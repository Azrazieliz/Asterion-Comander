"""Explicit command-line worker; no ambient network execution on import."""
from __future__ import annotations
import argparse, asyncio, json, sys
from desktop_effect_jobs import Journal
from desktop_effect_runtime import fetch

async def worker(journal, once):
    while True:
        result=await asyncio.to_thread(journal.execute_one, fetch)
        if result is not None: print(json.dumps(result,ensure_ascii=False),flush=True)
        if once: return
        if result is None: await asyncio.sleep(0.5)

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--db",required=True)
    ops=parser.add_subparsers(dest="command",required=True)
    ops.add_parser("prepare")
    enq=ops.add_parser("enqueue");enq.add_argument("--approved-request-digest",required=True)
    status=ops.add_parser("status");status.add_argument("id")
    cancel=ops.add_parser("cancel");cancel.add_argument("id")
    run=ops.add_parser("worker");run.add_argument("--execute-reviewed-network",action="store_true");run.add_argument("--once",action="store_true")
    args=parser.parse_args();journal=Journal(args.db)
    if args.command=="prepare":
        print(json.dumps(journal.prepare(json.load(sys.stdin)),ensure_ascii=False))
    elif args.command=="enqueue":
        print(journal.enqueue(json.load(sys.stdin),args.approved_request_digest))
    elif args.command=="status":
        print(json.dumps(journal.snapshot(args.id),ensure_ascii=False))
    elif args.command=="cancel":
        print(journal.cancel(args.id))
    elif args.command=="worker":
        if not args.execute_reviewed_network:
            parser.error("explicit authorization to execute previously approved GET jobs required")
        asyncio.run(worker(journal,args.once))
if __name__=="__main__":
    main()
