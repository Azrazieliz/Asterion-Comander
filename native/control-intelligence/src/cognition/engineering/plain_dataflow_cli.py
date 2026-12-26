import argparse
import csv
import json
from pathlib import Path
from .pipeline import run
from .schema import SPEC

def main():
    parser = argparse.ArgumentParser(description="Run the original-purpose typed dataflow source project.")
    parser.add_argument("--source", action="append", required=True, metavar="NAME=PATH",
                        help="Named original input source: " + ", ".join(sorted(SPEC["sources"])))
    parser.add_argument("--output", required=True)
    parser.add_argument("--overwrite", action="store_true", help="Explicitly replace an existing output file.")
    args = parser.parse_args()
    try:
        inputs = {}
        for item in args.source:
            name, marker, path = item.partition("=")
            if not marker or not name or not path or name in inputs:
                raise ValueError("each named source must be supplied exactly once")
            inputs[name] = path
        output_path = Path(args.output).resolve()
        if any(output_path == Path(path).resolve() for path in inputs.values()):
            raise ValueError("output must not overwrite an original input source")
        result = run(inputs, args.output, args.overwrite)
        print(json.dumps({"ok": True, **result}, ensure_ascii=False))
        return 0
    except (ValueError, OSError, TypeError, OverflowError, csv.Error) as error:
        print(json.dumps({"ok": False, "error": str(error)}, ensure_ascii=False))
        return 1

if __name__ == "__main__":
    raise SystemExit(main())
