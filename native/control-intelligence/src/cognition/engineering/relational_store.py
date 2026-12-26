"""Generated relational projection from exact output type/identity contract.
All SQL identifiers come from the frozen source contract, never user strings.
"""
import json, re
from pathlib import Path
from interfaces import shape
PLAN=json.loads((Path(__file__).parent/'relational-plan.json').read_text(encoding='utf-8'))
ENTITIES={r['entity']:r for r in PLAN['entities']}
PIN=PLAN['persistencePlanDigest']

def encode(value):return json.dumps(value,ensure_ascii=False,allow_nan=False,sort_keys=True,separators=(',',':'))
def ident(name):
    if not isinstance(name,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]*',name):raise ValueError('invalid generated relational identifier')
    return '"'+name+'"'
def pointer(value,path):
    if path=='':return value
    for part in path[1:].split('/'):value=value[part.replace('~1','/').replace('~0','~')]
    return value

def matches(spec,value):
    kind=spec['kind']
    if kind=='record':return isinstance(value,dict) and (spec.get('additional',False) or set(value)==set(spec['fields'])) and all(n in value and matches(s,value[n]) for n,s in spec['fields'].items())
    if kind=='array':return isinstance(value,list) and all(matches(spec['items'],x) for x in value)
    if kind=='union':return any(matches(s,value) for s in spec['options'])
    if not shape(spec,value):return False
    return kind not in ('integer','number') or (value>=spec.get('minimum',value) and value<=spec.get('maximum',value))

def encode_field(col,value):
    if not matches(col['shape'],value):raise ValueError('original entity field type differs')
    if col['storageType']=='JSON-TEXT':return encode(value)
    if col['shape']['kind']=='boolean':return int(value)
    return value

def decode_field(col,value):
    if col['storageType']=='JSON-TEXT':return json.loads(value)
    if col['shape']['kind']=='boolean':return bool(value)
    return value

def table(entity):
    return ident(entity['table']+'_'+PIN[:12])

def install(conn):
    if PLAN.get('complete') is not True:raise ValueError('derived relational contract unresolved')
    conn.execute('CREATE TABLE IF NOT EXISTS relational_contracts(plan TEXT PRIMARY KEY,contract TEXT NOT NULL)')
    current=conn.execute('SELECT contract FROM relational_contracts WHERE plan=?',(PIN,)).fetchone()
    if current is not None and current[0]!=encode(PLAN):raise ValueError('relational contract identity changed')
    conn.execute('INSERT OR IGNORE INTO relational_contracts VALUES(?,?)',(PIN,encode(PLAN)))
    for entity in ENTITIES.values():
        defs=[];key=entity['identityField'];columns=entity['columns']
        for field,col in columns.items():
            name=ident(col['column']);typ='TEXT' if col['storageType']=='JSON-TEXT' else col['storageType']
            if typ not in ('TEXT','INTEGER','REAL'):raise ValueError('invalid generated relational type')
            d=name+' '+typ+' NOT NULL'+(' PRIMARY KEY' if field==key else '')
            if col['shape']['kind']=='boolean':d+=' CHECK('+name+' IN (0,1))'
            defs.append(d)
        defs.extend(['"_source_job" TEXT NOT NULL','"_row_revision" INTEGER NOT NULL'])
        for fk in entity['foreignKeys']:
            target=ENTITIES[fk['targetEntity']];defs.append('FOREIGN KEY('+ident(columns[fk['field']]['column'])+') REFERENCES '+table(target)+'('+ident(target['columns'][fk['targetField']]['column'])+') DEFERRABLE INITIALLY DEFERRED')
        conn.execute('CREATE TABLE IF NOT EXISTS '+table(entity)+'('+','.join(defs)+')')

def persist_output(conn,result,source_job):
    """Must execute inside the same transaction that commits the job/state.
    Existing rows absent from output are not deleted without an original rule.
    """
    if not conn.in_transaction:raise RuntimeError('relational output requires atomic job transaction')
    install(conn)
    checked=[]
    for entity in ENTITIES.values():
        records=pointer(result,entity['sourceOutputPath']);key=entity['identityField'];columns=entity['columns']
        if not isinstance(records,list) or len(records)>100000:raise ValueError('original entity collection extent')
        encoded=[];seen=set()
        for row in records:
            if not matches(entity['recordShape'],row):raise ValueError('actual returned entity record type differs')
            identity=row[key]
            if identity in seen:raise ValueError('duplicate original entity key in one output')
            seen.add(identity);encoded.append([encode_field(col,row[field]) for field,col in columns.items()])
        checked.append((entity,encoded))
    for entity,rows in checked:
        columns=entity['columns'];names=[ident(col['column']) for col in columns.values()];key_col=ident(columns[entity['identityField']]['column'])
        updates=[name+'=excluded.'+name for name in names if name!=key_col]+['"_source_job"=excluded."_source_job"','"_row_revision"="_row_revision"+1']
        sql='INSERT INTO '+table(entity)+'('+','.join(names+['"_source_job"','"_row_revision"'])+') VALUES('+','.join(['?']*(len(names)+2))+') ON CONFLICT('+key_col+') DO UPDATE SET '+','.join(updates)
        conn.executemany(sql,(row+[source_job,1] for row in rows))

def list_entity(conn,name,*,limit=100,after=None):
    if type(limit) is not int or not 1<=limit<=1000:raise ValueError('bounded entity query required')
    entity=ENTITIES[name];columns=entity['columns'];key=entity['identityField'];column=ident(columns[key]['column']);args=[]
    where=''
    if after is not None:where=' WHERE '+column+' > ?';args.append(encode_field(columns[key],after))
    sql='SELECT '+','.join(ident(col['column']) for col in columns.values())+' FROM '+table(entity)+where+' ORDER BY '+column+' LIMIT ?';args.append(limit)
    return [{field:decode_field(col,row[i]) for i,(field,col) in enumerate(columns.items())} for row in conn.execute(sql,args)]

def get_entity(conn,name,identity):
    entity=ENTITIES[name];columns=entity['columns'];key=entity['identityField'];column=ident(columns[key]['column']);value=encode_field(columns[key],identity)
    row=conn.execute('SELECT '+','.join(ident(col['column']) for col in columns.values())+' FROM '+table(entity)+' WHERE '+column+'=?',(value,)).fetchone()
    return None if row is None else {field:decode_field(col,row[i]) for i,(field,col) in enumerate(columns.items())}

def related_entities(conn,child_name,field,parent_identity,*,limit=100):
    if type(limit) is not int or not 1<=limit<=1000:raise ValueError('bounded original relationship query required')
    child=ENTITIES[child_name];cols=child['columns']
    if not any(fk['field']==field for fk in child['foreignKeys']):raise ValueError('query is not a derived original relationship')
    key=ident(cols[child['identityField']]['column']);column=ident(cols[field]['column']);value=encode_field(cols[field],parent_identity)
    sql='SELECT '+','.join(ident(col['column']) for col in cols.values())+' FROM '+table(child)+' WHERE '+column+'=? ORDER BY '+key+' LIMIT ?'
    return [{name:decode_field(col,row[i]) for i,(name,col) in enumerate(cols.items())} for row in conn.execute(sql,(value,limit))]
