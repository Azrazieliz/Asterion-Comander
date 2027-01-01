"""Local Control worker action for a reviewed Nexus source correction.

qualify --package <export> --package-sha <sha256> --approval <reviewed profile>
        --approval-sha <sha256> runs original target + regression tests and
        independently runs the same tests on the exact candidate.
activate/rollback --package ... --reviewed-receipt <exact last receipt digest>
        CAS changes only the previously approved local development branch.
No action signs, pushes, installs or modifies a checked-out branch. A paired
Android control reads the durable receipt through its authenticated worker
catalog. An unavailable pinned offline toolchain is a blocker, not evidence.
"""
from pathlib import Path
import argparse
import json
import sys

ROOT = Path(__file__).resolve().parents[1]
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from asterion_remote.nexus_improvement_gate import NexusImprovementGate, _read_known_json, identity


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["qualify", "activate", "rollback"])
    parser.add_argument("--repository", required=True, help="Local Git repository selected by owner")
    parser.add_argument("--isolated", required=True, help="Private disposable candidate and verification workspace")
    parser.add_argument("--package", required=True, help="Exact Android reviewed candidate export")
    parser.add_argument("--package-sha", required=True)
    parser.add_argument("--approval")
    parser.add_argument("--approval-sha")
    parser.add_argument("--reviewed-receipt")
    args = parser.parse_args()
    package = _read_known_json(args.package, args.package_sha)
    gate = NexusImprovementGate(args.repository, args.isolated)
    if args.action == "qualify":
        if not args.approval or not args.approval_sha or args.reviewed_receipt:
            parser.error("qualify requires separately reviewed approval file and SHA")
        approval = _read_known_json(args.approval, args.approval_sha)
        result = gate.qualify(package, approval, package_sha=args.package_sha, approval_sha=args.approval_sha)
    else:
        if not args.reviewed_receipt or args.approval or args.approval_sha:
            parser.error("activation or rollback requires the exact separately reviewed receipt digest")
        result = gate.transition(identity(package), args.reviewed_receipt, args.action)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
