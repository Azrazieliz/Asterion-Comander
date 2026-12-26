import csv
import json
import os
import tempfile
from pathlib import Path

def write_output(path, rows, fmt, schema, overwrite=False):
    target = Path(path)
    if target.exists() and not overwrite:
        raise ValueError("output exists; choose a different path or explicitly allow overwrite")
    if not target.parent.is_dir():
        raise ValueError("output directory does not exist")
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", newline="", dir=target.parent, prefix=".derived-", delete=False) as stream:
            temporary = Path(stream.name)
            if fmt == "json":
                json.dump(rows, stream, ensure_ascii=False, allow_nan=False, indent=2)
                stream.write("\n")
            elif fmt in ("csv", "tsv"):
                fields = list(schema)
                fields.extend(sorted(set().union(*(row.keys() for row in rows)) - set(fields)))
                if not fields:
                    raise ValueError("original output record schema is empty")
                for row in rows:
                    if any(isinstance(v, (dict, list)) for v in row.values()):
                        raise ValueError("structured output fields require JSON output")
                writer = csv.DictWriter(stream, fieldnames=fields, delimiter="," if fmt == "csv" else "\t", extrasaction="raise")
                writer.writeheader()
                writer.writerows(rows)
            else:
                raise ValueError("unsupported original output format")
            stream.flush()
            os.fsync(stream.fileno())
        if overwrite:
            os.replace(temporary, target)
            temporary = None
        else:
            # Atomically publish without clobbering a file created concurrently.
            os.link(temporary, target)
            temporary.unlink()
            temporary = None
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
