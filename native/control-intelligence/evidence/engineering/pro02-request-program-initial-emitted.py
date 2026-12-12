"""Compile an actual file-owned deterministic request resolver program.

This module emits executable terms for the existing native symbolic VM. The
terms read the pinned file catalog, invoke its acquired language decoder, and
compile every surviving typed interpretation into guarded native operations.
Natural-language meaning is supplied by the file's learned sequence model.
The structural compiler has no keyword rules, stock answers or remote model.
"""
from __future__ import annotations

from copy import deepcopy

from .contracts import OwnedFault


def const(value):
    return {"op": "const", "value": value}


def var(name):
    return {"op": "var", "name": name}


def record(**fields):
    return {"op": "record", "fields": fields}


def array(*items):
    return {"op": "array", "items": list(items)}


def get(value, path, default=...):
    result = {"op": "get", "value": value, "path": path}
    if default is not ...:
        result["default"] = const(default)
    return result


def at(value, key):
    return {"op": "at", "value": value, "key": key}


def bind(bindings, body):
    return {"op": "let", "bindings": [{"name": k, "value": v} for k, v in bindings], "body": body}


def call(name, *args):
    return {"op": "call", "name": name, "args": list(args)}


def compare(operator, left, right):
    result={"op": "compare", "operator": operator, "args": [left, right]}
    if operator in ("lt","le","gt","ge"):
        # Exact ordering uses the actual IEEE significand/exponent and integer
        # numerator/denominator; it does not round wide integers into floats.
        result["numeric"]="exact-real"
    return result


def branch(condition, yes, no):
    return {"op": "if", "condition": condition, "then": yes, "else": no}


def map_(value, name, body):
    return {"op": "map", "value": value, "itemName": name, "body": body}


def filter_(value, name, predicate):
    return {"op": "filter", "value": value, "itemName": name, "body": predicate}


def get_or(value, path, fallback):
    """Evaluate a native expression on absence; get's ordinary default is literal."""
    return {"op": "get", "value": value, "path": path, "default": fallback}


def concat(*args):
    return {"op": "concat", "args": list(args)}


def merge(*args):
    return {"op": "merge", "replace": True, "args": list(args)}


def unique(value):
    return {"op": "unique", "value": value}


def require(condition, value, code):
    return {"op": "assert", "condition": condition, "value": value, "code": code}


def function(parameters, body):
    return {"parameters": parameters, "body": body}


def schema_object(fields):
    properties = {"op": "record", "fields": fields}
    return record(type=const("object"), properties=properties,
                  required={"op": "keys", "value": properties}, additionalProperties=const(False))


def schema_const(value):
    return record(const=value)


def native_role(semantic_id, native_type):
    return {"semantic_id": semantic_id, "native_type": native_type, "schema_revision": "1",
            "shape": [], "unit": None, "frame": None, "orientation": None,
            "range": {"lower": None, "upper": None}, "statuses": ["actual"]}


def resolver_contract(*, decoder=False):
    identity = "asterion.request.decode/1" if decoder else "asterion.request.resolve/1"
    return {"id": identity, "version": 1, "owner_revision": "self",
            "inputs": {"context": native_role("asterion:captured-context", "native:record")},
            "outputs": {"interpretations": native_role("asterion:guarded-interpretations", "native:record")},
            "effects": [], "preconditions": [], "postconditions": [],
            "numeric_policy": "strict-reference-v1", "fidelity": {},
            "reference_checks": ["captured-context", "native-grounding", "unchanged-parameters", "bounded-alternatives"],
            "applicability": "owned-native-request-decoding" if decoder else "owned-native-request-resolution"}


def normalize_catalog(catalog, namespace, records):
    """Require actual field contracts and identities before emitting a closure."""
    catalog = deepcopy(catalog)
    if catalog.get("namespace", namespace) != namespace:
        raise OwnedFault("authority_mismatch", "Resolver catalog belongs to another namespace")
    catalog["namespace"] = namespace
    # The concrete revision is supplied by the authenticated capture at runtime;
    # embedding a revision in its own hashed content would be circular.
    catalog.pop("revision", None)
    catalog.setdefault("query_pointers", [""])
    catalog.setdefault("traversal_roles", [])
    catalog.setdefault("creative_operations", {})
    catalog.setdefault("editable_fields", {})
    catalog.setdefault("protected", {})
    # This switch enables the existing machine-facing K07 catalog in the
    # ordinary owned conversational resolver; it does not create taxonomy UI.
    catalog.setdefault("canonical_maintenance", False)
    required = ("query_limit", "max_query_depth", "max_patch_changes", "permitted_effects", "retention")
    if any(key not in catalog for key in required):
        raise OwnedFault("incomplete_catalog", "Resolver lacks explicit query/edit authority limits")
    if not 0 < catalog["query_limit"] < 100_000 or catalog["max_query_depth"] < 1 or catalog["max_patch_changes"] < 1:
        raise OwnedFault("invalid_catalog", "Resolver query/edit limits")
    indexed = catalog.setdefault("records", {})
    for kind in ("objects", "assertions", "relations", "mechanisms"):
        indexed.setdefault(kind, [])
        for item in indexed[kind]:
            if item["id"] not in records[kind]:
                raise OwnedFault("incomplete_catalog", "Resolver declares an absent native record", kind=kind, id=item["id"])
    permitted = set(catalog["permitted_effects"])
    locations = set()
    for field, declaration in catalog["editable_fields"].items():
        required = ("schema", "kind", "id", "pointer", "authority", "effects", "reconciliation")
        if any(key not in declaration for key in required):
            raise OwnedFault("incomplete_catalog", "Native editable field lacks its actual contract", field=field)
        if declaration["kind"] not in records or declaration["id"] not in records[declaration["kind"]]:
            raise OwnedFault("incomplete_catalog", "Native editable field is absent", field=field)
        if not set(declaration["effects"]) <= permitted:
            raise OwnedFault("authority_mismatch", "Editable field exceeds file effects", field=field)
        pointer = declaration["pointer"]
        if pointer and not pointer.startswith("/"):
            raise OwnedFault("invalid_catalog", "Native field pointer is invalid", field=field)
        location = (declaration["kind"], declaration["id"], pointer)
        if location in locations:
            raise OwnedFault("invalid_catalog", "Two field names authorize the same native mutation", field=field)
        locations.add(location)
        declaration.setdefault("evidence", [])
        declaration.setdefault("preconditions", [])
        declaration.pop("current", None)
    if not any(indexed.values()) and not catalog["editable_fields"] and not catalog["creative_operations"] and not catalog["canonical_maintenance"]:
        raise OwnedFault("incomplete_catalog", "Resolver has no actual operational knowledge")
    return catalog


