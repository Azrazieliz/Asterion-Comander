//! Spatial questions over a single grant-bound sample. Screen strings are
//! operands only. No language acquisition, tools, or persistent assertions.
use super::*;

pub(super) const KIND: &str = "transient-screen-layout";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    nodes: Vec<Node>,
    truncated: bool,
    #[serde(default)]
    literal: bool,
    changed: Option<Vec<[i32; 4]>>,
    extent: [i32; 2],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    text: String,
    clickable: bool,
    bounds: [i32; 4],
}
fn valid(b: &[i32; 4]) -> bool {
    b.iter().all(|v| v.unsigned_abs() <= 1_000_000) && b[0] < b[2] && b[1] < b[3]
}
fn read(bytes: &str) -> Result<Scene, String> {
    let bad = || "E_EVIDENCE: invalid transient screen measurements".to_string();
    if bytes.len() > 262144 { return Err(bad()); }
    let scene: Scene = serde_json::from_str(bytes).map_err(|_| bad())?;
    if scene.nodes.len() > 250 || scene.extent.iter().any(|v| !(1..=1_000_000).contains(v))
        || scene.nodes.iter().any(|n| !valid(&n.bounds) || n.text.trim().is_empty() || n.text.len()>8192)
        || scene.changed.as_ref().is_some_and(|tiles| tiles.len()>64 || tiles.iter().any(|b|
            !valid(b) || b[0]<0 || b[1]<0 || b[2]>scene.extent[0] || b[3]>scene.extent[1])) {
        return Err(bad());
    }
    Ok(scene)
}

