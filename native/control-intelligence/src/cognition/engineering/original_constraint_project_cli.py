import argparse
import json
from .application import INPUT, PLAN, run, final_output

def main():
    parser=argparse.ArgumentParser(description='Original finite assignment application')
    parser.add_argument('--db')
    commands=parser.add_subparsers(dest='command',required=True)
    for name in ('run','submit'):
        p=commands.add_parser(name);p.add_argument('input')
        if name=='submit': p.add_argument('--retries',type=int,default=0)
    commands.add_parser('contract')
    for name in ('status','history','cancel','result'):
        commands.add_parser(name).add_argument('job')
    worker=commands.add_parser('worker')
    worker.add_argument('--once',action='store_true')
    worker.add_argument('--lease-seconds',type=int,default=300)
    a=parser.parse_args()
    try:
        if a.command=='run': result=run(json.loads(a.input))
        elif a.command=='contract': result={'input':INPUT,'plan':PLAN}
        else:
            from .journal import Journal
            import time
            if not a.db: raise ValueError('--db required for durable operations')
            queue=Journal(a.db)
            if a.command=='submit': result={'job':queue.submit(json.loads(a.input),a.retries)}
            elif a.command=='status': result=queue.status(a.job)
            elif a.command=='history': result=queue.history(a.job)
            elif a.command=='cancel': result={'cancelled':queue.cancel(a.job)}
            elif a.command=='result':
                row=queue.status(a.job)
                if row['status']!='succeeded': raise ValueError('job not complete')
                result=final_output(row['payload'],row['outputs'])
            elif a.once: result={'worked':queue.work_one(a.lease_seconds)}
            else:
                while True:
                    if not queue.work_one(a.lease_seconds): time.sleep(.25)
    except (ValueError,TypeError,ImportError) as exc: parser.exit(2,str(exc)+'\n')
    print(json.dumps(result,allow_nan=False))

if __name__=='__main__': main()
