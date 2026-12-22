//! Explicit unqualified German orthographic and Japanese kana pronunciation.
//! No unseen kanji reading, speaker identity, language detection or claim of
//! learned pronunciation. These targets deliberately reuse the native
//! source/filter inventory; unavailable phonetic distinctions remain approximate.
use super::Phone;

pub(super) fn german_integer(n:u64)->String{
    const SMALL:[&str;20]=["null","eins","zwei","drei","vier","fünf","sechs","sieben","acht","neun","zehn","elf","zwölf","dreizehn","vierzehn","fünfzehn","sechzehn","siebzehn","achtzehn","neunzehn"];
    if n<20{return SMALL[n as usize].into();}
    if n<100{
        let tens=["","","zwanzig","dreißig","vierzig","fünfzig","sechzig","siebzig","achtzig","neunzig"][(n/10)as usize];
        return if n%10==0{tens.into()}else{format!("{}und{tens}",if n%10==1{"ein"}else{SMALL[(n%10)as usize]})};
    }
    for(scale,singular,plural) in [(1_000_000_000_000,"billion","billionen"),(1_000_000_000,"milliarde","milliarden"),(1_000_000,"million","millionen"),(1000,"tausend","tausend"),(100,"hundert","hundert")]{
        if n>=scale{
            let count=n/scale;let remainder=n%scale;
            if scale>=1_000_000{
                let head=if count==1{format!("eine {singular}")}else{format!("{} {plural}",german_integer(count))};
                return if remainder==0{head}else{format!("{head} {}",german_integer(remainder))};
            }
            let head=if count==1{format!("ein{singular}")}else{format!("{}{singular}",german_integer(count))};
            return if remainder==0{head}else{format!("{head}{}",german_integer(remainder))};
        }
    }
    unreachable!()
}

pub(super) fn japanese_integer(mut n:u64)->String{
    if n==0{return "ぜろ".into();}
    const DIGITS:[&str;10]=["","いち","に","さん","よん","ご","ろく","なな","はち","きゅう"];
    fn small(n:u64)->String{
        let mut s=String::new();
        let k=(n/1000)as usize;
        if k>0{s.push_str(match k{1=>"せん",3=>"さんぜん",8=>"はっせん",_=>DIGITS[k]});if !matches!(k,1|3|8){s.push_str("せん");}}
        let h=((n/100)%10)as usize;
        if h>0{s.push_str(match h{1=>"ひゃく",3=>"さんびゃく",6=>"ろっぴゃく",8=>"はっぴゃく",_=>DIGITS[h]});if !matches!(h,1|3|6|8){s.push_str("ひゃく");}}
        let t=((n/10)%10)as usize;if t>0{if t>1{s.push_str(DIGITS[t]);}s.push_str("じゅう");}
        s.push_str(DIGITS[(n%10)as usize]);s
    }
    let mut out=String::new();
    for(scale,unit) in [(1_000_000_000_000,"ちょう"),(100_000_000,"おく"),(10_000,"まん"),(1,"")]{
        let count=n/scale;n%=scale;
        if count>0{out.push_str(&small(count));out.push_str(unit);}
    }
    out
}

