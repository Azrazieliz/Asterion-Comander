"""Generic transport/runtime for a newly constructed closed native program.
No external model, remote dependency, or automatic deployment is used.
Only explicit local requests execute the generated program; completed receipts persist.
"""
import argparse
import concurrent.futures
import hashlib
import json
import re
import sqlite3
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit
from source_program import solve

CONTRACT = json.loads(Path(__file__).with_name('api-contract.json').read_text(encoding='utf-8'))
LIMIT = 2 * 1024 * 1024
REQUEST_ID = re.compile(r'^[A-Za-z0-9_-]{8,100}$')

def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(',', ':'), allow_nan=False)

def check(value, shape, where='input'):
    if value is None and (shape.get('nullable') or shape.get('kind') == 'null'):
        return
    kind = shape.get('kind')
    types = {'boolean': bool, 'integer': int, 'string': str, 'record': dict, 'array': list}
    if kind in types and type(value) is not types[kind]:
        raise ValueError(f'{where}: expected {kind}')
    if kind == 'number' and type(value) not in (int, float):
        raise ValueError(f'{where}: expected number')
    if kind == 'null' and value is not None:
        raise ValueError(f'{where}: expected null')
    if kind == 'integer' and not -(2**63) <= value < 2**63:
        raise ValueError(f'{where}: outside exact signed integer range')
    if kind == 'record':
        for name, child in shape.get('fields', {}).items():
            if name in value:
                check(value[name], child, f'{where}.{name}')
            elif not child.get('optional'):
                raise ValueError(f'{where}.{name}: required input')
    elif kind == 'array':
        for index, item in enumerate(value):
            check(item, shape.get('item', {'kind':'unobserved'}), f'{where}[{index}]')

class Jobs:
    def __init__(self, path):
        self.path = str(path)
        self.pool = concurrent.futures.ThreadPoolExecutor(max_workers=4)
        self.pending = threading.BoundedSemaphore(128)
        with self.db() as db:
            db.execute('CREATE TABLE IF NOT EXISTS jobs (id TEXT PRIMARY KEY, digest TEXT NOT NULL, state TEXT NOT NULL, result TEXT, error TEXT)')
            # Restart is not implicit approval to replay an interrupted job.
            db.execute("UPDATE jobs SET state='interrupted' WHERE state IN ('queued','running')")
    def db(self):
        db = sqlite3.connect(self.path, timeout=15)
        db.row_factory = sqlite3.Row
        return db
    def get(self, identity):
        with self.db() as db:
            row = db.execute('SELECT * FROM jobs WHERE id=?',(identity,)).fetchone()
        if row is None:
            return None
        result = {'requestId': row['id'], 'inputSha256': row['digest'], 'state': row['state'], 'programDigest': CONTRACT['programDigest']}
        if row['result'] is not None:
            result['result'] = json.loads(row['result'])
        if row['error'] is not None:
            result['error'] = row['error']
        return result
    def submit(self, identity, value):
        check(value, CONTRACT['inputShape'])
        encoded = canonical(value)
        digest = hashlib.sha256(encoded.encode('utf-8')).hexdigest()
        with self.db() as db:
            db.execute('BEGIN IMMEDIATE')
            existing = db.execute('SELECT digest FROM jobs WHERE id=?',(identity,)).fetchone()
            if existing is not None:
                if existing['digest'] != digest:
                    raise FileExistsError('request identity already bound to different input')
                db.commit()
                return False
            if not self.pending.acquire(blocking=False):
                raise BlockingIOError('job queue is full')
            try:
                db.execute('INSERT INTO jobs(id,digest,state) VALUES(?,?,?)',(identity,digest,'queued'))
                db.commit()
            except BaseException:
                self.pending.release()
                raise
        try:
            self.pool.submit(self.run, identity, value)
        except BaseException:
            self.pending.release()
            with self.db() as db:
                db.execute("UPDATE jobs SET state='interrupted' WHERE id=?",(identity,))
            raise
        return True
    def run(self, identity, value):
        try:
            with self.db() as db:
                db.execute("UPDATE jobs SET state='running' WHERE id=?",(identity,))
            try:
                result = canonical(solve(value))
                if len(result.encode('utf-8')) > LIMIT:
                    raise ValueError('result exceeds service size limit')
                state,error = 'completed',None
            except Exception as exc:
                result,state,error = None,'failed',type(exc).__name__
            with self.db() as db:
                db.execute('UPDATE jobs SET state=?, result=?, error=? WHERE id=?',(state,result,error,identity))
        finally:
            self.pending.release()
    def close(self):
        self.pool.shutdown(wait=True, cancel_futures=False)

class Handler(BaseHTTPRequestHandler):
    def reply(self, status, value):
        data = canonical(value).encode('utf-8')
        self.send_response(status)
        self.send_header('Content-Type','application/json; charset=utf-8')
        self.send_header('Content-Length',str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    def do_GET(self):
        path = urlsplit(self.path).path
        if path == '/health':
            return self.reply(200,{'status':'ready','programDigest':CONTRACT['programDigest']})
        if path == '/schema':
            return self.reply(200,CONTRACT)
        if path.startswith('/jobs/') and REQUEST_ID.fullmatch(path[6:]):
            result = self.server.jobs.get(path[6:])
            return self.reply(200,result) if result is not None else self.reply(404,{'error':'unknown request'})
        return self.reply(404,{'error':'unknown endpoint'})
    def do_POST(self):
        if urlsplit(self.path).path != '/jobs':
            return self.reply(404,{'error':'unknown endpoint'})
        try:
            length = int(self.headers.get('Content-Length',''))
            if not 0 < length <= LIMIT:
                return self.reply(413,{'error':'input length outside service limit'})
            if self.headers.get('Content-Type','').split(';')[0].strip().lower() != 'application/json':
                return self.reply(415,{'error':'application/json required'})
            value = json.loads(self.rfile.read(length))
            if type(value) is not dict or set(value) != {'requestId','input'} or type(value['requestId']) is not str or not REQUEST_ID.fullmatch(value['requestId']):
                return self.reply(400,{'error':'requestId and input required'})
            created = self.server.jobs.submit(value['requestId'],value['input'])
            return self.reply(202 if created else 200,self.server.jobs.get(value['requestId']))
        except (json.JSONDecodeError,UnicodeDecodeError):
            return self.reply(400,{'error':'invalid JSON'})
        except FileExistsError as exc:
            return self.reply(409,{'error':str(exc)})
        except BlockingIOError as exc:
            return self.reply(503,{'error':str(exc)})
        except (ValueError,TypeError) as exc:
            return self.reply(422,{'error':str(exc)})
        except Exception:
            return self.reply(500,{'error':'local service execution unavailable'})

def main():
    parser=argparse.ArgumentParser(description='Generated local native program service')
    parser.add_argument('--port',type=int,default=8765)
    parser.add_argument('--database',default='jobs.sqlite3')
    args=parser.parse_args()
    jobs=Jobs(args.database)
    try:
        with ThreadingHTTPServer(('127.0.0.1',args.port),Handler) as server:
            server.jobs=jobs
            print(f'READY {server.server_address[1]}',flush=True)
            server.serve_forever()
    finally:
        jobs.close()

if __name__ == '__main__':
    main()
