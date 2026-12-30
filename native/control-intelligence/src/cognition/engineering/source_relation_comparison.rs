//! Productive typed relation partition over original keyed populations.
//! The field/key roles, source formats and diagnostics are derived from
//! original requirements, not a catalog of inventory-like applications.
use super::*;

#[derive(Clone,Debug)]
struct FieldRole{key:String,aliases:Vec<String>,kind:Kind,span:[usize;2],inferred_type:bool,nonnegative:bool}
#[derive(Clone,Debug)]
struct Comparison{format:String,fields:Vec<FieldRole>,key:String,classes:BTreeSet<String>,conflicts:bool,invalid:bool,immutable_inputs:bool,evidence:Vec<Value>,unresolved:Vec<Value>}
fn joined(w:&[frames::Word])->String{w.iter().map(|x|x.word.as_str()).collect::<Vec<_>>().join("_")}
fn role_named(roles:&BTreeSet<String>,head:&str)->bool{roles.iter().any(|r|r==head||frames::singular(r)==head||head.len()>=2&&r.strip_suffix('s')==Some(head))}
fn is_two(s:&str)->bool{matches!(s,"two"|"2"|"pair")}
fn family(s:&str)->Option<&'static str>{match s{"added"|"additions"|"introduced"|"new"=>Some("added"),"removed"|"removals"|"deleted"|"missing"=>Some("removed"),"changed"|"changes"|"modified"|"different"|"updated"=>Some("changed"),"unchanged"|"identical"|"same"=>Some("unchanged"),_=>None}}
fn sentences<'a>(s:&str,w:&'a[frames::Word])->Vec<&'a[frames::Word]>{let mut out=vec![];let mut start=0;for i in 1..w.len(){if s[w[i-1].z..w[i].a].chars().any(|c|matches!(c,'.'|'?'|'!'|';')||c=='\n'){out.push(&w[start..i]);start=i;}}if start<w.len(){out.push(&w[start..]);}out}
fn evidence(s:&str,w:&[frames::Word],role:&str)->Value{let span=[w.first().unwrap().a,w.last().unwrap().z];json!({"actualOriginalSpan":span,"actualOriginalText":&s[span[0]..span[1]],"actualDerivationRole":role,"externalEffectsAuthorized":false})}
fn derive(q:&Value,objective:&str,obligations:&Value)->Result<Option<Comparison>,String>{
 let words=frames::tokens(objective);if words.is_empty(){return Ok(None);}
 let clauses=sentences(objective,&words);let mut format=None;let mut output=false;let mut ev=vec![];let mut classes=BTreeSet::new();let mut conflict_heads=BTreeSet::new();let mut invalid_heads=BTreeSet::new();let mut immutable_inputs=false;
 for w in &clauses{
  if let Some(i)=w.iter().position(|x|matches!(x.word.as_str(),"compare"|"reconcile"|"diff"|"difference")){
   if let Some(j)=w.iter().enumerate().skip(i+1).find(|(_,x)|fmt(&x.word)).map(|(i,_)|i){if w[i+1..j].iter().any(|x|is_two(&x.word)){format=Some(w[j].word.clone());ev.push(evidence(objective,w,"original-two-population-relative-computation"));}}
  }
  if w.iter().any(|x|matches!(x.word.as_str(),"detect"|"identify"|"compare"|"report"|"reconcile")){let found=w.iter().filter_map(|x|family(&x.word)).map(str::to_owned).collect::<BTreeSet<_>>();if !found.is_empty(){classes.extend(found);ev.push(evidence(objective,w,"original-membership-and-value-partitions"));}}
  for(i,x)in w.iter().enumerate(){
   if matches!(x.word.as_str(),"duplicate"|"duplicates")&&w[..i].iter().any(|z|matches!(z.word.as_str(),"conflicting"|"conflict"|"different"|"invalid")){if let Some(head)=w.get(i+1){conflict_heads.insert(frames::singular(&head.word));ev.push(evidence(objective,w,"original-identity-conflict"));}}
   if matches!(x.word.as_str(),"invalid"|"malformed"|"incorrect"){if let Some(head)=w.get(i+1){invalid_heads.insert(frames::singular(&head.word));ev.push(evidence(objective,w,"original-value-validity"));}}
   if matches!(x.word.as_str(),"produce"|"report"|"export"|"output"|"write")&&w[i+1..].iter().any(|z|z.word=="json"){output=true;ev.push(evidence(objective,w,"original-json-output"));}
  }
  if w.iter().any(|x|matches!(x.word.as_str(),"entry"|"command"|"cli"|"parse"|"parsing"|"handling"|"deterministic")){ev.push(evidence(objective,w,"original-ordinary-file-io-entrypoint-and-report-contract"));}
  if w.iter().any(|x|matches!(x.word.as_str(),"modify"|"overwrite"|"alter"|"change"))&&w.iter().any(|x|matches!(x.word.as_str(),"not"|"never"|"without"))&&w.iter().any(|x|matches!(x.word.as_str(),"input"|"source"|"file"|"files")){immutable_inputs=true;ev.push(evidence(objective,w,"read-only-original-inputs"));}
 }
 let Some(format)=format else{return Ok(None);};
 if !output||!classes.contains("added")||!classes.contains("removed")||!classes.contains("changed"){return Ok(None);}
 let mut fields=Vec::<FieldRole>::new();
 if let Some(reviewed)=source_contract(q,objective)?{
  let sources=reviewed.values().collect::<Vec<_>>();if sources.len()!=2||sources[0].fields!=sources[1].fields{return Ok(None);}
  for (key,t)in &sources[0].fields{fields.push(FieldRole{key:key.clone(),aliases:vec![key.clone()],kind:*t,span:[0,0],inferred_type:false,nonnegative:false});}
 }else{
  for w in &clauses{
   let Some(i)=w.iter().position(|x|matches!(x.word.as_str(),"row"|"record"|"entry"|"rows"|"records"|"entries"))else{continue;};
   let Some(j)=w.iter().enumerate().skip(i+1).find(|(_,x)|matches!(x.word.as_str(),"has"|"have"|"contains"|"contain"|"includes"|"include"|"with")).map(|(i,_)|i)else{continue;};
   for g in frames::nominal_groups(objective,&w[j+1..]){
    let start=g.iter().position(|x|!matches!(x.word.as_str(),"a"|"an"|"the"|"each"|"all"|"and")).unwrap_or(g.len());
    let mut group=&g[start..];if group.is_empty(){continue;}
    let explicit=if group.len()>1{kind(&group[0].word)}else{None};
    if explicit.is_some(){group=&group[1..];}
    if group.is_empty()||group.iter().any(|x|!ident(&x.word)){return Ok(None);}
    let full=joined(group);let head=group.last().unwrap().word.clone();let stem=frames::singular(&head);
    let key=if role_named(&conflict_heads,&stem){head.clone()}else{full.clone()};
    if fields.iter().any(|f|f.key==key){return Ok(None);}
    let count=explicit.is_none()&&matches!(stem.as_str(),"count"|"quantity")&&role_named(&invalid_heads,&stem);
    let numeric=explicit.is_none()&&matches!(stem.as_str(),"amount"|"number"|"measurement"|"price"|"weight"|"distance"|"duration")&&role_named(&invalid_heads,&stem);
    let t=explicit.unwrap_or(if count{Kind::Int}else if numeric{Kind::Number}else{Kind::Text});
    let mut aliases=vec![key.clone(),full.clone(),group.iter().map(|x|x.word.as_str()).collect::<Vec<_>>().join(" ")];aliases.sort();aliases.dedup();
    fields.push(FieldRole{key,aliases,kind:t,span:[group[0].a,group.last().unwrap().z],inferred_type:explicit.is_none(),nonnegative:count});
   }
   ev.push(evidence(objective,w,"actual-original-declared-row-shape"));
  }
 }
 if fields.len()<2{return Ok(None);}
 let keys=fields.iter().filter(|f|f.aliases.iter().any(|a|role_named(&conflict_heads,&frames::singular(a.split('_').last().unwrap_or(a))))).map(|f|f.key.clone()).collect::<Vec<_>>();
 let key=if keys.len()==1{keys[0].clone()}else if keys.is_empty(){let ids=fields.iter().filter(|f|matches!(f.key.split('_').last(),Some("id"|"identifier"|"key"))).collect::<Vec<_>>();let[id]=ids.as_slice()else{return Ok(None);};id.key.clone()}else{return Ok(None);};
 let mut unresolved=vec![];for c in obligations["candidateObligations"].as_array().into_iter().flatten(){let span=&c["predicateSpan"];if span.is_array()&&!ev.iter().any(|v|v["actualOriginalSpan"][0].as_u64().zip(v["actualOriginalSpan"][1].as_u64()).zip(span[0].as_u64().zip(span[1].as_u64())).is_some_and(|((a,b),(x,y))|a<=x&&y<=b)){unresolved.push(json!({"actualOriginalUnattributedRequirement":c,"actualNativeSourceProposalNotWholeObjectiveProof":true}));}}
 Ok(Some(Comparison{format,fields,key,classes,conflicts:!conflict_heads.is_empty(),invalid:!invalid_heads.is_empty(),immutable_inputs,evidence:ev,unresolved}))
}
fn spec(p:&Comparison)->Value{json!({"schema":"asterion.control.original-keyed-relative-source-comparison/1","originalNamedInputRoles":["before","after"],"format":p.format,"outputFormat":"json","identityField":p.key,"fields":p.fields.iter().map(|f|json!({"name":f.key,"originalHeaderAlternatives":f.aliases,"type":label(f.kind),"actualTypeInferenceNotOwnerDeclaration":f.inferred_type,"nonnegative":f.nonnegative,"originalFieldSpan":f.span})).collect::<Vec<_>>(),"actualRelativeMembershipClasses":p.classes,"actualDerivedTypedRelationMechanism":[{"operation":"read-typed-source-populations","outputs":["before","after"]},{"operation":"validate-and-index-by-original-identity","identity":p.key,"outputs":["beforeIndex","afterIndex","diagnostics","disputed"]},{"operation":"union-key-membership-partition","inputs":["beforeIndex","afterIndex"],"identity":p.key,"distinctPartitions":["before-only","after-only","both"]},{"operation":"compare-shared-key-original-field-values","fields":p.fields.iter().filter(|f|f.key!=p.key).map(|f|&f.key).collect::<Vec<_>>(),"sourceOperation":"field-value-inequality"},{"operation":"construct-deterministic-structured-report","inputs":["partitions","diagnostics"],"output":"json"}],"originalConflictingIdentityObligation":p.conflicts,"originalInvalidValueObligation":p.invalid,"originalReadOnlyInputBoundary":p.immutable_inputs,"actualOriginalScopeEvidence":p.evidence,"unresolvedOriginalSourceRequirements":p.unresolved})}
fn emit(p:&Comparison)->Vec<Value>{
 let mut files=vec![];let contract=spec(p);
 add_file(&mut files,"control_app/__init__.py","\"\"\"Original source-derived keyed relation comparison.\"\"\"\n".into());
 add_file(&mut files,"control_app/schema.py",format!("import json\nSPEC = json.loads({})\n",py(&contract.to_string())));
 add_file(&mut files,"control_app/ingestion.py",r#"import csv
import json
from decimal import Decimal, InvalidOperation
from pathlib import Path
from .schema import SPEC

def _header_role(headers, field):
    normalized = {}
    for h in headers:
        k = str(h).strip().lower().replace(' ', '_')
        if k in normalized: raise ValueError('competing normalized header names')
        normalized[k] = h
    candidates = {normalized[a.lower().replace(' ', '_')] for a in field['originalHeaderAlternatives'] if a.lower().replace(' ', '_') in normalized}
    if len(candidates) != 1: raise ValueError(f"unresolved or competing column for {field['name']}")
    return next(iter(candidates))

def _typed(value, field):
    kind = field['type']
    if kind.startswith('nullable-'):
        if value is None or value == '': return None
        kind = kind.removeprefix('nullable-')
    if kind == 'string':
        if value is None: raise ValueError('missing text value')
        return str(value)
    if kind == 'boolean':
        if value is True or str(value).strip().lower() == 'true': return True
        if value is False or str(value).strip().lower() == 'false': return False
        raise ValueError('invalid boolean')
    if kind in ('integer','number'):
        if isinstance(value,bool) or value is None: raise ValueError('invalid numeric value')
        try: d = Decimal(str(value).strip())
        except InvalidOperation as exc: raise ValueError('invalid numeric value') from exc
        if not d.is_finite() or (field['nonnegative'] and d < 0): raise ValueError('invalid numeric range')
        if kind == 'integer':
            if d != d.to_integral_value(): raise ValueError('nonintegral value')
            return int(d)
        result = float(d)
        if result == float('inf') or result == float('-inf'): raise ValueError('nonfinite value')
        return result
    raise ValueError(f"unresolved original value type: {kind}")

def read_population(path, source_role):
    path=Path(path)
    if SPEC['format'] in ('csv','tsv'):
        with path.open('r',encoding='utf-8-sig',newline='') as stream:
            reader=csv.DictReader(stream,delimiter=',' if SPEC['format']=='csv' else '\t')
            headers=reader.fieldnames or []
            mapping={f['name']:_header_role(headers,f) for f in SPEC['fields']}
            if len(mapping)!=len(set(mapping.values())): raise ValueError('competing column roles')
            raw=[(i,dict(row)) for i,row in enumerate(reader,2)]
    elif SPEC['format']=='json':
        with path.open('r',encoding='utf-8') as stream: rows=json.load(stream)
        if not isinstance(rows,list) or any(not isinstance(row,dict) for row in rows): raise ValueError('expected record array')
        raw=list(enumerate(rows,1));mapping=None
    else: raise ValueError('unresolved original source format')
    valid={};invalid=[];conflicts={};disputed=set()
    key_name=SPEC['identityField']
    for line,row in raw:
        try: roles=mapping or {f['name']:_header_role(row.keys(),f) for f in SPEC['fields']}
        except ValueError as exc:
            invalid.append({'source':source_role,'line':line,'id':None,'field':None,'error':str(exc)});continue
        value=row.get(roles[key_name]);identity=str(value).strip() if value is not None else ''
        if not identity:
            invalid.append({'source':source_role,'line':line,'id':identity,'field':key_name,'error':'empty identity'});continue
        converted={};failed=[]
        for field in SPEC['fields']:
            try: converted[field['name']]=_typed(row.get(roles[field['name']]),field)
            except ValueError as exc: failed.append({'source':source_role,'line':line,'id':identity,'field':field['name'],'error':str(exc)})
        if failed:
            invalid.extend(failed);disputed.add(identity);valid.pop(identity,None);continue
        converted[key_name]=identity
        if identity in disputed:
            if identity in conflicts: conflicts[identity].append({'line':line,'record':converted})
            continue
        if identity in valid:
            old_line,old=valid[identity]
            if old != converted:
                disputed.add(identity);valid.pop(identity);conflicts[identity]=[{'line':old_line,'record':old},{'line':line,'record':converted}]
        else: valid[identity]=(line,converted)
    return {k:v[1] for k,v in valid.items()},invalid,conflicts,disputed
"#.into());
 // Lower each actual original non-identity field into explicit source
 // comparison expressions. Changed source schemas produce changed procedure
 // bodies, rather than a fixed application-domain operation table.
 let mut relation=String::from("def compare(before,after,disputed):\n    report={'added':[],'removed':[],'changed':[],'unchanged':[]}\n    for key in sorted((set(before)|set(after))-disputed):\n        if key not in before: report['added'].append({'id':key,'record':after[key]})\n        elif key not in after: report['removed'].append({'id':key,'record':before[key]})\n        else:\n            changed={}\n");
 for f in p.fields.iter().filter(|f|f.key!=p.key){let n=py(&f.key);relation.push_str(&format!("            if before[key][{n}] != after[key][{n}]:\n                changed[{n}] = {{'before':before[key][{n}],'after':after[key][{n}]}}\n"));}
 relation.push_str("            if changed: report['changed'].append({'id':key,'fields':changed,'before':before[key],'after':after[key]})\n            else: report['unchanged'].append({'id':key,'record':before[key]})\n    return report\n");
 add_file(&mut files,"control_app/relation.py",relation);
 add_file(&mut files,"control_app/pipeline.py",r#"from .ingestion import read_population
from .relation import compare

def run(before,after):
    left,left_invalid,left_conflicts,left_disputed=read_population(before,'before')
    right,right_invalid,right_conflicts,right_disputed=read_population(after,'after')
    disputed=left_disputed|right_disputed
    report=compare(left,right,disputed)
    report['invalid_records']=sorted(left_invalid+right_invalid,key=lambda row:(row['source'],row['line'],str(row['field'])))
    report['conflicting_duplicates']=[{'source':role,'id':identity,'observations':values} for role,conflicts in (('before',left_conflicts),('after',right_conflicts)) for identity,values in sorted(conflicts.items())]
    report['unresolved_identities']=sorted(disputed)
    return report
"#.into());
 add_file(&mut files,"control_app/__main__.py",r#"import argparse
import json
import sys
from pathlib import Path
from .pipeline import run

def main():
    parser=argparse.ArgumentParser(description='Compare two keyed source populations in input order')
    parser.add_argument('before')
    parser.add_argument('after')
    parser.add_argument('--output','-o',help='Optional JSON report path; default stdout')
    args=parser.parse_args()
    try:
        if args.output:
            output=Path(args.output).resolve()
            if any(output==Path(path).resolve() or (output.exists() and output.samefile(path)) for path in (args.before,args.after)):
                raise ValueError('report cannot overwrite an input')
        result=run(args.before,args.after)
        rendered=json.dumps(result,sort_keys=True,ensure_ascii=False,indent=2,allow_nan=False)+'\n'
        if args.output: Path(args.output).write_text(rendered,encoding='utf-8')
        else: sys.stdout.write(rendered)
        return 0
    except (OSError,ValueError,TypeError) as error:
        print(f'comparison error: {error}',file=sys.stderr)
        return 2

if __name__=='__main__': raise SystemExit(main())
"#.into());
 add_file(&mut files,"pyproject.toml","[project]\nname=\"control-derived-relation-comparison\"\nversion=\"0.1.0\"\nrequires-python=\">=3.10\"\ndependencies=[]\n[project.scripts]\ncontrol-compare=\"control_app.__main__:main\"\n".into());
 add_file(&mut files,"README.md",format!("Run python -m control_app BEFORE AFTER [--output REPORT].\nIdentity field: {}.\nThe typed source schema partitions key membership and changed values, reports disputed identities separately, and does not change inputs.\n",p.key));
 files
}
pub(super) fn project(q:&Value,objective:&str,obligations:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original keyed relative source computation".into());}
 if q["targetLanguage"].as_str().is_some_and(|x|x!="python"){return Ok(None);}
 let target_terms=super::super::repository_autodiscovery::words(objective);if target_terms.iter().any(|w|matches!(w.as_str(),"android"|"ios"|"rust"|"kotlin"|"java"|"javascript"|"typescript"|"golang")){return Ok(None);}
 let Some(p)=derive(q,objective,obligations)?else{return Ok(None);};
 b.spend(frames::tokens(objective).len()as u64,1)?;
 let architecture=spec(&p);let files=emit(&p);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 for f in &files{if f["path"].as_str().is_some_and(|v|v.ends_with(".py")){super::super::python_syntax::module(f["source"].as_str().unwrap(),memory/8)?;}}
 b.memory(&json!([architecture,files]))?;
 let frozen=digest("control.original-keyed-relative-source-comparison-candidate",&json!([sha(objective),architecture,files]))?;
 Ok(Some(json!({"schema":"asterion.control.plain-original-dataflow-source-project/1","state":"native-original-dataflow-ordinary-source-generated-runtime-unverified","sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"originalRequirementEvidence":p.evidence,"unresolvedOriginalRequirements":p.unresolved,"inferredTypedMultiModuleArchitecture":architecture,"generatedFiles":files,"targetLanguage":"python","frozenCandidateDigest":frozen,"actualSourceSyntaxParsed":true,"actualOriginalSourceFilesRead":false,"actualOriginalOutputFilesWritten":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"receipt":b.receipt()})))
}
