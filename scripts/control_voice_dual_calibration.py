#!/usr/bin/env python3
"""Bind a complete original-source dual acoustic fit to its separate original
calibration partition. Never read independent evaluation or issue acceptance.
Uses exact official corpus archives, fit plan, feature bytes and frozen model.
"""
import argparse,hashlib,json
from pathlib import Path
from control_voice_score_manifest import sha,within,seal,score_rows
from control_voice_minilibrispeech_prepare import ARCHIVES

def load(path):return json.loads(path.read_text(encoding="utf-8"))
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--cohort",required=True,type=Path);p.add_argument("--archives",required=True,type=Path)
    p.add_argument("--model",required=True,type=Path);p.add_argument("--model-sha256",required=True)
    p.add_argument("--fit-plan",default="native-fit-plan.json");p.add_argument("--feature-manifest",default="native-fit-features.json")
    p.add_argument("--features",default="native-fit-features.bin");p.add_argument("--label",default="dual-joint")
    args=p.parse_args();root=args.cohort.resolve(strict=True);archives=args.archives.resolve(strict=True)
    if not args.label or not all(c.isalnum() or c in "-_" for c in args.label):raise ValueError("Exact bounded candidate label")
    model_path=args.model.resolve(strict=True)
    if args.model.is_symlink() or not model_path.is_relative_to(root) or sha(model_path)!=args.model_sha256:raise ValueError("Frozen cohort-local candidate identity changed")
    model=load(model_path);audit=load(root/"original-source-receipt.json");source=load(root/"source-plan.json")
    if (source!=audit["sourcePlan"] or sha(root/"source-plan.json")!=audit["sourcePlanSha256"] or
        source.get("schema")!="asterion.control.minilibrispeech-original-cohort/1" or source.get("officialSource")!="https://openslr.org/31/" or
        source.get("license")!="CC BY 4.0" or audit.get("activationAuthorized") is not False or
        sha(root/"CHAPTERS.TXT")!=source["chapterMetadataSha256"] or sha(root/"LICENSE.TXT")!=source["licenseSha256"]):
        raise ValueError("Changed original corpus identity")
    for name,expected in ARCHIVES.items():
        path=archives/name;pin=source["sourceArchives"][name]
        if path.is_symlink() or not path.is_file() or path.stat().st_size!=pin["bytes"] or sha(path)!=pin["sha256"] or pin["officialMd5"]!=expected:
            raise ValueError("Changed official original archive")
        with path.open("rb") as stream:
            if hashlib.file_digest(stream,"md5").hexdigest()!=expected:raise ValueError("Official checksum changed")
    plan_path=within(root,args.fit_plan);plan=load(plan_path);plan_pin=sha(plan_path)
    manifest_path=within(root,args.feature_manifest);manifest=load(manifest_path);manifest_pin=sha(manifest_path)
    features=within(root,args.features)
    packed=model.get("packed_parameters")
    if packed is not None:
        weight_path=model_path.parent/"candidate-weights.f32"
        if model.get("parameters") not in (None,[]) or packed.get("filename")!=weight_path.name or packed.get("encoding")!="little-endian-f32" or type(packed.get("parameter_count")) is not int or packed["parameter_count"]<1 or weight_path.is_symlink() or not weight_path.is_file() or weight_path.stat().st_size!=packed["parameter_count"]*4 or sha(weight_path)!=packed.get("sha256"):
            raise ValueError("Exact compact acoustic candidate weights changed")
    replay=model.get("source_replay_acquisition")
    visits_valid=model["actual_source_visits"]==len(plan["fit"])*model["completed_epochs"]
    if replay is not None:
        counts=replay.get("completedEpochVisits",[]);orders=replay.get("completedSchedules",[]);digests=replay.get("completedScheduleDigests",[])
        original_groups={r["evidence"]["id"]:r["evidence"]["sourceGroup"] for r in plan["fit"]}
        expected_roles=[]
        for row in manifest["rows"]:
            expected_roles.append({"source:"+original_groups[row["id"]]}|{"g:"+c for c in row["text"]}|{"p:"+c for c in row["phoneLabels"]})
        all_roles=set().union(*expected_roles)
        visits_valid=(replay.get("schema")=="asterion.control.actual-fit-selective-replay/1" and replay.get("fitPlanSha256")==plan_pin and replay.get("completeOriginalFirstPass") is True
            and replay.get("selectionAndHeldLabelsUsed") is False and replay.get("actualRowsWithObservedLoss")==len(plan["fit"]) and replay.get("requiredRoleCount")==len(all_roles)
            and len(counts)==len(orders)==len(digests)==model["completed_epochs"] and bool(counts) and counts[0]==len(plan["fit"]) and sum(counts)==model["actual_source_visits"])
        if visits_valid:
            for count,order,digest in zip(counts,orders,digests):
                if not isinstance(order,list) or count!=len(order) or order!=sorted(set(order)) or any(type(i) is not int or not 0<=i<len(expected_roles) for i in order) or hashlib.sha256(json.dumps(order,separators=(",",":")).encode()).hexdigest()!=digest or set().union(*(expected_roles[i] for i in order))!=all_roles:
                    visits_valid=False;break
    if (model.get("schema")!="asterion.control.original-dual-temporal-conv/1" or model["fit_plan_sha256"]!=plan_pin or
        model["feature_manifest_sha256"]!=manifest_pin or model["actual_source_rows"]!=len(plan["fit"]) or model["completed_epochs"]<1 or
        not visits_valid or model["optimizer_updates"]<1 or
        manifest.get("schema")!="asterion.control.original-dual-temporal-conv-fit-export/1" or manifest["fitPlanSha256"]!=plan_pin or
        manifest["heldEvaluationOpened"] is not False or manifest["heldCalibrationOpened"] is not False or
        manifest["featureContract"]["fitOnly"] is not True or features.stat().st_size!=manifest["featureBytes"] or
        sha(features)!=manifest["featureSha256"] or plan["permissionManifestSha256"]!=sha(root/"fit-permissions.json")):
        raise ValueError("Complete original-source fit and frozen candidate required")
    fit=audit["admitted"]["fit"];rows=manifest["rows"]
    if len(fit)!=len(plan["fit"]) or len(rows)!=len(fit):raise ValueError("Incomplete fit source membership")
    originals={r["id"]:r for r in fit}
    if len(originals)!=len(fit):raise ValueError("Duplicate original record")
    offset=0
    with features.open("rb") as stream:
        for i,entry in enumerate(plan["fit"]):
            e=entry["evidence"];row=rows[i];original=originals[e["id"]]
            for k in ("id","sourceSha256","transcriptSha256"):
                if not(e[k]==row[k]==original[k]):raise ValueError("Changed original source fit identity")
            if row["sourcePcmSha256"]!=original["sourcePcmSha256"] or e["sourceRoot"]!=original["sourceRoot"] or row["offset"]!=offset:
                raise ValueError("Changed original fit source scope")
            if row["frames"]<=0 or row["frames"]>1500 or hashlib.sha256(row["text"].encode()).hexdigest()!=e["transcriptSha256"]:
                raise ValueError("Changed original fit label")
            n=row["frames"]*manifest["featureContract"]["width"];raw=stream.read(n)
            if len(raw)!=n or hashlib.sha256(raw).hexdigest()!=row["featureSha256"]:raise ValueError("Changed exact native feature row")
            offset+=n
        if stream.read(1) or offset!=manifest["featureBytes"]:raise ValueError("Unaccounted feature bytes")
    # Open only the separate presealed development calibration source after
    # the complete model and all fit evidence are checked. Do not read eval.
    observed,permissions=score_rows(root,plan,audit,"calibration")
    permission_file=root/f"calibration-{args.label}-score-permissions.json"
    manifest_file=root/f"calibration-{args.label}-score-manifest.json"
    if permission_file.exists() or manifest_file.exists():raise ValueError("New exact calibration receipt required")
    permission_pin=seal(permission_file,permissions)
    prepared={"schema":"asterion.control.temporal-score-manifest/1","purpose":"calibration","fitPlanSha256":plan_pin,
              "permissionManifestSha256":permission_pin,"artifactSha256":args.model_sha256,"fitFeatureManifestSha256":manifest_pin,"rows":observed}
    pin=seal(manifest_file,prepared)
    print(json.dumps({"state":"exact_dual_candidate_calibration_prepared","manifestSha256":pin,
                      "calibrationRows":len(observed),"evaluationOpened":False,
                      "recognitionAcquired":False,"activationAuthorized":False}))
if __name__=="__main__":main()
