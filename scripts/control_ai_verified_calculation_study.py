"""Run the two real calculator and sequential native expert comparison cases."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

from scripts.control_ai_compound import NativeModel
from scripts.control_ai_compound_fixture import CONTEXT, resident

CASES = (
    ("rail-weights",
     "Six freight cars weigh 13 tonnes each when empty. Three carry 24 tonnes each and two carry 15 tonnes each. The locomotive weighs 41 tonnes. Give the total number of tonnes as an integer only.",
     "221", "^[0-9]{1,8}$"),
    ("fr-calculation",
     "La réserve contient 86 litres. Après prélèvement de 19 litres, on remet la moitié du prélèvement dans la cuve. Réponds uniquement avec la valeur, au format français avec une virgule décimale.",
     "76,5", "^[0-9]{1,8},[0-9]{1,4}$"),
)


def schema(properties):
    return {"type": "object", "additionalProperties": False, "properties": properties,
            "required": list(properties)}


def save(path, value):
    temporary = path.with_suffix(".pending")
    temporary.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    temporary.replace(path)


def receipt_digest(original, operation, exit_code, output):
    return hashlib.sha256((original + "\0" + operation + "\0" + str(exit_code) + "\0" + output).encode()).hexdigest()


def calculate(args, model, key, original):
    prompt = ("Use the existing local calculator. Express the whole arithmetic task as a single expression "
              "with decimal numbers and + - * / % ^ parentheses. Return the requested JSON for the Calculate "
              "action.\n\nOriginal user request:\n" + original)
    output = model.infer(prompt, schema({"operation": {"const": "calculate"},
                                        "expression": {"type": "string"}}))
    action = json.loads(output["content"])
    if (output["finish_reason"] == "length" or set(action) != {"operation", "expression"}
            or action["operation"] != "calculate" or not isinstance(action["expression"], str)
            or any(c in action["expression"] for c in "\r\n")):
        raise ValueError("invalid_calculator_operation")
    operation = "```asterion_calculation\nexpression|" + action["expression"] + "\n```"
    tool = subprocess.run(["java", "-cp", str(args.classes.resolve()),
                           "com.asterion.control.VerifiedCalculationStudy"],
                          input=operation, text=True, capture_output=True, timeout=5, check=False)
    record_id = receipt_digest(original, operation, tool.returncode, tool.stdout)
    path = args.out / (key + "-calculator.json")
    save(path, {"case": key, "original": original, "receipt_sha256": record_id, "request": output,
                "encoded_operation": operation, "tool_output": tool.stdout, "tool_exit": tool.returncode})
    return path


def answer(model, original, pattern, receipt=None):
    prompt = ("Answer the original question in the requested exact number format. Return the number in the "
              "answer field.\n" + original)
    if receipt is not None:
        expected = receipt_digest(original, receipt["encoded_operation"],
                                  receipt["tool_exit"], receipt["tool_output"])
        if (receipt["original"] != original or receipt["tool_exit"] != 0 or
                receipt["receipt_sha256"] != expected):
            raise ValueError("calculator_receipt_not_verified")
        prompt += "\nActual verified arithmetic tool result with the same task provenance:\n" + receipt["tool_output"]
    result = model.infer(prompt, schema({"answer": {"type": "string", "pattern": pattern}}))
    decoded = json.loads(result["content"]) if result["finish_reason"] != "length" else {}
    return prompt, result, decoded.get("answer")


def run(args):
    args.out.mkdir(parents=True, exist_ok=True)
    results = []
    with resident(args, "qwen35", "direct-and-calculation-expert") as endpoint:
        for key, original, expected, pattern in CASES:
            model = NativeModel(endpoint, CONTEXT, 42)
            prompt, raw, text = answer(model, original, pattern)
            results.append({"mode": "direct", "case": key, "prompt": prompt,
                            "raw": raw, "answer": text, "passed": text == expected})
            calculate(args, NativeModel(endpoint, CONTEXT, 160), key, original)
    with resident(args, "lfm3", "answer-expert") as endpoint:
        model = NativeModel(endpoint, CONTEXT, 42)
        for key, original, expected, pattern in CASES:
            receipt = json.loads((args.out / (key + "-calculator.json")).read_text(encoding="utf-8"))
            prompt, raw, text = answer(model, original, pattern, receipt)
            results.append({"mode": "compound", "case": key, "receipt_sha256": receipt["receipt_sha256"],
                            "prompt": prompt, "raw": raw, "answer": text, "passed": text == expected})
    report = {"cases": results, "direct_passes": sum(row["mode"] == "direct" and row["passed"] for row in results),
              "compound_passes": sum(row["mode"] == "compound" and row["passed"] for row in results)}
    save(args.out / "comparison.json", report)
    print(json.dumps({k: v for k, v in report.items() if k != "cases"}), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for option in ("server", "models", "classes", "out"):
        parser.add_argument("--" + option, type=Path, required=True)
    run(parser.parse_args())
