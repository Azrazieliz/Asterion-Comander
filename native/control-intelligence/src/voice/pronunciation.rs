//! Original, inspectable multilingual pronunciation planning for the experimental
//! Control source/filter voice. This is not a learned general pronunciation
//! competence. Unknown words fail closed unless approximate rules are explicitly
//! requested; the plan records every approximation and the exact source text.
use serde::{Deserialize, Serialize};
mod multilingual;
mod readings;
#[cfg(feature="full-runtime")]
mod dialogue_language_routing;
#[cfg(feature="full-runtime")]
pub(crate) use dialogue_language_routing::plan_dialogue_reply;
pub(crate) use readings::ReadingModel;
pub(crate) fn contains_kanji(value:&str)->bool{
    value.chars().any(|c|matches!(c,'々'|'\u{3400}'..='\u{4dbf}'|'\u{4e00}'..='\u{9fff}'|'\u{20000}'..='\u{2fa1f}'))
}
fn is_kana_char(c:char)->bool{matches!(c,'\u{3041}'..='\u{3096}'|'\u{30a1}'..='\u{30f6}'|'ー')}
pub(crate) fn supports_kana_reading(value:&str)->bool{
    !value.is_empty()&&value.chars().all(is_kana_char)&&multilingual::japanese(value).is_ok()
}
pub(crate) fn acquire_reading_candidate(observations:Vec<serde_json::Value>,receipts:serde_json::Value,cancel:&std::sync::atomic::AtomicBool)->Result<serde_json::Value,String>{
    readings::acquire(observations,receipts,cancel)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "ja")]
    Japanese,
}
impl Language {
    pub fn parse(tag: &str) -> Result<Self, String> {
        match tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase().as_str() {
            "en" => Ok(Self::English),
            "fr" => Ok(Self::French),
            "de" => Ok(Self::German),
            "ja" => Ok(Self::Japanese),
            _ => Err("E_LANGUAGE: explicitly select en, fr, de or ja; automatic language detection is unacquired".into()),
        }
    }
    pub fn tag(self) -> &'static str { match self { Self::English => "en", Self::French => "fr", Self::German => "de", Self::Japanese => "ja" } }
}

