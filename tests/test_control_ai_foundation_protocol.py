import json

import pytest

from scripts.control_ai_foundation_trial import line_proposal, line_schema


FILES = [
    {"file": "scripts/a.py", "sha256": "a" * 64, "source": "before\r\nvalue\r\nafter\r\n"},
    {"file": "scripts/b.py", "sha256": "b" * 64, "source": "outside\nvalue"},
]
TASK = {"task_id": "test-reviewed-edit"}
WINDOWS = ((2, 3), (2, 2))


def edit(file=0, first=2, last=2, new=None):
    return {"file": file, "first_line": first, "last_line": last, "new_lines": new or ["next"]}


def test_originals_and_line_boundaries_are_preserved():
    response = json.dumps({"edits": [edit(new=["first", "second"]), edit(file=1)]})
    candidate = json.loads(line_proposal(response, TASK, FILES, WINDOWS))
    assert candidate["files"] == [
        {"path": "scripts/a.py", "expected_sha256": "a" * 64,
         "replacement": "before\r\nfirst\r\nsecond\r\nafter\r\n"},
        {"path": "scripts/b.py", "expected_sha256": "b" * 64, "replacement": "outside\nnext"},
    ]
    assert line_schema(FILES)["schema"]["properties"]["edits"]["items"]["properties"]["file"]["enum"] == [0, 1]


@pytest.mark.parametrize("edits", [
    [edit(file=2)], [edit(first=1)], [edit(last=4)],
    [edit(new=["one\ntwo"])], [edit(last=3), edit(first=3, last=3)],
])
def test_outside_and_overlapping_spans_are_rejected(edits):
    with pytest.raises(ValueError):
        line_proposal(json.dumps({"edits": edits}), TASK, FILES, WINDOWS)