def _asterion_native_0_fold(values, initial, step):
    if type(values) is not list:
        raise TypeError("native collection")
    for ordinal, element in enumerate(values):
        initial = step(element, ordinal, initial)
    return initial

def _asterion_native_0_kind(value, kind):
    return (kind == "any" or (kind == "null" and value is None) or
            (kind == "object" and type(value) is dict) or
            (kind == "array" and type(value) is list) or
            (kind == "string" and type(value) is str) or
            (kind == "boolean" and type(value) is bool) or
            (kind == "integer" and type(value) is int) or
            (kind == "number" and type(value) in (int, float)))

def _asterion_native_0_match(value, name, kind):
    matched = _asterion_native_0_kind(value, kind)
    return {"matched": matched, "bindings": {name: value} if matched else {}}

def _asterion_native_0_get(value, path, default):
    if type(path) is not str or (path and not path.startswith("/")):
        raise TypeError("native JSON pointer")
    if not path:
        return value
    current = value
    for encoded in path.split("/")[1:]:
        key = encoded.replace("~1", "/").replace("~0", "~")
        if type(current) is dict and key in current:
            current = current[key]
        elif type(current) is list and (key == "0" or (key and key[0] in "123456789" and all(c in "0123456789" for c in key))) and int(key) < len(current):
            current = current[int(key)]
        else:
            if default is not None:
                return default()
            raise KeyError(path)
    return current

def _asterion_native_0_at(value, key):
    if (type(value) is dict and type(key) is str and key in value) or (type(value) is list and type(key) is int and 0 <= key < len(value)):
        return value[key]
    raise KeyError("native index")

def _asterion_native_0_keys(value):
    if type(value) is not dict:
        raise TypeError("native record")
    return sorted(value)

def _asterion_native_0_concat(values):
    if all(type(value) is str for value in values):
        return "".join(values)
    if not all(type(value) is list for value in values):
        raise TypeError("native concatenation")
    return [item for value in values for item in value]

def _asterion_native_0_range(start, end):
    if type(start) is not int or type(end) is not int or start < -(2 ** 63) or end > 2 ** 63 - 1 or start > end:
        raise ValueError("native range")
    return list(range(start, end))

def _asterion_native_0_add(left, right):
    if type(left) is not int or type(right) is not int:
        raise TypeError("native exact integer")
    result = left + right
    if result < -(2 ** 63) or result > 2 ** 64 - 1:
        raise ValueError("native exact integer extent")
    return result

def _asterion_native_0_object(entries):
    if type(entries) is not list:
        raise TypeError("native object entries")
    result = {}
    for entry in entries:
        if type(entry) is not list or len(entry) != 2 or type(entry[0]) is not str:
            raise TypeError("native object entry")
        if entry[0] in result:
            raise ValueError("native duplicate computed key")
        result[entry[0]] = entry[1]
    return result

def _asterion_native_0_require(condition, value, code):
    if type(condition) is not bool:
        raise TypeError("native condition")
    if not condition:
        raise ValueError(code)
    return value()

def _asterion_native_0_integer(left, right, operator):
    if type(left) is not int or type(right) is not int:
        raise TypeError("native exact integer")
    if operator == "add":
        result = left + right
    elif operator == "sub":
        result = left - right
    elif operator == "mul":
        result = left * right
    elif operator == "div":
        result = abs(left) // abs(right)
        if (left < 0) != (right < 0):
            result = -result
    elif operator == "rem":
        result = left % abs(right)
    elif operator == "and":
        result = left & right
    elif operator == "or":
        result = left | right
    elif operator == "xor":
        result = left ^ right
    elif operator in ("shl", "shr"):
        if not 0 <= right < 64:
            raise ValueError("native shift extent")
        result = left << right if operator == "shl" else left >> right
    else:
        raise ValueError("native integer operation")
    if result < -(2 ** 63) or result > 2 ** 64 - 1:
        raise ValueError("native exact integer extent")
    return result

def _asterion_native_0_f0(_asterion_native_0_v0, _asterion_native_0_v1):
    return ((((lambda _asterion_native_0_v2: ((1 if _asterion_native_0_v2 else 0) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v2, "subject", "boolean"), "/matched", None) else _asterion_native_0_v2))(_asterion_native_0_v0) <= (lambda _asterion_native_0_v3: ((1 if _asterion_native_0_v3 else 0) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v3, "subject", "boolean"), "/matched", None) else _asterion_native_0_v3))(_asterion_native_0_v1)) and ((lambda _asterion_native_0_v4: ((1 if _asterion_native_0_v4 else 0) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v4, "subject", "boolean"), "/matched", None) else _asterion_native_0_v4))(_asterion_native_0_v0) >= (lambda _asterion_native_0_v5: ((1 if _asterion_native_0_v5 else 0) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v5, "subject", "boolean"), "/matched", None) else _asterion_native_0_v5))(_asterion_native_0_v1))) if ((_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v0, "subject", "number"), "/matched", None) or _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v0, "subject", "boolean"), "/matched", None)) and (_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v1, "subject", "number"), "/matched", None) or _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v1, "subject", "boolean"), "/matched", None))) else ((_asterion_native_0_fold(_asterion_native_0_v0, True, lambda _asterion_native_0_v6, _asterion_native_0_v7, _asterion_native_0_v8: (_asterion_native_0_v8 and _asterion_native_0_f0(_asterion_native_0_v6, _asterion_native_0_at(_asterion_native_0_v1, _asterion_native_0_v7)))) if (len(_asterion_native_0_v0) == len(_asterion_native_0_v1)) else False) if (_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v0, "subject", "array"), "/matched", None) and _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v1, "subject", "array"), "/matched", None)) else ((_asterion_native_0_fold(_asterion_native_0_keys(_asterion_native_0_v0), True, lambda _asterion_native_0_v9, _asterion_native_0_v10, _asterion_native_0_v11: (_asterion_native_0_v11 and _asterion_native_0_f0(_asterion_native_0_at(_asterion_native_0_v0, _asterion_native_0_v9), _asterion_native_0_at(_asterion_native_0_v1, _asterion_native_0_v9)))) if (_asterion_native_0_keys(_asterion_native_0_v0) in [_asterion_native_0_keys(_asterion_native_0_v1)]) else False) if (_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v0, "subject", "object"), "/matched", None) and _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v1, "subject", "object"), "/matched", None)) else (_asterion_native_0_v0 in [_asterion_native_0_v1]))))

