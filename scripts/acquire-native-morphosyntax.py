#!/usr/bin/env python3
"""Deterministic original UD fit morphology/construction projection.
No model fitting, outcome labels, example utterances, or heldout source data.
The exact original byte exclusion and provenance are independently checked.
"""
import argparse, collections, gzip, hashlib, json, pathlib

def sha(b): return hashlib.sha256(b).hexdigest()
def encoded(x): return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(",",":")).encode()
def parse_feats(s):
    # Preserve the source's full feature vocabulary (including future
    # grammatical dimensions), rather than a fixed predictive-tag subset.
    return {k:v for p in s.split("|") if "=" in p for k,v in [p.split("=",1)] if k and v}
def freeze(x): return tuple(sorted(x.items()))
def thaw(x): return dict(x)
def corpus_rows(data):
    for sent in data.decode("utf-8").split("\n\n"):
        rows={}
        for line in sent.splitlines():
            if line.startswith("#"): continue
            xs=line.split("\t")
            if len(xs)!=10 or not xs[0].isdigit() or not xs[6].isdigit(): continue
            i=int(xs[0]);rows[i]={"id":i,"surface":xs[1].lower(),"lemma":xs[2].lower(),"pos":xs[3],"features":parse_feats(xs[5]),"head":int(xs[6]),"relation":xs[7]}
        if rows and sum(r["head"]==0 for r in rows.values())==1 and all(r["head"]==0 or r["head"] in rows for r in rows.values()): yield rows

def project(data, language, manifest):
    lexical=collections.defaultdict(collections.Counter)
    frames=collections.Counter()
    complements=collections.defaultdict(collections.Counter)
    subjects=collections.Counter()
    sentence_count=token_count=0
    for rows in corpus_rows(data):
        sentence_count+=1;token_count+=len(rows)
        children=collections.defaultdict(list)
        for t in rows.values():
            children[t["head"]].append(t)
            lexical[t["surface"]][(t["lemma"],t["pos"],t["relation"],freeze(t["features"]))]+=1
            if t["pos"]=="PRON" and t["relation"]=="nsubj":
                f=t["features"]
                if f.get("Person") and f.get("Number"): subjects[(t["surface"],f["Person"],f["Number"],f.get("Gender","_"))]+=1
        # Only declarative source construction orders may generate an
        # asserted proposition. Interrogative force is not punctuation-only.
        if any(t["surface"] in {"?","？"} or "Int" in t["features"].get("PronType","").split(",") for t in rows.values()): continue
        for comp in rows.values():
            if comp["pos"] not in {"NOUN","ADJ"}: continue
            ch=children[comp["id"]]
            sub=[t for t in ch if t["relation"]=="nsubj"]
            cop=[t for t in ch if t["relation"]=="cop" and t["pos"]=="AUX"]
            if len(sub)!=1 or len(cop)!=1: continue
            sub,cop=sub[0],cop[0];cf=cop["features"];nf=comp["features"]
            if cf.get("VerbForm")!="Fin" or cf.get("Mood")!="Ind" or cf.get("Tense")!="Pres": continue
            person=cf.get("Person") or sub["features"].get("Person") or ("3" if sub["pos"] in {"NOUN","PROPN"} else "_")
            number=cf.get("Number") or sub["features"].get("Number") or "_"
            if person not in {"1","2","3"} or number not in {"Sing","Plur"}: continue
            det=[t for t in ch if t["relation"]=="det" and t["pos"]=="DET"]
            if comp["pos"]=="NOUN":
                if len(det)!=1 or det[0]["features"].get("Definite")!="Ind": continue
                det=det[0]
            else:
                if det: continue
                det=None
            # Only original independently covered simple clause construction;
            # other lexical modifiers are not carried into a new sentence.
            neg=[t for t in ch+children[cop["id"]] if t["features"].get("Polarity")=="Neg"]
            allowed={sub["id"],cop["id"],*(t["id"] for t in neg)}
            if det: allowed.add(det["id"])
            if any(t["id"] not in allowed and t["relation"] not in {"punct"} for t in ch): continue
            if any(t not in neg and t["relation"] not in {"punct"} for t in children[cop["id"]]): continue
            order=[(sub["id"],"subject"),(cop["id"],"copula"),(comp["id"],"complement")]
            if det: order.append((det["id"],"determiner"))
            order.extend((t["id"],"negative:"+t["surface"]) for t in neg)
            order=tuple(role for _,role in sorted(order))
            if len(set(order))!=len(order): continue
            kind="class" if comp["pos"]=="NOUN" else "property"
            # Retain exact observed source morphological features and
            # role order, not source sentence text or particular names.
            gender=nf.get("Gender","_");noun_number=nf.get("Number","_")
            frames[(kind,cop["lemma"],cop["surface"],person,number,gender,noun_number,det["surface"] if det else "",order)]+=1
            complements[(kind,comp["lemma"])][(comp["surface"],gender,noun_number,freeze(nf))]+=1
    lex={k:[{"lemma":a,"pos":b,"relation":c,"features":thaw(d),"observations":n} for (a,b,c,d),n in sorted(v.items())] for k,v in sorted(lexical.items())}
    frame_rows=[{"kind":kind,"copulaLemma":lemma,"copulaSurface":form,"subjectPerson":person,"subjectNumber":number,"complementGender":gender,"complementNumber":noun_number,"determiner":det,"roleOrder":list(order),"observations":n} for (kind,lemma,form,person,number,gender,noun_number,det,order),n in sorted(frames.items())]
    comp_rows={kind+":"+lemma:[{"surface":surface,"gender":gender,"number":number,"features":thaw(features),"observations":n} for (surface,gender,number,features),n in sorted(v.items())] for (kind,lemma),v in sorted(complements.items())}
    subject_rows=[{"surface":surface,"person":person,"number":number,"gender":gender,"observations":n} for (surface,person,number,gender),n in sorted(subjects.items())]
    return {"schema":"asterion.control.original-source-morphosyntax/1","language":language,"source":manifest,"retainedFitSha256":sha(data),"originalSentences":sentence_count,"originalTokens":token_count,"lexicalRoleProfiles":lex,"copularRoleFrames":frame_rows,"copularComplementForms":comp_rows,"subjectPronounForms":subject_rows,"sourceOnlyNoTraining":True,"worldFactsAsserted":False,"heldoutUsed":False}

