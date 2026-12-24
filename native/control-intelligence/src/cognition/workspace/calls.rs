//! Parse complete call expressions. Only the host has a skill catalog,
//! authority over providers, or permission to attach observed receipts.
use super::*;

fn identifier(s:&str)->bool{
    !s.is_empty()&&s.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'.'|'-'|' '))
}
fn reference(value:&str)->Option<Value>{
    let lower=value.to_ascii_lowercase();
    // The parser recognizes the reference; only the host can walk the scoped
    // prior result and check that every contributing source is still authorized.
    if matches!(lower.as_str(),"it"|"result"|"the result"|"that"){return Some(json!({"kind":"prior-result"}));}
    if lower.starts_with("result."){
        let path=value["result.".len()..].split('.').collect::<Vec<_>>();
        if path.iter().any(|key|key.is_empty()||!key.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'-'))){
            return None;
        }
        // Keep field spelling; native records and lists are traversed by type.
        return Some(json!({"kind":"prior-result","path":path}));
    }
    None
}
fn argument(value:&str)->Option<Value>{
    let value=value.trim();
    reference(value).or_else(||value.parse::<i64>().ok().map(|n|json!(n))).or_else(||numeric_argument(value))
}
/// An operand expression is pure data. It carries no source text or operation
/// name that the host could execute; the host checks each scalar and operator.
fn numeric_argument(value:&str)->Option<Value>{
    let mut chars=value.char_indices().peekable();
    let mut output=Vec::new();
    let mut operators:Vec<(u8,&str)>=Vec::new();
    let mut expect=true;
    while let Some((at,ch))=chars.next(){
        if ch.is_whitespace(){continue;}
        match ch{
            '(' if expect=>operators.push((0,"(")),
            ')' if !expect=>{
                loop{
                    let (_,op)=operators.pop()?;
                    if op=="("{break;}
                    output.push(json!(op));
                }
            }
            c if expect&&(c.is_ascii_digit()||matches!(c,'-'|'+')&&chars.peek().is_some_and(|(_,digit)|digit.is_ascii_digit()))=>{
                while chars.peek().is_some_and(|(_,digit)|digit.is_ascii_digit()){chars.next();}
                let end=chars.peek().map_or(value.len(),|(i,_)|*i);
                output.push(json!(value[at..end].parse::<i64>().ok()?));expect=false;
            }
            '-' if expect=>operators.push((3,"neg")),
            '+' if expect=>{},
            c @ ('+'|'-'|'*') if !expect=>{
                let (priority,op)=match c{'+'=>(1,"add"),'-'=>(1,"sub"),_=>(2,"mul")};
                while operators.last().is_some_and(|(p,_)|*p>=priority){output.push(json!(operators.pop()?.1));}
                operators.push((priority,op));expect=true;
            }
            c if expect&&c.is_alphabetic()=>{
                // Hyphens are legal in dotted field names; use a separating
                // space for a subtraction following such a field.
                let dotted=value[at..].get(..7).is_some_and(|prefix|prefix.eq_ignore_ascii_case("result."));
                while chars.peek().is_some_and(|(_,c)|c.is_alphanumeric()||*c=='_'||dotted&&matches!(*c,'.'|'-')){chars.next();}
                let end=chars.peek().map_or(value.len(),|(i,_)|*i);
                output.push(reference(&value[at..end])?);expect=false;
            }
            _=>return None,
        }
    }
    if expect{return None;}
    while let Some((_,op))=operators.pop(){
        if op=="("{return None;}
        output.push(json!(op));
    }
    if output.len()==1{return output.pop();}
    Some(json!({"kind":"integer-expression","postfix":output}))
}
fn skill(name:&str,args:&str,prior:&Value,reuse:bool)->Option<Value>{
    if !identifier(name){return None;}
    // Bind overrides separately so the host can resolve exact case against
    // the qualified domain before replacing a previous argument.
    let mut inputs=json!({});
    if reuse&&(!prior["inputs"].is_object()||!prior["revision"].is_string()){return None;}
    let mut positional=vec![];let mut supplied=BTreeSet::new();
    let mut fields=args.to_owned();
    while let Some(at)=fields.to_ascii_lowercase().find(" and "){fields.replace_range(at..at+5,",");}
    if fields.ends_with(','){return None;}
    for field in fields.split_terminator(','){
        let field=field.trim();let lower=field.to_ascii_lowercase();
        let assignment=["="," is "," to ",":"].iter().find_map(|sep|lower.find(*sep)
            .map(|at|(&field[..at],&field[at+sep.len()..])));
        if let Some((key,value))=assignment{
            let key=key.trim();
            if !identifier(key)||!supplied.insert(key.to_string()){return None;}
            inputs[key]=argument(value)?;
        }else{
            // Positional prefix followed by named bindings. The host owns the
            // qualified signature and detects aliasing after exact-case lookup.
            if !supplied.is_empty(){return None;}
            positional.push(argument(field)?);
        }
    }
    let previous=if reuse{prior["inputs"].clone()}else{json!({})};
    Some(json!({"kind":"retained-skill","skill_id":name,"inputs":inputs,"previousInputs":previous,"positional":positional,
        "repeatInvocation":reuse,"expectedRevision":if reuse{prior["revision"].clone()}else{Value::Null}}))
}
fn partner_observation(parts:&[&str])->Option<Value>{
    let (verb,tail)=parts.split_first()?;
    if !matches!(*verb,"check"|"show"|"review"|"interpret"){return None;}
    let tail=if *verb=="check"{tail.strip_prefix(&["on"]).unwrap_or(tail)}else{tail};
    let tail=tail.strip_prefix(&["the"]).unwrap_or(tail);
    let ["plugin"|"partner","receipt"|"result"|"status",rest @ ..]=tail else{return None;};
    let has_id=!rest.is_empty();
    let rest=rest.strip_prefix(&["for"]).unwrap_or(rest);
    let rest=rest.strip_prefix(&["request"]).unwrap_or(rest);
    let id=match rest{
        [] if !has_id=>None,
        [id]=>{
            let suffix=id.strip_prefix("assistant-")?;
            if suffix.len()!=36||!suffix.bytes().all(|c|c.is_ascii_hexdigit()||c==b'-'){return None;}
            Some(*id)
        }
        _=>return None,
    };
    Some(json!({"kind":"partner-observation","request_id":id,"refresh":*verb=="check"}))
}
fn parse(s:&Interaction)->Option<Value>{
    let original=s.text.trim().trim_end_matches(['.','?','!']).trim();
    let lower=original.to_ascii_lowercase();
    let mut body=lower.as_str();
    for lead in ["could you ","can you ","would you ","please "]{
        if let Some(rest)=body.strip_prefix(lead){body=rest.trim_start();}
    }
    let parts=body.split_whitespace().collect::<Vec<_>>();
    if let Some(plan)=partner_observation(&parts){return Some(plan);}
    match parts.as_slice(){
        // This is a read-only request for the live host capability catalog,
        // not an assertion that any particular competence has been acquired.
        ["what","can","you","do"]|["what","can","you","help","me","with"]|
        ["what","are","your","capabilities"|"abilities"]|
        ["show"|"list"|"describe","your","capabilities"|"abilities"]|
        ["que","peux-tu","faire"]|["quelles","sont","tes","capacités"]|
        ["montre"|"liste","tes","capacités"]=>{
            return Some(json!({"kind":"catalog","resource":"capabilities"}));
        }
        ["show"|"list","the","skills"|"plugins"|"connectors"|"integrations"|"crawlers"|"laboratory"]|["show"|"list","skills"|"plugins"|"connectors"|"integrations"|"crawlers"|"laboratory"]=>{
            return Some(json!({"kind":"catalog","resource":parts.last()?}));
        }
        ["what","did","the","plugin"|"partner","return"]|["what","was","the","plugin","result"]=>{
            return Some(json!({"kind":"partner-observation","refresh":false}));
        }
        _=>{}
    }
    // Arithmetic replaces the latest value, not the last qualified skill
    // target. Old retained contexts have only lastInvocation.
    let prior=s.discourse.get("lastReusableSkill").filter(|v|v.is_object()).unwrap_or(&s.discourse["lastInvocation"]);
    // A follow-up supplies data, never authority. The host resolves the
    // retained record, scope, revision and generation again before invocation.
    let waiting=&s.discourse["pendingSkillInputs"];
    if let Some(name)=waiting["skill_id"].as_str(){
        for intro in ["with ","now with ","use inputs ","supply "]{
            if let Some(args)=body.strip_prefix(intro){
                let args=&original[original.len()-args.len()..];
                if args.trim().is_empty(){return None;}
                let mut plan=skill(name,args,prior,false)?;
                // The live host resolves positions only against still-missing
                // slots of this exact qualified signature, never JSON key order.
                plan["completePendingInputs"]=json!(true);
                plan["expectedRevision"]=waiting["revision"].clone();
                return Some(plan);
            }
        }
    }
    for intro in ["now with ","again with ","repeat with ","and with ","what about ","now use "]{
        if let Some(args)=body.strip_prefix(intro){
            return skill(prior["skill_id"].as_str()?,&original[original.len()-args.len()..],prior,true);
        }
    }
    let lead=["run ","apply ","invoke ","use ","call ","execute ","evaluate "].into_iter().find(|p|body.starts_with(*p))?;
    body=body[lead.len()..].trim_start();
    if let Some(plugin)=body.strip_prefix("plugin "){
        let (target,payload)=if let Some(index)=plugin.find('{'){
            let start=lower.len()-plugin.len()+index;
            let value:Value=serde_json::from_str(&original[start..]).ok()?;
            if !value.is_object(){return None;}
            (plugin[..index].trim_end().trim_end_matches(" with"),value)
        }else{(plugin,json!({}))};
        let (app,action)=target.rsplit_once(' ')?;
        let offset=original.len()-plugin.len();
        let partner=original.get(offset..offset+app.len())?.trim();
        if !identifier(partner)||!identifier(action)||action.contains(' '){return None;}
        return Some(json!({"kind":"signed-action","partner":partner,"action":action,"payload":payload}));
    }
    let explicit_skill=body.starts_with("skill ");
    body=body.strip_prefix("skill ").unwrap_or(body);
    let direct=body.strip_suffix(')').and_then(|prefix|prefix.split_once('('));
    let separated=[" with "," on "," for "," using "].iter().find_map(|sep|body.split_once(*sep));
    // A group can also be the last operand in a separated call. Prefer a
    // valid separated argument list when the separator precedes that group.
    if let Some((name,args))=separated.filter(|(name,_)|!name.contains('(')){
        if let Some(plan)=skill_target(name,&original[original.len()-args.len()..],prior){return Some(plan);}
    }
    if let Some((name,args))=direct{
        let end=original.len()-1;
        return skill_target(name,&original[end-args.len()..end],prior);
    }
    if separated.is_none()&&explicit_skill{return skill_target(body,"",prior);}
    None
}
fn skill_target(name:&str,args:&str,prior:&Value)->Option<Value>{
    let name=name.trim();
    if matches!(name,"it"|"that"|"the same skill"){return skill(prior["skill_id"].as_str()?,args,prior,true);}
    if let Some((name,revision))=name.rsplit_once(" at revision "){
        let revision=revision.trim();
        if !(12..=64).contains(&revision.len())||!revision.bytes().all(|c|c.is_ascii_hexdigit()){return None;}
        let mut plan=skill(name.trim(),args,prior,false)?;
        plan["revisionPrefix"]=json!(revision);
        Some(plan)
    }else{skill(name,args,prior,false)}
}
/// Acquired compositional language may describe the same host invocation
/// interface as the old explicit-call syntax. Only argument data is admitted:
/// no learned meaning may assert a live revision, permission or execution
/// outcome. The owning application still resolves the capability.
pub(super) fn interpret_acquired(s:&mut Interaction,cancel:&AtomicBool)->Result<(),String>{
    let input=&s.meaning["arguments"];
    let Some(fields)=input.as_object()else{reject(s,"invocation",json!("The learned invocation requires typed arguments."));return Ok(());};
    let exact=|names:&[&str]|fields.len()==names.len()&&names.iter().all(|name|fields.contains_key(*name));
    let name=|key:&str|input[key].as_str().filter(|v|identifier(v));
    let plan=match input["kind"].as_str(){
        Some("catalog") if exact(&["kind","resource"])&&matches!(input["resource"].as_str(),Some("capabilities"|"skills"|"plugins"|"concepts"|"connectors"|"integrations"|"crawlers"|"laboratory"))=>Some(input.clone()),
        Some("retained-skill") if exact(&["kind","skill_id","inputs","positional"])&&name("skill_id").is_some()&&
            input["inputs"].as_object().is_some_and(|v|v.keys().all(|key|identifier(key)))&&input["positional"].is_array()=>
            Some(json!({"kind":"retained-skill","skill_id":input["skill_id"],"inputs":input["inputs"],"positional":input["positional"],
                "previousInputs":{},"repeatInvocation":false,"expectedRevision":null})),
        Some("local-work") if exact(&["kind","capability","inputs"])&&name("capability").is_some()&&input["inputs"].is_object()=>Some(input.clone()),
        Some("signed-action") if exact(&["kind","partner","action","payload"])&&name("partner").is_some()&&
            name("action").is_some_and(|action|!action.contains(' '))&&input["payload"].is_object()=>Some(input.clone()),
        Some("partner-observation") if (exact(&["kind","refresh"])||exact(&["kind","refresh","request_id"]))&&input["refresh"].is_boolean()&&
            input.get("request_id").is_none_or(|v|v.as_str().and_then(|id|id.strip_prefix("assistant-")).is_some_and(|id|id.len()==36&&id.bytes().all(|b|b.is_ascii_hexdigit()||b==b'-')))=>Some(input.clone()),
        _=>None,
    };
    let Some(mut plan)=plan else{reject(s,"invocation",json!("The learned invocation does not match an available host argument interface."));return Ok(());};
    if plan["kind"]=="catalog"&&plan["resource"]=="concepts"{
        s.meaning=json!({"act":"concept-catalog","utteranceSource":s.source});s.phase="concept-catalog".into();s.blocker=Value::Null;return Ok(());
    }
    let mut entry_binding=None;
    if plan["kind"]=="local-work"{
        if let Some(label)=plan["inputs"]["entry"].as_str(){
            let Some(binding)=s.evidence.mapped_entry_selector(label,s.time,cancel)?else{
                reject(s,"invocation-entry-reference",json!({"state":"exact-entry-needed","detail":"Select one exact current reviewed repository entry; a missing or ambiguous label cannot identify work."}));return Ok(());
            };
            plan["inputs"]["entry"]=binding["selector"].clone();
            entry_binding=Some(binding);
        }
        if work_results::observe_or_remember(s,&plan)?{return Ok(());}
    }
    s.meaning=json!({"act":"invoke","arguments":plan,"utteranceSource":s.source,"acquiredInvocation":true});
    if let Some(binding)=entry_binding{
        s.meaning["operandSources"]=json!([binding["sourceRoot"]]);
        s.meaning["entrySelectorBinding"]=binding;
    }
    s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;Ok(())
}
pub(super) fn interpret(s:&mut Interaction)->bool{
    let Some(plan)=parse(s)else{return false;};
    s.meaning=json!({"act":"invoke","arguments":plan,"utteranceSource":s.source});
    s.interpretations=json!([{"meaning":s.meaning}]);s.plan=plan;s.phase="awaiting-action".into();
    s.blocker=Value::Null;true
}

