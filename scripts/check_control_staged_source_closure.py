#!/usr/bin/env python3
"""Fast closure preflight for a staged native source tranche.

Check new Rust module declarations and literal embedded-source references against
the Git index, not the live working tree: an untracked worker file is not a
deliverable. Type and behavioral qualification remain separate.
"""
import json,posixpath,re,subprocess
from pathlib import Path

def git(*args):
    return subprocess.check_output(["git",*args])
MODULE=re.compile(r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+([A-Za-z_][A-Za-z_0-9]*)[ \t]*;")
INCLUDE=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"\n]+)"\s*\)')
PATH=re.compile(r'#\s*\[\s*path\s*=\s*"([^"\n]+)"\s*\]\s*$',re.S)
RAW=re.compile(r'(?:br|r)(#*)"')
def mask_literals(source):
    # Keep byte/string indices and newlines stable. Generated package templates
    # are often Rust raw strings containing legitimate "mod ..." lines that are
    # *not* imports in Control's native source closure.
    out=list(source);n=len(source);i=0
    def blank(a,b):
        for j in range(a,b):
            if out[j]!="\n":out[j]=" "
    while i<n:
        if source.startswith("//",i):
            end=source.find("\n",i+2);end=n if end<0 else end;blank(i,end);i=end;continue
        if source.startswith("/*",i):
            j=i+2;depth=1
            while j<n and depth:
                if source.startswith("/*",j):depth+=1;j+=2
                elif source.startswith("*/",j):depth-=1;j+=2
                else:j+=1
            blank(i,j);i=j;continue
        raw=RAW.match(source,i) if (i==0 or not(source[i-1].isalnum() or source[i-1]=="_")) and source[i] in "br" else None
        if raw:
            j=source.find('"'+raw.group(1),raw.end())
            end=n if j<0 else j+1+len(raw.group(1));blank(i,end);i=end;continue
        if source[i]=='"':
            j=i+1
            while j<n:
                if source[j]=='\\':j+=2;continue
                if source[j]=='"':j+=1;break
                j+=1
            blank(i,min(j,n));i=min(j,n);continue
        if source[i]=="'":
            char=re.match(r"'(?:\\.|[^'\\\n])'",source[i:])
            if char:blank(i,i+char.end());i+=char.end();continue
        i+=1
    return "".join(out)
def norm(parent,path):return posixpath.normpath(posixpath.join(parent,path))
def main():
    tracked=set(git("ls-files","--cached","-z").decode().split("\0"))
    changed=[p for p in git("diff","--cached","--name-only","--diff-filter=AM","-z").decode().split("\0") if p.endswith(".rs") and p.startswith("native/")]
    missing=[]
    for p in changed:
        source=git("show",":"+p).decode()
        parent=posixpath.dirname(p);stem=posixpath.basename(p)[:-3]
        module_dir=parent if stem in ("mod","lib","main") else norm(parent,stem)
        code=mask_literals(source)
        for match in MODULE.finditer(code):
            name=match.group(1)
            prefix=source[max(0,match.start()-350):match.start()]
            override=PATH.search(prefix)
            candidates=[norm(parent,override.group(1))] if override else [
                norm(module_dir,name+".rs"),norm(module_dir,name+"/mod.rs"),
                norm(parent,name+".rs"),norm(parent,name+"/mod.rs")]
            if not any(path in tracked for path in candidates):
                missing.append({"source":p,"kind":"module","name":name,"indexCandidates":candidates,
                                "workingTreeCandidates":[x for x in candidates if Path(x).is_file()]})
        for match in INCLUDE.finditer(source):
            if not code.startswith("include",match.start()):continue
            path=norm(parent,match.group(1))
            if path not in tracked:
                missing.append({"source":p,"kind":"literal-include","name":match.group(1),"indexCandidates":[path],
                                "workingTreeCandidates":[path] if Path(path).is_file() else []})
    print(json.dumps({"schema":"asterion.control.staged-source-closure/1","changedNativeFiles":len(changed),"missingReferences":missing,
                      "sourceClosurePreflightPassed":not missing,"typecheckEstablished":False,"behaviorQualified":False},indent=2))
    if missing:raise SystemExit(1)
if __name__=="__main__":main()
