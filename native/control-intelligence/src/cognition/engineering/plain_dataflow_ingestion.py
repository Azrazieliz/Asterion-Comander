import csv
import json
from .validation import normalize_row

def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate original JSON field: " + key)
        result[key] = value
    return result

def read_source(path, contract):
    fmt = contract["format"]
    fields = contract["fields"]
    result = []
    with open(path, "r", encoding="utf-8-sig", newline="") as stream:
        if fmt == "json":
            rows = json.load(stream, object_pairs_hook=unique_pairs, parse_constant=lambda _: (_ for _ in ()).throw(ValueError("nonfinite original number")))
            if not isinstance(rows, list):
                raise ValueError("original JSON input must be an array of records")
            for number, row in enumerate(rows, start=1):
                try:
                    result.append(normalize_row(row, fields))
                except ValueError as error:
                    raise ValueError(f"original input row {number}: {error}") from error
        elif fmt in ("csv", "tsv"):
            reader = csv.reader(stream, delimiter="," if fmt == "csv" else "\t", strict=True)
            header = next(reader, None)
            if not header or any(not h for h in header) or len(set(header)) != len(header):
                raise ValueError("original tabular header missing or duplicated")
            if not set(fields).issubset(header):
                raise ValueError("original typed source header missing required fields")
            for number, values in enumerate(reader, start=2):
                if len(values) != len(header):
                    raise ValueError(f"source row {number} has unexpected column count")
                try:
                    result.append(normalize_row(dict(zip(header, values)), fields, textual=True))
                except ValueError as error:
                    raise ValueError(f"original input row {number}: {error}") from error
        else:
            raise ValueError("unsupported original local input format")
    return result
