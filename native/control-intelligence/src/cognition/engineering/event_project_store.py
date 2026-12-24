"""Local SQLite transaction host for the generated native event reducer.

This reusable host is not a domain engine. All event routing, source-port
adaptation, dependency checks, receipt identity and revision logic come from
``source_program.solve``. Database writes require explicit local invocation.
"""
import argparse
import json
from pathlib import Path
import sqlite3
import sys
from source_program import solve

CONTRACT = json.loads(Path(__file__).with_name('event-contract.json').read_text(encoding='utf-8'))
LIMIT = 2 * 1024 * 1024

def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False)

def apply(path, event):
    if type(event) is not dict or set(event) != {'id','kind','expectedRevision','input'}:
        raise ValueError('event requires id, kind, expectedRevision and input')
    if type(event['id']) is not str or type(event['kind']) is not str or type(event['expectedRevision']) is not int or event['expectedRevision'] < 0 or type(event['input']) is not dict:
        raise ValueError('invalid event fields')
    with sqlite3.connect(path, timeout=15, isolation_level=None) as conn:
        conn.execute('CREATE TABLE IF NOT EXISTS world (singleton INTEGER PRIMARY KEY CHECK(singleton=1), program_digest TEXT NOT NULL, state TEXT NOT NULL)')
        conn.execute('BEGIN IMMEDIATE')
        try:
            row=conn.execute('SELECT program_digest,state FROM world WHERE singleton=1').fetchone()
            if row is not None and row[0] != CONTRACT['programDigest']:
                raise ValueError('database belongs to another original program')
            prior=None if row is None else json.loads(row[1])
            result=solve({'prior':prior,'events':[event]})
            encoded=canonical(result)
            if len(encoded.encode('utf-8')) > LIMIT:
                raise ValueError('local persisted state exceeds physical admission limit')
            if result['outcome']['status']=='committed':
                conn.execute('INSERT INTO world VALUES(1,?,?) ON CONFLICT(singleton) DO UPDATE SET state=excluded.state', (CONTRACT['programDigest'],encoded))
            conn.execute('COMMIT')
            return result
        except BaseException:
            conn.execute('ROLLBACK')
            raise

def main():
    args=argparse.ArgumentParser(description='Explicit local event execution')
    args.add_argument('database',type=Path)
    path=args.parse_args().database
    for line in sys.stdin:
        try:
            if len(line.encode('utf-8')) > LIMIT:
                raise ValueError('event exceeds physical input limit')
            print(canonical(apply(path,json.loads(line))),flush=True)
        except Exception as exc:
            print(canonical({'executionError':type(exc).__name__,'message':str(exc)}),flush=True)

if __name__=='__main__':
    main()
