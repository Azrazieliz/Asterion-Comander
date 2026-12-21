"""Stable isolated auth and allowed-root settings before API module imports."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
os.environ.setdefault('ASTERION_API_TOKEN','test-asterion-token-abcdefghijklmnopqrstuvwxyz')
os.environ.setdefault('ASTERION_REMOTE_ROOT',str(Path(__file__).resolve().parents[1]))

# Tests must never create or reuse the owner's production diagnostics journal.
_diagnostic_sandbox = TemporaryDirectory(prefix="control-test-diagnostics-")
os.environ["ASTERION_DIAGNOSTIC_ROOT"] = _diagnostic_sandbox.name