pub(super) fn german(word:&str)->Result<Vec<Phone>,String>{
    use Phone::*;
    let chars:Vec<_>=word.chars().collect();let(mut i,mut out)=(0,Vec::new());
    while i<chars.len(){
        let rest:String=chars[i..].iter().collect();
        let rule=[("tsch",&[CH][..]),("sch",&[SH][..]),("dsch",&[JH][..]),("ch",&[H][..]),("pf",&[P,F][..]),("ph",&[F][..]),
            ("qu",&[K,V][..]),("ei",&[AY][..]),("ai",&[AY][..]),("ie",&[IY][..]),("eu",&[OY][..]),("äu",&[OY][..]),("au",&[AW][..]),
            ("ng",&[NG][..]),("ck",&[K][..]),("tz",&[T,S][..]),("ee",&[EY][..]),("oo",&[OW][..])].into_iter().find(|(s,_)|rest.starts_with(s));
        if let Some((spelling,phones))=rule{out.extend_from_slice(phones);i+=spelling.chars().count();continue;}
        if i==0&&(rest.starts_with("st")||rest.starts_with("sp")){out.push(SH);i+=1;continue;}
        let c=chars[i];let next=chars.get(i+1).copied();
        if c=='\''{i+=1;continue;}
        // German doubling is not two independently articulated consonants.
        if next==Some(c)&&matches!(c,'b'|'d'|'f'|'g'|'k'|'l'|'m'|'n'|'p'|'r'|'s'|'t'){i+=1;}
        let final_consonant=i+1==chars.len();
        let p=match c{
            'a'=>AA,'ä'=>EH,'e'=>if final_consonant{AX}else{EH},'i'=>IY,'o'=>OW,'ö'=>EU,'u'=>UW,'ü'|'y'=>YF,
            'b'=>if final_consonant{P}else{B},'d'=>if final_consonant{T}else{D},'g'=>if final_consonant{K}else{G},
            'c'|'k'=>K,'f'|'v'=>F,'h'=>if i>0&&matches!(chars[i-1],'a'|'e'|'i'|'o'|'u'|'ä'|'ö'|'ü'){i+=1;continue;}else{H},
            'j'=>Y,'l'=>L,'m'=>M,'n'=>N,'p'=>P,'r'=>RF,'s'=>if next.is_some_and(|x|matches!(x,'a'|'e'|'i'|'o'|'u'|'ä'|'ö'|'ü')){Z}else{S},
            'ß'=>S,'t'=>T,'w'=>V,'x'=>{out.push(K);S},'z'=>{out.push(T);S},
            _=>return Err(format!("E_UNSUPPORTED: German pronunciation grapheme {c:?}")),
        };out.push(p);i+=1;
    }
    if out.is_empty(){return Err("E_PRONUNCIATION_UNACQUIRED: empty German phone sequence".into());}Ok(out)
}
fn kana(c:char)->char{if ('ァ'..='ヶ').contains(&c){char::from_u32(c as u32-0x60).unwrap_or(c)}else{c}}
fn mora(c:char)->Option<Vec<Phone>>{
    use Phone::*;
    let (onset,vowel)=match c{
        'あ'| 'ぁ'=>(vec![],AA),'い'|'ぃ'=>(vec![],IY),'う'|'ぅ'=>(vec![],UW),'え'|'ぇ'=>(vec![],EH),'お'|'ぉ'=>(vec![],AO),
        'か'=>(vec![K],AA),'き'=>(vec![K],IY),'く'=>(vec![K],UW),'け'=>(vec![K],EH),'こ'=>(vec![K],AO),
        'が'=>(vec![G],AA),'ぎ'=>(vec![G],IY),'ぐ'=>(vec![G],UW),'げ'=>(vec![G],EH),'ご'=>(vec![G],AO),
        'さ'=>(vec![S],AA),'し'=>(vec![SH],IY),'す'=>(vec![S],UW),'せ'=>(vec![S],EH),'そ'=>(vec![S],AO),
        'ざ'=>(vec![Z],AA),'じ'|'ぢ'=>(vec![JH],IY),'ず'|'づ'=>(vec![Z],UW),'ぜ'=>(vec![Z],EH),'ぞ'=>(vec![Z],AO),
        'た'=>(vec![T],AA),'ち'=>(vec![CH],IY),'つ'=>(vec![T,S],UW),'て'=>(vec![T],EH),'と'=>(vec![T],AO),
        'だ'=>(vec![D],AA),'で'=>(vec![D],EH),'ど'=>(vec![D],AO),
        'な'=>(vec![N],AA),'に'=>(vec![NY],IY),'ぬ'=>(vec![N],UW),'ね'=>(vec![N],EH),'の'=>(vec![N],AO),
        'は'=>(vec![H],AA),'ひ'=>(vec![H],IY),'ふ'=>(vec![F],UW),'へ'=>(vec![H],EH),'ほ'=>(vec![H],AO),
        'ば'=>(vec![B],AA),'び'=>(vec![B],IY),'ぶ'=>(vec![B],UW),'べ'=>(vec![B],EH),'ぼ'=>(vec![B],AO),
        'ぱ'=>(vec![P],AA),'ぴ'=>(vec![P],IY),'ぷ'=>(vec![P],UW),'ぺ'=>(vec![P],EH),'ぽ'=>(vec![P],AO),
        'ま'=>(vec![M],AA),'み'=>(vec![M],IY),'む'=>(vec![M],UW),'め'=>(vec![M],EH),'も'=>(vec![M],AO),
        'や'=>(vec![Y],AA),'ゆ'=>(vec![Y],UW),'よ'=>(vec![Y],AO),
        'ら'=>(vec![R],AA),'り'=>(vec![R],IY),'る'=>(vec![R],UW),'れ'=>(vec![R],EH),'ろ'=>(vec![R],AO),
        'わ'=>(vec![W],AA),'を'=>(vec![],AO),'ゔ'=>(vec![V],UW),'ん'=>return Some(vec![N]),
        _=>return None,
    };
    let mut result=onset;result.push(vowel);Some(result)
}
pub(super) fn japanese(word:&str)->Result<Vec<Phone>,String>{
    use Phone::*;
    let chars:Vec<_>=word.chars().map(kana).collect();let(mut i,mut result)=(0,Vec::new());let mut geminate=false;
    while i<chars.len(){
        let c=chars[i];
        if c=='っ'{if geminate{return Err("E_UNSUPPORTED: repeated kana gemination".into());}geminate=true;i+=1;continue;}
        if c=='ー'{
            if geminate{return Err("E_UNSUPPORTED: kana gemination before vowel length".into());}
            let prior=result.last().copied().filter(|p:&Phone|p.vowel()).ok_or("E_UNSUPPORTED: kana length mark without preceding vowel")?;
            result.push(prior);i+=1;continue;
        }
        let mut phones=mora(c).ok_or_else(||format!("E_PRONUNCIATION_UNACQUIRED: kana reading required for {c:?}; kanji and unacquired scripts are not guessed"))?;
        if let Some(&next)=chars.get(i+1){
            if matches!(next,'ゃ'|'ゅ'|'ょ')&&matches!(c,'き'|'ぎ'|'し'|'じ'|'ぢ'|'ち'|'に'|'ひ'|'び'|'ぴ'|'み'|'り'){
                phones.pop();
                if !matches!(phones.last(),Some(SH|CH|JH|NY)){phones.push(Y);}
                phones.push(match next{'ゃ'=>AA,'ゅ'=>UW,_=>AO});i+=1;
            }else if matches!(next,'ぁ'|'ぃ'|'ぅ'|'ぇ'|'ぉ')&&matches!(c,'ふ'|'ゔ'|'て'|'で'|'つ'|'し'|'じ'|'う'|'と'|'ど'){
                phones.pop();if c=='う'{phones.push(W);}
                phones.push(match next{'ぁ'=>AA,'ぃ'=>IY,'ぅ'=>UW,'ぇ'=>EH,_=>AO});i+=1;
            }
        }
        if geminate{
            let first=phones.first().copied().ok_or("E_UNSUPPORTED: kana gemination without onset")?;
            if first.vowel()||matches!(first,N|M|Y|W){return Err("E_UNSUPPORTED: kana gemination requires supported consonant".into());}
            result.push(first);geminate=false;
        }
        result.extend(phones);i+=1;
    }
    if geminate||result.is_empty(){return Err("E_PRONUNCIATION_UNACQUIRED: incomplete kana pronunciation".into());}Ok(result)
}
