//! Shared native proof realization for extended source communication.
//! Labels express epistemic and rhetorical operators only. All substantive
//! propositions are independently realized using the same actual native
//! grammar as ordinary dialogue; unsupported target grammar retains the
//! original symbolic or attributed source explicitly.
use super::*;
use super::super::meaning_response::surface_cache;

pub(super) struct Renderer{cache:surface_cache::Cache}
impl Renderer{
 pub(super) fn new(grant:&Value,work:u64,planned:usize)->Self{Self{cache:surface_cache::Cache::new(grant,work,planned)}}
 pub(super) fn used(&self)->u64{self.cache.work_used()}
 pub(super) fn atom(&mut self,s:&Interaction,a:&Atom,c:&AtomicBool)->Result<Value,String>{
  let result=self.cache.exact(s,a,c)?;let mut body=result.text;
  let native=result.native.filter(|r|multilingual_discourse::qualified_leaf_replay(r,a));
  if let Some(source)=result.attributed_source.as_ref(){let original_language=source["actualSurfaceOutputLanguage"].as_str().or_else(||source["actualSourceLanguage"].as_str()).unwrap_or("?");
   body=format!("{} ({original_language}): {}",label(&s.language,"original-wording"),body);
  }else if native.is_none(){
   body=surface_cache::structural(s,a);
  }
  Ok(json!({"atom":a,"text":body,"actualNativeScopeSurface":native,"actualOriginalAttributedSurface":result.attributed_source,"actualNativeGrammarDeferred":result.deferred,"actualCompleteTargetLanguageGrammar":native.is_some(),"actualExplicitSemanticDescriptionFallback":native.is_none()&&result.attributed_source.is_none(),"worldFactsAsserted":false}))
 }
}
pub(super) fn label(language:&str,kind:&str)->&'static str{
 match(language,kind){
 ("fr","findings")=>"Constats étayés par les sources",("de","findings")=>"Belegte Erkenntnisse aus den Quellen",("ja","findings")=>"情報源に裏付けられた知見",(_,"findings")=>"Source-supported findings",
 ("fr","events")=>"Événements consignés et leurs relations",("de","events")=>"Dokumentierte Ereignisse und ihre Beziehungen",("ja","events")=>"記録された出来事とその関係",(_,"events")=>"Recorded events and their relationships",
 ("fr","consequences")=>"Conséquences pour l’objectif",("de","consequences")=>"Folgerungen für das ursprüngliche Ziel",("ja","consequences")=>"当初の目的に対する結論",(_,"consequences")=>"Consequences for the stated objective",
 ("fr","hypotheses")=>"Explications possibles et critères de distinction",("de","hypotheses")=>"Mögliche Erklärungen und Unterscheidungskriterien",("ja","hypotheses")=>"考えられる説明とその区別",(_,"hypotheses")=>"Possible explanations and what would distinguish them",
 ("fr","learned")=>"Mécanismes candidats acquis précédemment",("de","learned")=>"Zuvor erworbene Mechanismushypothesen",("ja","learned")=>"以前に獲得した候補メカニズム",(_,"learned")=>"Previously acquired candidate mechanisms",
 ("fr","argument")=>"Comment les éléments étayent les conclusions",("de","argument")=>"Wie die Belege die Schlussfolgerungen stützen",("ja","argument")=>"根拠が結論を支える仕組み",(_,"argument")=>"How the evidence supports these conclusions",
 ("fr","limits")=>"Limites des éléments actuels",("de","limits")=>"Grenzen der vorhandenen Belege",("ja","limits")=>"現在の根拠の限界",(_,"limits")=>"Limits of the present evidence",
 ("fr","original-wording")=>"Formulation originale attribuée",("de","original-wording")=>"Zugeordneter Originalwortlaut",("ja","original-wording")=>"情報源の原文",(_,"original-wording")=>"Attributed original wording",
 ("fr","contrary")=>"Des éléments contraires subsistent :",("de","contrary")=>"Widersprechende Belege bleiben bestehen:",("ja","contrary")=>"反対の根拠が残っています：",(_,"contrary")=>"Contrary evidence remains:",
 ("fr","supported")=>"Les éléments disponibles établissent :",("de","supported")=>"Die vorhandenen Belege stützen:",("ja","supported")=>"現在の根拠が支持する内容：",(_,"supported")=>"The current evidence establishes:",
 ("fr","refuted")=>"Les éléments disponibles étayent le contraire de :",("de","refuted")=>"Die vorhandenen Belege stützen das Gegenteil von:",("ja","refuted")=>"現在の根拠が反対を支持する命題：",(_,"refuted")=>"The current evidence supports the opposite of:",
 ("fr","unknown")=>"Les éléments actuels ne permettent pas d’établir :",("de","unknown")=>"Die gegenwärtigen Belege reichen nicht aus für:",("ja","unknown")=>"現在の根拠では確定できない命題：",(_,"unknown")=>"The current evidence does not establish:",
 ("fr","inconsistent")=>"Les éléments restent contradictoires au sujet de :",("de","inconsistent")=>"Die Belege widersprechen sich hinsichtlich:",("ja","inconsistent")=>"根拠が矛盾している命題：",(_,"inconsistent")=>"The evidence conflicts over:",
 ("fr","conditional")=>"Conclusion conditionnelle :",("de","conditional")=>"Bedingte Schlussfolgerung:",("ja","conditional")=>"条件付きの結論：",(_,"conditional")=>"Conditional conclusion:",
 ("fr","premises")=>"Prémisses conjointes nécessaires, non établies comme des observations :",("de","premises")=>"Gemeinsam erforderliche, nicht als Beobachtung belegte Voraussetzungen:",("ja","premises")=>"観察事実として確定していない必要な共同前提：",(_,"premises")=>"Joint prerequisites, not established observations:",
 ("fr","common-inquiry")=>"Une question commune à plusieurs alternatives :",("de","common-inquiry")=>"Eine gemeinsame Frage mehrerer Alternativen:",("ja","common-inquiry")=>"複数の代替案に共通する問い：",(_,"common-inquiry")=>"An inquiry shared by several alternatives:",
 ("fr","none")=>"Les sources retenues ne contiennent pas encore de propositions indépendamment étayées sur le sujet demandé.",("de","none")=>"Die vorhandenen Quellen enthalten noch keine unabhängig belegten Aussagen zum angefragten Thema.",("ja","none")=>"求められた主題について独立に裏付けられた命題はまだ記録されていません。",(_,"none")=>"The retained source record does not yet contain independently supported propositions about the requested topic.",
 ("fr","deferred-inquiry")=>"Question connexe retenue mais pas encore évaluée :",("de","deferred-inquiry")=>"Verwandte Frage gespeichert, aber noch nicht ausgewertet:",("ja","deferred-inquiry")=>"保持された関連する問いはまだ評価されていません：",(_,"deferred-inquiry")=>"Related inquiry retained but not yet evaluated:",
 ("fr","optional-frontier")=>"Les pistes supplémentaires restent hors de cette réponse ; une nouvelle analyse pourra les reprendre si leurs sources demeurent disponibles.",("de","optional-frontier")=>"Zusätzliche Untersuchungspfade liegen außerhalb dieser Antwort; eine spätere Erweiterung kann sie bei verfügbaren Quellen fortsetzen.",("ja","optional-frontier")=>"追加の調査候補はこの回答の対象外です。情報源が利用可能であれば、分析を拡張できます。",(_,"optional-frontier")=>"Additional inquiry paths are outside this answer; a later expansion can continue them if the sources remain available.",
 ("fr","deferred")=>"Une partie de la portée d’origine reste à traiter ; les résultats présentés ne constituent pas une réponse complète.",("de","deferred")=>"Ein Teil des ursprünglichen Umfangs bleibt unbearbeitet; die dargestellten Ergebnisse bilden keine vollständige Antwort.",("ja","deferred")=>"元の範囲の一部は未処理であり、表示内容は完全な回答ではありません。",(_,"deferred")=>"Part of the original scope remains unresolved; the presented results are not a complete answer.",
 _=>"",
 }
}
pub(super) fn text(row:&Value)->&str{row["text"].as_str().unwrap_or("")}
pub(super) fn statement(language:&str,text:&str)->String{let mut out=text.trim().to_owned();if !out.ends_with(['.','!','?','。','！','？']){out.push(if language=="ja"{'。'}else{'.'});}out}
pub(super) fn qualify(language:&str,kind:&str,text:&str)->String{let lead=label(language,kind);statement(language,&format!("{lead}{}{}",if language=="ja"{""}else{" "},text))}
/// Realize an already evaluated event graph without treating the legacy
/// English narrative string as requested-language grammar. Exact native
/// event surfaces, original attributed wording and source temporal/causal
/// operators retain their separate provenance.
pub(super) fn narrative(s:&Interaction,graph:&Value)->Value{
 let mut labels=BTreeMap::<String,String>::new();let mut complete=true;
 for row in graph["actualEventSources"].as_array().into_iter().flatten(){
  let Some(id)=row["actualEvent"]["event"].as_str()else{complete=false;continue;};let surface=&row["sourceSurface"];
  let Some(text)=surface["text"].as_str()else{complete=false;continue;};
  let native=surface["actualNativeSurfaceReplay"].is_object()&&surface["actualNativeSurfaceReplay"]["actualSourceLanguageFallback"]!=true&&surface["actualNativeSurfaceReplay"]["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true;
  labels.insert(id.into(),if native{text.into()}else{complete=false;format!("{}: {text}",label(&s.language,"original-wording"))});
 }
 let mut paragraphs=Vec::new();
 for level in graph["partialChronologyLayers"].as_array().into_iter().flatten(){let mut units=vec![];for id in level.as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(text)=labels.get(id){units.push(statement(&s.language,text));}else{complete=false;}}if !units.is_empty(){paragraphs.push(units.join(if s.language=="ja"{""}else{" "}));}}
 for p in graph["actualTemporalPaths"].as_array().into_iter().flatten(){
  let Some((a,b))=p["before"].as_str().zip(p["after"].as_str()).and_then(|(a,b)|labels.get(a).zip(labels.get(b)))else{complete=false;continue;};
  let line=match s.language.as_str(){"fr"=>format!("La chronologie étayée situe « {a} » avant « {b} »."),"de"=>format!("Die belegte Chronologie ordnet „{a}“ vor „{b}“ ein."),"ja"=>format!("確認された時系列では「{a}」は「{b}」より前です。"),_=>format!("The supported chronology places “{a}” before “{b}”.")};paragraphs.push(line);
 }
 for row in graph["actualSourceRelations"].as_array().into_iter().flatten(){
  let Some((a,b))=row["leftEvent"].as_str().zip(row["rightEvent"].as_str()).and_then(|(a,b)|labels.get(a).zip(labels.get(b)))else{complete=false;continue;};
  let is_cause=row["relationCategory"]=="reported-cause";
  paragraphs.push(match(s.language.as_str(),is_cause){
   ("fr",true)=>format!("La source attribue « {b} » à « {a} » ; il ne s’agit pas d’une causalité démontrée."),("fr",false)=>format!("La source rapporte une relation entre « {a} » et « {b} »."),
   ("de",true)=>format!("Die Quelle führt „{b}“ auf „{a}“ zurück; ein Kausalnachweis ist das nicht."),("de",false)=>format!("Die Quelle berichtet eine Beziehung zwischen „{a}“ und „{b}“."),
   ("ja",true)=>format!("情報源では「{b}」は「{a}」に起因するとされていますが、因果関係の実証ではありません。"),("ja",false)=>format!("情報源では「{a}」と「{b}」の間の関係が報告されています。"),
   (_,true)=>format!("The source attributes “{b}” to “{a}”; this is not a demonstrated causal effect."),_=>format!("The source records a relationship between “{a}” and “{b}”.")
  });
 }
 for row in graph["actualJointSourceRelationships"].as_array().into_iter().flatten(){
  let left=row["left"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|id|labels.get(id).cloned()).collect::<Option<Vec<_>>>();
  let right=row["right"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|id|labels.get(id).cloned()).collect::<Option<Vec<_>>>();
  let(Some(a),Some(b))=(left,right)else{complete=false;continue;};let relation=row["originalGroupRelation"].as_str().unwrap_or("?");let(a,b)=(a.join("; "),b.join("; "));
  paragraphs.push(match s.language.as_str(){"fr"=>format!("Relation conjointe attribuée ({relation}) : ({a}) avec ({b})."),"de"=>format!("Zugeordnete gemeinsame Beziehung ({relation}): ({a}) mit ({b})."),"ja"=>format!("情報源の共同関係（{relation}）：（{a}）と（{b}）。"),_=>format!("Attributed joint relation ({relation}): ({a}) with ({b}).")});
 }
 if graph["contradictoryChronology"].as_array().is_some_and(|v|!v.is_empty())||graph["unresolvedCycleMembers"].as_array().is_some_and(|v|!v.is_empty()){
  complete=false;paragraphs.push(match s.language.as_str(){"fr"=>"Des relations temporelles se contredisent ou restent non résolues.","de"=>"Zeitliche Beziehungen widersprechen sich oder bleiben ungeklärt.","ja"=>"時間関係には矛盾または未解決の点があります。",_=>"Some temporal relationships conflict or remain unresolved."}.into());
 }
 if graph["directEventCount"].as_u64().unwrap_or(0)>graph["selectedEventCount"].as_u64().unwrap_or(0){complete=false;paragraphs.push(label(&s.language,"deferred").into());}
 json!({"paragraphs":paragraphs,"actualOriginalEventLabels":labels,"actualCompleteTargetLanguageEventSurface":complete,"causalIdentificationEstablished":false})
}
