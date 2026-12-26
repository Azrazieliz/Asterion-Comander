import argparse
import json
import time
from .journal import Journal

def main():
    parser = argparse.ArgumentParser(description='Persistent local background application')
    parser.add_argument('--db', required=True)
    commands = parser.add_subparsers(dest='command',required=True)
    submit = commands.add_parser('submit')
    submit.add_argument('payload')
    submit.add_argument('--retries', type=int, default=0)
    for command in ('status','history','cancel'):
        commands.add_parser(command).add_argument('job')
    worker = commands.add_parser('worker')
    worker.add_argument('--once', action='store_true')
    worker.add_argument('--lease-seconds', type=int, default=300)
    args = parser.parse_args()
    queue = Journal(args.db)
    try:
        if args.command=='submit':
            result={'job': queue.submit(json.loads(args.payload),args.retries)}
        elif args.command=='status':
            result=queue.status(args.job)
        elif args.command=='history':
            result=queue.history(args.job)
        elif args.command=='cancel':
            result={'cancelled':queue.cancel(args.job)}
        elif args.once:
            result={'worked':queue.work_one(args.lease_seconds)}
        else:
            while True:
                if not queue.work_one(args.lease_seconds):
                    time.sleep(.25)
    except (ValueError,TypeError) as exc:
        parser.exit(2,str(exc)+'\n')
    print(json.dumps(result,allow_nan=False))

if __name__=='__main__':
    main()
