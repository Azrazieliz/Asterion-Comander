//! Asterion-owned blocked native matrix computation. A packed row-major
//! product computes an entire sequence projection instead of independent
//! matrix-vector calls. Finite f32 inputs only. A different accumulation
//! order is an explicit numerical successor, not byte-identical arithmetic.
use std::sync::atomic::{AtomicBool, Ordering};
type R<T> = Result<T, String>;
fn cancelled(c:&AtomicBool)->R<()> { if c.load(Ordering::Acquire) {Err("E_CANCELLED: native matrix acquisition".into())} else {Ok(())} }
pub fn supported()->bool{
 #[cfg(target_arch="x86_64")] {return std::is_x86_feature_detected!("avx2")&&std::is_x86_feature_detected!("fma");}
 #[cfg(target_arch="aarch64")] {return std::arch::is_aarch64_feature_detected!("neon");}
 #[allow(unreachable_code)] false
}
pub fn transpose(source:&[f32],rows:usize,cols:usize)->Vec<f32>{let mut out=vec![0.;source.len()]; for i in (0..rows).step_by(32){for j in (0..cols).step_by(32){for r in i..(i+32).min(rows){for k in j..(j+32).min(cols){out[k*rows+r]=source[r*cols+k];}}}}out}
pub fn product(a:&[f32],b:&[f32],m:usize,k:usize,n:usize,workers:usize,c:&AtomicBool)->R<Vec<f32>>{
 if a.len()!=m.checked_mul(k).ok_or("E_SIZE: native matrix")?||b.len()!=k.checked_mul(n).ok_or("E_SIZE: native matrix")?||k==0||n==0{return Err("E_NUMERIC: native matrix geometry".into());}
 cancelled(c)?;let mut result=vec![0.;m.checked_mul(n).ok_or("E_SIZE: native matrix")?];if m==0{return Ok(result);}
 let rows=(m.div_ceil(workers.max(1)).div_ceil(4)*4).min(m);
 std::thread::scope(|s|{let jobs=result.chunks_mut(rows*n).enumerate().map(|(i,out)|s.spawn(move||{
  let input=&a[i*rows*k..i*rows*k+out.len()/n*k];
  #[cfg(target_arch="x86_64")]
  if std::is_x86_feature_detected!("avx512f")&&std::is_x86_feature_detected!("fma"){return unsafe{x86_wide::compute(input,b,out,k,n,c)};}
  #[cfg(target_arch="x86_64")]
  if std::is_x86_feature_detected!("avx2")&&std::is_x86_feature_detected!("fma"){return unsafe{x86::compute(input,b,out,k,n,c)};}
  #[cfg(target_arch="aarch64")]
  if std::arch::is_aarch64_feature_detected!("neon"){return unsafe{arm::compute(input,b,out,k,n,c)};}
  for (x,y) in input.chunks_exact(k).zip(out.chunks_exact_mut(n)){cancelled(c)?;for (r,&v) in x.iter().enumerate(){for (o,&w) in y.iter_mut().zip(&b[r*n..(r+1)*n]){*o+=v*w;}}}Ok(())
 })).collect::<Vec<_>>();for j in jobs{j.join().map_err(|_|"E_NUMERIC: native matrix worker failure".to_owned())??;}Ok::<(),String>(())})?;Ok(result)
}
#[cfg(target_arch="x86_64")]
mod x86{
 use super::*;use std::arch::x86_64::*;
 #[target_feature(enable="avx2,fma")]
 pub unsafe fn compute(a:&[f32],b:&[f32],out:&mut[f32],k:usize,n:usize,c:&AtomicBool)->R<()>{
  let m=a.len()/k;for tile in (0..n).step_by(64){cancelled(c)?;let limit=(tile+64).min(n);let full=tile+(limit-tile)/16*16;
   for i in (0..m).step_by(4){if i%64==0{cancelled(c)?;}let rc=(m-i).min(4);let mut j=tile;while j<full{
    let mut acc=[[_mm256_setzero_ps();2];4];for l in 0..k{let w0=_mm256_loadu_ps(b.as_ptr().add(l*n+j));let w1=_mm256_loadu_ps(b.as_ptr().add(l*n+j+8));for r in 0..rc{let x=_mm256_set1_ps(*a.get_unchecked((i+r)*k+l));acc[r][0]=_mm256_fmadd_ps(x,w0,acc[r][0]);acc[r][1]=_mm256_fmadd_ps(x,w1,acc[r][1]);}}for r in 0..rc{_mm256_storeu_ps(out.as_mut_ptr().add((i+r)*n+j),acc[r][0]);_mm256_storeu_ps(out.as_mut_ptr().add((i+r)*n+j+8),acc[r][1]);}j+=16;
   }for r in 0..rc{for j in full..limit{let mut v=0.;for l in 0..k{v+=a[(i+r)*k+l]*b[l*n+j];}out[(i+r)*n+j]=v;}}}
  }Ok(())
 }
}
#[cfg(target_arch="aarch64")]
mod arm{
 use super::*;use std::arch::aarch64::*;
 #[target_feature(enable="neon")]
 pub unsafe fn compute(a:&[f32],b:&[f32],out:&mut[f32],k:usize,n:usize,c:&AtomicBool)->R<()>{
  let m=a.len()/k;for tile in (0..n).step_by(64){cancelled(c)?;let limit=(tile+64).min(n);let full=tile+(limit-tile)/16*16;
   for i in (0..m).step_by(4){if i%64==0{cancelled(c)?;}let rc=(m-i).min(4);let mut j=tile;while j<full{
    let mut acc=[[vdupq_n_f32(0.);4];4]; for l in 0..k{let w=[vld1q_f32(b.as_ptr().add(l*n+j)),vld1q_f32(b.as_ptr().add(l*n+j+4)),vld1q_f32(b.as_ptr().add(l*n+j+8)),vld1q_f32(b.as_ptr().add(l*n+j+12))];for r in 0..rc{let x=vdupq_n_f32(*a.get_unchecked((i+r)*k+l));for q in 0..4{acc[r][q]=vfmaq_f32(acc[r][q],x,w[q]);}}}for r in 0..rc{for q in 0..4{vst1q_f32(out.as_mut_ptr().add((i+r)*n+j+q*4),acc[r][q]);}}j+=16;
   }for r in 0..rc{for j in full..limit{let mut v=0.;for l in 0..k{v+=a[(i+r)*k+l]*b[l*n+j];}out[(i+r)*n+j]=v;}}}
  }Ok(())
 }
}

