#!/usr/bin/env python3
"""Compare two signed Control APK files offline. This never checks or touches a device."""
import argparse
import json
from pathlib import Path
import re

if __package__:
    from .control_ai_release_pack import _OWNER_CERT, _tool_output
    from .control_owner_maintenance import blob
else:
    from control_ai_release_pack import _OWNER_CERT, _tool_output
    from control_owner_maintenance import blob

PACKAGE = "com.asterion.control"
HEX_DIGEST = re.compile(r"[a-f0-9]{64}")
SIGNER = re.compile(r"(?m)^\s*(?:Signer #\d+|V[234](?:\.\d+)? Signer):?\s+"
                    r"certificate SHA-256 digest:\s*([0-9a-fA-F]{64})\s*$")
VERSION_LABEL = r"A: (?:android|http://schemas\.android\.com/apk/res/android):(versionCodeMajor|versionCode)"
VERSION_ATTRIBUTE = re.compile(VERSION_LABEL + r"(?:\((0x[0-9a-fA-F]+)\))?=(.+?)"
                               r'(?: \(Raw: ".*"\))?')


def file_identity(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError("Provide regular non-symlink APK files")
    st = path.stat()
    return st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns


def pinned_file(path, expected):
    if not isinstance(expected, str) or not HEX_DIGEST.fullmatch(expected):
        raise ValueError("Both inputs require external pinned SHA-256 values")
    key = file_identity(path)
    found = blob(path)
    if found["sha256"] != expected:
        raise ValueError("An APK does not match its independently pinned SHA-256")
    if file_identity(path) != key:
        raise ValueError("An APK changed during its identity check")
    return key, found


def compiled_integer(value):
    if re.fullmatch(r"[0-9]{1,10}", value):
        return int(value)
    legacy = re.fullmatch(r"(?:\(type 0x1[01]\)\s*)?(0x[0-9a-fA-F]{1,8})", value)
    return int(legacy[1], 16) if legacy else None


def manifest_version(tree):
    fields = {}
    root = False
    for raw in tree.splitlines():
        line = raw.lstrip()
        if line.startswith("E: "):
            if root:
                break  # Only the manifest root's own attributes count.
            if line[3:].split(" ", 1)[0] != "manifest":
                raise ValueError("Expected the compiled Control manifest root")
            root = True
        if not root or not line.startswith("A: "):
            continue
        if re.match(VERSION_LABEL + r"(?=[=(\s]|$)", line) is None:
            continue
        match = VERSION_ATTRIBUTE.fullmatch(line)
        if match is None:
            raise ValueError("Unknown compiled versionCode/major attribute")
        name, resource, value = match.groups()
        expected_id = {"versionCode": 0x0101021B, "versionCodeMajor": 0x01010576}[name]
        if name in fields or not resource or int(resource, 16) != expected_id:
            raise ValueError("Ambiguous compiled " + name)
        fields[name] = compiled_integer(value)
    low = fields.get("versionCode")
    if type(low) is not int or not 1 <= low <= 0x7FFFFFFF:
        raise ValueError("Missing or invalid compiled versionCode")
    # Android combines versionCodeMajor with versionCode. Control does not
    # issue those two-part versions; never compare only their low bits.
    if fields.get("versionCodeMajor", 0) != 0:
        raise ValueError("Unsupported nonzero or unreadable versionCodeMajor")
    return low


def inspect(path, apksigner, aapt):
    printout = _tool_output(apksigner, "verify", "--print-certs", path)
    if {digest.lower() for digest in SIGNER.findall(printout)} != {_OWNER_CERT}:
        raise ValueError("APK does not have the allowed original signing certificate")
    badging = _tool_output(aapt, "dump", "badging", path)
    packages = [line for line in badging.splitlines() if line.startswith("package: ")]
    row = re.fullmatch(r"package: name='com\.asterion\.control' versionCode='([0-9]{1,10})'"
                       r" versionName='([0-9]+\.[0-9]+\.[0-9]+)'( .*)?", packages[0]) if len(packages) == 1 else None
    if row is None or re.search(r"\s(?:split|splitName)=", row[3] or "") or "application-debuggable" in badging:
        raise ValueError("Expected a signed, non-debuggable nonsplit Control APK")
    option = ["--file"] if Path(aapt).stem.lower().startswith("aapt2") else []
    compiled = manifest_version(_tool_output(aapt, "dump", "xmltree", path, *option, "AndroidManifest.xml"))
    if int(row[1]) != compiled:
        raise ValueError("Badging disagrees with compiled versionCode")
    return {"versionCode": compiled, "versionName": row[2]}


def verify_upgrade(candidate, candidate_sha256, incumbent, incumbent_sha256, apksigner, aapt):
    candidate, incumbent = Path(candidate), Path(incumbent)
    paths = (candidate, incumbent)
    before = [pinned_file(path, pin) for path, pin in zip(paths, (candidate_sha256, incumbent_sha256))]
    metadata = [inspect(path, apksigner, aapt) for path in paths]
    for path, (key, content) in zip(paths, before):
        if file_identity(path) != key or blob(path) != content or file_identity(path) != key:
            raise ValueError("An APK changed during signed upgrade preflight")
    outgoing, donor = metadata
    if not 943 < outgoing["versionCode"] <= 999_999_999:
        raise ValueError("Candidate needs a native release versionCode above 943 and at most nine digits")
    if outgoing["versionCode"] <= donor["versionCode"]:
        raise ValueError("Candidate versionCode must strictly exceed the offline incumbent versionCode")
    return {"schema": "asterion.control.owner-offline-upgrade/1", "applicationId": PACKAGE,
            "commonSignerSha256": _OWNER_CERT, "candidate": dict(before[0][1], **outgoing),
            "incumbentArtifact": dict(before[1][1], **donor), "offlineComparisonPassed": True,
            "installedIncumbentVerified": False, "candidateReleaseQualified": False, "installAuthorized": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate-apk", type=Path, required=True)
    parser.add_argument("--candidate-sha256", required=True)
    parser.add_argument("--incumbent-apk", type=Path, required=True, help="offline donor file, not live installed evidence")
    parser.add_argument("--incumbent-sha256", required=True)
    parser.add_argument("--apksigner", required=True)
    parser.add_argument("--aapt", required=True)
    args = parser.parse_args()
    print(json.dumps(verify_upgrade(args.candidate_apk, args.candidate_sha256, args.incumbent_apk,
                                    args.incumbent_sha256, args.apksigner, args.aapt), sort_keys=True))


if __name__ == "__main__":
    main()
