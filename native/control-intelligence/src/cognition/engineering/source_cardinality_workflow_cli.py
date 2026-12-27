import argparse,json,os,time,uuid
from .application import execute
from .journal import Journal

def main():
    p=argparse.ArgumentParser();p.add_argument('--db',required=True)
    ops=p.add_subparsers(dest='operation',required=True)
    submit=ops.add_parser('submit');submit.add_argument('input');submit.add_argument('--attempt-limit',type=int,required=True);submit.add_argument('--retry-errors',action='store_true')
    for name in ('status','history','cancel'):
        cmd=ops.add_parser(name);cmd.add_argument('job')
    worker=ops.add_parser('worker');worker.add_argument('--lease-seconds',type=float,required=True);worker.add_argument('--watch',action='store_true')
    args=p.parse_args();j=Journal(args.db)
    if args.operation=='submit':result={'job':j.submit(json.loads(args.input),args.attempt_limit,args.retry_errors)}
    elif args.operation=='status':result=j.status(args.job)
    elif args.operation=='history':result=j.history(args.job)
    elif args.operation=='cancel':result={'cancelled':j.cancel(args.job)}
    else:
        owner=f'{os.getpid()}-{uuid.uuid4().hex}'
        while True:
            token=j.claim(owner,args.lease_seconds)
            if token is None:
                if args.watch:time.sleep(.25);continue
                result={'claimed':False};break
            try:
                value=execute(token['stage'],token['input'])
                result={'claimed':True,'committed':j.complete(token,value)}
            except Exception:
                result={'claimed':True,'failureRecorded':j.fail(token,'source occurrence computation failed')}
            if not args.watch:break
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))
if __name__=='__main__':main()
