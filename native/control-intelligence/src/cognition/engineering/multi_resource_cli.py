import argparse
import json
import sqlite3
from .coordinator import Coordinator

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--database", required=True)
    ops = parser.add_subparsers(dest="action", required=True)
    enqueue = ops.add_parser("enqueue")
    enqueue.add_argument("--input", required=True)
    for action in ("status", "run", "cancel", "recover"):
        sub = ops.add_parser(action)
        sub.add_argument("job")
    approve = ops.add_parser("approve")
    approve.add_argument("job")
    approve.add_argument("stage")
    approve.add_argument("digest")
    args = parser.parse_args()
    try:
        worker = Coordinator(args.database)
        if args.action == "enqueue":
            result = worker.enqueue(json.loads(args.input))
        elif args.action == "approve":
            result = worker.approve(args.job, args.stage, args.digest)
        elif args.action == "run":
            result = worker.run_approved(args.job)
        else:
            result = getattr(worker, args.action)(args.job)
        print(json.dumps(result, ensure_ascii=False))
        return 0
    except (ValueError, TypeError, sqlite3.Error) as error:
        print(json.dumps({"ok": False, "error": str(error)}))
        return 1

if __name__ == "__main__":
    raise SystemExit(main())
