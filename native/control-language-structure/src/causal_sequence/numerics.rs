//! Dense and block-quantized numeric kernels. Dispatch only to native CPU
//! instruction sets available on the current host; scalar fallback remains
//! the portable reference. No device accelerator or throughput claim.
#[inline]
fn scalar_dot(a:&[f32],b:&[f32])->f32{a.iter().zip(b).map(|(x,y)|x*y).sum()}
#[inline]
fn scalar_i8_dot(a:&[i8],b:&[f32])->f32{a.iter().zip(b).map(|(&x,&y)|f32::from(x)*y).sum()}
#[inline]
fn scalar_axpy(dst:&mut[f32],src:&[f32],scale:f32){for(d,s)in dst.iter_mut().zip(src){*d+=scale*s;}}

pub(super) fn available_backend()->&'static str{
    #[cfg(target_arch="x86_64")]
    if std::is_x86_feature_detected!("avx2"){return "x86_64-avx2";}
    #[cfg(target_arch="aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon"){return "aarch64-neon";}
    "scalar-f32"
}
#[inline]
pub(super) fn dot(a:&[f32],b:&[f32])->f32{
    debug_assert_eq!(a.len(),b.len());let n=a.len().min(b.len());let a=&a[..n];let b=&b[..n];
    #[cfg(target_arch="x86_64")]
    if n>=32&&std::is_x86_feature_detected!("avx2"){return unsafe{x86::dot(a,b)};}
    #[cfg(target_arch="aarch64")]
    if n>=16&&std::arch::is_aarch64_feature_detected!("neon"){return unsafe{arm::dot(a,b)};}
    scalar_dot(a,b)
}
#[inline]
pub(super) fn dot_i8(a:&[i8],b:&[f32])->f32{
    debug_assert_eq!(a.len(),b.len());let n=a.len().min(b.len());let a=&a[..n];let b=&b[..n];
    #[cfg(target_arch="x86_64")]
    if n>=16&&std::is_x86_feature_detected!("avx2"){return unsafe{x86::dot_i8(a,b)};}
    #[cfg(target_arch="aarch64")]
    if n>=16&&std::arch::is_aarch64_feature_detected!("neon"){return unsafe{arm::dot_i8(a,b)};}
    scalar_i8_dot(a,b)
}
#[inline]
pub(super) fn axpy(dst:&mut[f32],src:&[f32],scale:f32){
    debug_assert_eq!(dst.len(),src.len());let n=dst.len().min(src.len());let dst=&mut dst[..n];let src=&src[..n];
    #[cfg(target_arch="x86_64")]
    if n>=32&&std::is_x86_feature_detected!("avx2"){unsafe{x86::axpy(dst,src,scale)};return;}
    #[cfg(target_arch="aarch64")]
    if n>=16&&std::arch::is_aarch64_feature_detected!("neon"){unsafe{arm::axpy(dst,src,scale)};return;}
    scalar_axpy(dst,src,scale)
}
#[cfg(target_arch="x86_64")]
mod x86{
    use super::*;use std::arch::x86_64::*;
    #[target_feature(enable="avx2")]
    pub unsafe fn dot(a:&[f32],b:&[f32])->f32{
        let mut acc=_mm256_setzero_ps();let mut i=0;
        while i+8<=a.len(){
            let x=_mm256_loadu_ps(a.as_ptr().add(i));let y=_mm256_loadu_ps(b.as_ptr().add(i));
            acc=_mm256_add_ps(acc,_mm256_mul_ps(x,y));i+=8;
        }
        let mut lanes=[0.;8];_mm256_storeu_ps(lanes.as_mut_ptr(),acc);
        lanes.iter().sum::<f32>()+scalar_dot(&a[i..],&b[i..])
    }
    #[target_feature(enable="avx2")]
    pub unsafe fn dot_i8(a:&[i8],b:&[f32])->f32{
        let mut acc=_mm256_setzero_ps();let mut i=0;
        while i+8<=a.len(){
            let bytes=_mm_loadl_epi64(a.as_ptr().add(i).cast());let x=_mm256_cvtepi32_ps(_mm256_cvtepi8_epi32(bytes));
            acc=_mm256_add_ps(acc,_mm256_mul_ps(x,_mm256_loadu_ps(b.as_ptr().add(i))));i+=8;
        }
        let mut lanes=[0.;8];_mm256_storeu_ps(lanes.as_mut_ptr(),acc);
        lanes.iter().sum::<f32>()+scalar_i8_dot(&a[i..],&b[i..])
    }
    #[target_feature(enable="avx2")]
    pub unsafe fn axpy(dst:&mut[f32],src:&[f32],scale:f32){
        let s=_mm256_set1_ps(scale);let mut i=0;
        while i+8<=dst.len(){
            let d=_mm256_loadu_ps(dst.as_ptr().add(i));let x=_mm256_loadu_ps(src.as_ptr().add(i));
            _mm256_storeu_ps(dst.as_mut_ptr().add(i),_mm256_add_ps(d,_mm256_mul_ps(s,x)));i+=8;
        }
        scalar_axpy(&mut dst[i..],&src[i..],scale)
    }
}
#[cfg(target_arch="aarch64")]
mod arm{
    use super::*;use std::arch::aarch64::*;
    #[target_feature(enable="neon")]
    pub unsafe fn dot(a:&[f32],b:&[f32])->f32{
        let mut acc=vdupq_n_f32(0.);let mut i=0;
        while i+4<=a.len(){
            acc=vaddq_f32(acc,vmulq_f32(vld1q_f32(a.as_ptr().add(i)),vld1q_f32(b.as_ptr().add(i))));i+=4;
        }
        vaddvq_f32(acc)+scalar_dot(&a[i..],&b[i..])
    }
    #[target_feature(enable="neon")]
    pub unsafe fn dot_i8(a:&[i8],b:&[f32])->f32{
        let mut lo=vdupq_n_f32(0.);let mut hi=vdupq_n_f32(0.);let mut i=0;
        while i+8<=a.len(){
            let w=vmovl_s8(vld1_s8(a.as_ptr().add(i)));
            let x=vcvtq_f32_s32(vmovl_s16(vget_low_s16(w)));let y=vcvtq_f32_s32(vmovl_s16(vget_high_s16(w)));
            lo=vaddq_f32(lo,vmulq_f32(x,vld1q_f32(b.as_ptr().add(i))));
            hi=vaddq_f32(hi,vmulq_f32(y,vld1q_f32(b.as_ptr().add(i+4))));i+=8;
        }
        vaddvq_f32(lo)+vaddvq_f32(hi)+scalar_i8_dot(&a[i..],&b[i..])
    }
    #[target_feature(enable="neon")]
    pub unsafe fn axpy(dst:&mut[f32],src:&[f32],scale:f32){
        let s=vdupq_n_f32(scale);let mut i=0;
        while i+4<=dst.len(){
            let d=vld1q_f32(dst.as_ptr().add(i));let x=vld1q_f32(src.as_ptr().add(i));
            vst1q_f32(dst.as_mut_ptr().add(i),vaddq_f32(d,vmulq_f32(s,x)));i+=4;
        }
        scalar_axpy(&mut dst[i..],&src[i..],scale)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn hardware_kernels_match_portable_reference(){
        for n in [0,1,7,8,15,16,31,32,63,64,65,257,1027]{
            let a=(0..n).map(|i|((i*37%131)as f32-65.)/29.).collect::<Vec<_>>();
            let b=(0..n).map(|i|((i*19%137)as f32-68.)/39.).collect::<Vec<_>>();
            let q=(0..n).map(|i|((i*41%255)as i16-127)as i8).collect::<Vec<_>>();
            let r=scalar_dot(&a,&b);let v=dot(&a,&b);
            assert!((r-v).abs()<=3e-4*(1.+r.abs()),"dense {n} {r} {v}");
            let r=scalar_i8_dot(&q,&b);let v=dot_i8(&q,&b);
            assert!((r-v).abs()<=2e-3*(1.+r.abs()),"int8 {n} {r} {v}");
            let mut r=a.clone();let mut v=a.clone();scalar_axpy(&mut r,&b,0.73);axpy(&mut v,&b,0.73);
            assert_eq!(r,v);
        }
    }
}
