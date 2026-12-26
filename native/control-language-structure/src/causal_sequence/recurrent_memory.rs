//! Input- and state-conditioned recurrent memory with per-channel update
//! gates. Unlike a dense second recurrent matrix, the gate adds just three
//! trainable coefficients per channel, enabling long retention with linear
//! rather than quadratic additional computation and storage.
pub(super) struct Trace{pub candidate:Vec<f32>,pub gate:Vec<f32>}
pub(super) fn sigmoid(x:f32)->f32{
    if x>=0.{1./(1.+(-x).exp())}else{let e=x.exp();e/(1.+e)}
}
pub(super) fn forward(candidate:f32,x:f32,previous:f32,a:f32,b:f32,bias:f32)->(f32,f32){
    let gate=sigmoid(a*x+b*previous+bias);
    // Convex mixture preserves the existing state [-1,1] invariant.
    let output=previous*(1.-gate)+candidate*gate;
    (output.clamp(-1.,1.),gate)
}
pub(super) struct Reverse{pub candidate_logit:f32,pub input:f32,pub previous:f32,pub a:f32,pub b:f32,pub bias:f32}
pub(super) fn backward(dy:f32,candidate:f32,gate:f32,x:f32,previous:f32,a:f32,b:f32)->Reverse{
    let dg=dy*(candidate-previous)*gate*(1.-gate);
    Reverse{candidate_logit:dy*gate*(1.-candidate*candidate),input:dg*a,previous:dy*(1.-gate)+dg*b,a:dg*x,b:dg*previous,bias:dg}
}
