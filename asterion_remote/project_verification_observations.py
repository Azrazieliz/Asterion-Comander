"""Private projection of *previously authorized* native product builds. No
compiler, runner, repository checkout, subprocess, network or source content
exists at this read surface. Retention is disabled until explicitly enabled."""
from hashlib import sha256
import json,os,sqlite3
from pathlib import Path
from urllib.parse import quote

def canonical(x):return json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode()
def _path():return Path(os.environ.get('ASTERION_PROJECT_BUILD_OBSERVATIONS_PATH',str(Path(os.getenv('LOCALAPPDATA',str(Path.home())))/'AsterionControl'/'observations'/'prior-gradle.sqlite3'))).expanduser().resolve()
def record_if_enabled(*,plan,receipt,generated,original,excluded):
    if os.getenv('ASTERION_RETAIN_PROJECT_BUILD_OBSERVATIONS')!='1':return False
    path=_path()
    if any(path==Path(root).resolve() or Path(root).resolve() in path.parents for root in excluded):raise ValueError("observation store must be outside original and isolated working trees")
    if len(generated)+len(original)>4096:raise ValueError("bounded source pin set required")
    core={'schema':'asterion.control.previously-authorized-build-observation/1','repository':plan['reviewedRepositoryId'],'revision':receipt['baseline_commit'],'snapshot':receipt['approved_snapshot_digest'],'plan':receipt['approved_plan_sha256'],'originalSourcePins':dict(sorted(original.items())),'generatedSourcePins':dict(sorted(generated.items())),'tree':receipt['tree_sha'],'isolatedReceiptSha256':receipt['receipt_sha256'],'runnerKind':receipt['runner_kind'],'profile':receipt['verification_profile'],'exitCode':receipt['exit_code'],'compiledCandidateVerified':receipt['compiled_candidate_verified'],'originalRepositoryModified':False,'installationAuthorized':False,'publicationAuthorized':False,'newBuildAuthorized':False}
    buf=canonical(core)
    if len(buf)>160000:raise ValueError("private observed metadata too large")
    pin=sha256(buf).hexdigest();path.parent.mkdir(parents=True,exist_ok=True)
    with sqlite3.connect(path) as db:
        db.execute('CREATE TABLE IF NOT EXISTS build_observation (repository TEXT NOT NULL,revision TEXT NOT NULL,snapshot TEXT NOT NULL,plan TEXT NOT NULL,receipt_sha TEXT PRIMARY KEY,body BLOB NOT NULL)')
        db.execute('INSERT OR IGNORE INTO build_observation VALUES(?,?,?,?,?,?)',(core['repository'],core['revision'],core['snapshot'],core['plan'],pin,buf))
    return True
def _read(repository,revision,snapshot,plan,receipt_sha=None):
    if os.getenv('ASTERION_RETAIN_PROJECT_BUILD_OBSERVATIONS')!='1':return []
    p=_path()
    if not p.is_file():return []
    db=sqlite3.connect('file:'+quote(str(p))+'?mode=ro',uri=True)
    try:
        db.execute('PRAGMA query_only=ON')
        tail=' AND receipt_sha=?' if receipt_sha is not None else ''
        params=(repository,revision,snapshot,plan,*(() if receipt_sha is None else (receipt_sha,)))
        rows=db.execute('SELECT receipt_sha,body FROM build_observation WHERE repository=? AND revision=? AND snapshot=? AND plan=?'+tail+' ORDER BY receipt_sha LIMIT 33',params).fetchall()
        if len(rows)>32:raise ValueError("too many prior matching receipts")
        out=[]
        for sha,body in rows:
            if len(body)>160000 or sha256(body).hexdigest()!=sha:raise ValueError("unavailable exact prior observation")
            v=json.loads(body)
            if (v['repository'],v['revision'],v['snapshot'],v['plan'])!=(repository,revision,snapshot,plan):raise ValueError("prior source identities changed")
            out.append((sha,v))
        return out
    finally:db.close()
def choices(**p):return {'schema':'asterion.control.observed-build-choices/1','choices':[{'receiptSha256':h,'compiledCandidateVerified':v['compiledCandidateVerified'],'exitCode':v['exitCode']} for h,v in _read(**p)],'newBuildAuthorized':False}
def observe(**p):
    rows=_read(**p)
    if len(rows)!=1:raise KeyError('No matching prior project build')
    h,v=rows[0];return {'schema':'asterion.control.observed-build-selection/1','receiptSha256':h,'exactObservationJson':canonical(v).decode(),'observation':v,'newBuildAuthorized':False}
