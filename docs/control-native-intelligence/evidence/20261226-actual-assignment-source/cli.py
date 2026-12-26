"""Original pure CLI remains backward compatible with the acquired optimizer."""
import argparse,json,sys,time,uuid
from assignment_search import solve,CONTRACT

def main():
    if len(sys.argv)==1:
        print(json.dumps(solve(json.load(sys.stdin)),ensure_ascii=False));return
    p=argparse.ArgumentParser(description='Acquired original assignment workflow');p.add_argument('--db');c=p.add_subparsers(dest='command',required=True)
    a=c.add_parser('run');a.add_argument('input')
    c.add_parser('contract');a=c.add_parser('save');a.add_argument('input');c.add_parser('latest');a=c.add_parser('enqueue');a.add_argument('dataset',type=int)
    a=c.add_parser('worker');a.add_argument('--watch',action='store_true')
    c.add_parser('jobs')
    for name in ('status','history','cancel'):
        a=c.add_parser(name);a.add_argument('job')
    a=c.add_parser('revise');a.add_argument('job');a.add_argument('version',type=int);a.add_argument('assignments')
    a=c.add_parser('approve');a.add_argument('job');a.add_argument('version',type=int)
    a=c.add_parser('complete');a.add_argument('job');a.add_argument('version',type=int);a.add_argument('identity')
    c.add_parser('desktop');args=p.parse_args()
    if args.command=='run':result=solve(json.loads(args.input))
    elif args.command=='contract':result=CONTRACT
    else:
        if not args.db:p.error('--db required for the durable original workflow')
        if args.command=='desktop':
            from natural_assignment_ui import launch
            launch(args.db);return
        from natural_assignment_workflow import Workflow
        w=Workflow(args.db)
        try:
            if args.command=='save':result={'dataset':w.save(json.loads(args.input))}
            elif args.command=='latest':result=w.latest()
            elif args.command=='enqueue':result={'job':w.enqueue(args.dataset)}
            elif args.command=='jobs':result=w.jobs()
            elif args.command=='status':result=w.status(args.job)
            elif args.command=='history':result=w.history(args.job)
            elif args.command=='cancel':result={'cancelled':w.cancel(args.job)}
            elif args.command=='revise':result=w.revise(args.job,args.version,json.loads(args.assignments))
            elif args.command=='approve':result=w.approve(args.job,args.version)
            elif args.command=='complete':result={'completed':w.complete(args.job,args.identity,args.version)}
            else:
                owner=uuid.uuid4().hex
                while True:
                    result=w.work_one(owner)
                    if not args.watch:break
                    if not result.get('claimed'):time.sleep(.25)
        finally:w.close()
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))
if __name__=='__main__':main()
