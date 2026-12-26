import argparse
import inspect
import json
import sqlite3
from .operations import OPERATIONS

def main() -> int:
    parser = argparse.ArgumentParser(description="Manage the original objective's persisted records and event history.")
    parser.add_argument("--database", required=True, help="Local persistent application database.")
    commands = parser.add_subparsers(dest="command", required=True)
    for name, operation in sorted(OPERATIONS.items()):
        command = commands.add_parser(name, help=name.replace("-", " "))
        command.add_argument("--data", help="Alternative exact named JSON input.")
        for parameter in inspect.signature(operation).parameters.values():
            if parameter.name == "db":
                continue
            command.add_argument("--" + parameter.name.replace("_", "-"), dest="field_" + parameter.name,
                                 help="Required" if parameter.default is inspect.Parameter.empty else "Optional")
    args = parser.parse_args()
    try:
        operation = OPERATIONS[args.command]
        signature = inspect.signature(operation)
        data = {} if args.data is None else json.loads(args.data)
        if not isinstance(data, dict) or "db" in data:
            raise ValueError("expected named JSON input")
        for parameter in signature.parameters.values():
            if parameter.name == "db":
                continue
            supplied = getattr(args, "field_" + parameter.name, None)
            if supplied is not None:
                if parameter.name in data:
                    raise ValueError("field supplied twice: " + parameter.name)
                data[parameter.name] = supplied
            if parameter.default is inspect.Parameter.empty and parameter.name not in data:
                raise ValueError("missing required --" + parameter.name.replace("_", "-"))
        bound = signature.bind(args.database, **data)
        result = operation(*bound.args, **bound.kwargs)
        print(json.dumps({"ok": True, "result": result}, ensure_ascii=False))
        return 0
    except (ValueError, TypeError, sqlite3.Error) as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=False))
        return 1

if __name__ == "__main__":
    raise SystemExit(main())
