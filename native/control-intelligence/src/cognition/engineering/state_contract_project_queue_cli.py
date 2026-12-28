"""Explicit local submission/observation/worker of the original durable queue."""
import argparse
import json
import sys
import time
from state_contract_queue import CommandQueue
from state_contract_server import request
from system import run
from state_store import step

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--state",required=True)
    parser.add_argument("action",choices=("submit","observe","worker"))
    parser.add_argument("--job")
    args = parser.parse_args()
    queue = CommandQueue(args.state,run,step,request)
    if args.action == "submit":
        print(json.dumps(queue.submit(json.load(sys.stdin)),ensure_ascii=False))
    elif args.action == "observe":
        if not args.job:
            raise ValueError("explicit original job identity required")
        print(json.dumps(queue.observe(args.job),ensure_ascii=False))
    else:
        queue.start()
        try:
            while True:
                time.sleep(1)
        except KeyboardInterrupt:
            queue.stop()

if __name__ == "__main__":
    main()
