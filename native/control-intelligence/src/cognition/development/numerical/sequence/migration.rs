//! Exact inference-preserving migrations within the sequence candidate family.
//! No arbitrary parameter alignment, unit conversion or accepted activation.
use super::*;

pub(super) fn migrate(q:&Value,c:&AtomicBool)->Result<Value,String>{
    admit(q)?;
    let mut m=open_sequence(&q["model"],c)?;
    let prior=q["model"]["digest"].as_str().ok_or("E_REVISION: migration predecessor")?.to_owned();
    let source=roots(&q["sourceRoots"])?;
    if source.is_empty(){return Err("E_PROVENANCE: migration source roots required".into());}
    let prune:usize=match q.get("pruneNeutralSuffix"){Some(v)=>decode(v)?,None=>0};
    let reset:BTreeSet<String>=match q.get("resetParameters"){Some(v)=>decode(v)?,None=>BTreeSet::new()};
    let freeze:BTreeSet<String>=match q.get("freezeParameters"){Some(v)=>decode(v)?,None=>BTreeSet::new()};
    if prune==0&&reset.is_empty()&&freeze.is_empty(){return Err("E_TYPE: explicit migration required".into());}
    if prune>=m.layers.len(){return Err("E_SHAPE: cannot remove final underlying computation".into());}
    let retained=m.layers.len()-prune;
    let cost=m.layers.iter().fold(0u64,|n,l|n.saturating_add((l.parameters.len() as u64).saturating_mul(16)));
    if cost>work(q){return Err("E_RESOURCE: migration primitive grant".into());}
    for l in &m.layers[retained..]{
        stop(c)?;
        if !l.residual||l.parameters.iter().any(|p|p.value!=0.){
            return Err("E_INCOMPATIBLE: only exactly zero neutral residual suffixes can be pruned".into());
        }
    }
    let ids:BTreeSet<String>=m.layers[..retained].iter().flat_map(|l|&l.parameters).map(|p|p.id.clone()).collect();
    if !reset.is_subset(&ids)||!freeze.is_subset(&ids){
        return Err("E_INCOMPATIBLE: migration ids must name retained parameters exactly".into());
    }
    let removed:Vec<String>=m.layers[retained..].iter().map(|l|l.id.clone()).collect();
    m.layers.truncate(retained);
    for p in m.layers.iter_mut().flat_map(|l|&mut l.parameters){
        stop(c)?;
        if reset.contains(&p.id){p.first=0.;p.second=0.;p.clock=0;}
        if freeze.contains(&p.id){p.trainable=false;}
    }
    m.predecessor=Some(prior);
    m.source_roots.extend(source);
    validate_sequence(&m,c)?;
    let model=seal_model(&m)?;
    if resident_bytes(&model)?.saturating_mul(4)>memory(q){return Err("E_RESOURCE: migration residency".into());}
    Ok(json!({"state":"candidate","model":model,"prunedLayers":removed,"resetParameters":reset,
        "frozenParameters":freeze,"preservation":"finite inference values; signed zero, resource effects and future optimizer trajectory excluded",
        "objectiveComplete":false,"independentQualification":false,"activationAuthorized":false}))
}

#[cfg(test)]
mod tests{
    use super::*;
    use super::super::tests::model;
    #[test]
    fn exact_units_neutral_pruning_and_explicit_optimizer_reset(){
        let c=AtomicBool::new(false);
        let mut original=model();
        original.input_ports[0].unit="m".into();
        original.layers[0].output_ports[0].unit="m".into();
        assert!(validate_sequence(&original,&c).is_err());
        let ratios=coefficient_units(&original.input_ports,&original.layers[0]);
        original.layers[0].coefficient_units=ratios;
        original.updates=3;
        original.layers[0].parameters[0].clock=3;
        original.layers[0].parameters[0].first=0.1;
        original.layers[0].parameters[0].second=0.2;
        original.layers[0].parameters[1].clock=2;
        original.layers[0].parameters[1].first=0.3;
        let prior=seal_model(&original).unwrap();
        let grown=training::grow(&json!({"model":prior,"layerId":"neutral","recurrent":true,"sourceRoots":["growth"]}),&c).unwrap();
        let result=migrate(&json!({"model":grown["model"],"sourceRoots":["migration"],"pruneNeutralSuffix":1,
            "resetParameters":["x"],"freezeParameters":["h"]}),&c).unwrap();
        let migrated=open_sequence(&result["model"],&c).unwrap();
        assert_eq!(migrated.layers.len(),1);
        assert_eq!(migrated.layers[0].parameters[0].clock,0);
        assert_eq!(migrated.layers[0].parameters[1].clock,2);
        assert!(!migrated.layers[0].parameters[1].trainable);
        let (mut a,mut b)=(zero_state(&original),zero_state(&migrated));
        for x in [0.2,0.5,-1.]{
            a=step(&original,&[x],&a,&c).unwrap();
            b=step(&migrated,&[x],&b,&c).unwrap();
            assert_eq!(a,b);
        }
        let mut incompatible=open_sequence(&grown["model"],&c).unwrap();
        incompatible.layers[1].parameters[0].value=0.1;
        assert!(migrate(&json!({"model":seal_model(&incompatible).unwrap(),"sourceRoots":["migration"],"pruneNeutralSuffix":1}),&c).is_err());
    }
}
