"""Private exact prior self-upgrade verification receipts. This read surface
never accepts a candidate, runs a compiler, or starts an upgrade."""
from hashlib import sha256
from pathlib import Path
from urllib.parse import quote
import json
import os
import sqlite3


def canonical(v):
    return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False).encode('utf-8')


def _enabled():
    return os.getenv('ASTERION_RETAIN_SELF_UPGRADE_OBSERVATIONS')=='1'


def _path():
    return Path(os.environ.get('ASTERION_SELF_UPGRADE_OBSERVATIONS_PATH',str(Path(os.getenv('LOCALAPPDATA',str(Path.home())))/'AsterionControl'/'observations'/'self-upgrades.sqlite3'))).expanduser().resolve()


def record_if_enabled(receipt,excluded):
    if not _enabled():return False
    p=_path()
    if any(p==Path(x).resolve() or Path(x).resolve() in p.parents for x in excluded):
        raise ValueError('self upgrade receipt storage must be outside source worktrees')
    raw=canonical(receipt['body']);digest=sha256(raw).hexdigest();body=receipt['body']
    if len(raw)>256*1024 or digest!=receipt['receiptSha256'] or body['schema']!='asterion.control.actual-isolated-self-upgrade-verification/1' or body['originalRepositoryModified'] is not False or body['productionKernelActivated'] is not False:
        raise ValueError('invalid exact isolated self upgrade receipt')
    p.parent.mkdir(parents=True,exist_ok=True)
    with sqlite3.connect(p) as db:
        db.execute('CREATE TABLE IF NOT EXISTS self_upgrade_observation (transport TEXT NOT NULL, built_source TEXT NOT NULL, receipt_sha TEXT PRIMARY KEY, body BLOB NOT NULL)')
        db.execute('INSERT OR IGNORE INTO self_upgrade_observation VALUES(?,?,?,?)',(body['approvedTransportSha256'],body['actualBuiltSourceIdentity'],digest,raw))
    return True


def _read(transport,built_source,receipt_sha=None):
    if not _enabled() or not _path().is_file():return []
    db=sqlite3.connect('file:'+quote(str(_path()))+'?mode=ro',uri=True)
    try:
        db.execute('PRAGMA query_only=ON')
        suffix=' AND receipt_sha=?' if receipt_sha is not None else ''
        rows=db.execute('SELECT receipt_sha,body FROM self_upgrade_observation WHERE transport=? AND built_source=?'+suffix+' ORDER BY receipt_sha LIMIT 33',(transport,built_source,*(() if receipt_sha is None else (receipt_sha,)))).fetchall()
        if len(rows)>32:raise ValueError('too many exact prior self upgrade receipts')
        out=[]
        for h,raw in rows:
            if len(raw)>256*1024 or sha256(raw).hexdigest()!=h:raise ValueError('self upgrade receipt bytes changed')
            v=json.loads(raw)
            if (v['approvedTransportSha256'],v['actualBuiltSourceIdentity'])!=(transport,built_source):raise ValueError('self upgrade receipt scope changed')
            out.append((h,v,raw.decode('utf-8')))
        return out
    finally:db.close()


def choices(**p):
    return {'schema':'asterion.control.self-upgrade-observation-choices/1','choices':[{'receiptSha256':h,'allCandidateConfiguredGatesPassed':v['allCandidateConfiguredGatesPassed'],'sameProfileOutcomeImprovementObserved':v['sameProfileOutcomeImprovementObserved'],'independentWholeSuiteImprovementQualified':v.get('independentWholeSuiteImprovementQualified',False)} for h,v,_ in _read(**p)],'newBuildAuthorized':False}


def observe(**p):
    rows=_read(**p)
    if len(rows)!=1:raise KeyError('No matching exact self upgrade receipt')
    h,v,raw=rows[0];return {'schema':'asterion.control.selected-self-upgrade-observation/1','receiptSha256':h,'exactObservationJson':raw,'observation':v,'newBuildAuthorized':False}
