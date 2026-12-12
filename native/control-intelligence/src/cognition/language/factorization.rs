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

pub(super) fn factor(row:&Value)->Result<Value,String>{
    let original=array(&row["tree"],"nodes")?;let chars=text(row,"text")?.chars().collect::<Vec<_>>();
    let mut nodes=Vec::<Value>::new();let mut completed=BTreeMap::<String,Value>::new();
    for node in original{
        let id=text(node,"id")?;
        if node["lexeme"].is_null(){nodes.push(node.clone());completed.insert(id.into(),node.clone());continue;}
        let mut edges=array(node,"children")?.as_slice();
        if edges.is_empty(){nodes.push(node.clone());completed.insert(id.into(),node.clone());continue;}
        if node["meaning"].get("head").is_none()||node["meaning"]["relations"].as_object().is_none(){
            return Err("E_LANGUAGE_ALIGNMENT: relational factorization requires attributed dependency meaning".into());
        }
        let mut current=node.clone();current["id"]=json!(format!("{id}:lexical"));current["children"]=json!([]);
        current["spans"]=json!([node["lexicalSpan"]]);current["meaning"]=json!({"head":node["meaning"]["head"],"relations":{}});
        current["semanticAlignment"]=json!({"/head":"$lexical"});
        // A fused leaf yields a single original interval and the entire
        // sibling relation map. Remaining attachments still use $extend.
        if let Some(edge)=edges.first().filter(|e|e["role"]=="fused-relations"){
            let fused=completed.get(text(edge,"id")?).filter(|n|n.get("fusedSource").is_some())
                .ok_or("E_LANGUAGE_ALIGNMENT: missing fused source leaf")?;
            current["children"]=json!([edge]);
            current["spans"]=union_spans(&current["spans"],&fused["spans"],&chars)?;
            current["meaning"]["relations"]=fused["meaning"].clone();
            current["semanticAlignment"]["/relations"]=edge["role"].clone();
            edges=&edges[1..];
            if edges.is_empty(){current["id"]=json!(id);}
        }
        nodes.push(current.clone());
        for(index,edge)in edges.iter().enumerate(){
            let dependent=completed.get(text(edge,"id")?).ok_or("E_LANGUAGE_ALIGNMENT: child before relational parent")?;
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
    let mut result=row.clone();result["tree"]["nodes"]=json!(nodes);result["constructionProfile"]=json!("relational-attachments-v1");
    result["sourceDependencyMeaningPreserved"]=json!(true);Ok(result)
}