fn words(text: &str) -> Vec<String> {
    use unicode_normalization::UnicodeNormalization;
    text.nfc().collect::<String>().split(|ch: char| !ch.is_alphanumeric())
        .filter(|s| !s.is_empty()).map(str::to_lowercase).collect()
}
fn quoted(label: &str) -> String {
    let mut s: String = label.chars().take(100).map(|c| match c {
        '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '“' | '”' => ' ',
        c if c.is_control() => ' ', c => c,
    }).collect();
    if label.chars().count()>100 { s.push('…'); }
    format!("“{s}”")
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Relation { Left, Right, Above, Below, Near, Inside }
impl Relation {
    fn parse(w: &str) -> Option<Self> {
        Some(match w {
            "left"|"gauche" => Self::Left,
            "right"|"droite" => Self::Right,
            "above"|"over"|"dessus" => Self::Above,
            "below"|"under"|"beneath"|"dessous"|"sous" => Self::Below,
            "near"|"closest"|"nearest"|"beside"|"près"|"proche" => Self::Near,
            "inside"|"within"|"dans" => Self::Inside,
            _ => return None,
        })
    }
    // Require projection onto the same row/column for cardinal directions.
    // Prefer intervening edges, then alignment. Never break ties by tree order.
    fn cost(self, a: [i32;4], b: [i32;4]) -> Option<(i64,i64)> {
        let [l,t,r,d] = a;
        let [x,y,z,w] = b;
        let dx = i64::from((l+r-x-z).abs());
        let dy = i64::from((t+d-y-w).abs());
        let row = t<w && d>y;
        let column = l<z && r>x;
        match self {
            Self::Left if row && r<=x => Some(((x-r).into(),dy)),
            Self::Right if row && l>=z => Some(((l-z).into(),dy)),
            Self::Above if column && d<=y => Some(((y-d).into(),dx)),
            Self::Below if column && t>=w => Some(((t-w).into(),dx)),
            Self::Near if !(row && column) => Some((dx*dx+dy*dy,0)),
            Self::Inside if a!=b && l>=x && t>=y && r<=z && d<=w => Some((0,0)),
            _ => None,
        }
    }
}

struct Finding {
    ids: Vec<usize>,
    anchors: Vec<usize>,
    operation: &'static str,
    message: String,
}
fn uncertain(reason: &str) -> Finding {
    Finding {ids:vec![],anchors:vec![],operation:"clarify",message:reason.to_owned()}
}
fn locate(scene: &Scene, question: &str, focus: Option<usize>, cancel: &AtomicBool) -> Result<Finding,String> {
    if scene.literal {
        let ids:Vec<usize>=scene.nodes.iter().enumerate().filter(|(_,n)|n.text==question).map(|(i,_)|i).collect();
        let message=if ids.is_empty() {
            "The exact label was absent from the sampled regions.".to_string()
        } else {
            let places=ids.iter().take(12).map(|i|{
                let [x,y,r,d]=scene.nodes[*i].bounds;
                format!("({x}, {y})–({r}, {d})")
            }).collect::<Vec<_>>().join(", ");
            format!("{} at {places}",quoted(question))
        };
        return Ok(Finding{ids,anchors:vec![],operation:"literal",message});
    }
    let q = words(question);
    let has = |w: &str| q.iter().any(|s| s==w);
    if q.is_empty() || q.len()>256 || ["except","not","don't","dont","never","pas","sauf","without","unless"].iter().any(|w|has(w))
        || q.windows(2).any(|p| p[0]=="don" && p[1]=="t") {
        return Ok(uncertain("I can’t resolve those constraints reliably from this sample. Which visible label should I use?"));
    }
    let labels: Vec<_> = scene.nodes.iter().map(|n| words(&n.text)).collect();
    let mut spans = Vec::new();
    let mut relations = Vec::new();
    let mut controls = false;
    let mut pos = 0;
    while pos<q.len() {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {return Err("E_CANCELLED: layout query".into());}
        let mut size = 0;
        let mut ids = Vec::new();
        for (i,label) in labels.iter().enumerate() {
            if label.is_empty() || label.len()<size || !q[pos..].starts_with(label) { continue; }
            if label.len()>size { ids.clear(); size=label.len(); }
            ids.push(i);
        }
        if size!=0 {spans.push((pos,ids)); pos+=size; continue;}
        let token = q[pos].as_str();
        if let Some(rel) = Relation::parse(token) {relations.push((pos,rel));}
        controls |= matches!(token,"button"|"buttons"|"control"|"controls"|"clickable"|"bouton"|"boutons");
        pos+=1;
    }
    let change = ["change","changes","changed","motion","changé","changements"].iter().any(|w|has(w));
    if change && spans.is_empty() && relations.is_empty() && !controls {
        let Some(tiles) = &scene.changed else {return Ok(uncertain("There is no comparable earlier frame in this capture session."));};
        let msg = if tiles.is_empty() {
            "No sampled tile crossed the change threshold. Smaller changes may be missing.".into()
        } else {
            let places: BTreeSet<_> = tiles.iter().map(|b| {
                let x = (b[0]+b[2])*3/(2*scene.extent[0]);
                let y = (b[1]+b[3])*3/(2*scene.extent[1]);
                format!("{} {}",["upper","middle","lower"][y as usize],["left","centre","right"][x as usize])
            }).collect();
            format!("{} sampled tiles changed in the {}. Pixels alone don’t establish which control changed.",tiles.len(),places.into_iter().collect::<Vec<_>>().join(", "))
        };
        return Ok(Finding{ids:vec![],anchors:vec![],operation:"pixel-change",message:msg});
    }
    if change || relations.len()>6 || spans.len()>relations.len()+1 {
        return Ok(uncertain("Please identify one layout relationship at a time. Pixel changes can’t be attributed to individual controls here."));
    }
    let mut anchors = vec![];
    let mut candidates: Vec<usize> = (0..scene.nodes.len()).collect();
    let mut right = q.len();
    let mut resolved = None;
    for (at,rel) in relations.iter().rev().copied() {
        let mentions = spans.iter().filter(|(p,_)| *p>at && *p<right).collect::<Vec<_>>();
        let anchor = match (resolved,mentions.as_slice()) {
            (Some(i),[]) => Some(i),
            (None,[span]) if span.1.len()==1 => Some(span.1[0]),
            (None,[]) if q[at+1..right].iter().any(|s|matches!(s.as_str(),"it"|"that"|"this"|"celui"|"elle"|"lui")) => focus,
            _ => None,
        };
        let Some(i) = anchor else {return Ok(uncertain("I need a unique reference. Which visible item do you mean?"));};
        anchors.push(i);
        let left = relations.iter().filter(|(p,_)|*p<at).map(|(p,_)|p+1).max().unwrap_or(0);
        let targets = spans.iter().filter(|(p,_)| *p>=left && *p<at).collect::<Vec<_>>();
        if targets.len()>1 {return Ok(uncertain("Which target should I compare with that label?"));}
        let mut ranked = BTreeMap::<(i64,i64),Vec<usize>>::new();
        for (j,node) in scene.nodes.iter().enumerate() {
            if j==i || (controls && left==0 && !node.clickable) || targets.first().is_some_and(|span| !span.1.contains(&j)) {continue;}
            if let Some(cost) = rel.cost(node.bounds,scene.nodes[i].bounds) {
                ranked.entry(cost).or_default().push(j);
            }
        }
        candidates = ranked.into_values().next().unwrap_or_default();
        if left!=0 && candidates.len()!=1 {return Ok(uncertain("The intermediate item isn’t unique in the sample."));}
        resolved = candidates.first().copied();
        // An intermediate label was already consumed by the inner relation.
        right = left;
    }
    if relations.is_empty() {
        if let Some((_,ids))=spans.first() {candidates=ids.clone();}
        else if has("it")||has("that")||has("there")||has("elle") {
            candidates=focus.into_iter().collect();
        } else if !controls && !["layout","screen","visible","écran","labels"].iter().any(|w|has(w)) {
            return Ok(uncertain("I couldn’t match a visible label. Which item or spatial relationship should I look for?"));
        }
        if controls {candidates.retain(|i|scene.nodes[*i].clickable);}
    }
    candidates.sort_by_key(|i|{let b=scene.nodes[*i].bounds;(b[1],b[0])});
    let listing = relations.is_empty() && spans.is_empty() && !has("it") && !has("that");
    let mut message = if candidates.is_empty() {
        "I can’t identify a match in the sampled accessibility regions.".into()
    } else {
        let lines = candidates.iter().take(12).map(|&i|{
            let n=&scene.nodes[i];let [x,y,r,d]=n.bounds;
            format!("{} at ({x}, {y})–({r}, {d}){}",quoted(&n.text),if n.clickable{" · marked clickable"}else{""})
        }).collect::<Vec<_>>().join("\n");
        let title = if listing {"Sampled regions"} else if candidates.len()>1 {"Multiple matches"} else {"Sampled match"};
        format!("{title} ({})\n{lines}",candidates.len())
    };
    if scene.truncated {message.push_str("\nOnly part of this window was available.");}
    Ok(Finding{ids:candidates,anchors,operation:if listing{"list"}else{"locate"},message})
}

pub(super) fn answer(s:&mut Interaction, grant:&Value, cancel:&AtomicBool)->Result<bool,String>{
    let Some((source,text))=s.evidence.screen_sample() else{return Ok(false);};
    let root=source.to_owned();
    let need=(text.len() as u64).saturating_mul(16).saturating_add(1<<20);
    if need>grant["memoryBytes"].as_u64().unwrap_or(64<<20) {
        s.blocker=json!({"kind":"memory","minimumMemoryBytes":need});return Ok(true);
    }
    let scene=read(text)?;
    let previous=&s.discourse["screenFocus"];
    let focus=previous["index"].as_u64().and_then(|v|usize::try_from(v).ok())
        .filter(|i|previous["root"]==root && *i<scene.nodes.len());
    let f=locate(&scene,&s.text,focus,cancel)?;
    if f.operation=="locate" && f.ids.len()==1 {
        if !s.discourse.is_object(){s.discourse=json!({});}
        s.discourse["screenFocus"]=json!({"root":root,"index":f.ids[0]});
    } else if let Some(obj)=s.discourse.as_object_mut(){obj.remove("screenFocus");}
    let witness=|i:&usize|json!({"index":i,"bounds":scene.nodes[*i].bounds,"clickable":scene.nodes[*i].clickable});
    s.meaning=json!({"act":"screen-layout-query","sourceRoot":root,"utteranceSource":s.source,"operation":f.operation});
    s.answers=json!({"status":"screen-layout-reading","externalEffectsAuthorized":false,
        "layout":{"sourceRoot":root,"operation":f.operation,"truncated":scene.truncated,
        "anchors":f.anchors.iter().map(witness).collect::<Vec<_>>(),
        "matches":f.ids.iter().map(witness).collect::<Vec<_>>(),
        "pixelAlignmentVerified":false,"coordinateSpace":"accessibility_screen",
        "changedPixelBounds":if f.operation=="pixel-change"{json!(scene.changed)}else{Value::Null}}});
    s.total_work=s.total_work.saturating_add(1+scene.nodes.len() as u64);
    s.responses.push(json!({"text":f.message}));
    s.phase="done".into();s.blocker=Value::Null;s.pending=None;
    Ok(true)
}
