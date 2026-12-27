//! Shared source-local reading structure, independent of question words.
//! Observed baselines/ink boxes, relative type scale and spacing determine
//! candidate reading units; competing row/column and title/body partitions
//! are retained rather than flattened into an invented identity.
use serde_json::{json,Value};
#[derive(Clone,Debug)]
pub struct Fragment{pub id:usize,pub bounds:[f64;4],pub scale:f64,pub anchor_only:bool,pub text:Option<String>,pub witness:Value}
#[derive(Clone,Debug)]
pub struct Assembly{pub groups:Vec<Vec<usize>>,pub primary:Option<Vec<usize>>,pub receipt:Value}
fn width(b:[f64;4])->f64{(b[2]-b[0]).max(0.)}
fn height(b:[f64;4])->f64{(b[3]-b[1]).max(0.)}
fn cx(b:[f64;4])->f64{(b[0]+b[2])*0.5}
fn cy(b:[f64;4])->f64{(b[1]+b[3])*0.5}
fn median(mut v:Vec<f64>)->f64{v.sort_by(f64::total_cmp);v.get(v.len()/2).copied().unwrap_or(1.).max(0.001)}
fn compatible(a:&Fragment,b:&Fragment,h:f64,w:f64)->bool{
 let x=a.bounds;let y=b.bounds;let dy=cy(y)-cy(x);let scale=(a.scale.max(b.scale)/a.scale.min(b.scale).max(0.001)).ln().abs();
 let align=(x[0]-y[0]).abs().min((cx(x)-cx(y)).abs()).min((x[2]-y[2]).abs());
 let overlap=(x[2].min(y[2])-x[0].max(y[0])).max(0.);
 dy>0.42*h&&dy<2.1*h&&scale<0.30&&(align<0.75*h+0.025*w || !a.anchor_only&&!b.anchor_only&&overlap>0.55*width(x).min(width(y)))
}
pub fn assemble(region:[f64;4],input:&[Fragment])->Assembly{
 let mut fs=input.iter().filter(|x|x.scale.is_finite()&&x.scale>0.&&x.bounds.iter().all(|v|v.is_finite())).take(48).cloned().collect::<Vec<_>>();
 let w=width(region).max(0.001);let h=median(fs.iter().map(|x|x.scale).collect());fs.sort_by(|a,b|cy(a.bounds).total_cmp(&cy(b.bounds)).then_with(||cx(a.bounds).total_cmp(&cx(b.bounds))));
 let mut rows:Vec<Vec<usize>>=vec![];
 for i in 0..fs.len(){if let Some(row)=rows.last_mut().filter(|r|(cy(fs[r[0]].bounds)-cy(fs[i].bounds)).abs()<0.42*h){row.push(i);}else{rows.push(vec![i]);}}
 for r in &mut rows{r.sort_by(|&a,&b|cx(fs[a].bounds).total_cmp(&cx(fs[b].bounds)));}
 let mut runs:Vec<Vec<usize>>=vec![];for row in &rows{for &i in row{let previous=runs.iter().enumerate().filter_map(|(j,r)|{let k=*r.last()?;compatible(&fs[k],&fs[i],h,w).then_some((j,(cx(fs[k].bounds)-cx(fs[i].bounds)).abs()/w+(cy(fs[i].bounds)-cy(fs[k].bounds))/h*0.15))}).min_by(|a,b|a.1.total_cmp(&b.1));if let Some((j,_))=previous{runs[j].push(i);}else{runs.push(vec![i]);}}}
 let group_scale=|r:&Vec<usize>|median(r.iter().map(|&i|fs[i].scale).collect());
 let mut ranked=runs.iter().enumerate().map(|(i,r)|{let s=group_scale(r);let first=cy(fs[r[0]].bounds);let cent=r.iter().map(|&i|cx(fs[i].bounds)).sum::<f64>()/r.len()as f64;let score=0.46*(s/h).ln()+0.16*(r.len()as f64).ln()-0.20*(cent-cx(region)).abs()/w-0.10*(first-region[1])/height(region).max(h);(i,score)}).collect::<Vec<_>>();
 ranked.sort_by(|a,b|b.1.total_cmp(&a.1));let complete=input.len()==fs.len();let one_column=rows.iter().all(|r|r.len()==1);let primary=ranked.first().filter(|a|complete&&(runs.len()==1||ranked.get(1).is_some_and(|b|a.1-b.1>0.16&&group_scale(&runs[a.0])>1.18*group_scale(&runs[b.0])))).map(|a|runs[a.0].iter().map(|&i|fs[i].id).collect::<Vec<_>>());
 let ids=|r:&Vec<usize>|r.iter().map(|&i|fs[i].id).collect::<Vec<_>>();
 let groups=runs.iter().map(ids).collect::<Vec<_>>();
 let receipt=json!({"actualRegionLocalFragments":fs.iter().map(|v|json!({"id":v.id,"sourceLocalBoundsOrAnchorProxy":v.bounds,"sourceLocalScale":v.scale,"anchorOnlyExtent":v.anchor_only,"actualSourceText":v.text,"sourceWitness":v.witness})).collect::<Vec<_>>(),"actualBaselineRows":rows.iter().map(ids).collect::<Vec<_>>(),"actualAlignedVerticalReadingUnits":groups,"actualCompetingRoleReadingUnits":ranked.iter().map(|(i,s)|json!({"fragmentIds":ids(&runs[*i]),"conditionalVisualRoleScore":s,"conditionalRelativeTypeScale":group_scale(&runs[*i])/h})).collect::<Vec<_>>(),"conditionalPrimaryReadingUnit":primary,"actualRowMajorReadingAlternative":rows.iter().flat_map(|r|ids(r)).collect::<Vec<_>>(),"actualColumnMajorReadingAlternative":runs.iter().flat_map(|r|ids(r)).collect::<Vec<_>>(),"singleColumnObserved":one_column,"completeFragmentScope":complete,"semanticIdentityEstablished":false,"roleNameVersusAnnotationEstablished":false});
 Assembly{groups,primary,receipt}
}
