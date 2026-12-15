#!/usr/bin/env python3
"""Verify native owner release ABI selection and final packaged SDK bounds."""
import argparse
import json
from pathlib import Path
import re

import control_native_delivery as delivery

SCHEMA = "asterion.control.owner-native-abi-plan/1"


def delivery_pin(value):
    if re.fullmatch(r"[a-f0-9]{64}", value) is None:
        raise argparse.ArgumentTypeError("expected the lowercase SHA-256 of a verified native stage")
    return value


def require_delivery_pin(actual, expected):
    if actual != expected:
        raise ValueError("Verified native stage changed after ABI selection; configure the owner build again")


def owner_abi_plan(report):
    abis = report.get("abis")
    digest = report.get("deliverySha256")
    if (report.get("ok") is not True or report.get("compiledArtifactVerified") is not True
            or report.get("qualificationFixtures") is not False
            or not isinstance(digest, str) or re.fullmatch(r"[a-f0-9]{64}", digest) is None
            or not isinstance(abis, list) or not abis
            or any(abi not in ("arm64-v8a", "x86_64") for abi in abis)
            or len(set(abis)) != len(abis)):
        raise ValueError("No verified non-fixture owner native ABI plan is available")
    return {"schema": SCHEMA, "abiFilters": list(abis), "deliverySha256": digest}


def sdk_argument(value):
    if re.fullmatch(r"[1-9][0-9]{0,9}", value) is None or int(value) > 0x7FFFFFFF:
        raise argparse.ArgumentTypeError("expected a positive, non-preview Gradle SDK API level")
    return int(value)


def verify_packaged_target_sdk(apk, aapt, expected_sdk, verified_apk_sha256):
    from control_ai_release_pack import _tool_output

    badging = _tool_output(aapt, "dump", "badging", apk)
    targets = [line for line in badging.splitlines() if line.startswith("targetSdkVersion:")]
    target = re.fullmatch(r"targetSdkVersion:'([1-9][0-9]{0,9})'", targets[0]) if len(targets) == 1 else None
    if target is None:
        raise ValueError("Owner APK must declare exactly one numeric targetSdkVersion")
    observed = int(target[1])
    if observed != expected_sdk:
        raise ValueError(f"Owner APK targetSdkVersion {observed} does not match Gradle targetSdk {expected_sdk}")
    if delivery.sha(apk) != verified_apk_sha256:
        raise ValueError("Owner APK changed during targetSdkVersion verification")
    return observed


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    plan = sub.add_parser("plan")
    stage = sub.add_parser("verify-stage")
    apk = sub.add_parser("verify-apk")
    apk.add_argument("apk", type=Path)
    for command in (plan, stage, apk):
        command.add_argument("root", type=Path)
        command.add_argument("--readelf")
    for command in (stage, apk):
        command.add_argument("--expect-delivery-sha256", type=delivery_pin, required=True)
    for flag in ("apksigner", "aapt", "version-name"):
        apk.add_argument("--" + flag, required=True)
    apk.add_argument("--version-code", type=int, required=True)
    apk.add_argument("--min-sdk", type=sdk_argument, required=True)
    apk.add_argument("--target-sdk", type=sdk_argument, required=True)
    args = parser.parse_args(argv)
    if args.command == "plan":
        result = owner_abi_plan(delivery.verify_stage(args.root, args.readelf, owner=True))
    elif args.command == "verify-stage":
        result = delivery.verify_stage(args.root, args.readelf, owner=True)
        require_delivery_pin(result.get("deliverySha256"), args.expect_delivery_sha256)
    else:
        if args.min_sdk > args.target_sdk:
            parser.error("the native owner Gradle minimum SDK must not exceed its target SDK")
        # A manifest-only precheck avoids running signer tools for an already
        # stale selection. The original verifier still reopens the actual
        # stage and package, and its own verified digest is checked again.
        require_delivery_pin(delivery.sha(args.root / delivery.MANIFEST), args.expect_delivery_sha256)
        result = delivery.verify_apk(args.apk, args.root, args.apksigner, args.aapt,
                                     args.version_code, args.version_name, args.readelf)
        require_delivery_pin(result.get("deliverySha256"), args.expect_delivery_sha256)
        # ABI loadability alone does not establish the app's install floor.
        minimum = result.get("apkMinSdkVersion")
        if type(minimum) is not int:
            raise ValueError("Verified owner APK is missing its compiled minSdkVersion")
        if minimum != args.min_sdk:
            raise ValueError(f"Owner APK minSdkVersion {minimum} does not match Gradle minSdk {args.min_sdk}")
        target_sdk = verify_packaged_target_sdk(args.apk, args.aapt, args.target_sdk, result.get("apkSha256"))
        result = dict(result, apkTargetSdkVersion=target_sdk)
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
