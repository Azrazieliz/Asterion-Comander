import argparse
import inspect
import json
import sqlite3
from .operations import OPERATIONS

def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--database", required=True)
    parser.add_argument("command", choices=sorted(OPERATIONS))
    parser.add_argument("--data", default="{}")
    args = parser.parse_args()
    try:
        operation = OPERATIONS[args.command]
        data = json.loads(args.data)
        if not isinstance(data, dict) or "db" in data:
            raise ValueError("expected named JSON input")
        bound = inspect.signature(operation).bind(args.database, **data)
        result = operation(*bound.args, **bound.kwargs)
        print(json.dumps({"ok": True, "result": result}, ensure_ascii=False))
        return 0
    except (ValueError, TypeError, sqlite3.Error) as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=False))
        return 1

if __name__ == "__main__":
    raise SystemExit(main())