def _asterion_native_0_f1(_asterion_native_0_v12):
    return {"items": (list(_asterion_native_0_v12) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v12, "subject", "string"), "/matched", None) else _asterion_native_0_require(_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v12, "subject", "array"), "/matched", None), lambda: _asterion_native_0_v12, "E_TYPE: collection conversion requires an array or string")), "op": "array"}

def _asterion_native_0_f2(_asterion_native_0_v13, _asterion_native_0_v14):
    return {"key": _asterion_native_0_v14, "op": "at", "value": _asterion_native_0_v13}

def _asterion_native_0_f3(_asterion_native_0_v15, _asterion_native_0_v16):
    return {"bindings": _asterion_native_0_fold(_asterion_native_0_v15, [], lambda _asterion_native_0_v17, _asterion_native_0_v18, _asterion_native_0_v19: (lambda _asterion_native_0_v20: (lambda _asterion_native_0_v21: (lambda _asterion_native_0_v22: (lambda _asterion_native_0_v23: _asterion_native_0_concat([_asterion_native_0_v19, [{"name": _asterion_native_0_v22, "value": _asterion_native_0_v23}]]))(_asterion_native_0_at(_asterion_native_0_v21, 1)))(_asterion_native_0_at(_asterion_native_0_v21, 0)))(_asterion_native_0_require((len(_asterion_native_0_v20) == 2), lambda: _asterion_native_0_v20, "E_TYPE: exact Python unpacking arity")))(_asterion_native_0_v17)), "body": _asterion_native_0_v16, "op": "let"}

def _asterion_native_0_f4(_asterion_native_0_v24, _asterion_native_0_v25, _asterion_native_0_v26):
    return {"condition": _asterion_native_0_v24, "else": _asterion_native_0_v26, "op": "if", "then": _asterion_native_0_v25}

def _asterion_native_0_f5(_asterion_native_0_v27, _asterion_native_0_v28):
    return {"args": (list(_asterion_native_0_v28) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v28, "subject", "string"), "/matched", None) else _asterion_native_0_require(_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v28, "subject", "array"), "/matched", None), lambda: _asterion_native_0_v28, "E_TYPE: collection conversion requires an array or string")), "name": _asterion_native_0_v27, "op": "call"}

def _asterion_native_0_f6(_asterion_native_0_v29, _asterion_native_0_v30, _asterion_native_0_v31):
    return (lambda _asterion_native_0_v32: ((lambda _asterion_native_0_v33: _asterion_native_0_v33)({**(_asterion_native_0_v32), **(_asterion_native_0_object([["numeric", "exact-real"]]))}) if (lambda _asterion_native_0_v39: (False if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v39, "subject", "null"), "/matched", None) else (_asterion_native_0_v39 if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v39, "subject", "boolean"), "/matched", None) else (((_asterion_native_0_v39 < 0) or (_asterion_native_0_v39 > 0)) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v39, "subject", "number"), "/matched", None) else (len(_asterion_native_0_v39) > 0)))))((lambda _asterion_native_0_v34: (lambda _asterion_native_0_v35: (True if _asterion_native_0_fold((_asterion_native_0_keys(_asterion_native_0_v35) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v35, "subject", "object"), "/matched", None) else _asterion_native_0_v35), False, lambda _asterion_native_0_v36, _asterion_native_0_v37, _asterion_native_0_v38: (_asterion_native_0_v38 or _asterion_native_0_f0(_asterion_native_0_v34, _asterion_native_0_v36))) else False))(["lt", "le", "gt", "ge"]))(_asterion_native_0_v29)) else _asterion_native_0_v32))({"args": [_asterion_native_0_v30, _asterion_native_0_v31], "op": "compare", "operator": _asterion_native_0_v29})

def _asterion_native_0_f7(_asterion_native_0_v40):
    return {"args": (list(_asterion_native_0_v40) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v40, "subject", "string"), "/matched", None) else _asterion_native_0_require(_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v40, "subject", "array"), "/matched", None), lambda: _asterion_native_0_v40, "E_TYPE: collection conversion requires an array or string")), "op": "concat"}

def _asterion_native_0_f8(_asterion_native_0_v41):
    return {"op": "const", "value": _asterion_native_0_v41}

def _asterion_native_0_f9(_asterion_native_0_v42, _asterion_native_0_v43):
    return {"body": _asterion_native_0_v43, "parameters": _asterion_native_0_v42}

def _asterion_native_0_f10(_asterion_native_0_v44, _asterion_native_0_v45, _asterion_native_0_v46):
    return (lambda _asterion_native_0_v47: ((lambda _asterion_native_0_v48: _asterion_native_0_v48)({**(_asterion_native_0_v47), **(_asterion_native_0_object([["default", _asterion_native_0_f8(_asterion_native_0_require(_asterion_native_0_at(_asterion_native_0_v46, 0), lambda: _asterion_native_0_at(_asterion_native_0_v46, 1), "E_UNSUPPORTED: Python Ellipsis cannot escape the JSON value profile"))]]))}) if (lambda _asterion_native_0_v49: (False if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v49, "subject", "null"), "/matched", None) else (_asterion_native_0_v49 if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v49, "subject", "boolean"), "/matched", None) else (((_asterion_native_0_v49 < 0) or (_asterion_native_0_v49 > 0)) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v49, "subject", "number"), "/matched", None) else (len(_asterion_native_0_v49) > 0)))))((not (not _asterion_native_0_at(_asterion_native_0_v46, 0)))) else _asterion_native_0_v47))({"op": "get", "path": _asterion_native_0_v45, "value": _asterion_native_0_v44})

