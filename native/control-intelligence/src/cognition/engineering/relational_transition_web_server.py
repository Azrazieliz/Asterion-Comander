"""Local user-operated interface for the actual generated relational system."""
import argparse
import hmac
import json
import math
import secrets
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit
from system import run, STATE_FIELD
from state_store import step, read_state

BASE=Path(__file__).resolve().parent
PLAN=json.loads((BASE/'relational_application_plan.json').read_text(encoding='utf-8'))
CONTRACT=json.loads((BASE/'relational_transaction_contract.json').read_text(encoding='utf-8'))
if PLAN['frozenProgramDigest']!=CONTRACT['frozenOriginalTransitionProgramDigest']:
    raise ValueError('Generated relational interface is not bound to the exact native transaction source')
INITIAL=json.loads((BASE/'initial_empty_state.json').read_text(encoding='utf-8'))
OPERATIONS={item['id']:item for item in PLAN['operations']}
QUERIES={item['id']:item for item in PLAN.get('queries',[])}
LOCK=threading.RLock()


def exact_json(text):
    def unique(rows):
        value={}
        for key,item in rows:
            if key in value:
                raise ValueError('Duplicate exact JSON field')
            value[key]=item
        return value
    def integer(raw):
        value=int(raw)
        if not -(1<<63)<=value<(1<<64):
            raise ValueError('Value outside admitted exact integer extent')
        return value
    def finite(raw):
        value=float(raw)
        if not math.isfinite(value):
            raise ValueError('Finite numeric value required')
        return value
    return json.loads(text,object_pairs_hook=unique,parse_int=integer,parse_float=finite,
                      parse_constant=lambda value:(_ for _ in ()).throw(ValueError('Finite JSON value required')))


class Handler(BaseHTTPRequestHandler):
    def respond(self,status,payload,content_type='application/json; charset=utf-8'):
        body=payload if isinstance(payload,bytes) else json.dumps(payload,ensure_ascii=False,allow_nan=False).encode('utf-8')
        self.send_response(status)
        self.send_header('Content-Type',content_type)
        self.send_header('Content-Length',str(len(body)))
        self.send_header('Cache-Control','no-store')
        self.send_header('X-Content-Type-Options','nosniff')
        self.send_header('Referrer-Policy','no-referrer')
        self.send_header('Content-Security-Policy',"default-src 'self'; style-src 'self'; script-src 'self'; connect-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'self'")
        self.end_headers(); self.wfile.write(body)

    def token_ok(self):
        return hmac.compare_digest(self.headers.get('X-Local-Application-Token',''),self.server.token)

    def current(self):
        with LOCK:
            return read_state(self.server.path,INITIAL)

    def do_GET(self):
        path=urlsplit(self.path).path
        static={'/':('relational_web/index.html','text/html; charset=utf-8'),'/style.css':('relational_web/style.css','text/css; charset=utf-8'),'/app.js':('relational_web/app.js','application/javascript; charset=utf-8')}
        try:
            if path in static:
                file,kind=static[path]; self.respond(200,(BASE/file).read_bytes(),kind);return
            if path=='/api/bootstrap':
                # Same-origin local session; no third-party or remote resource.
                self.respond(200,{'plan':PLAN,'token':self.server.token,'state':self.current()});return
            if path=='/api/state':
                if not self.token_ok():self.respond(403,{'error':'Local application session token required'});return
                self.respond(200,{'state':self.current()});return
            self.respond(404,{'error':'Unknown original application route'})
        except Exception as error:
            self.respond(409,{'error':str(error)})

    def do_POST(self):
        path=urlsplit(self.path).path
        if not self.token_ok():self.respond(403,{'error':'Local application session token required'});return
        if path.startswith('/api/queries/'):
            name=unquote(path.removeprefix('/api/queries/'))
            if name not in QUERIES:
                self.respond(404,{'error':'Unknown original read-only view'});return
            try:
                length=int(self.headers.get('Content-Length','-1'))
                if length<0 or length>self.server.max_request_bytes:
                    self.respond(413,{'error':'Request exceeds configured local resource allowance'});return
                body=exact_json(self.rfile.read(length).decode('utf-8'))
                if not isinstance(body,dict) or set(body)!={'expectedRevision','arguments'}:
                    raise ValueError('Exact original read-only view envelope required')
                snapshot=self.current()
                if snapshot['revision']!=body['expectedRevision']:
                    self.respond(409,{'error':'Original persistent revision changed; refresh the view','state':snapshot});return
                from relational_view_runtime import execute
                result=execute(name,body['arguments'],snapshot,extent=self.server.max_request_bytes)
                self.respond(200,result);return
            except Exception as error:
                self.respond(400,{'error':str(error)});return
        if not path.startswith('/api/actions/'):
            self.respond(404,{'error':'Unknown original operation route'});return
        name=unquote(path.removeprefix('/api/actions/'))
        if name not in OPERATIONS:
            self.respond(404,{'error':'Unknown original operation'});return
        try:
            length=int(self.headers.get('Content-Length','-1'))
            if length<0 or length>self.server.max_request_bytes:
                self.respond(413,{'error':'Request exceeds the configured local resource allowance'});return
            body=exact_json(self.rfile.read(length).decode('utf-8'))
            if not isinstance(body,dict) or set(body)!={'id','expectedRevision','arguments'}:
                raise ValueError('Exact original command envelope required')
            # Exact argument admission, receipt identity, and revision precedence
            # are owned by the generated native coordinator, not the HTTP view.
            command={'id':body['id'],'operation':name,'expectedRevision':body['expectedRevision'],'arguments':body['arguments']}
            # State is loaded, revision-checked and committed within the
            # generated store's atomic transaction. No browser-side state
            # projection is accepted as mutation authority.
            with LOCK:
                result=step(self.server.path,{'state':INITIAL,'command':command},run,STATE_FIELD)
            status=200 if result['status'] in ('committed','replayed') else 409
            self.respond(status,result)
        except Exception as error:
            self.respond(400,{'error':str(error)})


def main():
    parser=argparse.ArgumentParser(description='Local original relational application')
    parser.add_argument('--state',required=True,help='Explicit local persistent state path')
    parser.add_argument('--port',type=int,default=8000)
    parser.add_argument('--max-request-bytes',type=int,default=16*1024*1024,help='Local configurable request resource allowance')
    args=parser.parse_args()
    if args.max_request_bytes<1:parser.error('Positive local resource allowance required')
    server=ThreadingHTTPServer(('127.0.0.1',args.port),Handler)
    server.path=args.state;server.max_request_bytes=args.max_request_bytes;server.token=secrets.token_urlsafe(24)
    print(f'Open http://127.0.0.1:{server.server_port}/')
    server.serve_forever()

if __name__=='__main__':main()