#[cfg(test)]
mod entry_binding_tests{
    use super::*;
    fn source(root:&str,snapshot:&str,label:&str)->Value{
        let entity=format!("{root}:entry:selector");
        let text="Exact selected fixture source index.";
        let fact=|id:&str,predicate:&str,arguments:Value|json!({
            "id":format!("{root}:{id}"),"atom":{"predicate":predicate,"arguments":arguments,"negative":false},
            "epistemic":"observed","sources":[root]
        });
        json!({"sourceRoot":root,"sourceRevision":"original","sourceSha256":asterion_store::persistence::hash(text.as_bytes()),
            "kind":"typed-observation","text":text,"facts":[
                fact("alias","alias_of",json!([label,entity])),
                fact("selector","entry_selector",json!([entity,{"language":"java","path":"src/Main.java","type":"app.Main","symbol":"tag","parameterTypes":["boolean","String"]}])),
                fact("snapshot","snapshot_entry",json!([format!("repository-snapshot:{snapshot}"),entity]))
            ]})
    }
    fn meaning(label:&str)->Value{json!({"act":"invoke","arguments":{"kind":"local-work","capability":"repository.maintain_entry","inputs":{"entry":label}}})}
    #[test]
    fn acquired_work_binds_only_an_exact_current_entry_and_preserves_ambiguity(){
        let cancel=AtomicBool::new(false);
        let root=format!("reviewed-repository:{}","a".repeat(64));
        let snapshot="b".repeat(64);
        let label="entry-original";
        let evidence=source(&root,&snapshot,label);
        let input=json!({"text":"Fixture acquired invocation.","sourceId":"owner:fixture","objectiveId":"fixture",
            "language":"en","reviewedSources":[evidence]});
        let mut state=super::super::open(&input,&cancel).unwrap();
        state.meaning=meaning(label);
        interpret_acquired(&mut state,&cancel).unwrap();
        assert_eq!(state.phase,"awaiting-action");
        assert_eq!(state.plan["inputs"]["entry"]["symbol"],"tag");
        assert_eq!(state.meaning["entrySelectorBinding"]["snapshotDigest"],snapshot);
        assert_eq!(state.meaning["entrySelectorBinding"]["sourceRoot"],root);
        assert_eq!(state.meaning["entrySelectorBinding"]["worldEffectsAuthorized"],false);
        for sources in [json!([]),json!([evidence,source(&format!("reviewed-repository:{}","c".repeat(64)),&"d".repeat(64),label)])]{
            let mut query=input.clone();query["reviewedSources"]=sources;
            // Historical unadmitted proof facts cannot resurrect a binding.
            query["facts"]=evidence["facts"].clone();
            let mut state=super::super::open(&query,&cancel).unwrap();
            state.meaning=meaning(label);
            interpret_acquired(&mut state,&cancel).unwrap();
            assert_eq!(state.phase,"blocked");assert_eq!(state.blocker["kind"],"invocation-entry-reference");
            assert!(state.plan.is_null());
        }
    }
}
