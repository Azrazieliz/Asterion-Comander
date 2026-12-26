"""CLI for the actual generated architecture and optional durable worker."""
import argparse
import json
from .application import INPUT, PLAN, run, final_output

def main():
    parser = argparse.ArgumentParser(description='Original source-derived application')
    parser.add_argument('--db')
    commands = parser.add_subparsers(dest='command',required=True)
    execute=commands.add_parser('run')
    execute.add_argument('input')
    commands.add_parser('contract')
    submit=commands.add_parser('submit')
    submit.add_argument('input')
    submit.add_argument('--retries',type=int,default=0)
    for name in ('status','history','cancel','result'):
        commands.add_parser(name).add_argument('job')
    worker=commands.add_parser('worker')
    worker.add_argument('--once',action='store_true')
    worker.add_argument('--lease-seconds',type=int,default=300)
    args=parser.parse_args()
    try:
        if args.command=='run':
            response=run(json.loads(args.input))
        elif args.command=='contract':
            response={'plan':PLAN,'input':INPUT}
        else:
            from .journal import Journal
            import time
            if not args.db: raise ValueError('--db required for durable operations')
            queue=Journal(args.db)
            if args.command=='submit':
                response={'job':queue.submit(json.loads(args.input),args.retries)}
            elif args.command=='status':
                response=queue.status(args.job)
            elif args.command=='history':
                response=queue.history(args.job)
            elif args.command=='cancel':
                response={'cancelled':queue.cancel(args.job)}
            elif args.command=='result':
                row=queue.status(args.job)
                if row['status']!='succeeded': raise ValueError('job not complete')
                response=final_output(row['outputs'])
            elif args.once:
                response={'worked':queue.work_one(args.lease_seconds)}
            else:
                while True:
                    if not queue.work_one(args.lease_seconds): time.sleep(.25)
    except (ValueError,TypeError,ImportError) as exc:
        parser.exit(2,str(exc)+'\n')
    print(json.dumps(response,allow_nan=False))

if __name__=='__main__': main()
