//! An ordinary Chat objective may produce an editable local visual document.
//! Source content is inert; it is neither an instruction nor a live permission.
//! This route never launches a renderer, reads a URL, or publishes a result.
use super::*;
#[path="reviewed_visual_argument.rs"]mod reviewed_argument;
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||
  !s.source.strip_prefix("utterance:").or_else(||s.source.strip_prefix("transient:")).is_some_and(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit())){return Ok(false);}
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: visual document interaction".into());}
 let inline=super::super::engineering::visual_document::from_utterance(&s.text)?;let (brief,source,reviewed)=if let Some((b,s))=inline{(b,s,false)}else if let Some((b,s))=reviewed_argument::source(s,grant,cancel)?{(b,s,true)}else{return Ok(false);};
 let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=super::super::engineering::resident_bytes(&encode(s)?)?.saturating_mul(2);
 let Some(available)=mem.checked_sub(held).filter(|m|*m>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(true)};
 let mut child=grant.clone();child["memoryBytes"]=json!(available);
 let request=json!({"objective":brief,"source":source,"sourceRoot":s.source,"grant":child});let candidate=if reviewed{super::super::engineering::visual_document::compose_reviewed(&request,cancel)?}else{super::super::engineering::visual_document::compose(&request,cancel)?};
 if candidate["state"]=="suspended"{s.blocker=candidate["blocker"].clone();return Ok(true);}
 if candidate["actualDocumentSourceCreated"]!=true||candidate["actualVisualRenderedInThisRequest"]!=false||candidate["sourceRoot"]!=s.source||candidate["publicationAuthorized"]!=false||candidate["externalEffectsAuthorized"]!=false{return Err("E_EVIDENCE: inconsistent local visual document result".into());}
 let work=candidate["workspaceWorkCharged"].as_u64().ok_or("E_RESOURCE: visual source work missing")?;
 s.meaning=json!({"act":"construct-original-native-document","composition":"source-grounded-local-visual-document/1","utteranceSource":s.source,"originalInputDigest":candidate["originalInputDigest"],"hostAuthorityGranted":false});
 s.answers=json!({"status":"original-native-document-created","candidate":candidate,"externalEffectsAuthorized":false,"publicationAuthorized":false,"objectiveComplete":false});
 s.responses.push(json!({"text":if reviewed{"I created a visual explanation from the selected chart measurements. It distinguishes what was observed from what can be inferred and links the conclusion to the source evidence. Open visual.html locally to inspect it."}else if s.answers["candidate"]["originalSceneSelectionRequired"]==true{"I created a source-linked visual recomposition document. Open it and choose your saved notation and original scene PNG. It will compare the observed scene with your source-role records and propose variants from your new records. No original file was read here."}else if s.answers["candidate"]["originalNotationSelectionRequired"]==true{"I created a local sheet for the new records. Open it and choose your saved notation file. It checks the data and rebuilds the supported mappings before drawing. It does not open your original images or run code from the file."}else if s.answers["candidate"]["sourceKind"]=="learned-mark-sheet"{"I created a local visual-learning sheet. Select each named original PNG to compare it with its record. Identifiable encodings can be applied to new records; ambiguous ones are shown as unresolved. No image was read here."}else if s.answers["candidate"]["originalImageSelectionRequired"]==true{"I created visual.html with a local source slot for each image you named. Open it and choose those PNGs to compose the requested illustration. No image was read or rendered here."}else{"I created visual.html from your brief. Open it locally to compose and inspect the visual and save it as an SVG. It uses no external service. I have not verified this particular render or its artistic quality."}}));
 s.phase="done".into();s.blocker=Value::Null;s.pending=None;experience(s,"visual.create-owned-document",work,Some(true),Value::Null);Ok(true)
}
