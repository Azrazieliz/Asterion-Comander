"""Bounds shared by the authenticated Windows API and its private relay."""

from hashlib import sha256

PC_COMMAND_MAX_CHARS = 4000
COMMAND_REQUEST_ID = r"^[A-Za-z0-9][A-Za-z0-9_.-]{2,95}$"
COMMAND_RECEIPTS_CAPABILITY = "command_receipts_v1"


def command_job_id(request_id: str) -> str:
    return sha256(f"control-command/v1:{request_id}".encode("ascii")).hexdigest()[:32]
