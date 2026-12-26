import argparse,json,os,uuid,time
from service_graph_runtime import PLAN, Journal, live_transport, TransientRead

def main():
    p=argparse.ArgumentParser();p.add_argument('--db',required=True);c=p.add_subparsers(dest='command',required=True)
    a=c.add_parser('submit');a.add_argument('input')
    for name in ('status','cancel','finish'):
        a=c.add_parser(name);a.add_argument('job')
    a=c.add_parser('prepare');a.add_argument('job');a.add_argument('stage')
    a=c.add_parser('approve');a.add_argument('job');a.add_argument('stage');a.add_argument('approval_digest')
    a=c.add_parser('worker');a.add_argument('--execute-reviewed-network',action='store_true');a.add_argument('--watch',action='store_true')
    args=p.parse_args();j=Journal(args.db)
    if args.command=='submit':result={'job':j.submit(json.loads(args.input))}
    elif args.command=='status':result=j.status(args.job)
    elif args.command=='cancel':result={'cancelled':j.cancel(args.job)}
    elif args.command=='finish':result=j.finish(args.job)
    elif args.command=='prepare':result=j.prepare(args.job,args.stage)
    elif args.command=='approve':result={'approved':j.approve(args.job,args.stage,args.approval_digest)}
    else:
        if not args.execute_reviewed_network:p.error('explicit --execute-reviewed-network required')
        if PLAN.get('complete') is not True:p.error('independent original service graph evidence required before live worker')
        owner=f'{os.getpid()}-{uuid.uuid4().hex}'
        while True:
            work=j.claim(owner)
            if work is None:
                if args.watch:time.sleep(.25);continue
                result={'claimed':False};break
            try:result={'claimed':True,'recorded':j.receive(work,live_transport(j,work))}
            except TransientRead:result={'claimed':True,'failureRecorded':j.fail(work,True),'newApprovalRequired':True}
            except Exception:result={'claimed':True,'failureRecorded':j.fail(work,False)}
            if not args.watch:break
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))
if __name__=='__main__':main()
