import math

def checked_number(value, kind):
    if kind == "integer":
        if type(value) is not int or not -(2**63) <= value <= 2**63 - 1:
            raise ValueError("signed original integer extent exceeded")
        return value
    if type(value) not in (int, float) or not math.isfinite(value):
        raise ValueError("finite original numeric value required")
    return value

def normalize(value, kind, textual=False):
    if kind.startswith("nullable-"):
        if value is None or textual and value == "":
            return None
        kind = kind.removeprefix("nullable-")
    if kind == "string":
        if not isinstance(value, str):
            raise ValueError("original string field required")
        return value
    if kind == "boolean":
        if textual and isinstance(value, str):
            if value.lower() in ("true", "1"):
                return True
            if value.lower() in ("false", "0"):
                return False
        if type(value) is not bool:
            raise ValueError("original boolean field required")
        return value
    if kind == "integer":
        if textual and isinstance(value, str):
            value = int(value)
        return checked_number(value, "integer")
    if kind == "number":
        if textual and isinstance(value, str):
            value = float(value)
        return checked_number(value, "number")
    raise ValueError("unsupported original data field type")

def normalize_row(row, fields, textual=False):
    if not isinstance(row, dict):
        raise ValueError("source record must be a named object")
    result = dict(row)
    for name, kind in fields.items():
        if name not in row:
            raise ValueError("required original field missing: " + name)
        try:
            result[name] = normalize(row[name], kind, textual)
        except (ValueError, TypeError, OverflowError) as error:
            raise ValueError(name + ": " + str(error)) from error
    return result

def validate_rows(rows, fields):
    if not isinstance(rows, list):
        raise ValueError("original stage output must be a record collection")
    for number, row in enumerate(rows, start=1):
        try:
            normalize_row(row, fields)
        except ValueError as error:
            raise ValueError(f"stage output row {number}: {error}") from error
