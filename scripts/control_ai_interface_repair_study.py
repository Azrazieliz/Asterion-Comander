"""Measure generated interfaces with the production Java parser and behavioral probes."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess

from scripts.control_ai_compound import NativeModel


def object_schema(fields, optional=()):
    return {"type": "object", "properties": fields, "additionalProperties": False,
            "required": [key for key in fields if key not in optional]}


def interface_schema():
    # The full recursive grammar stalled before the first token in this native build.
    # Constrain the envelope and validate the complete tree in actual Java.
    return object_schema({"version": {"const": 1}, "title": {"type": "string"},
                          "state": {"type": "object"}, "layout": {"type": "object"}})


def flat_schema():
    text, integer = {"type": "string"}, {"type": "integer"}
    required = {"parent": integer}
    components = {
        "column": {}, "row": {}, "panel": {}, "text": {"label": text},
        "value": {"label": text, "formula": text, "unit": text},
        "range": {"label": text, "field": text}, "when": {"formula": text},
        "set": {"label": text, "field": text, "formula": text},
        "event": {"label": text, "name": text},
    }
    nodes = [object_schema({**required, "type": {"const": kind}, **fields})
             for kind, fields in components.items()]
    return object_schema({"title": text,
                          "inputs": {"type": "array", "items": object_schema(
                              {"name": text, "min": integer, "max": integer, "initial": integer}),
                              "minItems": 1, "maxItems": 7},
                          "nodes": {"type": "array", "items": {"anyOf": nodes}, "minItems": 1, "maxItems": 22}})


def assemble_flat(reply):
    state = {}
    for raw in reply["inputs"]:
        field = dict(raw)
        name = field.pop("name")
        if name in state:
            raise ValueError("duplicate_interface_input")
        state[name] = field
    nodes = []
    group = {"column", "row", "panel", "when"}
    for index, row in enumerate(reply["nodes"]):
        node = dict(row)
        parent = node.pop("parent")
        if type(parent) is not int or (parent != -1 if index == 0 else not 0 <= parent < index):
            raise ValueError("parent_must_reference_existing_group")
        if node["type"] in group:
            node["children"] = []
        if index:
            nodes[parent]["children"].append(node)
        nodes.append(node)
    return {"version": 1, "title": reply["title"], "state": state, "layout": nodes[0]}


GUIDE = """Generate one interactive Asterion interface as JSON, version 1.
State holds only adjustable inputs, named with min, max and initial integers.
Use a range with the name of an existing state field. Value nodes present a label
and an arithmetic formula string. Formulae support + - * / % ^, parentheses and
$field. Preserve measured constants exactly. A when node shows its children when
its arithmetic result is greater than zero. A set node updates an existing field
to its formula value. An event node records a requested user interaction.
Choose an informative layout and show meaningful explanatory text.
"""

FLAT_GUIDE = """
Use a flat node list with zero-based indices. The first node is a column with
parent -1. Every other node has the integer index of its container as parent.
Containers column, row, panel and when may have children. A when node shows its
children if its arithmetic formula is positive. Use only integers in input
ranges and $inputName in formulas. Numeric constants belong in formulas.
An unrelated example of the wire structure is
{"title":"Shelf size","inputs":[{"name":"shelves","min":1,"max":5,"initial":2}],
 "nodes":[{"parent":-1,"type":"column"},{"parent":0,"type":"range","label":"Shelves","field":"shelves"},
 {"parent":0,"type":"value","label":"Capacity","formula":"$shelves * 9","unit":"books"}]}.
Choose all labels, container structure, state, formulas and events for the actual task.
"""


def run(args):
    native = NativeModel(args.endpoint, 6144, 700)
    flat = getattr(args, "flat", False)
    schema = flat_schema() if flat else interface_schema()
    for case in ("transfer-estimate", "batch-build", "cache-simulation"):
        raw = json.loads((args.evidence / (case + ".json")).read_text())
        spec = args.evidence / (case + ".spec.json")
        java = ["java", "-cp", str(args.classes), "com.asterion.control.AssistantInterfaceTest"]
        first = subprocess.run([*java, str(spec), case], capture_output=True, text=True, timeout=30)
        diagnostic = (first.stdout or first.stderr).splitlines()[0]
        prompt = ((FLAT_GUIDE + "\nTask: " + raw["question"]) if flat else
                  (GUIDE + "\nTask: " + raw["question"] + "\nActual validator result: " + diagnostic +
                   "\nPrevious draft: " + raw["content"] + "\nReturn the corrected complete interface."))
        result = native.infer(prompt, schema)
        stage = "flat" if flat else "correction"
        corrected = args.evidence / (case + "." + stage + ".spec.json")
        try:
            document = json.dumps(assemble_flat(json.loads(result["content"]))) if flat else result["content"]
            corrected.write_text(document + "\n")
            test = subprocess.run([*java, str(corrected), case], capture_output=True, text=True, timeout=30)
        except (ValueError, IndexError, KeyError, TypeError) as invalid:
            test = subprocess.CompletedProcess([], 1, "", repr(invalid))
        receipt = {"case": case, "request": prompt, "schema": schema, "response": result,
                   "test_exit": test.returncode, "test_output": test.stdout + test.stderr,
                   "passed": result["finish_reason"] == "stop" and test.returncode == 0}
        (args.evidence / (case + "." + stage + ".json")).write_text(json.dumps(receipt, indent=2) + "\n")
        print(case, receipt["passed"], (test.stdout or test.stderr).splitlines()[0], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--evidence", type=Path, required=True)
    parser.add_argument("--classes", type=Path, required=True)
    parser.add_argument("--flat", action="store_true")
    run(parser.parse_args())
