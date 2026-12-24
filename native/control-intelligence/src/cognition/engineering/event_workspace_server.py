"""Local browser transport. The original generated reducer controls execution."""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
import sqlite3
from event_store import apply, canonical, CONTRACT
from source_program import solve
BASE=Path(__file__).parent
FILES={'/':('web/index.html','text/html; charset=utf-8'),'/style.css':('web/style.css','text/css; charset=utf-8'),'/workspace.js':('web/workspace.js','text/javascript; charset=utf-8'),'/api/plan':('workspace-plan.json','application/json; charset=utf-8')}

def current(path):
    with sqlite3.connect(path,timeout=10) as db:
        db.execute('CREATE TABLE IF NOT EXISTS world (singleton INTEGER PRIMARY KEY CHECK(singleton=1), program_digest TEXT NOT NULL, state TEXT NOT NULL)')
        row=db.execute('SELECT program_digest,state FROM world WHERE singleton=1').fetchone()
        if row is not None and row[0]!=CONTRACT['programDigest']:
            raise ValueError('database belongs to another original program')
        return json.loads(row[1]) if row else solve({'prior':None,'events':[]})

class Handler(BaseHTTPRequestHandler):
    def reply(self,status,data,mime='application/json; charset=utf-8'):
        if not isinstance(data,bytes):data=canonical(data).encode('utf-8')
        self.send_response(status);self.send_header('Content-Type',mime);self.send_header('Content-Length',str(len(data)));self.send_header('Cache-Control','no-store');self.send_header('X-Content-Type-Options','nosniff');self.send_header('Content-Security-Policy',"default-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'");self.end_headers();self.wfile.write(data)
    def local(self):
        port=self.server.server_address[1];host=self.headers.get('Host','');origin=self.headers.get('Origin')
        return host in (f'127.0.0.1:{port}',f'localhost:{port}') and (origin is None or origin=='http://'+host)
    def do_GET(self):
        if not self.local():return self.reply(403,{'error':'loopback-local workspace only'})
        try:
            if self.path=='/api/state':return self.reply(200,current(self.server.database))
            if self.path in FILES:
                file,mime=FILES[self.path];return self.reply(200,(BASE/file).read_bytes(),mime)
            self.reply(404,{'error':'not found'})
        except Exception as e:self.reply(409,{'error':str(e)})
    def do_POST(self):
        if not self.local():return self.reply(403,{'error':'loopback-local workspace only'})
        if self.path!='/api/events':return self.reply(404,{'error':'not found'})
        try:
            if self.headers.get('Content-Type','').split(';')[0].strip()!='application/json':return self.reply(415,{'error':'JSON input required'})
            size=int(self.headers.get('Content-Length','0'))
            if size<=0 or size>1024*1024:return self.reply(413,{'error':'physical request limit'})
            event=json.loads(self.rfile.read(size));state=apply(self.server.database,event);outcome=state['outcome'];status=outcome['status'];code=200 if status in ('committed','duplicate') else 409 if status in ('revision-conflict','identity-conflict') else 422
            self.reply(code,state)
        except Exception as e:self.reply(400,{'error':str(e)})

def main():
    ap=argparse.ArgumentParser(description='Local generated event workflow workspace');ap.add_argument('--port',type=int,default=0);ap.add_argument('--database',type=Path,required=True);args=ap.parse_args()
    with ThreadingHTTPServer(('127.0.0.1',args.port),Handler) as server:
        server.database=args.database;print('READY '+str(server.server_address[1]),flush=True);server.serve_forever()
if __name__=='__main__':main()
