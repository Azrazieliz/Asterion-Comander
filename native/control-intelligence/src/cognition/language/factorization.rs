//! Factor aligned dependency structures into reusable relational attachments.
//! Exact original characters and final source meaning are preserved. Learned
//! attachment recipes add one independently meaningful relation at a time.
use super::*;

fn union_spans(left:&Value,right:&Value,chars:&[char])->Result<Value,String>{
    let mut ranges=left.as_array().ok_or("E_LANGUAGE_ALIGNMENT: base spans")?.iter()
        .chain(right.as_array().ok_or("E_LANGUAGE_ALIGNMENT: dependent spans")?).map(|span|{
            let pair=span.as_array().filter(|v|v.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: exact source interval")?;
            let a=pair[0].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: source start")? as usize;
            let z=pair[1].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: source end")? as usize;
            if a>=z||z>chars.len(){return Err("E_LANGUAGE_ALIGNMENT: source interval extent".to_owned());}Ok((a,z))
        }).collect::<Result<Vec<_>,String>>()?;
    ranges.sort();let mut result=Vec::<(usize,usize)>::new();
    for(a,z)in ranges{
        if let Some((_,end))=result.last_mut(){
            if a<*end{return Err("E_LANGUAGE_ALIGNMENT: overlapping relational yields".into());}
            if chars[*end..a].iter().all(|c|c.is_whitespace()){*end=z;continue;}
        }
        result.push((a,z));
    }
    Ok(json!(result))
}

fn span_extent(span:&Value)->Result<(u64,u64),String>{
    let pair=span.as_array().filter(|values|values.len()==2).ok_or("E_LANGUAGE_ALIGNMENT: exact attachment interval")?;
    let start=pair[0].as_u64().ok_or("E_LANGUAGE_ALIGNMENT: attachment start")?;
    let end=pair[1].as_u64().filter(|value|*value>start).ok_or("E_LANGUAGE_ALIGNMENT: attachment end")?;
    Ok((start,end))
}

fn source_distance(head:(u64,u64),dependent:&Value)->Result<u64,String>{
    let spans=array(dependent,"spans")?;
    let mut distance=None::<u64>;
    for span in spans{
        let (start,end)=span_extent(span)?;
        let gap=head.0.saturating_sub(end).max(start.saturating_sub(head.1));
        distance=Some(distance.map_or(gap,|current|current.min(gap)));
    }
    distance.ok_or("E_LANGUAGE_ALIGNMENT: attachment has no source extent".into())
}

fn gap_cost(head:&Value,children:&[(&Value,&Value)],chars:&[char])->Result<(usize,u64),String>{
    let mut base=head.clone();
    let mut gaps=0usize;let mut width=0u64;
    for (_,dependent) in children{
        base=union_spans(&base,&dependent["spans"],chars)?;
        let spans=base.as_array().ok_or("E_LANGUAGE_ALIGNMENT: factored attachment spans")?;
        gaps=gaps.saturating_add(spans.len().saturating_sub(1));
        for pair in spans.windows(2){
            width=width.saturating_add(span_extent(&pair[1])?.0.saturating_sub(span_extent(&pair[0])?.1));
        }
    }
    Ok((gaps,width))
}

pub(super) fn factor(row:&Value)->Result<Value,String>{factor_with_order(row,false,"relational-attachments-v1")}
pub(super) fn english_adjacent(row:&Value)->Result<Value,String>{factor_with_order(row,true,"english-relational-attachments-v2")}
/// The outward-order proof depends on exact character spans, not English
/// word order or language-specific lexical knowledge. New cohorts can opt
/// into the same compositional representation without changing old cursors.
pub(super) fn relational_adjacent(row:&Value)->Result<Value,String>{factor_with_order(row,true,"relational-adjacent-attachments-v2")}

fn factor_with_order(row:&Value,adjacent:bool,profile:&str)->Result<Value,String>{
    let original=array(&row["tree"],"nodes")?;let chars=text(row,"text")?.chars().collect::<Vec<_>>();
    let mut nodes=Vec::<Value>::new();let mut completed=BTreeMap::<String,Value>::new();
    for node in original{
        let id=text(node,"id")?;
        if node["lexeme"].is_null(){nodes.push(node.clone());completed.insert(id.into(),node.clone());continue;}
        let edges=array(node,"children")?;
        if edges.is_empty(){nodes.push(node.clone());completed.insert(id.into(),node.clone());continue;}
        if node["meaning"].get("head").is_none()||node["meaning"]["relations"].as_object().is_none(){
            return Err("E_LANGUAGE_ALIGNMENT: relational factorization requires attributed dependency meaning".into());
        }
        let mut current=node.clone();current["id"]=json!(format!("{id}:lexical"));current["children"]=json!([]);
        current["spans"]=json!([node["lexicalSpan"]]);current["meaning"]=json!({"head":node["meaning"]["head"],"relations":{}});
        current["semanticAlignment"]=json!({"/head":"$lexical"});nodes.push(current.clone());
        let mut order=edges.iter().map(|edge|{
            let dependent=completed.get(text(edge,"id")?).ok_or("E_LANGUAGE_ALIGNMENT: child before relational parent")?;
            Ok((edge,dependent))
        }).collect::<Result<Vec<_>,String>>()?;
        if adjacent&&order.len()>1{
            // The same declared dependency can be built outward from the
            // head instead of attaching distant left dependents first. Use
            // that ordering only when the exact original spans prove it
            // avoids or shortens intermediate discontinuities.
            let head=span_extent(&node["lexicalSpan"])?;
            let mut ranked=order.iter().enumerate().map(|(index,&pair)|
                Ok((source_distance(head,pair.1)?,index,pair))).collect::<Result<Vec<_>,String>>()?;
            ranked.sort_by_key(|row|(row.0,row.1));
            let outward=ranked.into_iter().map(|(_,_,pair)|pair).collect::<Vec<_>>();
            if gap_cost(&current["spans"],&outward,&chars)?<gap_cost(&current["spans"],&order,&chars)?{order=outward;}
        }
        for(index,(edge,dependent))in order.into_iter().enumerate(){
            let role=text(edge,"role")?;let mut meaning=current["meaning"].clone();meaning["relations"][role]=dependent["meaning"].clone();
            let next_id=if index+1==edges.len(){id.to_owned()}else{format!("{id}:attach-{index}")};
            let next=json!({"id":next_id,"category":node["category"],"features":node["features"],"lexeme":null,
                "children":[{"role":"base","id":current["id"]},{"role":role,"id":dependent["id"]}],
                "spans":union_spans(&current["spans"],&dependent["spans"],&chars)?,"meaning":meaning});
            nodes.push(next.clone());current=next;
        }
        if current["meaning"]!=node["meaning"]||current["spans"]!=node["spans"]{
            return Err("E_LANGUAGE_ALIGNMENT: factorization did not preserve source meaning or exact yields".into());
        }
        completed.insert(id.into(),current);
    }
    let mut result=row.clone();result["tree"]["nodes"]=json!(nodes);
    result["constructionProfile"]=json!(profile);
    result["sourceDependencyMeaningPreserved"]=json!(true);Ok(result)
}
