import argparse
import json
import sqlite3
from .state import State
from .transitions import transition, available_events

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("event", nargs="*")
    parser.add_argument("--initial")
    parser.add_argument("--database")
    args = parser.parse_args()
    try:
        if args.database is not None:
            if args.initial is not None:
                raise ValueError("cannot substitute supplied state for database")
            from .store import StateStore
            store = StateStore(args.database)
            current = store.read()
            for event in args.event:
                current = store.send(event)
        else:
            current = State() if args.initial is None else State.from_record(json.loads(args.initial))
            for event in args.event:
                current = transition(current, event)
        print(json.dumps({"ok": True, "state": current.to_record(), "availableEvents": available_events(current)}, ensure_ascii=False))
        return 0
    except (ValueError, TypeError, sqlite3.Error) as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=False))
        return 1

if __name__ == "__main__":
    raise SystemExit(main())