def bundle(value, pack):
    lexical=value["lexicalRoleProfiles"]
    inverse=collections.defaultdict(collections.Counter)
    copula=collections.Counter()
    determiner=collections.Counter()
    sections=collections.defaultdict(dict)
    for surface,profiles in lexical.items():
        bucket=sha(surface.encode())[:2];sections["surface:"+bucket][surface]=profiles
        for r in profiles:
            f=r["features"];n=r["observations"]
            if r["pos"] in {"NOUN","ADJ"}:
                kind="class" if r["pos"]=="NOUN" else "property"
                inverse[kind+":"+r["lemma"]][(surface,freeze(f))]+=n
            if r["pos"]=="AUX" and r["relation"]=="cop" and f.get("VerbForm")=="Fin" and f.get("Tense")=="Pres" and f.get("Mood")=="Ind" and f.get("Person") and f.get("Number"):
                copula[(r["lemma"],surface,f["Person"],f["Number"])]+=n
            if r["pos"]=="DET" and r["relation"]=="det" and f.get("Definite")=="Ind":
                determiner[(surface,freeze(f))]+=n
    for lemma,profiles in inverse.items():
        bucket=sha(lemma.encode())[:2]
        sections["lemma:"+bucket][lemma]=[{"surface":surface,"features":thaw(f),"observations":n} for (surface,f),n in sorted(profiles.items())]
    grammar={"copularRoleFrames":value["copularRoleFrames"],"subjectPronounForms":value["subjectPronounForms"],"copulaForms":[{"lemma":lemma,"surface":surface,"person":person,"number":number,"observations":n} for (lemma,surface,person,number),n in sorted(copula.items())],"indefiniteDeterminers":[{"surface":surface,"features":thaw(f),"observations":n} for (surface,f),n in sorted(determiner.items())]}
    sections["construction"]=grammar
    data=bytearray();index={}
    for key,section in sorted(sections.items()):
        decoded=encoded(section);packed=gzip.compress(decoded,compresslevel=9,mtime=0)
        index[key]={"offset":len(data),"packedBytes":len(packed),"packedSha256":sha(packed),"decodedBytes":len(decoded),"decodedSha256":sha(decoded)}
        data.extend(packed)
    meta={"schema":"asterion.control.original-source-morphosyntax-bundle/1","language":pack["language"],"source":value["source"],"originalNativeSurfaceRevision":pack["surfaceRevision"],"originalStructureRevision":pack["revision"],"packedBytes":len(data),"packedSha256":sha(data),"sections":index,"actualSourceRoleProfileCount":sum(map(len,lexical.values())),"actualSourceLemmaMorphologyCount":len(inverse),"actualSourceCopularFrameCount":len(grammar["copularRoleFrames"]),"actualSourceCopulaMorphologyCount":len(grammar["copulaForms"]),"originalSentences":value["originalSentences"],"originalTokens":value["originalTokens"],"heldoutUsed":False,"sourceOnlyNoTraining":True}
    return bytes(data),meta

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--source",type=pathlib.Path,required=True)
    p.add_argument("--pack-manifest",type=pathlib.Path,required=True)
    p.add_argument("--output",type=pathlib.Path,required=True)
    p.add_argument("--output-manifest",type=pathlib.Path,required=True)
    a=p.parse_args()
    pack=json.loads(a.pack_manifest.read_text());m=pack["surfaceSourceManifest"];raw=a.source.read_bytes()
    if sha(raw)!=m["originalCompleteSha256"]: raise SystemExit("original complete fit source hash differs")
    start,end=m["originalDevelopmentExcludedByteRange"];excluded=raw[start:end]
    if sha(excluded)!=m["originalDevelopmentExcludedSha256"]: raise SystemExit("excluded development byte digest differs")
    data=raw[:start]+raw[end:]
    if sha(data)!=m["originalRetainedFitSha256"] or m["originalIndependentTestUsed"] is not False: raise SystemExit("retained source fit partition differs")
    value=project(data,pack["language"],m)
    packed,meta=bundle(value,pack)
    a.output.write_bytes(packed)
    a.output_manifest.write_bytes(encoded(meta)+b"\n")


if __name__=="__main__":main()