def _asterion_native_0_f11(_asterion_native_0_v50, _asterion_native_0_v51, _asterion_native_0_v52):
    return {"body": _asterion_native_0_v52, "itemName": _asterion_native_0_v51, "op": "map", "value": _asterion_native_0_v50}

def _asterion_native_0_f12(_asterion_native_0_v53):
    return {"args": (list(_asterion_native_0_v53) if _asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v53, "subject", "string"), "/matched", None) else _asterion_native_0_require(_asterion_native_0_get(_asterion_native_0_match(_asterion_native_0_v53, "subject", "array"), "/matched", None), lambda: _asterion_native_0_v53, "E_TYPE: collection conversion requires an array or string")), "op": "merge", "replace": True}

def _asterion_native_0_f13(_asterion_native_0_v54):
    return {"fields": _asterion_native_0_v54, "op": "record"}

def _asterion_native_0_f14(_asterion_native_0_v55, _asterion_native_0_v56, _asterion_native_0_v57):
    return {"code": _asterion_native_0_v57, "condition": _asterion_native_0_v55, "op": "assert", "value": _asterion_native_0_v56}

def _asterion_native_0_f15(_asterion_native_0_v58):
    return _asterion_native_0_f13({"const": _asterion_native_0_v58})

def _asterion_native_0_f16(_asterion_native_0_v59):
    return (lambda _asterion_native_0_v60: _asterion_native_0_f13({"additionalProperties": _asterion_native_0_f8(False), "properties": _asterion_native_0_v60, "required": {"op": "keys", "value": _asterion_native_0_v60}, "type": _asterion_native_0_f8("object")}))({"fields": _asterion_native_0_v59, "op": "record"})

def _asterion_native_0_f17(_asterion_native_0_v61):
    return {"op": "unique", "value": _asterion_native_0_v61}

def _asterion_native_0_f18(_asterion_native_0_v62):
    return {"name": _asterion_native_0_v62, "op": "var"}

