#!/usr/bin/env python3
"""Bind a complete original native fit to its presealed speech partition.

This creates score/permission manifests only. It cannot change fitted weights,
read a calibration label into the fit plan, substitute a protected recording,
sign model acceptance, or use evaluation to choose a development gate.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re


def sha(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def exact_json(path: Path, expected: str):
    if not re.fullmatch(r"[a-f0-9]{64}", expected) or sha(path) != expected:
        raise ValueError(f"Exact retained JSON pin changed: {path.name}")
    return json.loads(path.read_text(encoding="utf-8"))


def within(root: Path, relative: str) -> Path:
    p = Path(relative)
    if p.is_absolute() or any(part in ("", ".", "..") for part in p.parts):
        raise ValueError("Exact original cohort-relative path required")
    target = root / p
    if not target.is_file() or target.is_symlink() or not target.resolve().is_relative_to(root):
        raise ValueError("Original source escaped its cohort")
    return target


def seal(path: Path, value) -> str:
    with path.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(value, out, ensure_ascii=False, separators=(",", ":"))
        out.write("\n")
        out.flush()
        os.fsync(out.fileno())
    return sha(path)


def score_rows(root: Path, plan: dict, audit: dict, purpose: str):
    source = json.loads((root / f"{purpose}-source-evidence.json").read_text(encoding="utf-8"))
    rows = source["rows"]
    if source.get("partition") != purpose or rows != audit["admitted"][purpose]:
        raise ValueError("Sealed original held-out source evidence changed")
    excluded = {e["id"]: e for e in plan["excluded"] if e["partition"] == purpose}
    if not rows or len(excluded) != len(rows) or {r["id"] for r in rows} != set(excluded):
        raise ValueError("Every presealed held-out recording must be scored")
    permissions, out = [], []
    for row in rows:
        bound = excluded[row["id"]]
        for field in ("partition","id","sourceSha256","pcmSha256","sourcePcmSha256","speakerId","sourceGroup"):
            if row[field] != bound[field]:
                raise ValueError("Protected held-out source substitution")
        if row["kind"] != "human" or not row["audioFile"].startswith(purpose+"/") or not row["transcriptFile"].startswith(purpose+"/"):
            raise ValueError("Separate original human held-out source required")
        if sha(within(root,row["audioFile"])) != row["sourceSha256"] or sha(within(root,row["transcriptFile"])) != row["transcriptSha256"]:
            raise ValueError("Held-out original bytes differ from the audited source")
        permissions.append({"permissionId":row["permissionId"],"sourceRoot":row["sourceRoot"],
                            "sourceSha256":row["sourceSha256"],"permittedUse":purpose})
        evidence = {k: row[k] for k in ("id","sourceRoot","sourceSha256","pcmSha256","transcriptSha256",
                                        "speakerId","sourceGroup","permissionId","kind")}
        evidence.update({"permittedUse":purpose,"startSample":0,"endSample":row["samples"],"labelKind":"utterance_text"})
        out.append({"audioFile":row["audioFile"],"transcriptFile":row["transcriptFile"],"evidence":evidence,
                    "sourcePcmSha256":row["sourcePcmSha256"]})
    return out, {"schema":"asterion.control.acoustic-permissions/1","authorizedSources":permissions}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cohort", type=Path, required=True)
    parser.add_argument("--audit-sha256", required=True)
    parser.add_argument("--fit-plan", default="native-fit-plan.json", help="Exact cohort-relative completed native fit plan")
    parser.add_argument("--checkpoint", type=Path, required=True)
    parser.add_argument("--checkpoint-sha256", required=True)
    parser.add_argument("--purpose", choices=("calibration","evaluation"), required=True)
    parser.add_argument("--output-label", default="", help="Optional distinct candidate label; original manifests are never overwritten")
    parser.add_argument("--calibrated-dir", type=Path)
    parser.add_argument("--calibrated-manifest-sha256")
    args = parser.parse_args()
    root = args.cohort.resolve(strict=True)
    if args.output_label and not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}",args.output_label):
        raise ValueError("Exact bounded scoring candidate label required")
    stem=args.purpose+("-"+args.output_label if args.output_label else "")
    permissions_path=root/f"{stem}-score-permissions.json"
    manifest_path=root/f"{stem}-score-manifest.json"
    if permissions_path.exists() or manifest_path.exists():
        raise ValueError("New scoring manifest and permission files required")
    audit = exact_json(root/"original-source-receipt.json",args.audit_sha256)
    source_plan = audit["sourcePlan"]
    if source_plan.get("schema") == "asterion.control.minilibrispeech-original-cohort/1":
        # The official Mini LibriSpeech distribution exposes its original
        # chapter metadata in the training archive (not a second dev copy).
        # Verify the exact published packages and their pre-audio source plan;
        # never manufacture a second identical metadata acquisition.
        archive_directory = root.parent / "archives"
        expected = {"train-clean-5.tar.gz":"5df7d4e78065366204ca6845bb08f490",
                    "dev-clean-2.tar.gz":"6d7ab67ac6a1d2c993d050e16d61080d"}
        if (source_plan.get("officialSource") != "https://openslr.org/31/" or
                source_plan.get("license") != "CC BY 4.0" or
                source_plan.get("selectionBeforeWaveformOrTranscriptRead") is not True or
                exact_json(root/"source-plan.json",audit["sourcePlanSha256"]) != source_plan or
                sha(root/"CHAPTERS.TXT") != source_plan.get("chapterMetadataSha256") or
                sha(root/"LICENSE.TXT") != source_plan.get("licenseSha256") or
                set(source_plan.get("sourceArchives",{})) != set(expected)):
            raise ValueError("Official Mini LibriSpeech source identity changed")
        for name, md5 in expected.items():
            path = archive_directory/name
            pin = source_plan["sourceArchives"][name]
            if path.is_symlink() or path.stat().st_size != pin["bytes"] or sha(path) != pin["sha256"] or pin["officialMd5"] != md5:
                raise ValueError("Official original archive changed")
            with path.open("rb") as stream:
                if hashlib.file_digest(stream, "md5").hexdigest() != md5:
                    raise ValueError("Official raw archive checksum changed")
        audit_work_ok = True
    else:
        audit_work_ok = source_plan["chapterMetadata"]["bothExactCopiesIdentical"] is True
    if not audit_work_ok or audit["activationAuthorized"] is not False:
        raise ValueError("Audited original work identities and unactivated source receipt required")
    fit_path = within(root,args.fit_plan)
    fit_pin = sha(fit_path)
    plan = json.loads(fit_path.read_text(encoding="utf-8"))
    if plan["permissionManifestSha256"] != sha(root/"fit-permissions.json"):
        raise ValueError("Original fit permission metadata changed")
    if len(plan["fit"]) != len(audit["admitted"]["fit"]):
        raise ValueError("Audited fit recording extent changed")
    audit_fit = {r["id"]:r for r in audit["admitted"]["fit"]}
    for fit in plan["fit"]:
        e = fit["evidence"];row = audit_fit[e["id"]]
        for key in ("sourceRoot","sourceSha256","pcmSha256","transcriptSha256","speakerId","sourceGroup","permissionId"):
            if row[key] != e[key]:
                raise ValueError("Audited fit identity differs from native fit plan")
    checkpoint = args.checkpoint.resolve(strict=True)
    if not checkpoint.is_relative_to(root):
        raise ValueError("Exact local cohort checkpoint required")
    base = exact_json(checkpoint/"manifest.json",args.checkpoint_sha256)
    if (base["schema"]!="asterion.control.temporal-checkpoint/2" or base["planSha256"]!=fit_pin or
            base["visits"]!=len(plan["fit"])*plan["epochs"] or base["updates"]!=((len(plan["fit"])+plan["batchSize"]-1)//plan["batchSize"])*plan["epochs"]):
        raise ValueError("Incomplete or changed native fit cannot open a protected scoring partition")
    for filename,key in (("inference.bin","inferenceSha256"),("optimizer.bin","optimizerSha256"),
                         ("evidence.json","evidenceSha256"),("receipt.json","receiptSha256")):
        if sha(checkpoint/filename)!=base[key]:
            raise ValueError("Retained fitted checkpoint bytes changed")
    artifact = base["inferenceSha256"]
    artifact_file = None
    if args.purpose=="evaluation":
        if args.calibrated_dir is None or args.calibrated_manifest_sha256 is None:
            raise ValueError("Independent evaluation requires an exact separate development-calibrated candidate")
        directory=args.calibrated_dir.resolve(strict=True)
        if not directory.is_relative_to(root):
            raise ValueError("Calibrated artifact must remain in the original cohort")
        gate=exact_json(directory/"manifest.json",args.calibrated_manifest_sha256)
        if (gate["schema"]!="asterion.control.temporal-calibration-receipt/1" or gate["baseArtifactSha256"]!=artifact or
                gate["weightsChanged"] is not False or gate["evaluationDataRead"] is not False or
                gate["recognitionAcquired"] is not False or gate["activationAuthorized"] is not False):
            raise ValueError("Exact unaccepted development gate required")
        artifact_file=str((directory/"inference.bin").relative_to(root))
        artifact=sha(directory/"inference.bin")
        if artifact!=gate["artifactSha256"] or sha(directory/"gate.json")!=gate["gateSha256"]:
            raise ValueError("Calibrated original model or development gate changed")
    elif args.calibrated_dir is not None or args.calibrated_manifest_sha256 is not None:
        raise ValueError("Calibration may observe only the complete uncalibrated fitted base")
    rows,permissions=score_rows(root,plan,audit,args.purpose)
    permission_pin=seal(permissions_path,permissions)
    manifest={"schema":"asterion.control.temporal-score-manifest/1","purpose":args.purpose,
              "fitPlanSha256":fit_pin,"baseManifestSha256":args.checkpoint_sha256,"artifactSha256":artifact,
              "artifactFile":artifact_file,"permissionManifestSha256":permission_pin,"rows":rows}
    manifest_pin=seal(manifest_path,manifest)
    print(json.dumps({"state":"exact_scoring_manifest_prepared","purpose":args.purpose,"scoreManifestSha256":manifest_pin,
                      "permissionsSha256":permission_pin,"utterances":len(rows),"independentlyQualified":False,
                      "recognitionAcquired":False,"activationAuthorized":False}))


if __name__=="__main__":
    main()
