"""Local receipts for commands executed by the original Control API."""

import json
import os
import re
from hashlib import sha256
from pathlib import Path
from tempfile import NamedTemporaryFile


def fingerprint(command: str, cwd: Path) -> str:
    return sha256(json.dumps([command, str(cwd)]).encode("ascii")).hexdigest()


def read_receipt(logs: Path, job_id: str) -> dict | None:
    if not re.fullmatch(r"[0-9a-f]{32}", job_id):
        return None
    try:
        value = json.loads((logs / f"{job_id}.receipt.json").read_text(encoding="utf-8"))
    except FileNotFoundError:
        return None
    if (not isinstance(value, dict) or value.get("id") != job_id
            or not isinstance(value.get("fingerprint"), str)
            or value.get("status") not in ("outcome_unknown", "finished")
            or (value["status"] == "finished" and type(value.get("exit_code")) is not int)):
        raise ValueError("Invalid managed command receipt")
    return value


def reserve(logs: Path, job_id: str, command_hash: str) -> None:
    # Reserve the identity before any subprocess can start. Exclusive creation
    # also protects against a second API process briefly overlapping startup.
    with (logs / f"{job_id}.receipt.json").open("x", encoding="utf-8") as out:
        json.dump({"id": job_id, "fingerprint": command_hash,
                   "status": "outcome_unknown", "exit_code": None}, out)
        out.flush()
        os.fsync(out.fileno())


def finish(logs: Path, job_id: str, command_hash: str, pid: int, exit_code: int) -> None:
    destination = logs / f"{job_id}.receipt.json"
    temporary = None
    try:
        with NamedTemporaryFile(mode="w", encoding="utf-8", dir=logs, delete=False) as out:
            temporary = Path(out.name)
            json.dump({"id": job_id, "fingerprint": command_hash, "pid": pid,
                       "status": "finished", "exit_code": exit_code}, out)
            out.flush()
            os.fsync(out.fileno())
        os.replace(temporary, destination)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
