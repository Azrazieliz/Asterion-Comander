//! Opt-in original-surface projection for an explicitly annotated fused token.
//! The header owns exactly one interval. Its syntactic words are *not* literal
//! substrings, individual lexical forms, or evidence for productive inflection.
use super::*;

pub(super) const PROFILE: &str = "relational-attachments-fused-v1";

pub(super) struct Group<'a> {
    first: usize,
    header: &'a [&'a str],
    parts: &'a [Vec<&'a str>],
    block_sha: String,
}

impl<'a> Group<'a> {
    pub(super) fn read(first: usize, last: usize, header: &'a [&'a str],
                      remaining: &'a [Vec<&'a str>], block: &str) -> Result<Option<Self>,String> {
        let parts = remaining.get(..last-first+1).ok_or("incomplete-multiword-token-components")?;
        if header[1].trim().is_empty() || header[1]=="_" ||
           header[2..9].iter().enumerate().any(|(i,v)|*v!="_" && !(i==3 && *v=="Typo=Yes")) {
            return Err("invalid-multiword-surface-annotation".into());
        }
        let mut literal = Some(header[1]);
        for (i, part) in parts.iter().enumerate() {
            if part.len()!=10 || part[0]!=(first+i).to_string() ||
               [1,2,3,7].iter().any(|&k|part[k].trim().is_empty() || part[k]=="_") {
                return Err("invalid-multiword-component-annotation".into());
            }
            literal = literal.and_then(|tail|tail.trim_start().strip_prefix(part[1]));
        }
        if literal==Some("") { return Ok(None); }
        Ok(Some(Self {first,header,parts,block_sha:asterion_store::persistence::hash(block.as_bytes())}))
    }

    pub(super) fn contains(&self, id:usize) -> bool {
        (self.first..self.first+self.parts.len()).contains(&id)
    }

    // One reversible relation-map insertion can represent siblings with the
    // same external head. Do not lose internal or outside links by guessing.
    pub(super) fn head_index(&self, tokens:&[Token], children:&[Vec<usize>]) -> Result<usize,String> {
        let first = self.first-1;
        let head = tokens[first].head;
        if head==0 || self.contains(head) || (first..first+self.parts.len()).any(|i|
            tokens[i].head!=head || !children[i].is_empty()) {
            return Err("unsupported-fused-token-dependency-topology".into());
        }
        Ok(head-1)
    }

    pub(super) fn lexical(&self, tokens:&[Token], language:&str, roles:&[String],
                          relations:&serde_json::Map<String,Value>) -> Result<Value,String> {
        if roles.len()!=self.parts.len() { return Err("incomplete-fused-source-links".into()); }
        let anchor = &tokens[self.first-1];
        let mut components = Vec::new();
        let mut shape = Vec::new();
        let mut meaning = serde_json::Map::new();
        for (i,(part,role)) in self.parts.iter().zip(roles).enumerate() {
            let t = &tokens[self.first-1+i];
            components.push(json!({"id":t.id,"form":part[1],"lemma":t.lemma,"category":t.category,
                "xpos":part[4],"features":t.features,"head":t.head,"relation":t.relation,
                "role":role,"deps":part[8],"misc":part[9]}));
            shape.push(json!([role,t.category]));
            meaning.insert(role.clone(),relations[role].clone());
        }
        // Position, parent identity and source provenance must not turn a
        // reusable lexical choice into a lookup of a specific utterance.
        let category = format!("fused:{}",digest("control-fused-child-roles-v1",&json!(shape))?);
        let lexical_id = digest("control-fused-choice-v1",&json!([language,category,meaning,self.header[1]]))?;
        let features = json!({"language":language});
        Ok(json!({"id":format!("fused-{}",self.first),"category":category,"features":features,
            "children":[],"lexeme":format!("fused:{lexical_id}"),"lemma":null,"language":language,
            "lexicalFeatures":features,"lexicalSpan":[anchor.start,anchor.end],"spans":[[anchor.start,anchor.end]],
            "meaning":meaning,"lexicalMeaning":meaning,"semanticAlignment":{"":"$lexical"},
            "fusedSource":{"range":[self.first,self.first+self.parts.len()-1],"surface":self.header[1],
                "headerFeatures":self.header[5],"misc":self.header[9],"originalBlockSha256":self.block_sha,
                "components":components}}))
    }
}
