from scripts.control_ai_localized_repair_training import function_spans, region, verify_generated


def test_extract_exact_decorated_method():
    code = "class C:\n    @staticmethod\n    def f(x):\n        return x + 1\n"
    spans = function_spans(code)
    assert region(code, spans["C.f"]) == "@staticmethod\ndef f(x):\n    return x + 1\n"


def test_duplicate_declarations_are_excluded():
    assert "f" not in function_spans("def f(): pass\ndef f(): pass\n")


def test_invalid_candidate_never_reaches_runner():
    case = {"symbol": "C.f"}
    assert verify_generated(case, "")["error"] == "empty_generation"
    assert verify_generated(case, "def wrong(): pass")["error"] == "wrong_reviewed_declaration"
    assert verify_generated(case, "def f(")["error"] == "candidate_source_syntax_failed"
