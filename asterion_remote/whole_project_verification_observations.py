"""Read-only, opt-in retention of actual previously approved whole-project
compiler/acceptance worker receipts. No compiler, source write or launch can
occur through this observation surface."""
from __future__ import annotations
from hashlib import sha256
import json, os, re, sqlite3
from pathlib import Path
from urllib.parse import quote

_SHA=re.compile(r"[a-f0-9]{64}")
MAX_PAIRED_RECEIPT_BYTES=150000
def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode("utf-8")
def path():return Path(os.environ.get("ASTERION_WHOLE_PROJECT_OBSERVATIONS_PATH",str(Path(os.getenv("LOCALAPPDATA",str(Path.home())))/"AsterionControl"/"observations"/"whole-project-compiler.sqlite3"))).expanduser().resolve()
def enabled():return os.getenv("ASTERION_RETAIN_WHOLE_PROJECT_OBSERVATIONS")=="1"
def source_manifest_sha(manifest):return sha256(canonical(manifest)).hexdigest()
def record_if_enabled(*,receipt,excluded):
    if not enabled():return False
    target=path()
    if any(target==Path(root).resolve() or Path(root).resolve() in target.parents for root in excluded):raise ValueError("whole-project observation store must remain outside source and isolated roots")
    body=receipt.get("body");raw=receipt.get("receiptJson")
    if isinstance(raw,str) and len(raw.encode("utf-8"))>MAX_PAIRED_RECEIPT_BYTES:return False
    if not isinstance(body,dict) or not isinstance(raw,str) or json.loads(raw)!=body or sha256(raw.encode("utf-8")).hexdigest()!=receipt.get("receiptSha256"):
        raise ValueError("actual whole-project receipt identity unexpected")
    if body.get("schema")!="asterion.control.isolated-project-verification-observation/1" or body.get("runnerKind")!="isolated_container" or not _SHA.fullmatch(body.get("approvedPlanSha256","")) or any(body.get(k) is not False for k in ("newBuildAuthorized","originalRepositoryModified","publicationAuthorized","externalEffectsAuthorized")):
        raise ValueError("not a previous isolated owner-authorized observation")
    manifest=body.get("sourceManifest")
    if not isinstance(manifest,dict) or not 1<=len(manifest)<=256 or any(not isinstance(k,str) or not isinstance(v,str) or not _SHA.fullmatch(v) for k,v in manifest.items()):
        raise ValueError("actual whole-project source manifest missing")
    manifest_pin=source_manifest_sha(manifest);target.parent.mkdir(parents=True,exist_ok=True)
    with sqlite3.connect(target) as db:
        db.execute("CREATE TABLE IF NOT EXISTS observation(plan_sha TEXT NOT NULL,manifest_sha TEXT NOT NULL,receipt_sha TEXT PRIMARY KEY,body TEXT NOT NULL)")
        db.execute("INSERT OR IGNORE INTO observation VALUES(?,?,?,?)",(body["approvedPlanSha256"],manifest_pin,receipt["receiptSha256"],raw))
    return True
def _read(plan,manifest,receipt_sha=None):
    if not enabled():return []
    if not _SHA.fullmatch(plan) or not _SHA.fullmatch(manifest) or receipt_sha is not None and not _SHA.fullmatch(receipt_sha):raise ValueError("exact original compiler plan/source/receipt pins required")
    target=path()
    if not target.is_file():return []
    db=sqlite3.connect("file:"+quote(str(target))+"?mode=ro",uri=True)
    try:
        db.execute("PRAGMA query_only=ON")
        tail=" AND receipt_sha=?" if receipt_sha is not None else ""
        args=(plan,manifest,*(() if receipt_sha is None else (receipt_sha,)))
        rows=db.execute("SELECT receipt_sha,body FROM observation WHERE plan_sha=? AND manifest_sha=?"+tail+" ORDER BY receipt_sha LIMIT 33",args).fetchall()
        if len(rows)>32:raise ValueError("too many prior exact compiler observations")
        out=[]
        for pin,raw in rows:
            if len(raw.encode("utf-8"))>MAX_PAIRED_RECEIPT_BYTES or sha256(raw.encode("utf-8")).hexdigest()!=pin:raise ValueError("retained actual compiler receipt changed")
            body=json.loads(raw)
            if body.get("approvedPlanSha256")!=plan or source_manifest_sha(body.get("sourceManifest"))!=manifest or body.get("newBuildAuthorized") is not False:raise ValueError("retained source-bound compiler scope changed")
            out.append((pin,raw,body))
        return out
    finally:db.close()
def choices(**p):
    return {"schema":"asterion.control.previous-whole-project-compiler-choices/1","choices":[{"receiptSha256":pin,"compilerExitCode":body["exitCode"],"independentAcceptanceExitCode":body["independentAcceptanceExitCode"],"workerProfileKind":body["workerProfileKind"]}for pin,_,body in _read(**p)],"newBuildAuthorized":False}
def observe(**p):
    rows=_read(**p)
    if len(rows)!=1:raise KeyError("No matching actual prior compiler receipt")
    pin,raw,body=rows[0];return {"schema":"asterion.control.previous-whole-project-compiler-selection/1","receiptSha256":pin,"receiptJson":raw,"newBuildAuthorized":False}
