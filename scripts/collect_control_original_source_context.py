#!/usr/bin/env python3
"""Actual original-source declarations and adjacent source-authored descriptions.
No source execution, external model or manufactured retrieval labels."""
import argparse,hashlib,json,pathlib,re,subprocess
p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
def sha(raw):return hashlib.sha256(raw).hexdigest()
def body_without_comments(text):
 # Java source code with comments removed; quoted literals remain lexical
 # source evidence, never neighboring documentation or assessment labels.
 out=[];at=0;quote=None
 while at<len(text):
  c=text[at]
  if quote:
   out.append(c);at+=1
   if c=="\\" and at<len(text):out.append(text[at]);at+=1;continue
   if c==quote:quote=None
   continue
  if c in ("'",'"'):quote=c;out.append(c);at+=1;continue
  if text.startswith("//",at):
   end=text.find("\n",at+2);at=len(text)if end<0 else end;out.append(" ");continue
  if text.startswith("/*",at):
   end=text.find("*/",at+2);at=len(text)if end<0 else end+2;out.append(" ");continue
  out.append(c);at+=1
 return "".join(out)
def adjacent_doc(raw,start):
 prefix=raw[:start]
 # Source byte-exact documentation block before a declaration; never
 # attach a preceding method's internal comment across braces or semicolon.
 end=prefix.rfind(b"*/")
 if end>=0:
  begin=prefix.rfind(b"/**",0,end)
  if begin>=0:
   gap=prefix[end+2:]
   cr=raw[begin:end+2]
   if len(gap)<512 and not any(x in gap for x in (b"{",b"}",b";",b"//",b"/*")) and b"*/"not in cr[:-2]:
    text=cr[3:-2].decode("utf-8").replace("\r","")
    text=" ".join(line.strip().lstrip("*").strip()for line in text.splitlines())
    text=" ".join(text.split())
    if len(re.findall(r"\b\w+\b",text))>=5:return {"text":text,"startByte":begin,"endByte":end+2,"commentSha256":sha(cr),"commentKind":"adjacent-original-javadoc"}
 return None
paths=[x for x in subprocess.check_output(["git","ls-tree","-r","--name-only",a.revision,"android/app/src/main/java","shared/asterion-files/native/android/src","android/app/src/nativeFiles/java"],text=True).splitlines()if x.endswith(".java")]
docs=[];catalog=[];total=0;eligible=0;failures=[];man=[]
with subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
 for i,path in enumerate(paths):
  raw=subprocess.check_output(["git","show",f"{a.revision}:{path}"]);man.append({"path":path,"sha256":sha(raw)})
  q={"operation":"reasoning.analyze_source","files":[{"path":path,"source":raw.decode(),"language":"java","revision":a.revision}],"memory_bytes":256<<20}
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline())
  if not r["ok"]:failures.append({"path":path,"error":r["error"]});continue
  f=r["result"]["files"][0];assert f["source_sha256"]==sha(raw)
  for s in f["symbols"]:
   if s["kind"]!="function"or not s.get("has_body"):continue
   total+=1;typed=isinstance(s.get("javaValueSignature"),dict);eligible+=typed
   catalog.append({"id":s["id"],"path":path,"name":s["name"],"owner":s.get("javaOwner"),"sourceGroup":sha(path.encode()),"sourceSha256":sha(raw),"eligibleTypedValue":typed,"bodyCode":body_without_comments(raw[s["byte_start"]:s["byte_end"]].decode("utf-8"))})
   doc=adjacent_doc(raw,s["byte_start"])
   if doc:
    text=doc["text"];group=sha(path.encode())
    docs.append({"path":path,"sourceSha256":sha(raw),"symbol":s["name"],"symbolId":s["id"],"owner":s.get("javaOwner"),"signature":s.get("javaValueSignature"),"typedValueProfile":typed,"sourceGroup":group,"sourceSpan":[s["byte_start"],s["byte_end"]],"description":doc})
  if (i+1)%40==0:print(json.dumps({"originalFiles":i+1,"declarations":total,"adjacentDescriptions":len(docs)}),flush=True)
 proc.stdin.close()
for row in catalog:row["bodyCodeSha256"]=sha(row["bodyCode"].encode())
report={"schema":"asterion.control.original-source-description-evidence/1","originalRevision":a.revision,"originalFiles":len(paths),"originalManifest":man,"actualNativeSourceAnalysis":True,"functions":total,"typedDeclarations":eligible,"descriptionPairs":docs,"declarationCatalog":catalog,"unresolvedOriginalUnits":failures,"externalModel":False,"bodyContextCommentFree":True,"heldDomain":"original shared dependency production Java source, read-only"}
a.out.write_text(json.dumps(report,indent=2)+"\n")
print(json.dumps({"originalFiles":len(paths),"functions":total,"typedDeclarations":eligible,"descriptionPairs":len(docs),"distinctFilesWithDescription":len(set(x["path"]for x in docs)),"unresolvedUnits":len(failures)}),flush=True)
