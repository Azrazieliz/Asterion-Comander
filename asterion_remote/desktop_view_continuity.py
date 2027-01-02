"""Exact process-local desktop view succession identity, not an auth token."""
from __future__ import annotations

import re

HEADER = "x-asterion-desktop-view"
_IDENTITY = re.compile(r"([0-9a-f]{32})\.([1-9][0-9]{0,18})\Z")


def parse(value: str) -> tuple[str, int]:
    if not isinstance(value, str):
        raise ValueError("Invalid desktop view continuity")
    match = _IDENTITY.fullmatch(value)
    if match is None:
        raise ValueError("Invalid desktop view continuity")
    attempt = int(match[2])
    if attempt > (1 << 63) - 1:
        raise ValueError("Invalid desktop view attempt")
    return match[1], attempt
