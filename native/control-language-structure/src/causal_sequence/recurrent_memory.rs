//! Input- and state-conditioned recurrent memory with per-channel update
//! gates. Unlike a dense second recurrent matrix, the gate adds just three
//! trainable coefficients per channel, enabling long retention with linear
//! rather than quadratic additional computation and storage.
pub(super) struct Trace{pub candidate:Vec<f32>,pub gate:Vec<f32>,pub normalized_logits:Vec<f32>,pub inverse_rms:f32}
/// An observed recurrent layer can accumulate correlated preactivations far
/// beyond tanh's useful derivative range. Normalize the actual full channel
/// vector, preserving direction and small-signal behavior. The smooth unit
/// reference scale avoids singular gradients and requires no new weights.
pub(super) fn normalize_logits(values:&mut [f32])->f32{
    let mean=values.iter().map(|&v|f64::from(v)*f64::from(v)).sum::<f64>()/values.len().max(1)as f64;
    let inverse=(1.+mean).sqrt().recip()as f32;
    for value in values{*value*=inverse;}inverse
}
/// Exact Jacobian-vector product for z / sqrt(1 + mean(z^2)). The common
/// scale derivative couples all channels; treating it as detached would
/// train a different architecture from the one actually used for cognition.
pub(super) fn normalize_backward(gradient:&mut [f32],normalized:&[f32],inverse:f32)->Result<(),String>{
    if gradient.len()!=normalized.len()||gradient.is_empty()||!inverse.is_finite()||inverse<=0.{return Err("E_NUMERIC: original normalized recurrent derivative trace".into());}
    let projection=gradient.iter().zip(normalized).map(|(&g,&x)|f64::from(g)*f64::from(x)).sum::<f64>()/gradient.len()as f64;
    for (g,&x) in gradient.iter_mut().zip(normalized){*g=(f64::from(inverse)*(f64::from(*g)-f64::from(x)*projection))as f32;}Ok(())
}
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

#[cfg(test)]mod normalized_tests{
    use super::*;
    #[test]fn cross_channel_normalization_exact_derivative_and_no_saturation_collapse(){
        let values=[5.7f32,-7.2,3.8,0.2];let upstream=[0.6f32,-0.4,0.3,1.1];
        let mut normalized=values;let inverse=normalize_logits(&mut normalized);let mut analytic=upstream;normalize_backward(&mut analytic,&normalized,inverse).unwrap();
        let objective=|mut v:[f32;4]|{normalize_logits(&mut v);v.iter().zip(upstream).map(|(&x,g)|f64::from(x)*f64::from(g)).sum::<f64>()};
        for i in 0..values.len(){let mut plus=values;let mut minus=values;plus[i]+=0.001;minus[i]-=0.001;let numeric=(objective(plus)-objective(minus))/f64::from(plus[i]-minus[i]);assert!((numeric-f64::from(analytic[i])).abs()<0.00015,"channel {i}: {numeric} != {}",analytic[i]);}
        let rms=(normalized.iter().map(|v|v*v).sum::<f32>()/normalized.len()as f32).sqrt();assert!(rms<1.);assert!(normalized.iter().map(|v|1.-v.tanh().powi(2)).sum::<f32>()>0.8);
    }
}