#[cfg(target_arch="x86_64")]
mod x86_wide{
 use super::*;use std::arch::x86_64::*;
 // Same ascending K-order f32 FMA as the existing 8-wide backend. The
 // physical vector has sixteen coordinates, not a different reduction.
 #[target_feature(enable="avx512f,fma")]
 pub unsafe fn compute(a:&[f32],b:&[f32],out:&mut[f32],k:usize,n:usize,c:&AtomicBool)->R<()>{
  let m=a.len()/k;
  // Wider register reuse pays off on substantial expanding projections,
  // not contraction shapes or small worker shards. No additional buffers,
  // altered reduction order, or changed admission/worker scheduling.
  let expand_tile=m>=128 && n%64==0 && n>=k.saturating_mul(4);
  for tile in (0..n).step_by(64){
   cancelled(c)?;let limit=(tile+64).min(n);let full=tile+(limit-tile)/16*16;
   let mut i=0;
   if expand_tile && full-tile==64{
    while i+6<=m{
     if i%48==0{cancelled(c)?;}
     let mut acc=[[_mm512_setzero_ps();4];6];
     for l in 0..k{
      let w0=_mm512_loadu_ps(b.as_ptr().add(l*n+tile));
      let w1=_mm512_loadu_ps(b.as_ptr().add(l*n+tile+16));
      let w2=_mm512_loadu_ps(b.as_ptr().add(l*n+tile+32));
      let w3=_mm512_loadu_ps(b.as_ptr().add(l*n+tile+48));
      for r in 0..6{let x=_mm512_set1_ps(*a.get_unchecked((i+r)*k+l));
       acc[r][0]=_mm512_fmadd_ps(x,w0,acc[r][0]);
       acc[r][1]=_mm512_fmadd_ps(x,w1,acc[r][1]);
       acc[r][2]=_mm512_fmadd_ps(x,w2,acc[r][2]);
       acc[r][3]=_mm512_fmadd_ps(x,w3,acc[r][3]);}
     }
     for r in 0..6{for q in 0..4{_mm512_storeu_ps(out.as_mut_ptr().add((i+r)*n+tile+q*16),acc[r][q]);}}
     i+=6;
    }
   }
   for i in (i..m).step_by(4){if i%64==0{cancelled(c)?;}let rc=(m-i).min(4);let mut j=tile;while j+32<=full{
    let mut acc=[[_mm512_setzero_ps();2];4];for l in 0..k{let w0=_mm512_loadu_ps(b.as_ptr().add(l*n+j));let w1=_mm512_loadu_ps(b.as_ptr().add(l*n+j+16));for r in 0..rc{let x=_mm512_set1_ps(*a.get_unchecked((i+r)*k+l));acc[r][0]=_mm512_fmadd_ps(x,w0,acc[r][0]);acc[r][1]=_mm512_fmadd_ps(x,w1,acc[r][1]);}}for r in 0..rc{_mm512_storeu_ps(out.as_mut_ptr().add((i+r)*n+j),acc[r][0]);_mm512_storeu_ps(out.as_mut_ptr().add((i+r)*n+j+16),acc[r][1]);}j+=32;
   }if j<full{let mut acc=[_mm512_setzero_ps();4];for l in 0..k{let w=_mm512_loadu_ps(b.as_ptr().add(l*n+j));for r in 0..rc{let x=_mm512_set1_ps(*a.get_unchecked((i+r)*k+l));acc[r]=_mm512_fmadd_ps(x,w,acc[r]);}}for r in 0..rc{_mm512_storeu_ps(out.as_mut_ptr().add((i+r)*n+j),acc[r]);}}
   for r in 0..rc{for j in full..limit{let mut value=0.;for l in 0..k{value+=a[(i+r)*k+l]*b[l*n+j];}out[(i+r)*n+j]=value;}}}
  }Ok(())
 }
}