/// Symbols describe articulatory targets, never a speaker identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phone {
    IY, IH, EH, AE, AA, AH, AO, UH, UW, ER, AX, EY, AY, OW, AW, OY,
    YF, EU, OE, AN, EN, ON, UN,
    P, B, T, D, K, G, F, V, TH, DH, S, Z, SH, ZH, CH, JH,
    M, N, NG, NY, L, R, RF, W, Y, H, Pause,
}
impl Phone {
    pub fn voiced(self) -> bool {
        !matches!(self, Self::P|Self::T|Self::K|Self::F|Self::TH|Self::S|Self::SH|Self::CH|Self::H|Self::Pause)
    }
    pub fn vowel(self) -> bool {
        matches!(self, Self::IY|Self::IH|Self::EH|Self::AE|Self::AA|Self::AH|Self::AO|Self::UH|Self::UW|
            Self::ER|Self::AX|Self::EY|Self::AY|Self::OW|Self::AW|Self::OY|Self::YF|Self::EU|Self::OE|
            Self::AN|Self::EN|Self::ON|Self::UN)
    }
    fn parse(symbol: &str) -> Self {
        use Phone::*;
        match symbol {
            "IY"=>IY,"IH"=>IH,"EH"=>EH,"AE"=>AE,"AA"=>AA,"AH"=>AH,"AO"=>AO,"UH"=>UH,
            "UW"=>UW,"ER"=>ER,"AX"=>AX,"EY"=>EY,"AY"=>AY,"OW"=>OW,"AW"=>AW,"OY"=>OY,
            "YF"=>YF,"EU"=>EU,"OE"=>OE,"AN"=>AN,"EN"=>EN,"ON"=>ON,"UN"=>UN,
            "P"=>P,"B"=>B,"T"=>T,"D"=>D,"K"=>K,"G"=>G,"F"=>F,"V"=>V,"TH"=>TH,"DH"=>DH,
            "S"=>S,"Z"=>Z,"SH"=>SH,"ZH"=>ZH,"CH"=>CH,"JH"=>JH,"M"=>M,"N"=>N,"NG"=>NG,
            "NY"=>NY,"L"=>L,"R"=>R,"RF"=>RF,"W"=>W,"Y"=>Y,"H"=>H,
            _ => unreachable!("invalid compile-time phone inventory: {symbol}"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SpeechUnit {
    pub phone: Phone,
    pub duration_ms: u32,
    pub pitch_scale: f64,
    pub end_pitch_scale: f64,
    pub source_start_byte: usize,
    pub source_end_byte: usize,
    pub language: Language,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedToken {
    pub text: String,
    pub source_start_byte: usize,
    pub source_end_byte: usize,
    pub language: Language,
    pub punctuation: bool,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct ReadingUse{pub source_start_byte:usize,pub source_end_byte:usize,pub surface:String,pub kana:String,pub candidate_revision:String,
    #[serde(default,skip_serializing_if="Option::is_none")]pub parent_revision:Option<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct SourcePronunciationUse{
 pub source_start_byte:usize,pub source_end_byte:usize,pub surface:String,pub original_phones_with_stress:Vec<(String,u8)>,
 pub source_dictionary_sha256:String,pub pronunciation_selection:String,
}
#[derive(Clone,Debug,Serialize,Deserialize)]
pub struct SourceSpeechLanguageRoute{pub source_start_byte:usize,pub source_end_byte:usize,pub selected_language:Language,pub route_basis:String,pub native_source_language_evidence:serde_json::Value}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PronunciationPlan {
    pub original_text: String,
    pub tokens: Vec<NormalizedToken>,
    pub units: Vec<SpeechUnit>,
    pub approximated_words: Vec<String>,
    pub language_selection: String,
    pub intelligibility_verified: bool,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub acquired_readings:Vec<ReadingUse>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub source_pronunciations:Vec<SourcePronunciationUse>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub source_language_routes:Vec<SourceSpeechLanguageRoute>,
}

/// Normalization preserves the original UTF-8 bytes and byte spans. Numeric
/// expansion is reversible through those spans; no transcript is rewritten.
pub fn normalize(text: &str, language: Language) -> Result<Vec<NormalizedToken>, String> {
    if text.len() > 65_536 { return Err("E_LIMIT: pronunciation text exceeds 65536 UTF-8 bytes".into()); }
    if text.trim().is_empty() { return Err("E_EMPTY: speech text is empty".into()); }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (start, c) = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        let mut j = i + 1;
        let mut expanded = Vec::new();
        let punctuation;
        if c.is_alphabetic() || (language==Language::Japanese&&c=='ー') {
            while j < chars.len() && (chars[j].1.is_alphabetic() || (language==Language::Japanese&&chars[j].1=='ー') || is_accent(chars[j].1) ||
                (matches!(chars[j].1, '\''|'’') && j+1 < chars.len() && chars[j+1].1.is_alphabetic())) { j += 1; }
            let end = chars.get(j).map(|p|p.0).unwrap_or(text.len());
            expanded.push(canonical_word(&text[start..end])?);
            punctuation = false;
        } else if c.is_ascii_digit() || (matches!(c,'-'|'−'|'+') && j < chars.len() && chars[j].1.is_ascii_digit()) {
            while j < chars.len() {
                if chars[j].1.is_ascii_digit() || (j+1 < chars.len() && matches!(chars[j].1,'.'|',') && chars[j+1].1.is_ascii_digit()) { j += 1; }
                else { break; }
            }
            let end = chars.get(j).map(|p|p.0).unwrap_or(text.len());
            expanded = number_words(&text[start..end], language)?;
            punctuation = false;
        } else {
            punctuation = matches!(c,'.'|','|'!'|'?'|';'|':'|'…'|'-'|'—'|'–'|'('|')'|'['|']'|'"'|'“'|'”'|'«'|'»'|'\''|'。'|'、'|'！'|'？'|'「'|'」'|'『'|'』'|'・');
            if punctuation { expanded.push(c.to_string()); }
            else {
                let words = match (c,language) {
                    ('%',Language::English)=>"percent", ('%',Language::French)=>"pour cent",
                    ('+',Language::English)=>"plus", ('+',Language::French)=>"plus",
                    ('=',Language::English)=>"equals", ('=',Language::French)=>"égale",
                    ('&',Language::English)=>"and", ('&',Language::French)=>"et",
                    ('/',Language::English)=>"slash", ('/',Language::French)=>"barre",
                    ('%',Language::German)=>"prozent", ('+',Language::German)=>"plus", ('=',Language::German)=>"gleich",
                    ('&',Language::German)=>"und", ('/',Language::German)=>"schrägstrich",
                    ('%',Language::Japanese)=>"ぱーせんと", ('+',Language::Japanese)=>"ぷらす", ('=',Language::Japanese)=>"いこーる",
                    ('&',Language::Japanese)=>"あんど", ('/',Language::Japanese)=>"すらっしゅ",
                    _=>return Err(format!("E_UNSUPPORTED: speech symbol U+{:04X} at byte {start}",c as u32)),
                };
                expanded.extend(words.split_whitespace().map(str::to_owned));
            }
        }
        let end = chars.get(j).map(|p|p.0).unwrap_or(text.len());
        for word in expanded { out.push(NormalizedToken {text:word,source_start_byte:start,source_end_byte:end,language,punctuation}); }
        if out.len() > 16_384 { return Err("E_LIMIT: expanded speech token budget".into()); }
        i = j;
    }
    Ok(out)
}

fn is_accent(c:char)->bool { matches!(c,'\u{300}'|'\u{301}'|'\u{302}'|'\u{308}'|'\u{327}') }
fn canonical_word(word:&str)->Result<String,String> {
    let mut out = String::new();
    for c in word.to_lowercase().chars() {
        if is_accent(c) {
            let p = out.pop().ok_or("E_UNSUPPORTED: unattached pronunciation accent")?;
            let composed = match (p,c) {
                ('a','\u{300}')=>'à',('a','\u{302}')=>'â',('a','\u{308}')=>'ä',
                ('e','\u{300}')=>'è',('e','\u{301}')=>'é',('e','\u{302}')=>'ê',('e','\u{308}')=>'ë',
                ('i','\u{302}')=>'î',('i','\u{308}')=>'ï',('o','\u{302}')=>'ô',('o','\u{308}')=>'ö',
                ('u','\u{300}')=>'ù',('u','\u{302}')=>'û',('u','\u{308}')=>'ü',('c','\u{327}')=>'ç',
                _=>return Err("E_UNSUPPORTED: pronunciation combining sequence".into()),
            };
            out.push(composed);
        } else if c=='’' { out.push('\''); } else { out.push(c); }
    }
    Ok(out)
}

fn number_words(raw:&str, language:Language)->Result<Vec<String>,String> {
    let (negative,positive,digits) = if let Some(t)=raw.strip_prefix('-').or_else(||raw.strip_prefix('−')) {(true,false,t)}
        else if let Some(t)=raw.strip_prefix('+') {(false,true,t)} else {(false,false,raw)};
    let mut out = Vec::new();
    if negative { out.push(match language {Language::English|Language::German=>"minus",Language::French=>"moins",Language::Japanese=>"まいなす"}.into()); }
    if positive { out.push(if language==Language::Japanese{"ぷらす"}else{"plus"}.into()); }
    let (integer,fraction)=numeric_parts(digits,language)?;
    if integer.len()>1 && integer.starts_with('0') || integer.len()>15 {
        // Preserve identifiers/long numbers instead of silently rounding them.
        for c in integer.chars() { out.push(digit(c,language)?.to_owned()); }
    } else {
        let n:u64=integer.parse().map_err(|_|"E_NUMBER: invalid speech integer")?;
        let phrase=match language {Language::English=>english_integer(n),Language::French=>french_integer(n),Language::German=>multilingual::german_integer(n),Language::Japanese=>multilingual::japanese_integer(n)};
        out.extend(phrase.split_whitespace().map(str::to_owned));
    }
    if let Some(fraction)=fraction {
        out.push(match language{Language::English=>"point",Language::French=>"virgule",Language::German=>"komma",Language::Japanese=>"てん"}.into());
        for c in fraction.chars() { out.push(digit(c,language)?.to_owned()); }
    }
    Ok(out)
}
fn numeric_parts(raw:&str,language:Language)->Result<(String,Option<&str>),String>{
    // Locale is explicit. EN commas are grouping, not a secretly reinterpreted
    // decimal. FR accepts a comma decimal (or a dot in computational text).
    let (decimal,group)=match language {
        Language::English=>('.',Some(',')),
        Language::French=>if raw.contains(','){(',',Some('.'))}else{('.',None)},
        Language::German=>(',',Some('.')),
        Language::Japanese=>('.',Some(',')),
    };
    let parts:Vec<_>=raw.split(decimal).collect();
    if parts.len()>2{return Err("E_NUMBER: ambiguous repeated decimal separators".into());}
    let fraction=parts.get(1).copied();
    if fraction.is_some_and(|s|s.is_empty()||!s.bytes().all(|c|c.is_ascii_digit())) {
        return Err("E_NUMBER: malformed fractional digits".into());
    }
    let integer=parts[0];
    let normalized=if let Some(group)=group.filter(|c|integer.contains(*c)){
        let groups:Vec<_>=integer.split(group).collect();
        if groups[0].is_empty()||groups[0].len()>3||groups.iter().skip(1).any(|s|s.len()!=3)||
            groups.iter().any(|s|!s.bytes().all(|c|c.is_ascii_digit())) {
            return Err("E_NUMBER: invalid locale grouping; use ungrouped integer digits".into());
        }
        groups.concat()
    }else{integer.to_owned()};
    if normalized.is_empty()||!normalized.bytes().all(|c|c.is_ascii_digit()) {
        return Err("E_NUMBER: unsupported numeric syntax".into());
    }
    Ok((normalized,fraction))
}
fn digit(c:char,language:Language)->Result<&'static str,String>{
    let n=c.to_digit(10).filter(|_|c.is_ascii_digit()).ok_or("E_NUMBER: unsupported digit")? as usize;
    Ok(match language { Language::English=>["zero","one","two","three","four","five","six","seven","eight","nine"][n],
        Language::French=>["zéro","un","deux","trois","quatre","cinq","six","sept","huit","neuf"][n],
        Language::German=>["null","eins","zwei","drei","vier","fünf","sechs","sieben","acht","neun"][n],
        Language::Japanese=>["ぜろ","いち","に","さん","よん","ご","ろく","なな","はち","きゅう"][n] })
}
fn english_integer(n:u64)->String{
    const SMALL:[&str;20]=["zero","one","two","three","four","five","six","seven","eight","nine","ten","eleven","twelve","thirteen","fourteen","fifteen","sixteen","seventeen","eighteen","nineteen"];
    if n<20{return SMALL[n as usize].into();}
    if n<100 { let tens=["","","twenty","thirty","forty","fifty","sixty","seventy","eighty","ninety"][(n/10)as usize];
        return if n%10==0 {tens.into()}else{format!("{tens} {}",SMALL[(n%10)as usize])}; }
    for (scale,name) in [(1_000_000_000_000,"trillion"),(1_000_000_000,"billion"),(1_000_000,"million"),(1000,"thousand"),(100,"hundred")] {
        if n>=scale{return format!("{} {name}{}",english_integer(n/scale),if n%scale==0{String::new()}else{format!(" {}",english_integer(n%scale))});}
    }
    unreachable!()
}
fn french_integer(n:u64)->String{
    const SMALL:[&str;20]=["zéro","un","deux","trois","quatre","cinq","six","sept","huit","neuf","dix","onze","douze","treize","quatorze","quinze","seize","dix sept","dix huit","dix neuf"];
    if n<20{return SMALL[n as usize].into();}
    if n<70{let tens=["","","vingt","trente","quarante","cinquante","soixante"][(n/10)as usize];return if n%10==0{tens.into()}else{format!("{tens} {}{}",if n%10==1{"et "}else{""},SMALL[(n%10)as usize])};}
    if n<80{return format!("soixante {}{}",if n==71{"et "}else{""},SMALL[(n-60)as usize]);}
    if n<100{return if n==80{"quatre vingt".into()}else{format!("quatre vingt {}",SMALL[(n-80)as usize])};}
    for (scale,name) in [(1_000_000_000_000,"billion"),(1_000_000_000,"milliard"),(1_000_000,"million"),(1000,"mille"),(100,"cent")] {
        if n>=scale { let head=if n/scale==1&&scale<=1000{name.to_owned()}else{format!("{} {name}",french_integer(n/scale))};
            return if n%scale==0{head}else{format!("{head} {}",french_integer(n%scale))};}
    }
    unreachable!()
}

pub fn plan(text:&str,language:Language)->Result<PronunciationPlan,String>{plan_with_policy(text,language,false)}
pub fn plan_with_policy(text:&str,language:Language,allow_approximate:bool)->Result<PronunciationPlan,String>{
    build_plan(text.to_owned(),normalize(text,language)?,allow_approximate,"explicit".into(),None)
}
/// Mixed language is explicit by segment; no unverified automatic detector is
/// substituted. Spans refer to the exact concatenation (without inserted text).
pub fn plan_mixed(segments:&[(String,Language)],allow_approximate:bool)->Result<PronunciationPlan,String>{
    plan_mixed_with_model(segments,allow_approximate,None)
}
fn plan_mixed_with_model(segments:&[(String,Language)],allow_approximate:bool,reading_model:Option<&readings::ReadingModel>)->Result<PronunciationPlan,String>{
    let mut original=String::new();let mut tokens=Vec::new();
    for (text,language) in segments {
        let offset=original.len();
        if offset.checked_add(text.len()).is_none_or(|n|n>65_536){return Err("E_LIMIT: mixed speech text extent".into());}
        let mut next=normalize(text,*language)?;
        for token in &mut next{token.source_start_byte+=offset;token.source_end_byte+=offset;}
        original.push_str(text);tokens.extend(next);
    }
    build_plan(original,tokens,allow_approximate,"explicit-segments".into(),reading_model)
}
/// Consume exact independently generated canonical response-language spans
/// instead of reclassifying the output text. Whitespace gaps are attached to
/// an adjacent spoken segment without adding/removing any source bytes.
pub(crate) fn plan_canonical_source_languages(text:&str,expression:&serde_json::Value,allow_approximate:bool)->Result<Option<PronunciationPlan>,String>{
 plan_canonical_source_languages_with_readings(text,expression,allow_approximate,None)
}
pub(crate) fn plan_canonical_source_languages_with_readings(text:&str,expression:&serde_json::Value,allow_approximate:bool,candidate:Option<&serde_json::Value>)->Result<Option<PronunciationPlan>,String>{
 let v=&expression["actualCanonicalSpeechLanguageProjection"];let sha=super::scorer::sha256(text.as_bytes());
 let pin=|v:&serde_json::Value|v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()));
 if v["schema"]!="asterion.control.canonical-speech-language-projection/1"||v["actualSpeakableTextSha256"]!=sha||v["actualFinalAnswerSha256"]!=expression["actualOriginalAnswerSha256"]||!pin(&v["actualOriginalNativeSpeechPresentationSha256"])||(v["actualSourceLanguageSpansVerified"]!=true&&v["actualExactLanguageOrExplicitPronunciationContextCoverage"]!=true)||v["sourceTextUnchangedForExpression"]!=true||v["newPlaybackOrExternalExecutionAuthorized"]!=false{return Ok(None);}
 let Some(rows)=v["actualExactLanguageUnits"].as_array().filter(|r|!r.is_empty()&&r.len()<=text.len())else{return Ok(None);};let mut spans=Vec::<(usize,usize,Language)>::new();let mut exact_routes=Vec::new();let mut at=0usize;
 for row in rows{let Some((a,b))=row["sourceStartByte"].as_u64().zip(row["sourceEndByte"].as_u64())else{return Ok(None);};let(Ok(a),Ok(b))=(usize::try_from(a),usize::try_from(b))else{return Ok(None);};let Some(language)=row["language"].as_str().filter(|l|matches!(*l,"en"|"fr"|"de"|"ja")).and_then(|l|Language::parse(l).ok())else{return Ok(None);};let Some(part)=text.get(a..b).filter(|_|a<b)else{return Ok(None);};
  if a<at||text.get(at..a).is_none_or(|t|!t.chars().all(char::is_whitespace))||row["actualExactSourceSpanSha256"]!=super::scorer::sha256(part.as_bytes()){return Ok(None);}
  let verified=row["actualOriginalLanguageVerified"]!=false&&(v["actualSourceLanguageSpansVerified"]==true||row["actualOriginalLanguageVerified"]==true);
  if !verified&&(row["actualSourceSurfacePronunciationContextOnly"]!=true||!pin(&row["actualSourceSurfaceOriginDigest"])){return Ok(None);}
  exact_routes.push(SourceSpeechLanguageRoute{source_start_byte:a,source_end_byte:b,selected_language:language,route_basis:if verified{"exact-native-canonical-response-speech-span".into()}else{"source-literal-or-retained-surface-pronunciation-context-only".into()},native_source_language_evidence:serde_json::json!({"actualOriginalNativeSpeechPresentationSha256":v["actualOriginalNativeSpeechPresentationSha256"],"sourceEvidenceQualified":verified,"actualOriginalLanguageVerified":verified,"actualSourceSurfaceOriginDigest":row["actualSourceSurfaceOriginDigest"],"actualLanguageFromCanonicalMeaningNotAcousticRecognition":verified,"actualSourceSurfacePronunciationContextOnly":!verified,"newPlaybackOrExternalExecutionAuthorized":false})});
  if part.trim().is_empty(){if let Some(last)=spans.last_mut(){last.1=b;}at=b;continue;}
  if let Some(last)=spans.last_mut(){if last.2==language{last.1=b;}else{let start=last.1;spans.push((start,b,language));}}else{spans.push((0,b,language));}at=b;
 }
 if text.get(at..).is_none_or(|t|!t.chars().all(char::is_whitespace)){return Ok(None);}let Some(last)=spans.last_mut()else{return Ok(None);};last.1=text.len();
 let segments=spans.iter().map(|(a,b,l)|(text[*a..*b].to_owned(),*l)).collect::<Vec<_>>();
 let reading_model=if let Some(source)=candidate{if !allow_approximate{return Err("E_PERMISSION: explicit experimental dialogue reading consent required".into());}let model=readings::ReadingModel::parse(source)?;if model.parent_revision().is_none(){return Err("E_PRONUNCIATION_EVIDENCE: exact projected dialogue reading required".into());}model.require_text(text)?;Some(model)}else{None};
 let mut plan=plan_mixed_with_model(&segments,allow_approximate,reading_model.as_ref())?;
 if plan.original_text!=text{return Err("E_INTEGRITY: canonical speech source bytes changed".into());}
 plan.language_selection=if v["actualSourceLanguageSpansVerified"]==true{"canonical-shared-meaning-exact-source-language-units".into()}else{"canonical-shared-meaning-exact-narrative-source-literal-pronunciation-context".into()};plan.source_language_routes=exact_routes;Ok(Some(plan))
}
pub(crate) fn project_reading_candidate(text:&str,candidate:&serde_json::Value)->Result<serde_json::Value,String>{
    serde_json::to_value(readings::ReadingModel::parse(candidate)?.project(text)?).map_err(|e|e.to_string())
}
pub fn plan_with_reading_candidate(text:&str,language:Language,allow_approximate:bool,candidate:&serde_json::Value)->Result<PronunciationPlan,String>{
    if language!=Language::Japanese||!allow_approximate{return Err("E_PERMISSION: explicit experimental Japanese pronunciation candidate required".into());}
    let model=readings::ReadingModel::parse(candidate)?;
    model.require_text(text)?;
    build_plan(text.to_owned(),normalize(text,language)?,true,"explicit-original-reading-candidate".into(),Some(&model))
}
/// Phrase timing acts on the exact pronunciation and lexical stress source.
/// Short token delimiters are not silence at every written word. Longer
/// punctuation still has an independent physical pause, and final syllables
/// lengthen according to the actual phrase boundary. No phonetic identity or
/// independently measured naturalness is inferred from this mechanism.
fn connected_phrase_timing(units:&mut [SpeechUnit]){
    for i in 1..units.len(){
        if units[i].phone!=Phone::Pause||units[i].duration_ms!=35{continue;}
        let previous=units[i-1].phone;
        let following=units.get(i+1).map(|u|(u.phone,u.duration_ms,u.language));
        if let Some((phone,pause,language))=following{
            if phone==Phone::Pause&&pause>=70{units[i].duration_ms=1;continue;}
            if phone!=Phone::Pause&&language==units[i-1].language{
                units[i].duration_ms=if previous.voiced()&&phone.voiced(){4}else if previous.vowel()||phone.vowel(){8}else{12};
            }else if phone!=Phone::Pause{units[i].duration_ms=20;}
        }
    }
    for i in 0..units.len(){
        if units[i].phone!=Phone::Pause||units[i].duration_ms<70{continue;}
        let long=units[i].duration_ms>=200;
        let Some(vowel)=(0..i).rev().take_while(|j|units[*j].phone!=Phone::Pause||units[*j].duration_ms<70).find(|j|units[*j].phone.vowel())else{continue;};
        let duration=units[vowel].duration_ms;
        units[vowel].duration_ms=(duration as f64*if long{1.22}else{1.12}).round().min(250.)as u32;
        if long&&vowel+1<i&&units[vowel+1].phone!=Phone::Pause{let d=units[vowel+1].duration_ms;units[vowel+1].duration_ms=(d as f64*1.08).round().min(160.)as u32;}
    }
}
fn build_plan(original_text:String,tokens:Vec<NormalizedToken>,allow_approximate:bool,language_selection:String,reading_model:Option<&readings::ReadingModel>)->Result<PronunciationPlan,String>{
    let mut units:Vec<SpeechUnit>=Vec::new();let mut approximated_words=Vec::new();let mut acquired_readings=Vec::new();let mut source_pronunciations=Vec::new();
    for token in &tokens {
        if token.punctuation {
            let pause=match token.text.as_str(){"."|"!"|"?"|"…"|"。"|"！"|"？"=>240,","|";"|":"|"、"|"・"=>120,"—"|"–"=>100,_=>0};
            if pause>0 {
                if let Some(last)=units.iter_mut().rev().find(|u|u.phone.vowel()) {last.end_pitch_scale=if matches!(token.text.as_str(),"?"|"？"){1.22}else{0.82};}
                units.push(unit(Phone::Pause,pause,token));
            }
            continue;
        }
        if token.language==Language::English{
            if let Some((source,source_dictionary_sha256))=super::phonetic_units::source_pronunciation(&token.text)?{
                for (symbol,stress) in &source{
                    let phone=Phone::parse(symbol);let base=if phone.vowel(){125}else if matches!(phone,Phone::P|Phone::B|Phone::T|Phone::D|Phone::K|Phone::G){75}else{85};
                    let mut u=unit(phone,if phone.vowel(){match stress{0=>base*85/100,1=>base*115/100,2=>base*105/100,_=>base}}else{base},token);
                    if phone.vowel(){u.pitch_scale=match stress{0=>0.96,1=>1.10,2=>1.04,_=>1.0};u.end_pitch_scale=u.pitch_scale;}
                    units.push(u);
                }
                source_pronunciations.push(SourcePronunciationUse{source_start_byte:token.source_start_byte,source_end_byte:token.source_end_byte,surface:token.text.clone(),
                    original_phones_with_stress:source,source_dictionary_sha256,pronunciation_selection:"first exact original source variant; stress retained; context-specific variant not established".into()});
                units.push(unit(Phone::Pause,35,token));if units.len()>65_536{return Err("E_LIMIT: pronunciation unit budget".into());}continue;
            }
        }
        let phones=if let Some(model)=reading_model.filter(|_|token.language==Language::Japanese&&contains_kanji(&token.text)){
            match model.resolve(&token.text){
                Ok(kana)=>{let phones=multilingual::japanese(&kana)?;
                    acquired_readings.push(ReadingUse{source_start_byte:token.source_start_byte,source_end_byte:token.source_end_byte,
                        surface:token.text.clone(),kana,candidate_revision:model.revision().to_owned(),parent_revision:model.parent_revision().map(str::to_owned)});
                    approximated_words.push(token.text.clone());phones},
                // Mixed dialogue can retain an independently existing exact
                // pronunciation where this candidate adds no reading. Never
                // guess between conflicting acquired readings, and preserve
                // the original readback-only route's strict semantics.
                Err(e) if language_selection=="explicit-segments"&&e=="E_PRONUNCIATION_UNACQUIRED: missing exact Japanese lexeme reading"=>known_pronunciation(&token.text,token.language).ok_or(e)?,
                Err(e)=>return Err(e),
            }
        }else if let Some(phones)=known_pronunciation(&token.text,token.language){phones}
            else if allow_approximate {let phones=approximate(&token.text,token.language)?;approximated_words.push(token.text.clone());phones}
            else {return Err(format!("E_PRONUNCIATION_UNACQUIRED: {} word {:?}; explicit approximate rules or acquired pronunciation required",token.language.tag(),token.text));};
        for phone in phones {units.push(unit(phone,if phone.vowel(){125}else if matches!(phone,Phone::P|Phone::B|Phone::T|Phone::D|Phone::K|Phone::G){75}else{85},token));}
        units.push(unit(Phone::Pause,35,token));
        if units.len()>65_536{return Err("E_LIMIT: pronunciation unit budget".into());}
    }
    if !units.iter().any(|u|u.phone!=Phone::Pause){return Err("E_EMPTY: speech text contains no pronounceable content".into());}
    connected_phrase_timing(&mut units);
    Ok(PronunciationPlan{original_text,tokens,units,approximated_words,language_selection,intelligibility_verified:false,acquired_readings,source_pronunciations,source_language_routes:vec![]})
}
fn unit(phone:Phone,duration_ms:u32,token:&NormalizedToken)->SpeechUnit{
    SpeechUnit{phone,duration_ms,pitch_scale:1.0,end_pitch_scale:1.0,source_start_byte:token.source_start_byte,source_end_byte:token.source_end_byte,language:token.language}
}

fn known_pronunciation(word:&str,language:Language)->Option<Vec<Phone>>{
    if let Some(row)=lexicon(word,language){return Some(row.split_whitespace().map(Phone::parse).collect());}
    if language==Language::French {
        if let Some((prefix,tail))=word.split_once('\''){
            let first=match prefix{"l"=>Phone::L,"d"=>Phone::D,"j"=>Phone::ZH,"t"=>Phone::T,
                "s"|"c"=>Phone::S,"n"=>Phone::N,"m"=>Phone::M,"qu"=>Phone::K,_=>return None};
            let known=lexicon(tail,language)?;
            let mut out=vec![first];out.extend(known.split_whitespace().map(Phone::parse));return Some(out);
        }
    }
    None
}

fn lexicon(word:&str,language:Language)->Option<&'static str>{
    Some(match language {
        Language::German|Language::Japanese=>return None,
        Language::English=>match word {
            "zero"=>"Z IH R OW","one"=>"W AH N","two"=>"T UW","three"=>"TH R IY","four"=>"F AO R","five"=>"F AY V","six"=>"S IH K S","seven"=>"S EH V AX N","eight"=>"EY T","nine"=>"N AY N",
            "ten"=>"T EH N","eleven"=>"IH L EH V AX N","twelve"=>"T W EH L V","thirteen"=>"TH ER T IY N","fourteen"=>"F AO R T IY N","fifteen"=>"F IH F T IY N","sixteen"=>"S IH K S T IY N","seventeen"=>"S EH V AX N T IY N","eighteen"=>"EY T IY N","nineteen"=>"N AY N T IY N",
            "twenty"=>"T W EH N T IY","thirty"=>"TH ER T IY","forty"=>"F AO R T IY","fifty"=>"F IH F T IY","sixty"=>"S IH K S T IY","seventy"=>"S EH V AX N T IY","eighty"=>"EY T IY","ninety"=>"N AY N T IY",
            "hundred"=>"H AH N D R AX D","thousand"=>"TH AW Z AX N D","million"=>"M IH L Y AX N","billion"=>"B IH L Y AX N","trillion"=>"T R IH L Y AX N","point"=>"P OY N T","minus"=>"M AY N AX S","plus"=>"P L AH S","percent"=>"P ER S EH N T","equals"=>"IY K W AX L Z","slash"=>"S L AE SH",
            "a"=>"AX","an"=>"AE N","the"=>"DH AX","is"=>"IH Z","are"=>"AA R","was"=>"W AH Z","it"=>"IH T","this"=>"DH IH S","that"=>"DH AE T","and"=>"AE N D","or"=>"AO R","of"=>"AH V","to"=>"T UW","for"=>"F AO R","from"=>"F R AH M","with"=>"W IH DH","in"=>"IH N","on"=>"AA N","at"=>"AE T",
            "i"=>"AY","you"=>"Y UW","your"=>"Y AO R","my"=>"M AY","we"=>"W IY","he"=>"H IY","she"=>"SH IY","they"=>"DH EY","me"=>"M IY","can"=>"K AE N","cannot"=>"K AE N AA T","not"=>"N AA T","don't"=>"D OW N T","yes"=>"Y EH S","no"=>"N OW",
            "hello"=>"H AX L OW","world"=>"W ER L D","good"=>"G UH D","morning"=>"M AO R N IH NG","thank"=>"TH AE NG K","thanks"=>"TH AE NG K S","please"=>"P L IY Z","stop"=>"S T AA P","start"=>"S T AA R T","ready"=>"R EH D IY","status"=>"S T EY T AX S","control"=>"K AX N T R OW L","answer"=>"AE N S ER","total"=>"T OW T AX L","result"=>"R IH Z AH L T",
            "native"=>"N EY T IH V","voice"=>"V OY S","audio"=>"AO D IY OW","speech"=>"S P IY CH","sound"=>"S AW N D","speaker"=>"S P IY K ER","microphone"=>"M AY K R AX F OW N","listening"=>"L IH S AX N IH NG","speaking"=>"S P IY K IH NG","permission"=>"P ER M IH SH AX N","granted"=>"G R AE N T IH D","denied"=>"D IH N AY D","muted"=>"M Y UW T IH D","cancelled"|"canceled"=>"K AE N S AX L D","stopped"=>"S T AA P T","interrupted"=>"IH N T AX R AH P T IH D","restart"=>"R IY S T AA R T",
            "time"=>"T AY M","what"=>"W AH T","how"=>"H AW","when"=>"W EH N","where"=>"W EH R","why"=>"W AY","open"=>"OW P AX N","close"=>"K L OW Z","new"=>"N UW","old"=>"OW L D","text"=>"T EH K S T","test"=>"T EH S T","english"=>"IH NG G L IH SH","french"=>"F R EH N CH","available"=>"AX V EY L AX B AX L","unavailable"=>"AH N AX V EY L AX B AX L","failed"=>"F EY L D","complete"=>"K AX M P L IY T",
            _=>return None,
        },
        Language::French=>match word {
            "zéro"=>"Z EY RF OW","un"=>"UN","deux"=>"D EU","trois"=>"T RF W AA","quatre"=>"K AA T RF","cinq"=>"S EN K","six"=>"S IY S","sept"=>"S EH T","huit"=>"YF IY T","neuf"=>"N OE F","dix"=>"D IY S","onze"=>"ON Z","douze"=>"D UW Z","treize"=>"T RF EH Z","quatorze"=>"K AA T AO RF Z","quinze"=>"K EN Z","seize"=>"S EH Z",
            "vingt"=>"V EN","trente"=>"T RF AN T","quarante"=>"K AA RF AN T","cinquante"=>"S EN K AN T","soixante"=>"S W AA S AN T","cent"=>"S AN","mille"=>"M IY L","million"=>"M IY L Y ON","milliard"=>"M IY L Y AA RF","billion"=>"B IY L Y ON","virgule"=>"V IY RF G YF L","moins"=>"M W EN","plus"=>"P L YF S","pour"=>"P UW RF","égale"=>"EY G AA L","barre"=>"B AA RF",
            "le"=>"L AX","la"=>"L AA","les"=>"L EY","l'"=>"L","une"=>"YF N","des"=>"D EY","du"=>"D YF","de"=>"D AX","à"=>"AA","au"=>"OW","aux"=>"OW","et"=>"EY","ou"=>"UW","est"=>"EH","sont"=>"S ON","en"=>"AN","dans"=>"D AN","sur"=>"S YF RF","avec"=>"AA V EH K","sans"=>"S AN","ce"=>"S AX","c'est"=>"S EH","ça"=>"S AA","il"=>"IY L","elle"=>"EH L","je"=>"ZH AX","tu"=>"T YF","vous"=>"V UW","nous"=>"N UW","mon"=>"M ON","votre"=>"V AO T RF",
            "oui"=>"W IY","non"=>"N ON","bonjour"=>"B ON ZH UW RF","bonsoir"=>"B ON S W AA RF","salut"=>"S AA L YF","merci"=>"M EH RF S IY","arrête"|"arrêter"=>"AA RF EH T","stop"=>"S T AO P","prêt"=>"P RF EH","prête"=>"P RF EH T","état"=>"EY T AA","contrôle"=>"K ON T RF OW L","réponse"=>"RF EY P ON S","total"=>"T AO T AA L","résultat"=>"RF EY Z YF L T AA",
            "natif"=>"N AA T IY F","native"=>"N AA T IY V","voix"=>"V W AA","audio"=>"OW D Y OW","parole"=>"P AA RF AO L","son"=>"S ON","microphone"=>"M IY K RF AO F AO N","micro"=>"M IY K RF OW","écoute"=>"EY K UW T","écouter"=>"EY K UW T EY","parle"=>"P AA RF L","permission"=>"P EH RF M IY S Y ON","autorisé"=>"OW T AO RF IY Z EY","refusé"=>"RF AX F YF Z EY","coupé"=>"K UW P EY","annulé"=>"AA N YF L EY","arrêté"=>"AA RF EH T EY","interrompu"=>"EN T EH RF ON P YF","redémarrer"=>"RF AX D EY M AA RF EY",
            "temps"=>"T AN","heure"=>"OE RF","quelle"=>"K EH L","comment"=>"K AO M AN","quand"=>"K AN","où"=>"UW","pourquoi"=>"P UW RF K W AA","ouvrir"=>"UW V RF IY RF","fermer"=>"F EH RF M EY","nouveau"=>"N UW V OW","texte"=>"T EH K S T","test"=>"T EH S T","anglais"=>"AN G L EH","français"=>"F RF AN S EH","disponible"=>"D IY S P AO N IY B L","indisponible"=>"EN D IY S P AO N IY B L","échec"=>"EY SH EH K","terminé"=>"T EH RF M IY N EY",
            _=>return None,
        },
    })
}

fn approximate(word:&str,language:Language)->Result<Vec<Phone>,String>{
    use Phone::*;
    if language==Language::German{return multilingual::german(word);}
    if language==Language::Japanese{return multilingual::japanese(word);}

    if word.chars().any(|c|!matches!(c,'a'..='z'|'à'|'â'|'ä'|'é'|'è'|'ê'|'ë'|'î'|'ï'|'ô'|'ö'|'ù'|'û'|'ü'|'ç'|'œ'|'æ'|'\'')){
        return Err(format!("E_UNSUPPORTED: pronunciation script for {word:?}"));
    }
    let mut out=Vec::new();let chars:Vec<char>=word.chars().collect();let mut i=0;
    while i<chars.len(){
        let rest:String=chars[i..].iter().collect();
        let rule=match language {
            Language::German|Language::Japanese=>return Err("E_INTERNAL: multilingual pronunciation dispatch".into()),
            Language::English=>[("tion",&[SH,AX,N][..]),("tch",&[CH][..]),("igh",&[AY][..]),("ch",&[CH][..]),("sh",&[SH][..]),("th",&[TH][..]),("ph",&[F][..]),("ng",&[NG][..]),("ee",&[IY][..]),("ea",&[IY][..]),("oo",&[UW][..]),("ai",&[EY][..]),("ay",&[EY][..]),("oy",&[OY][..]),("oi",&[OY][..]),("ou",&[AW][..]),("ow",&[OW][..]),("qu",&[K,W][..]),("ck",&[K][..])].into_iter().find(|(s,_)|rest.starts_with(s)),
            Language::French=>[("eau",&[OW][..]),("oin",&[W,EN][..]),("ch",&[SH][..]),("ph",&[F][..]),("gn",&[NY][..]),("ou",&[UW][..]),("oi",&[W,AA][..]),("au",&[OW][..]),("ai",&[EH][..]),("ei",&[EH][..]),("eu",&[EU][..]),("œu",&[OE][..]),("qu",&[K][..]),("an",&[AN][..]),("en",&[AN][..]),("on",&[ON][..]),("in",&[EN][..]),("un",&[UN][..])].into_iter().find(|(s,_)|rest.starts_with(s)),
        };
        if let Some((spelling,phones))=rule{out.extend_from_slice(phones);i+=spelling.chars().count();continue;}
        let c=chars[i];let next=chars.get(i+1).copied();
        if c=='\''{i+=1;continue;}
        if language==Language::French&&i+1==chars.len()&&matches!(c,'e'|'s'|'t'|'d'|'x'){i+=1;continue;}
        let phone=match c {
            'a'|'à'|'â'|'ä'|'æ'=>if language==Language::English{AE}else{AA},
            'e'=>if language==Language::English{EH}else{AX},'é'=>EY,'è'|'ê'|'ë'=>EH,
            'i'|'î'|'ï'=>if language==Language::English{IH}else{IY},'o'|'ô'|'ö'=>if language==Language::English{AA}else{OW},
            'u'|'ù'|'û'|'ü'=>if language==Language::English{AH}else{YF},'œ'=>OE,
            'b'=>B,'c'=>if next.is_some_and(|n|matches!(n,'e'|'i'|'y'|'é'|'è')){S}else{K},'ç'=>S,
            'd'=>D,'f'=>F,'g'=>if next.is_some_and(|n|matches!(n,'e'|'i'|'y')){if language==Language::French{ZH}else{JH}}else{G},
            'h'=>if language==Language::French{i+=1;continue}else{H},'j'=>if language==Language::French{ZH}else{JH},
            'k'=>K,'l'=>L,'m'=>M,'n'=>N,'p'=>P,'q'=>K,'r'=>if language==Language::French{RF}else{R},
            's'=>S,'t'=>T,'v'=>V,'w'=>W,'x'=>{out.push(K);S},'y'=>Y,'z'=>Z,
            _=>return Err("E_UNSUPPORTED: pronunciation grapheme".into()),
        };
        out.push(phone);i+=1;
    }
    if out.is_empty(){return Err(format!("E_PRONUNCIATION_UNACQUIRED: no sound for {word:?}"));}
    Ok(out)
}
