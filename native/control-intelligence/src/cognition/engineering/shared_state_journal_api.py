"""Exact original source-operation command surface. Persistence is never
opened until a caller explicitly supplies a local journal path and command."""
import argparse
import asyncio
import json
import sys
from pathlib import Path
from event_journal import EventJournal

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("--journal")
    commands=parser.add_subparsers(dest="action",required=True)
    commands.add_parser("describe")
    init=commands.add_parser("initialize")
    init.add_argument("session")
    submit=commands.add_parser("submit")
    submit.add_argument("session")
    submit.add_argument("event_identity")
    submit.add_argument("operation")
    process=commands.add_parser("process")
    process.add_argument("session")
    process.add_argument("--background",action="store_true")
    parallel=commands.add_parser("process-independent")
    parallel.add_argument("session")
    parallel.add_argument("--workers",type=int,required=True)
    status=commands.add_parser("snapshot")
    status.add_argument("session")
    args=parser.parse_args()
    contract=json.loads(Path(__file__).with_name("event_journal_contract.json").read_text())
    if args.action=="describe":
        print(json.dumps({"state":contract["stateShape"],"operations":contract["actualOriginalCommandInterfaces"],"requiresExplicitJournalPath":True,"parallelSchedule":contract.get("actualOriginalParallelStateScheduling")},ensure_ascii=False))
        return
    if not args.journal:
        parser.error("--journal is required for an explicit local state command")
    journal=EventJournal(args.journal)
    if args.action=="initialize":
        journal.initialize(args.session,json.load(sys.stdin))
        result=journal.snapshot(args.session)
    elif args.action=="submit":
        if not any(row["actualCommandIdentity"]==args.operation for row in contract["actualOriginalCommandInterfaces"]):
            parser.error("unknown original source operation")
        result={"sequence":journal.submit(args.session,args.event_identity,{"operation":args.operation,"arguments":json.load(sys.stdin)})}
    elif args.action=="process":
        result=asyncio.run(journal.process_one_async(args.session)) if args.background else journal.process_one(args.session)
    elif args.action=="process-independent":
        result=asyncio.run(journal.process_independent_async(args.session,args.workers))
    else:
        result=journal.snapshot(args.session)
    print(json.dumps(result,ensure_ascii=False,allow_nan=False))

if __name__=="__main__":
    main()
