"""Generated relational integrity law scenarios; not independent owner intent."""
import argparse, copy, json, sqlite3, tempfile
from pathlib import Path
from relational_store import ENTITIES, install, persist_output, pointer, list_entity

def run(result):
    with tempfile.TemporaryDirectory() as d:
        db=sqlite3.connect(Path(d)/'law.sqlite',isolation_level=None);db.execute('PRAGMA foreign_keys=ON')
        def commit(out,job):
            db.execute('BEGIN IMMEDIATE')
            try:persist_output(db,out,job);db.execute('COMMIT')
            except BaseException:db.execute('ROLLBACK');raise
        commit(result,'original-source-fixture')
        before={name:list_entity(db,name,limit=1000) for name in ENTITIES}
        duplicate=copy.deepcopy(result);case=next((e for e in ENTITIES.values() if pointer(duplicate,e['sourceOutputPath'])),None)
        laws=[]
        if case is not None:
            rows=pointer(duplicate,case['sourceOutputPath']);rows.append(copy.deepcopy(rows[0]));rejected=False
            try:commit(duplicate,'duplicate-original-id')
            except (ValueError,sqlite3.IntegrityError):rejected=True
            assert rejected and before=={name:list_entity(db,name,limit=1000) for name in ENTITIES};laws.append('duplicate entity identity rejects entire transaction')
        edited=copy.deepcopy(result)
        for child in ENTITIES.values():
            rows=pointer(edited,child['sourceOutputPath'])
            if not rows or not child['foreignKeys']:continue
            fk=child['foreignKeys'][0];parent=ENTITIES[fk['targetEntity']];parent_values={r[parent['identityField']] for r in before[parent['entity']]};v=rows[0][fk['field']]
            if type(v) is int:
                replacement=next((x for x in range(-10,11) if x not in parent_values),None)
            elif isinstance(v,str):
                replacement='__derived_missing_reference__'
                while replacement in parent_values:replacement+='_'
            else:replacement=None
            if replacement is None:continue
            rows[0][fk['field']]=replacement;rejected=False
            try:commit(edited,'dangling-original-reference')
            except (ValueError,sqlite3.IntegrityError):rejected=True
            assert rejected and before=={name:list_entity(db,name,limit=1000) for name in ENTITIES};laws.append('missing parent rejects entire transaction');break
        commit(result,'replayed-source-fixture')
        assert before=={name:list_entity(db,name,limit=1000) for name in ENTITIES};laws.append('replay upserts without duplicate rows')
        return {'generatedRelationalLawsMatched':laws,'independentOriginalPersistenceEstablished':False}
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('source_result_json');a=p.parse_args();print(run(json.loads(Path(a.source_result_json).read_text(encoding='utf-8'))))
