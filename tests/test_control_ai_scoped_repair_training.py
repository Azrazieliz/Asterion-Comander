import pytest

from scripts.control_ai_scoped_repair_training import derive, span, splice, request


@pytest.mark.parametrize("old,new", [
    ("def f():\n    return 1\n", "def f():\n    return 2\n"),
    ("def f():\n    return 1\n", "def f():\n    x = 1\n    return x\n"),
    ("def f():\n    x = 1\n    return x\n", "def f():\n    return x\n"),
    ("def f():\n    x = 1\n    return x\n", "def f():\n    x = 1\n"),
])
def test_exact_edit_projection(old, new):
    item = derive({"input": old, "target": new, "goal": "fix behavior"})
    assert splice(item, item["replacement"]) == new
    assert "REPLACEMENT:" in request(item)


def test_source_outside_window_is_preserved_and_preimage_checked():
    item = span({"input": "a = 1\nb = 2\nc = 3\n", "goal": "update b"}, 2, 2)
    assert splice(item, "b = 4") == "a = 1\nb = 4\nc = 3\n"
    with pytest.raises(ValueError, match="preimage"):
        splice({**item, "input": "a = 1\nb = 5\nc = 3\n"}, "b = 4")
    with pytest.raises(ValueError, match="invalid_replacement"):
        splice(item, "")
