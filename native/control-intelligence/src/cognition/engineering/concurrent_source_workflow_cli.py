import argparse, json, os, sys, time, uuid
from .application import PLAN, DEPENDENCIES, INPUT, RETRY_FAILURES, execute_stage
from .types import validate
from .journal import Journal

def main():
    p=argparse.ArgumentParser();p.add_argument('--db',required=True);cmd=p.add_subparsers(dest='command',required=True)
    create=cmd.add_parser('submit');create.add_argument('input')
    for name in ('status','history','cancel'):
        q=cmd.add_parser(name);q.add_argument('job')
    w=cmd.add_parser('worker');w.add_argument('--watch',action='store_true');w.add_argument('--lease-seconds',type=float,default=300)
    args=p.parse_args();j=Journal(args.db,PLAN,DEPENDENCIES,retry_failures=RETRY_FAILURES)
    if args.command=='submit':
        data=json.loads(args.input);validate(INPUT,data);answer={'job':j.submit(data)}
    elif args.command=='status': answer=j.status(args.job)
    elif args.command=='history': answer=j.history(args.job)
    elif args.command=='cancel': answer={'cancelled':j.cancel(args.job)}
    else:
        owner=f'{os.getpid()}-{uuid.uuid4().hex}'
        while True:
            work=j.claim(owner,args.lease_seconds)
            if work is None:
                if args.watch: time.sleep(.25);continue
                answer={'claimed':False};break
            try:
                result=execute_stage(work['stage'],work['payload'],work['prior'])
                answer={'claimed':True,'committed':j.complete(work,result),'stage':work['stage']}
            except Exception as e:
                answer={'claimed':True,'failureRecorded':j.fail(work,str(e)),'stage':work['stage']}
            if not args.watch: break
    print(json.dumps(answer,ensure_ascii=False,allow_nan=False))
if __name__=='__main__': main()
