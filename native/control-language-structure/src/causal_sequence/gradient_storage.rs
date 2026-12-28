//! Exact selective gradient storage. Factorized vocabulary updates touch
//! only the selected leaf cluster plus input embedding rows. Keep dense
//! recurrent/attention/group parameters and allocate embedding gradients
//! and token biases on first use; no omitted nonzero derivative. Legacy
//! models keep their existing dense gradient representation.
use std::collections::BTreeMap;
pub(super) trait Sink{
 fn add(&mut self,at:usize,value:f32);
 fn range_mut(&mut self,start:usize,len:usize)->&mut[f32];
}
impl Sink for [f32]{
 fn add(&mut self,at:usize,value:f32){self[at]+=value;}
 fn range_mut(&mut self,start:usize,len:usize)->&mut[f32]{&mut self[start..start+len]}
}
impl Sink for Vec<f32>{
 fn add(&mut self,at:usize,value:f32){self[at]+=value;}
 fn range_mut(&mut self,start:usize,len:usize)->&mut[f32]{&mut self[start..start+len]}
}
pub(super) fn touched_upper(v:usize,steps:usize)->usize{v.min(steps.saturating_mul(super::factored_output::group_width(v).saturating_add(1)))}
fn body_count(n:usize,v:usize,width:usize)->usize{n-v*width-v}
fn sparse_extent(n:usize,v:usize,width:usize,steps:usize)->u64{(body_count(n,v,width)as u64).saturating_mul(4).saturating_add((touched_upper(v,steps)as u64).saturating_mul((width as u64).saturating_mul(4).saturating_add(192)))}
pub(super) fn gradient_extent(n:usize,v:usize,width:usize,steps:usize,factored:bool)->u64{
 let dense=(n as u64).saturating_mul(4);if factored{dense.min(sparse_extent(n,v,width,steps))}else{dense}
}
pub(super) fn update_extent(n:usize,v:usize,width:usize,steps:usize,factored:bool)->u64{
 if factored&&sparse_extent(n,v,width,steps)<(n as u64).saturating_mul(4){(body_count(n,v,width)as u64).saturating_add((touched_upper(v,steps)as u64).saturating_mul((width as u64).saturating_add(1)))}else{n as u64}
}
pub(super) enum Buffer{
 Dense(Vec<f32>),
 Sparse{width:usize,v:usize,n:usize,embedding:BTreeMap<usize,Vec<f32>>,body:Vec<f32>,bias:BTreeMap<usize,f32>},
}
impl Buffer{
 pub(super) fn new(n:usize,v:usize,width:usize,steps:usize,factored:bool)->Self{
  if factored&&sparse_extent(n,v,width,steps)<(n as u64).saturating_mul(4){Self::Sparse{width,v,n,embedding:BTreeMap::new(),body:vec![0.;body_count(n,v,width)],bias:BTreeMap::new()}}
  else{Self::Dense(vec![0.;n])}
 }
 pub(super) fn squared_norm(&self)->f64{
  // Exactly the original coefficient index order, excluding only untouched
  // mathematical zeros. Ordered sparse rows and biases preserve reduction.
  let mut total=0f64;let mut add=|g:f32|{total+=f64::from(g)*f64::from(g);};
  match self{
   Self::Dense(v)=>{for &x in v{add(x);}},
   Self::Sparse{embedding,body,bias,..}=>{for row in embedding.values(){for &x in row{add(x);}}for &x in body{add(x);}for &x in bias.values(){add(x);}}
  }total
 }
 pub(super) fn visit_slices(&self,mut visit:impl FnMut(usize,&[f32])){
  match self{Self::Dense(v)=>visit(0,v),Self::Sparse{width,v,n,embedding,body,bias}=>{for (&row,g) in embedding{visit(row* *width,g);}visit(*v* *width,body);for (&i,g) in bias{visit(*n-*v+i,std::slice::from_ref(g));}}}
 }
 pub(super) fn apply(self,weights:&mut[f32],scale:f32){
  match self{
   Self::Dense(grad)=>{for(w,g)in weights.iter_mut().zip(grad){*w-=scale*g;}},
   Self::Sparse{width,v,n,embedding,body,bias}=>{
    for (row,g)in embedding{let start=row*width;for(w,g)in weights[start..start+width].iter_mut().zip(g){*w-=scale*g;}}
    let start=v*width;for(w,g)in weights[start..n-v].iter_mut().zip(body){*w-=scale*g;}
    for(i,g)in bias{weights[n-v+i]-=scale*g;}
   }
  }
 }
}
impl Sink for Buffer{
 fn add(&mut self,at:usize,value:f32){
  match self{
   Self::Dense(v)=>v[at]+=value,
   Self::Sparse{width,v,n,embedding,body,bias}=>{let b=(*v)*(*width);
    if at<b{let row=at/ *width;embedding.entry(row).or_insert_with(||vec![0.;*width])[at% *width]+=value;}
    else if at<*n-*v{body[at-b]+=value;}
    else{*bias.entry(at-(*n-*v)).or_default()+=value;}
   }
  }
 }
 fn range_mut(&mut self,start:usize,len:usize)->&mut[f32]{
  match self{
   Self::Dense(v)=>&mut v[start..start+len],
   Self::Sparse{width,v,n,embedding,body,..}=>{let b=(*v)*(*width);
    if start<b{let offset=start% *width;assert!(offset+len<=*width);let row=start/ *width;&mut embedding.entry(row).or_insert_with(||vec![0.;*width])[offset..offset+len]}
    else{assert!(start+len<=*n-*v);&mut body[start-b..start-b+len]}
   }
  }
 }
}