def _asterion_native_0_entry(_asterion_native_0_v63, _asterion_native_0_v64, _asterion_native_0_v65):
    return (lambda _asterion_native_0_v66: (lambda _asterion_native_0_v67: (lambda _asterion_native_0_v68: (lambda _asterion_native_0_v69: (lambda _asterion_native_0_v70: (lambda _asterion_native_0_v71: (lambda _asterion_native_0_v72: (lambda _asterion_native_0_v73: (lambda _asterion_native_0_v78: (lambda _asterion_native_0_v83: (lambda _asterion_native_0_v88: (lambda _asterion_native_0_v89: (lambda _asterion_native_0_v90: (lambda _asterion_native_0_v91: (lambda _asterion_native_0_v92: (lambda _asterion_native_0_v93: (lambda _asterion_native_0_v94: (lambda _asterion_native_0_v95: (lambda _asterion_native_0_v96: (lambda _asterion_native_0_v97: (lambda _asterion_native_0_v98: (lambda _asterion_native_0_v99: {"body": _asterion_native_0_v99, "functions": _asterion_native_0_v98, "numericPolicy": "strict-reference-v1", "schema": "asterion.program/1"})(_asterion_native_0_f3([["context", {"op": "input", "path": "/context"}], ["catalog", _asterion_native_0_f5("load_catalog", [_asterion_native_0_v70])], ["schema", _asterion_native_0_f5("make_schema", [_asterion_native_0_v70, _asterion_native_0_v71])], ["decoded", {"op": "native.invoke", "request": _asterion_native_0_f13({"inputs": _asterion_native_0_f13({"captured_context": _asterion_native_0_f13({"context": _asterion_native_0_v70, "native_catalog": _asterion_native_0_v71}), "value_schema": _asterion_native_0_f18("schema")}), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8(_asterion_native_0_v65), "revision": _asterion_native_0_v73})}], ["result", _asterion_native_0_f10(_asterion_native_0_f18("decoded"), "/result", [False, None])], ["interpretations", _asterion_native_0_f17({"body": _asterion_native_0_f7([_asterion_native_0_f18("acc"), _asterion_native_0_f5("compile", [_asterion_native_0_f10(_asterion_native_0_f18("candidate"), "/value", [False, None]), _asterion_native_0_v70, _asterion_native_0_v71])]), "initial": _asterion_native_0_f8([]), "itemName": "candidate", "op": "fold", "value": _asterion_native_0_f10(_asterion_native_0_f18("result"), "/values", [False, None])})]], _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v70, "/numeric_policy", [False, None]), _asterion_native_0_f8("strict-reference-v1")), _asterion_native_0_f13({"catalog_hash": {"domain": "owned-request-catalog", "op": "digest", "value": _asterion_native_0_v71}, "complete": _asterion_native_0_f10(_asterion_native_0_f18("result"), "/complete", [False, None]), "context_hash": {"domain": "resolved-context", "op": "digest", "value": _asterion_native_0_v70}, "decode": _asterion_native_0_f10(_asterion_native_0_f18("result"), "/bounded_search", [False, None]), "interpretations": _asterion_native_0_f18("interpretations"), "resolver": _asterion_native_0_f10(_asterion_native_0_v70, "/resolver_revision", [False, None])}), "numeric-policy-mismatch"))))({**(_asterion_native_0_v97), **(_asterion_native_0_object([["compile", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v72, "/kind", [False, None]), _asterion_native_0_f8("canonical")), _asterion_native_0_f5("compile_canonical", [_asterion_native_0_v72, _asterion_native_0_v70, _asterion_native_0_v71]), _asterion_native_0_f1([_asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v72, "/kind", [False, None]), _asterion_native_0_f8("query")), _asterion_native_0_f5("compile_query", [_asterion_native_0_v72, _asterion_native_0_v70, _asterion_native_0_v71]), _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v72, "/kind", [False, None]), _asterion_native_0_f8("edit")), _asterion_native_0_f5("compile_edit", [_asterion_native_0_v72, _asterion_native_0_v70, _asterion_native_0_v71]), _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v72, "/kind", [False, None]), _asterion_native_0_f8("construction")), _asterion_native_0_f5("compile_construction", [_asterion_native_0_v72, _asterion_native_0_v70, _asterion_native_0_v71]), _asterion_native_0_f5("compile_creative", [_asterion_native_0_v72, _asterion_native_0_v70, _asterion_native_0_v71]))))])))]]))}))({**(_asterion_native_0_v96), **(_asterion_native_0_object([["compile_construction", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f3([["descriptor", _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v70, "/construction_actions", [False, None]), _asterion_native_0_f10(_asterion_native_0_v72, "/action", [False, None]))]], _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v72, "/parameters/instruction", [False, None]), _asterion_native_0_f10(_asterion_native_0_v70, "/utterance", [False, None])), _asterion_native_0_f13({"action": _asterion_native_0_f10(_asterion_native_0_v72, "/action", [False, None]), "kind": _asterion_native_0_f8("construction"), "namespace": _asterion_native_0_v67, "parameters": _asterion_native_0_f10(_asterion_native_0_v72, "/parameters", [False, None]), "referents": _asterion_native_0_f17(_asterion_native_0_f10(_asterion_native_0_f18("descriptor"), "/referents", [False, None]))}), "exact-captured-native-construction-intent")))]]))}))({**(_asterion_native_0_v95), **(_asterion_native_0_object([["compile_canonical", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f3([["resolved", {"op": "native.query", "request": _asterion_native_0_f13({"action": _asterion_native_0_f10(_asterion_native_0_v72, "/action", [False, None]), "context": _asterion_native_0_v70, "mode": _asterion_native_0_f8("prepare"), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8("canonicalCatalog"), "revision": _asterion_native_0_v73})}]], _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("resolved"), "/complete", [False, None]), _asterion_native_0_f8(True)), _asterion_native_0_f10(_asterion_native_0_f18("resolved"), "/interpretations", [False, None]), "canonical-resolution-incomplete")))]]))}))({**(_asterion_native_0_v94), **(_asterion_native_0_object([["compile_edit", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f3([["changes", _asterion_native_0_f10(_asterion_native_0_v72, "/changes", [False, None])], ["names", _asterion_native_0_f11(_asterion_native_0_f18("changes"), "change", _asterion_native_0_f10(_asterion_native_0_f18("change"), "/field", [False, None]))], ["targets", _asterion_native_0_f11(_asterion_native_0_f18("changes"), "change", _asterion_native_0_f5("compile_change", [_asterion_native_0_f18("change"), _asterion_native_0_v71]))], ["effects", _asterion_native_0_f5("field_union", [_asterion_native_0_f18("changes"), _asterion_native_0_v71, _asterion_native_0_f8("effects")])], ["allowed", {"body": {"items": [_asterion_native_0_f18("acc"), _asterion_native_0_f6("in", _asterion_native_0_f18("effect"), _asterion_native_0_f10(_asterion_native_0_v71, "/permitted_effects", [False, None]))], "op": "and"}, "initial": _asterion_native_0_f8(True), "itemName": "effect", "op": "fold", "value": _asterion_native_0_f18("effects")}]], _asterion_native_0_f14({"items": [_asterion_native_0_f18("allowed"), _asterion_native_0_f6("eq", {"op": "length", "value": _asterion_native_0_f18("names")}, {"op": "length", "value": _asterion_native_0_f17(_asterion_native_0_f18("names"))})], "op": "and"}, _asterion_native_0_f13({"kind": _asterion_native_0_f8("edit"), "patch": _asterion_native_0_f13({"effects": _asterion_native_0_f18("effects"), "expected_revision": _asterion_native_0_v73, "interpreted_intent": _asterion_native_0_f10(_asterion_native_0_v70, "/utterance", [False, None]), "namespace": _asterion_native_0_v67, "preconditions": _asterion_native_0_f5("field_union", [_asterion_native_0_f18("changes"), _asterion_native_0_v71, _asterion_native_0_f8("preconditions")]), "protected": _asterion_native_0_f10(_asterion_native_0_v71, "/protected", [False, None]), "reconciliation": _asterion_native_0_f5("field_union", [_asterion_native_0_f18("changes"), _asterion_native_0_v71, _asterion_native_0_f8("reconciliation")]), "retention": _asterion_native_0_f10(_asterion_native_0_v71, "/retention", [False, None]), "targets": {"key": _asterion_native_0_f1([_asterion_native_0_f10(_asterion_native_0_f18("item"), "/kind", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("item"), "/id", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("item"), "/pointer", [False, None])]), "op": "sort", "value": _asterion_native_0_f18("targets")}})}), "invalid-or-conflicting-edit")))]]))}))({**(_asterion_native_0_v93), **(_asterion_native_0_object([["field_union", _asterion_native_0_f9(["changes", "catalog", "key"], _asterion_native_0_f17({"body": _asterion_native_0_f7([_asterion_native_0_f18("acc"), _asterion_native_0_f2(_asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v71, "/editable_fields", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("change"), "/field", [False, None])), _asterion_native_0_f18("key"))]), "initial": _asterion_native_0_f8([]), "itemName": "change", "op": "fold", "value": _asterion_native_0_f18("changes")}))]]))}))({**(_asterion_native_0_v92), **(_asterion_native_0_object([["compile_change", _asterion_native_0_f9(["change", "catalog"], _asterion_native_0_f3([["field", _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v71, "/editable_fields", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("change"), "/field", [False, None]))], ["replacement", _asterion_native_0_f10(_asterion_native_0_f18("change"), "/replacement", [False, None])], ["units", _asterion_native_0_f10(_asterion_native_0_f18("field"), "/unit_conversion", [True, None])], ["converted", _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f18("units"), _asterion_native_0_f8(None)), _asterion_native_0_f18("replacement"), _asterion_native_0_f3([["conversion", _asterion_native_0_f2(_asterion_native_0_f18("units"), _asterion_native_0_f10(_asterion_native_0_f18("replacement"), "/unit", [False, None]))]], _asterion_native_0_f4(_asterion_native_0_f10(_asterion_native_0_f18("field"), "/floating", [True, False]), {"float": True, "op": "rational", "scale": _asterion_native_0_f18("conversion"), "value": _asterion_native_0_f10(_asterion_native_0_f18("replacement"), "/value", [False, None])}, {"op": "rational", "scale": _asterion_native_0_f18("conversion"), "value": _asterion_native_0_f10(_asterion_native_0_f18("replacement"), "/value", [False, None])})))]], _asterion_native_0_f13({"authority": _asterion_native_0_f10(_asterion_native_0_f18("field"), "/authority", [False, None]), "evidence": _asterion_native_0_f17(_asterion_native_0_f10(_asterion_native_0_f18("field"), "/evidence", [False, None])), "expected": _asterion_native_0_f10(_asterion_native_0_f18("field"), "/current", [False, None]), "id": _asterion_native_0_f10(_asterion_native_0_f18("field"), "/id", [False, None]), "kind": _asterion_native_0_f10(_asterion_native_0_f18("field"), "/kind", [False, None]), "pointer": _asterion_native_0_f10(_asterion_native_0_f18("field"), "/pointer", [False, None]), "replacement": _asterion_native_0_f18("converted")})))]]))}))({**(_asterion_native_0_v91), **(_asterion_native_0_object([["compile_creative", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f14(_asterion_native_0_f6("ne", _asterion_native_0_f10(_asterion_native_0_v70, "/creative_authorization", [True, None]), _asterion_native_0_f8(None)), _asterion_native_0_f3([["descriptor", _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v71, "/creative_operations", [False, None]), _asterion_native_0_f10(_asterion_native_0_v72, "/operation", [False, None]))]], _asterion_native_0_f13({"inputs": _asterion_native_0_f10(_asterion_native_0_v72, "/inputs", [False, None]), "kind": _asterion_native_0_f8("creative"), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f10(_asterion_native_0_v72, "/operation", [False, None]), "referents": _asterion_native_0_f17(_asterion_native_0_f10(_asterion_native_0_f18("descriptor"), "/referents", [True, []]))})), "creative-not-authorized"))]]))}))({**(_asterion_native_0_v90), **(_asterion_native_0_object([["compile_query", _asterion_native_0_f9(["proposal", "context", "catalog"], _asterion_native_0_f3([["query", _asterion_native_0_f12([_asterion_native_0_f10(_asterion_native_0_v72, "/query", [False, None]), _asterion_native_0_f13({"limit": _asterion_native_0_f10(_asterion_native_0_v71, "/query_limit", [False, None]), "revision": _asterion_native_0_v73})])]], _asterion_native_0_f13({"kind": _asterion_native_0_f8("query"), "namespace": _asterion_native_0_v67, "query": _asterion_native_0_f18("query"), "referents": _asterion_native_0_f1([_asterion_native_0_f10(_asterion_native_0_f18("query"), "/id", [False, None])])})))]]))}))({**(_asterion_native_0_v89), **(_asterion_native_0_object([["make_schema", _asterion_native_0_f9(["context", "catalog"], _asterion_native_0_f3([["queries", _asterion_native_0_f5("query_schemas", [_asterion_native_0_v71])], ["ids", _asterion_native_0_f17({"body": _asterion_native_0_f7([_asterion_native_0_f18("acc"), _asterion_native_0_f11(_asterion_native_0_f2(_asterion_native_0_f18("table"), _asterion_native_0_f8(1)), "entry", _asterion_native_0_f10(_asterion_native_0_f18("entry"), "/id", [False, None]))]), "initial": _asterion_native_0_f8([]), "itemName": "table", "op": "fold", "value": {"op": "entries", "value": _asterion_native_0_f10(_asterion_native_0_v71, "/records", [False, None])}})], ["traversals", _asterion_native_0_f4({"items": [_asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f10(_asterion_native_0_v71, "/traversal_roles", [False, None])}, _asterion_native_0_f8(0)), _asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f18("ids")}, _asterion_native_0_f8(0))], "op": "and"}, _asterion_native_0_f1([_asterion_native_0_f16({"kind": _asterion_native_0_f15(_asterion_native_0_f8("query")), "query": _asterion_native_0_f16({"depth": _asterion_native_0_f13({"maxDigits": _asterion_native_0_f8(4), "maximum": _asterion_native_0_f10(_asterion_native_0_v71, "/max_query_depth", [False, None]), "minimum": _asterion_native_0_f8(1), "type": _asterion_native_0_f8("integer")}), "id": _asterion_native_0_f13({"enum": _asterion_native_0_f18("ids")}), "kind": _asterion_native_0_f15(_asterion_native_0_f8("relations")), "operation": _asterion_native_0_f15(_asterion_native_0_f8("traverse")), "role": _asterion_native_0_f13({"enum": _asterion_native_0_f10(_asterion_native_0_v71, "/traversal_roles", [False, None])})})})]), _asterion_native_0_f8([]))], ["changes", _asterion_native_0_f11({"op": "entries", "value": _asterion_native_0_f10(_asterion_native_0_v71, "/editable_fields", [False, None])}, "entry", _asterion_native_0_f16({"field": _asterion_native_0_f15(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(0))), "replacement": _asterion_native_0_f10(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(1)), "/schema", [False, None])}))], ["edits", _asterion_native_0_f4(_asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f18("changes")}, _asterion_native_0_f8(0)), _asterion_native_0_f1([_asterion_native_0_f16({"changes": _asterion_native_0_f13({"items": _asterion_native_0_f13({"oneOf": _asterion_native_0_f18("changes")}), "maxItems": _asterion_native_0_f10(_asterion_native_0_v71, "/max_patch_changes", [False, None]), "minItems": _asterion_native_0_f8(1), "type": _asterion_native_0_f8("array")}), "kind": _asterion_native_0_f15(_asterion_native_0_f8("edit"))})]), _asterion_native_0_f8([]))], ["creatives", _asterion_native_0_f4(_asterion_native_0_f6("ne", _asterion_native_0_f10(_asterion_native_0_v70, "/creative_authorization", [True, None]), _asterion_native_0_f8(None)), _asterion_native_0_f11({"op": "entries", "value": _asterion_native_0_f10(_asterion_native_0_v71, "/creative_operations", [False, None])}, "entry", _asterion_native_0_f16({"inputs": _asterion_native_0_f10(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(1)), "/input_schema", [False, None]), "kind": _asterion_native_0_f15(_asterion_native_0_f8("creative")), "operation": _asterion_native_0_f15(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(0)))})), _asterion_native_0_f8([]))], ["constructions", _asterion_native_0_f11({"op": "entries", "value": _asterion_native_0_f10(_asterion_native_0_v70, "/construction_actions", [True, {}])}, "entry", _asterion_native_0_f16({"action": _asterion_native_0_f15(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(0))), "kind": _asterion_native_0_f15(_asterion_native_0_f8("construction")), "parameters": _asterion_native_0_f10(_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(1)), "/input_schema", [False, None])}))], ["alternatives", _asterion_native_0_f7([_asterion_native_0_f18("queries"), _asterion_native_0_f18("traversals"), _asterion_native_0_f18("edits"), _asterion_native_0_f18("creatives"), _asterion_native_0_f18("constructions"), _asterion_native_0_f10(_asterion_native_0_v71, "/canonical/schemas", [True, []])])]], _asterion_native_0_f14(_asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f18("alternatives")}, _asterion_native_0_f8(0)), _asterion_native_0_f13({"oneOf": _asterion_native_0_f18("alternatives")}), "no-native-scope")))]]))}))({**(_asterion_native_0_v88), **(_asterion_native_0_object([["query_schemas", _asterion_native_0_f9(["catalog"], {"accumulatorName": "result", "body": _asterion_native_0_f3([["records", {"body": _asterion_native_0_f10(_asterion_native_0_f18("entry"), "/queryable", [True, True]), "itemName": "entry", "op": "filter", "value": _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v71, "/records", [False, None]), _asterion_native_0_f18("kind"))}], ["ids", _asterion_native_0_f11(_asterion_native_0_f18("records"), "entry", _asterion_native_0_f10(_asterion_native_0_f18("entry"), "/id", [False, None]))]], _asterion_native_0_f4(_asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f18("ids")}, _asterion_native_0_f8(0)), _asterion_native_0_f7([_asterion_native_0_f18("result"), _asterion_native_0_f1([_asterion_native_0_f16({"kind": _asterion_native_0_f15(_asterion_native_0_f8("query")), "query": _asterion_native_0_f16({"id": _asterion_native_0_f13({"enum": _asterion_native_0_f18("ids")}), "kind": _asterion_native_0_f15(_asterion_native_0_f18("kind")), "operation": _asterion_native_0_f15(_asterion_native_0_f8("get")), "pointer": _asterion_native_0_f13({"enum": _asterion_native_0_f10(_asterion_native_0_v71, "/query_pointers", [False, None])})})})])]), _asterion_native_0_f18("result"))), "initial": _asterion_native_0_f8([]), "itemName": "kind", "op": "fold", "value": _asterion_native_0_f8(["objects", "assertions", "relations", "mechanisms"])})]]))}))({**(_asterion_native_0_v83), **(_asterion_native_0_object([["load_catalog", _asterion_native_0_f9(["context"], _asterion_native_0_f3([["query", (lambda _asterion_native_0_v84: (lambda _asterion_native_0_v85: (lambda _asterion_native_0_v86: (lambda _asterion_native_0_v87: {"op": "native.query", "request": _asterion_native_0_f13({"id": _asterion_native_0_v85, "kind": _asterion_native_0_v84, "limit": _asterion_native_0_f8(1), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8("get"), "pointer": _asterion_native_0_v86, "revision": _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v87, "/revisions", [False, None]), _asterion_native_0_v67)})})(_asterion_native_0_v70))(_asterion_native_0_f8("/payload")))(_asterion_native_0_f8(_asterion_native_0_v64)))(_asterion_native_0_f8("objects"))], ["stored", _asterion_native_0_f10(_asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_f18("query"), "/records", [False, None]), _asterion_native_0_f8(0)), "/value", [False, None])], ["fields", {"entries": _asterion_native_0_f11({"op": "entries", "value": _asterion_native_0_f10(_asterion_native_0_f18("stored"), "/editable_fields", [False, None])}, "field", _asterion_native_0_f5("read_field", [_asterion_native_0_f18("field"), _asterion_native_0_v70])), "op": "object"}], ["canonical", _asterion_native_0_f4(_asterion_native_0_f10(_asterion_native_0_f18("stored"), "/canonical_maintenance", [True, False]), {"op": "native.query", "request": _asterion_native_0_f13({"mode": _asterion_native_0_f8("conversationSchema"), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8("canonicalCatalog"), "revision": _asterion_native_0_v73})}, _asterion_native_0_f8({"namespaces": [], "schemas": []}))]], _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("stored"), "/namespace", [False, None]), _asterion_native_0_v67), _asterion_native_0_f5("selected_native_catalog", [_asterion_native_0_v70, _asterion_native_0_f12([_asterion_native_0_f18("stored"), _asterion_native_0_f13({"canonical": _asterion_native_0_f18("canonical"), "editable_fields": _asterion_native_0_f18("fields"), "revision": _asterion_native_0_v73})])]), "catalog-owner-mismatch")))]]))}))({**(_asterion_native_0_v78), **(_asterion_native_0_object([["selected_native_catalog", _asterion_native_0_f9(["context", "catalog"], _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v70, "/selection", [True, None]), _asterion_native_0_f8(None)), _asterion_native_0_v71, _asterion_native_0_f3([["handle", _asterion_native_0_f10(_asterion_native_0_v70, "/selection", [False, None])], ["selected", _asterion_native_0_f14({"items": [_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/namespace", [False, None]), _asterion_native_0_v67), _asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/revision", [False, None]), _asterion_native_0_v73)], "op": "and"}, (lambda _asterion_native_0_v79: (lambda _asterion_native_0_v80: (lambda _asterion_native_0_v81: (lambda _asterion_native_0_v82: {"op": "native.query", "request": _asterion_native_0_f13({"id": _asterion_native_0_v80, "kind": _asterion_native_0_v79, "limit": _asterion_native_0_f8(1), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8("get"), "pointer": _asterion_native_0_v81, "revision": _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v82, "/revisions", [False, None]), _asterion_native_0_v67)})})(_asterion_native_0_v70))(_asterion_native_0_f8("")))(_asterion_native_0_f10(_asterion_native_0_f18("handle"), "/object", [False, None])))(_asterion_native_0_f8("objects")), "selected-native-owner-scope")], ["actual", _asterion_native_0_f2(_asterion_native_0_f14(_asterion_native_0_f6("eq", {"op": "length", "value": _asterion_native_0_f10(_asterion_native_0_f18("selected"), "/records", [False, None])}, _asterion_native_0_f8(1)), _asterion_native_0_f10(_asterion_native_0_f18("selected"), "/records", [False, None]), "one-actual-selected-native-object"), _asterion_native_0_f8(0))], ["path", _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/selector", [False, None])], ["native", _asterion_native_0_f10(_asterion_native_0_f18("actual"), _asterion_native_0_f18("path"), [False, None])], ["links", _asterion_native_0_f10(_asterion_native_0_v70, "/text_selection/links", [True, []])], ["records", _asterion_native_0_f10(_asterion_native_0_v71, "/records", [False, None])], ["objects", _asterion_native_0_f10(_asterion_native_0_f18("records"), "/objects", [False, None])], ["already", {"body": _asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("record"), "/id", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/object", [False, None])), "itemName": "record", "op": "filter", "value": _asterion_native_0_f18("objects")}], ["selected_objects", _asterion_native_0_f4(_asterion_native_0_f6("gt", {"op": "length", "value": _asterion_native_0_f18("already")}, _asterion_native_0_f8(0)), _asterion_native_0_f18("objects"), _asterion_native_0_f7([_asterion_native_0_f18("objects"), _asterion_native_0_f1([_asterion_native_0_f13({"id": _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/object", [False, None]), "queryable": _asterion_native_0_f8(True), "type": _asterion_native_0_f10(_asterion_native_0_f18("actual"), "/type", [False, None])})])]))], ["selected_record", _asterion_native_0_f13({"object": _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/object", [False, None]), "path": _asterion_native_0_f18("path"), "type": _asterion_native_0_f10(_asterion_native_0_f18("actual"), "/type", [False, None]), "value": _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_v70, "/text_selection", [True, None]), _asterion_native_0_f8(None)), _asterion_native_0_f18("native"), _asterion_native_0_f10(_asterion_native_0_v70, "/text_selection", [False, None]))})]], _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("actual"), "/id", [False, None]), _asterion_native_0_f10(_asterion_native_0_f18("handle"), "/object", [False, None])), _asterion_native_0_f12([_asterion_native_0_v71, _asterion_native_0_f13({"query_pointers": _asterion_native_0_f17(_asterion_native_0_f7([_asterion_native_0_f10(_asterion_native_0_v71, "/query_pointers", [False, None]), _asterion_native_0_f1([_asterion_native_0_f18("path")]), _asterion_native_0_f11(_asterion_native_0_f18("links"), "link", _asterion_native_0_f10(_asterion_native_0_f18("link"), "/path", [False, None]))])), "records": _asterion_native_0_f12([_asterion_native_0_f18("records"), _asterion_native_0_f13({"objects": _asterion_native_0_f18("selected_objects")})]), "selected_native": _asterion_native_0_f18("selected_record")})]), "selected-native-object"))))]]))}))({**(_asterion_native_0_v66), **(_asterion_native_0_object([["read_field", _asterion_native_0_f9(["entry", "context"], _asterion_native_0_f3([["field", _asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(1))], ["query", (lambda _asterion_native_0_v74: (lambda _asterion_native_0_v75: (lambda _asterion_native_0_v76: (lambda _asterion_native_0_v77: {"op": "native.query", "request": _asterion_native_0_f13({"id": _asterion_native_0_v75, "kind": _asterion_native_0_v74, "limit": _asterion_native_0_f8(1), "namespace": _asterion_native_0_v67, "operation": _asterion_native_0_f8("get"), "pointer": _asterion_native_0_v76, "revision": _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v77, "/revisions", [False, None]), _asterion_native_0_v67)})})(_asterion_native_0_v70))(_asterion_native_0_f10(_asterion_native_0_f18("field"), "/pointer", [False, None])))(_asterion_native_0_f10(_asterion_native_0_f18("field"), "/id", [False, None])))(_asterion_native_0_f10(_asterion_native_0_f18("field"), "/kind", [False, None]))], ["selected", _asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_f18("query"), "/records", [False, None]), _asterion_native_0_f8(0))], ["current", _asterion_native_0_f4(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("field"), "/pointer", [False, None]), _asterion_native_0_f8("")), _asterion_native_0_f18("selected"), _asterion_native_0_f14(_asterion_native_0_f6("eq", _asterion_native_0_f10(_asterion_native_0_f18("selected"), "/present", [False, None]), _asterion_native_0_f8(True)), _asterion_native_0_f10(_asterion_native_0_f18("selected"), "/value", [False, None]), "native-field-missing"))]], _asterion_native_0_f1([_asterion_native_0_f2(_asterion_native_0_f18("entry"), _asterion_native_0_f8(0)), _asterion_native_0_f12([_asterion_native_0_f18("field"), _asterion_native_0_f13({"current": _asterion_native_0_f18("current")})])])))]]))}))(_asterion_native_0_f2(_asterion_native_0_f10(_asterion_native_0_v70, "/revisions", [False, None]), _asterion_native_0_v67)))(_asterion_native_0_at(_asterion_native_0_v69, 2)))(_asterion_native_0_at(_asterion_native_0_v69, 1)))(_asterion_native_0_at(_asterion_native_0_v69, 0)))(_asterion_native_0_require((len(_asterion_native_0_v68) == 3), lambda: _asterion_native_0_v68, "E_TYPE: exact Python unpacking arity")))([_asterion_native_0_f18("context"), _asterion_native_0_f18("catalog"), _asterion_native_0_f18("proposal")]))(_asterion_native_0_f8(_asterion_native_0_v63)))({})

def request_program(namespace, catalog_id, decoder_id):
    """Concrete owned AST; only catalog/decoder semantic identities are bound."""
    return _asterion_native_0_entry(namespace, catalog_id, decoder_id)
