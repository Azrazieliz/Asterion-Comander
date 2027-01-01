//! Independent head partitions of the original exact reverse attention.
use super::{numerics,cancelled,AtomicBool,Result};
/// Each head has disjoint q/k/v derivative coordinates. Its original
/// chronological accumulation order is retained exactly (not parallel sum).
pub fn reverse(q:&[Vec<f32>],k:&[Vec<f32>],v:&[Vec<f32>],prob:&[Vec<Vec<f32>>],dmix:&[Vec<f32>],heads:usize,context:usize,workers:usize,c:&AtomicBool)->Result<(Vec<Vec<f32>>,Vec<Vec<f32>>,Vec<Vec<f32>>)> {
 let t=q.len();if t==0{return Ok((vec![],vec![],vec![]));}let d=q[0].len();let width=d/heads;let scale=(width as f32).sqrt().recip();
 let mut dq=vec![vec![0.;d];t];let mut dk=dq.clone();let mut dv=dq.clone();
 if workers<=1{for i in 0..t{cancelled(c)?;for h in 0..heads{let s=h*width;let z=s+width;let p=&prob[i][h];let start=(i+1).saturating_sub(context);let mut dg=Vec::with_capacity(p.len());for(local,&weight)in p.iter().enumerate(){let j=start+local;dg.push(numerics::dot(&dmix[i][s..z],&v[j][s..z]));numerics::axpy(&mut dv[j][s..z],&dmix[i][s..z],weight);}let dot=numerics::dot(&dg,p);for(local,&weight)in p.iter().enumerate(){let j=start+local;let g=weight*(dg[local]-dot)*scale;numerics::axpy(&mut dq[i][s..z],&k[j][s..z],g);numerics::axpy(&mut dk[j][s..z],&q[i][s..z],g);}}}return Ok((dq,dk,dv));}
 // Split the exact destination rows into disjoint head tiles. There is no
 // extra per-head tensor allocation, no reordering within any destination.
 let head_tile=heads.div_ceil(workers.min(heads));let tile=head_tile*width;let groups=heads.div_ceil(head_tile);
 let mut qs=(0..groups).map(|_|Vec::with_capacity(t)).collect::<Vec<_>>();let mut ks=(0..groups).map(|_|Vec::with_capacity(t)).collect::<Vec<_>>();let mut vs=(0..groups).map(|_|Vec::with_capacity(t)).collect::<Vec<_>>();for row in &mut dq{for(i,part)in row.chunks_mut(tile).enumerate(){qs[i].push(part);}}for row in &mut dk{for(i,part)in row.chunks_mut(tile).enumerate(){ks[i].push(part);}}for row in &mut dv{for(i,part)in row.chunks_mut(tile).enumerate(){vs[i].push(part);}}
 std::thread::scope(|scope|{let handles=qs.into_iter().zip(ks).zip(vs).enumerate().map(|(group,((mut dq,mut dk),mut dv))|scope.spawn(move||->Result<()> {
  let h0=group*head_tile;let h1=(h0+head_tile).min(heads);
  for i in 0..t{cancelled(c)?;for h in h0..h1{let s=h*width;let z=s+width;let lo=(h-h0)*width;let hi=lo+width;let p=&prob[i][h];let start=(i+1).saturating_sub(context);let mut dg=Vec::with_capacity(p.len());for(local,&weight)in p.iter().enumerate(){let j=start+local;dg.push(numerics::dot(&dmix[i][s..z],&v[j][s..z]));numerics::axpy(&mut dv[j][lo..hi],&dmix[i][s..z],weight);}let dot=numerics::dot(&dg,p);for(local,&weight)in p.iter().enumerate(){let j=start+local;let g=weight*(dg[local]-dot)*scale;numerics::axpy(&mut dq[i][lo..hi],&k[j][s..z],g);numerics::axpy(&mut dk[j][lo..hi],&q[i][s..z],g);}}}Ok(())
 })).collect::<Vec<_>>();for h in handles{h.join().map_err(|_|"E_NUMERIC: native attention derivative worker terminated".to_owned())??;}Ok::<(),String>(())})?;Ok((dq,dk,dv))
}
