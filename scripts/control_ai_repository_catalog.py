"""Read an explicitly scoped project at the current or a pinned Git revision."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from asterion_remote.repository_context import RepositoryContext


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True, type=Path)
    parser.add_argument("--project", required=True)
    parser.add_argument("--commit")
    parser.add_argument("--scope", required=True, action="append")
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--read", nargs=3, metavar=("FILE", "FIRST", "LAST"))
    actions.add_argument("--symbols")
    args = parser.parse_args()
    context = RepositoryContext(args.root, args.project, args.commit, args.scope)
    if args.read is not None:
        path, first, last = args.read
        result = context.read(path, int(first), int(last))
    elif args.symbols is not None:
        result = {"project": context.project, "commit": context.commit,
                  "path": args.symbols, "symbols": context.symbols(args.symbols)}
    else:
        result = context.catalog()
    print(json.dumps(result, ensure_ascii=True, indent=2))


if __name__ == "__main__":
    main()
