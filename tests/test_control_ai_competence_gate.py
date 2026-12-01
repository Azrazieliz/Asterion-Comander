import json

import pytest

from scripts.control_ai_competence_gate import changes, response_edits, unique_json

FILES = [
    {"file": "scripts/a.py", "sha256": "a" * 64, "source": "a = 1\nb = 2\nc = 3\n"},
    {"file": "scripts/b.py", "sha256": "b" * 64, "source": "def f():\n    return 1\n"},
]
TASK = {"task_id": "test-reviewed-competence"}


def edit(before="b = 2", after="b = 4", file="scripts/a.py"):
    return {"file": file, "before": before, "after": after}


def test_exact_multifile_proposal_preserves_originals():
    response = {"edits": [edit("c = 3", "c = 5"), edit(),
                         edit("return 1", "return 2", "scripts/b.py")]}
    result = changes(response, TASK, FILES)
    assert result["files"] == [
        {"path": "scripts/a.py", "expected_sha256": "a" * 64,
         "replacement": "a = 1\nb = 4\nc = 5\n"},
        {"path": "scripts/b.py", "expected_sha256": "b" * 64,
         "replacement": "def f():\n    return 2\n"},
    ]
    assert FILES[0]["source"] == "a = 1\nb = 2\nc = 3\n"


@pytest.mark.parametrize("edits", [
    [edit(file="tests/test_a.py")], [edit("missing", "value")],
    [edit(" = ", " = 2")], [edit("b = 2\nc = 3", "b = 5"), edit()],
    [edit(after="b = 2")], [edit(after="b = (")],
])
def test_bad_proposals_cannot_execute(edits):
    with pytest.raises(ValueError):
        changes({"edits": edits}, TASK, FILES)


def test_native_tool_and_literal_json_are_same_verified_protocol():
    args = {"edits": [edit()]}
    fn = {"type": "function", "function": {"name": "submit_edits", "arguments": json.dumps(args)}}
    choice = {"finish_reason": "tool_calls", "message": {"tool_calls": [fn]}}
    assert response_edits({"choices": [choice]}) == (args, "native_tool")
    literal = {"finish_reason": "stop", "message": {"content": json.dumps(args)}}
    assert response_edits({"choices": [literal]}) == (args, "literal_json")
    for bad in [
        {**choice, "finish_reason": "length"},
        {**choice, "message": {"tool_calls": [fn, fn]}},
        {**choice, "message": {"tool_calls": [{"type": "function", "function": {"name": "shell", "arguments": "{}"}}]}},
    ]:
        with pytest.raises(ValueError):
            response_edits({"choices": [bad]})
    with pytest.raises(ValueError, match="duplicate_json_key"):
        unique_json('{"edits":[],"edits":[]}')
