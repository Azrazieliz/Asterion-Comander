"""Generated application's generic durable typed workspace protocol.
Persistent record identities are supplied by original native feature contracts.
Only explicit revisioned edits invoke the exact generated pure source program.
"""
import hashlib
import json
import re
import sqlite3
from pathlib import Path
from source_program import solve

CONTRACT=json.loads(Path(__file__).with_name('workspace-contract.json').read_text(encoding='utf-8'))
LIMIT=2*1024*1024
IDENTITY=re.compile(r'^[A-Za-z0-9_-]{8,100}$')
def canonical(value):
    return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)
class Conflict(ValueError):
    pass
class Workspace:
    def __init__(self,path,check,service_contract):
        self.path=str(path);self.check=check
        if service_contract['programDigest']!=CONTRACT['programDigest']:
            raise ValueError('workspace contract is bound to another source program')
        self.shape=service_contract['inputShape'];self.collections=CONTRACT['collections'];self.incremental=None
        if 'incrementalPlanDigest' in CONTRACT:
            source=Path(__file__).with_name('incremental-plan.json')
            if hashlib.sha256(source.read_bytes()).hexdigest()!=CONTRACT['incrementalPlanSha256']:raise ValueError('exact incremental plan bytes changed')
            from incremental_runtime import PLAN,evaluate
            if PLAN['planDigest']!=CONTRACT['incrementalPlanDigest']or PLAN['fusedProgramDigest']!=CONTRACT['programDigest']:raise ValueError('incremental plan belongs to another original program')
            self.incremental=evaluate
        with self.db() as db:
            db.execute("CREATE TABLE IF NOT EXISTS product_workspace (singleton INTEGER PRIMARY KEY CHECK(singleton=1), contract TEXT NOT NULL, revision INTEGER NOT NULL, input TEXT NOT NULL, result TEXT NOT NULL, cache TEXT NOT NULL DEFAULT '{}', execution TEXT NOT NULL DEFAULT '[]')")
            columns={r['name']for r in db.execute('PRAGMA table_info(product_workspace)')}
            if 'cache'not in columns:db.execute("ALTER TABLE product_workspace ADD COLUMN cache TEXT NOT NULL DEFAULT '{}'")
            if 'execution'not in columns:db.execute("ALTER TABLE product_workspace ADD COLUMN execution TEXT NOT NULL DEFAULT '[]'")
            db.execute('CREATE TABLE IF NOT EXISTS product_workspace_edits (id TEXT PRIMARY KEY, digest TEXT NOT NULL, receipt TEXT NOT NULL)')
            db.execute('BEGIN IMMEDIATE')
            original=db.execute('SELECT contract FROM product_workspace WHERE singleton=1').fetchone()
            if original is None:
                if db.execute('SELECT COUNT(*) FROM product_workspace_edits').fetchone()[0]:raise ValueError('workspace receipts have no source-bound state')
                initial=CONTRACT['emptyOriginalInput'];self.check(initial,self.shape)
                result,cache,execution=self.evaluation(initial,{})
                db.execute('INSERT INTO product_workspace(singleton,contract,revision,input,result,cache,execution) VALUES (1,?,?,?,?,?,?)',(CONTRACT['workspaceSchemaDigest'],0,canonical(initial),canonical(result),canonical(cache),canonical(execution)))
            elif original['contract']!=CONTRACT['workspaceSchemaDigest']:
                raise ValueError('workspace database belongs to a different source contract')
    def db(self):
        db=sqlite3.connect(self.path,timeout=15);db.row_factory=sqlite3.Row;return db
    def evaluation(self,data,prior_cache):
        encoded=canonical(data)
        if len(encoded.encode('utf-8'))>LIMIT:raise ValueError('workspace input exceeds service limit')
        if self.incremental is None:
            result=solve(data);cache={};execution=[{'component':'fused','executed':True}]
        else:result,cache,execution=self.incremental(data,prior_cache)
        if len(canonical(result).encode('utf-8'))>LIMIT:raise ValueError('workspace result exceeds service limit')
        return result,cache,execution
    def state(self):
        with self.db() as db:
            row=db.execute('SELECT revision,input,result,execution FROM product_workspace WHERE singleton=1').fetchone()
            return {'programDigest':CONTRACT['programDigest'],'workspaceSchemaDigest':CONTRACT['workspaceSchemaDigest'],'revision':row['revision'],'input':json.loads(row['input']),'result':json.loads(row['result']),'execution':json.loads(row['execution'])}
    def verify(self):
        state=self.state();expected=solve(state['input'])
        return {'programDigest':CONTRACT['programDigest'],'workspaceSchemaDigest':CONTRACT['workspaceSchemaDigest'],'revision':state['revision'],'fusedMatchesStoredResult':canonical(expected)==canonical(state['result'])}
    @staticmethod
    def key(value,kind,whole_fact=False):
        if kind=='string' and type(value) is str and (whole_fact or value) and len(value)<=512:return value
        if kind=='integer' and type(value) is int and -(2**63)<=value<2**63:return value
        if kind=='boolean' and type(value) is bool:return value
        raise ValueError('invalid original collection record identity')
    def identity_key(self,value,spec):
        if spec['identityKind']!='tuple':return self.key(value,spec['identityKind'],spec.get('wholeFactIdentity',False))
        if type(value) is not list or len(value)!=len(spec['identityKinds']):raise ValueError('invalid original compound fact identity')
        return tuple(self.key(v,k,True)for v,k in zip(value,spec['identityKinds']))
    def record_key(self,row,spec):
        if spec['identityKind']!='tuple':return self.identity_key(row[spec['identityField']],spec)
        return self.identity_key([row[f]for f in spec['identityFields']],spec)
    def exact_fields(self,value,shape):
        if value is None:return
        if shape['kind']=='record':
            fields=shape['fields']
            if set(value)-set(fields):raise ValueError('record includes fields absent from original workspace schema')
            for k,v in value.items():self.exact_fields(v,fields[k])
        elif shape['kind']=='array':
            for item in value:self.exact_fields(item,shape['item'])
    def apply(self,data,edits):
        logical=data['problem'];seen=set();ordering={}
        for edit in edits:
            if type(edit) is not dict or not {'operation','collection'}.issubset(edit):raise ValueError('typed record edit required')
            operation=edit['operation'];name=edit['collection'];spec=self.collections.get(name)
            if spec is None or operation not in ('put','remove','order'):raise ValueError('unknown collection or edit operation')
            if operation=='order':
                if set(edit)!={'operation','collection','identities'} or name in ordering or type(edit['identities']) is not list:raise ValueError('one explicit collection ordering required')
                ordering[name]=[self.identity_key(v,spec)for v in edit['identities']];continue
            expected={'operation','collection','identity','record'} if operation=='put' else {'operation','collection','identity'}
            if set(edit)!=expected:raise ValueError('unexpected record-edit fields')
            key=self.identity_key(edit['identity'],spec)
            if (name,key)in seen:raise ValueError('one operation per record identity in each revision')
            seen.add((name,key));rows=logical[name]
            matches=[i for i,row in enumerate(rows)if self.record_key(row,spec)==key]
            if len(matches)>1:raise ValueError('existing duplicate original identity')
            if operation=='remove':
                if not matches:raise ValueError('record to remove does not exist')
                rows.pop(matches[0])
            else:
                record=edit['record'];self.check(record,spec['recordShape'],f'workspace.{name}');self.exact_fields(record,spec['recordShape'])
                if self.record_key(record,spec)!=key:raise ValueError('record identity differs from explicit edit identity')
                if matches:rows[matches[0]]=record
                else:rows.append(record)
        for name,ids in ordering.items():
            spec=self.collections[name];rows=logical[name]
            keyed={self.record_key(row,spec):row for row in rows}
            if len(keyed)!=len(rows) or len(ids)!=len(set(ids)) or set(ids)!=set(keyed):raise ValueError('collection ordering must name each original record exactly once')
            logical[name]=[keyed[i]for i in ids]
        self.check(data,self.shape)
    def commit(self,request):
        if type(request) is not dict or set(request)!={'requestId','expectedRevision','edits'}:raise ValueError('revisioned edit request required')
        identity=request['requestId'];revision=request['expectedRevision'];edits=request['edits']
        if type(identity) is not str or not IDENTITY.fullmatch(identity):raise ValueError('invalid request identity')
        if type(revision) is not int or revision<0:raise ValueError('nonnegative revision required')
        if type(edits) is not list or not 1<=len(edits)<=128:raise ValueError('1 to 128 edits required per explicit revision')
        digest=hashlib.sha256(canonical(request).encode()).hexdigest()
        with self.db() as db:
            db.execute('BEGIN IMMEDIATE')
            prior=db.execute('SELECT digest,receipt FROM product_workspace_edits WHERE id=?',(identity,)).fetchone()
            if prior is not None:
                if prior['digest']!=digest:raise Conflict('request identity already bound to different edits')
                return False,json.loads(prior['receipt'])
            state=db.execute('SELECT revision,input,cache FROM product_workspace WHERE singleton=1').fetchone()
            if state['revision']!=revision:raise Conflict(f'workspace revision conflict: current {state["revision"]}, expected {revision}')
            data=json.loads(state['input']);self.apply(data,edits);result,cache,execution=self.evaluation(data,json.loads(state['cache']))
            successor=revision+1;receipt={'requestId':identity,'programDigest':CONTRACT['programDigest'],'workspaceSchemaDigest':CONTRACT['workspaceSchemaDigest'],'revision':successor,'input':data,'result':result,'execution':execution}
            encoded=canonical(receipt)
            if len(encoded.encode())>LIMIT:raise ValueError('workspace receipt exceeds service limit')
            db.execute('UPDATE product_workspace SET revision=?,input=?,result=?,cache=?,execution=? WHERE singleton=1',(successor,canonical(data),canonical(result),canonical(cache),canonical(execution)))
            db.execute('INSERT INTO product_workspace_edits VALUES (?,?,?)',(identity,digest,encoded))
            db.commit();return True,receipt

def serve_changes(handler):
    try:
        try:length=int(handler.headers.get('Content-Length',''))
        except ValueError:return handler.reply(400,{'error':'content length required'})
        if not 0<length<=LIMIT:return handler.reply(413,{'error':'input length outside service limit'})
        if handler.headers.get('Content-Type','').split(';')[0].strip().lower()!='application/json':return handler.reply(415,{'error':'application/json required'})
        value=json.loads(handler.rfile.read(length));created,receipt=handler.server.workspace.commit(value)
        return handler.reply(201 if created else 200,receipt)
    except Conflict as exc:return handler.reply(409,{'error':str(exc)})
    except (ValueError,TypeError,KeyError,UnicodeDecodeError) as exc:return handler.reply(422,{'error':str(exc)})
    except Exception:return handler.reply(500,{'error':'local workspace execution unavailable'})
