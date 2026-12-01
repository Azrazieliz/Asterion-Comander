"""Read an explicitly scoped project at the current or a pinned Git revision."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from asterion_remote.repository_context import RepositoryContext
from asterion_remote.repository_retrieval import RepositoryEmbedding, retrieve


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True, type=Path)
    parser.add_argument("--project", required=True)
    parser.add_argument("--commit")
    parser.add_argument("--scope", required=True, action="append")
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--read", nargs=3, metavar=("FILE", "FIRST", "LAST"))
    actions.add_argument("--symbols")
    actions.add_argument("--find-symbol")
    actions.add_argument("--search")
    parser.add_argument("--embedding-endpoint")
    parser.add_argument("--limit", type=int, default=4)
    parser.add_argument("--reranker-directory",type=Path)
    parser.add_argument("--reranker-tokenizer-sha256")
    args = parser.parse_args()
    context = RepositoryContext(args.root, args.project, args.commit, args.scope)
    if args.read is not None:
        path, first, last = args.read
        result = context.read(path, int(first), int(last))
    elif args.symbols is not None:
        result = {"project": context.project, "commit": context.commit,
                  "path": args.symbols, "symbols": context.symbols(args.symbols)}
    elif args.find_symbol is not None:
        result = {"project": context.project, "commit": context.commit,
                  "matches": context.find_symbol(args.find_symbol, limit=args.limit)}
    elif args.search is not None:
        if args.embedding_endpoint is None:
            parser.error("--search requires --embedding-endpoint")
        reranker=None
        if args.reranker_directory is not None or args.reranker_tokenizer_sha256 is not None:
            if args.reranker_directory is None or args.reranker_tokenizer_sha256 is None:
                parser.error("reranking requires both reviewed model directory and tokenizer digest")
            from asterion_remote.repository_reranker import RepositoryReranker
            reranker=RepositoryReranker(args.reranker_directory,args.reranker_tokenizer_sha256)
        result = retrieve(context, args.search, RepositoryEmbedding(args.embedding_endpoint),
                          limit=args.limit,reranker=reranker)
    else:
        result = context.catalog()
    print(json.dumps(result, ensure_ascii=True, indent=2))


if __name__ == "__main__":
    main()
