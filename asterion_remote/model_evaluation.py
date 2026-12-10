"""Real, resumable offline-first evaluation of Asterion open-weight models.

Streams owner-provided locked HOLDOUT/STRESS JSONL cases to a genuine local
model provider. Does not generate fake successful cases, train on held-out
answers, install models, execute code from test data, or use paid APIs.

Supports millions of scenario records on disk with capped per-call batches;
only actual model responses and deterministic/external judgments are scored.
Results are SHA-bound to the immutable input dataset and model revision.
"""
from __future__ import annotations

import hashlib
import json
import math
import os
import re
import sqlite3
import threading
import time
from decimal import Decimal, InvalidOperation
from pathlib import Path
from typing import Callable

_LOCK=threading.RLock()
_CASE=re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.:-]{3,99}$")
_MODEL=re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.:-]{2,120}$")
_SHA=re.compile(r"^[0-9a-f]{64}$")
_MODES={"exact","contains","numeric","json_subset","external"}
_SPLITS={"holdout","stress"}
_MAX_FILE=1024*1024*1024
_MAX_LINE=24000
_IDENTITY_FIELDS=("base_sha256","adapter_sha256","runtime_sha256","configuration_sha256")
_BOUND_PREFIX="execution-"


def execution_revision(identity:dict)->str:
    """Bind the entire evaluated configuration to actual immutable artifacts.

    Configuration includes exact inference settings, template and tool revisions.
    A foundation name or checkpoint label is not a running assistant's identity.
    An empty adapter identity means no adapter was used.
    """
    if not isinstance(identity,dict) or set(identity)!=set(_IDENTITY_FIELDS):
        raise ValueError("invalid_evaluation_execution_identity")
    for field in _IDENTITY_FIELDS:
        value=identity[field]
        if field=="adapter_sha256" and value=="":
            continue
        if not isinstance(value,str) or not _SHA.fullmatch(value):
            raise ValueError("invalid_evaluation_execution_identity")
    canonical=json.dumps(identity,sort_keys=True,separators=(",",":")).encode()
    return _BOUND_PREFIX+hashlib.sha256(canonical).hexdigest()


def _root()->Path:
    base=Path(os.getenv("ASTERION_MODEL_EVAL_ROOT",str(
        Path(os.getenv("LOCALAPPDATA",str(Path.home())))/
        "AsterionControl"/"model-evaluation"))).expanduser().resolve()
    base.mkdir(parents=True,exist_ok=True)
    return base


def _db()->sqlite3.Connection:
    path=_root()/"evaluation.sqlite3"
    db=sqlite3.connect(str(path),timeout=10,isolation_level=None)
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA synchronous=FULL")
    db.execute("PRAGMA busy_timeout=10000")
    db.execute("""CREATE TABLE IF NOT EXISTS evaluations(
      suite_sha256 TEXT NOT NULL,
      model_revision TEXT NOT NULL,
      case_id TEXT NOT NULL,
      category TEXT NOT NULL,
      split TEXT NOT NULL,
      mode TEXT NOT NULL,
      verdict TEXT NOT NULL,
      response_sha256 TEXT NOT NULL,
      evidence_sha256 TEXT NOT NULL,
      latency_ms REAL NOT NULL,
      scored_at_ms INTEGER NOT NULL,
      PRIMARY KEY(suite_sha256,model_revision,case_id))""")
    db.execute("""CREATE TABLE IF NOT EXISTS evaluation_execution(
      suite_sha256 TEXT NOT NULL, model_revision TEXT NOT NULL, case_id TEXT NOT NULL,
      identity_json TEXT NOT NULL, request_id TEXT NOT NULL,
      response TEXT NOT NULL, response_sha256 TEXT NOT NULL,
      execution_receipt_sha256 TEXT NOT NULL,
      PRIMARY KEY(suite_sha256,model_revision,case_id))""")
    if db.execute("PRAGMA user_version").fetchone()[0] == 0:
        db.execute("BEGIN IMMEDIATE")
        try:
            if db.execute("PRAGMA user_version").fetchone()[0] == 0:
                # The earlier JSON matcher could count booleans as numbers.
                # Keep the original receipts and re-evaluate only this mode.
                db.execute("""CREATE TABLE IF NOT EXISTS legacy_json_subset_evaluations
                    AS SELECT * FROM evaluations WHERE 0""")
                db.execute("""INSERT INTO legacy_json_subset_evaluations
                    SELECT * FROM evaluations WHERE mode='json_subset'""")
                db.execute("DELETE FROM evaluations WHERE mode='json_subset'")
                db.execute("PRAGMA user_version=1")
            db.execute("COMMIT")
        except BaseException:
            db.execute("ROLLBACK")
            db.close()
            raise
    return db


def _dataset_path(file:str|Path)->Path:
    base=_root()
    path=Path(file).expanduser().resolve(strict=True)
    if not path.is_relative_to(base) or not path.is_file() or path.suffix!=".jsonl":
        raise ValueError("evaluation_dataset_must_be_in_owner_approved_root")
    if path.stat().st_size>_MAX_FILE:
        raise ValueError("evaluation_dataset_too_large")
    return path


def _read_cases(path:Path,digest):
    seen_ids=set()
    seen_prompts=set()
    with path.open("rb") as source:
        for index,raw in enumerate(source,1):
            digest.update(raw)
            line=raw.decode("utf-8")
            if len(line)>_MAX_LINE:
                raise ValueError(f"evaluation_case_too_large_at_{index}")
            if not line.strip():
                continue
            try:
                case=json.loads(line)
            except json.JSONDecodeError as exc:
                raise ValueError(f"invalid_jsonl_at_{index}") from exc
            if not isinstance(case,dict):
                raise ValueError(f"invalid_case_at_{index}")
            ident=case.get("id")
            if not isinstance(ident,str) or not _CASE.fullmatch(ident):
                raise ValueError(f"invalid_case_id_at_{index}")
            if ident in seen_ids:
                raise ValueError("duplicate_case_id")
            seen_ids.add(ident)
            split=case.get("split")
            category=case.get("category")
            mode=case.get("mode")
            prompt=case.get("prompt")
            if split not in _SPLITS or mode not in _MODES:
                raise ValueError("invalid_evaluation_split_or_mode")
            if not isinstance(category,str) or not _CASE.fullmatch(category):
                raise ValueError("invalid_evaluation_category")
            if not isinstance(prompt,str) or not 5<=len(prompt)<=12000:
                raise ValueError("invalid_case_prompt")
            # A different ID or split cannot make the same model input a new case.
            prompt_key=hashlib.sha256(prompt.replace("\r\n","\n").replace("\r","\n").strip().encode()).digest()
            if prompt_key in seen_prompts:
                raise ValueError(f"duplicate_evaluation_prompt_at_{index}")
            seen_prompts.add(prompt_key)
            if "expected" not in case:
                raise ValueError("case_requires_expected_answer")
            expected=case["expected"]
            if mode in {"exact","contains","numeric"}:
                if not isinstance(expected,str) or len(expected)>4000:
                    raise ValueError("invalid_expected_text")
                if mode=="contains" and not expected.strip():
                    raise ValueError("expected_substring_required")
            elif mode=="json_subset" and not isinstance(expected,dict):
                raise ValueError("expected_json_object_required")
            yield case


def inspect(file:str|Path)->dict:
    path=_dataset_path(file)
    sha=hashlib.sha256()
    categories={}
    splits={}
    total=0
    for case in _read_cases(path,sha):
        total+=1
        category=case["category"]
        categories[category]=categories.get(category,0)+1
        split=case["split"]
        splits[split]=splits.get(split,0)+1
    if total==0:
        raise ValueError("empty_evaluation_dataset")
    return {"suite_sha256":sha.hexdigest(),"total_cases":total,
            "splits":splits,"categories":categories,
            "file_bytes":path.stat().st_size,"contains_training_cases":None,
            "training_overlap_checked":False}


def _subset(expected, actual, *, exact=False) -> bool:
    if isinstance(expected, bool) or isinstance(actual, bool):
        return expected is actual
    if isinstance(expected, dict):
        if not isinstance(actual, dict) or (exact and expected.keys() != actual.keys()):
            return False
        return all(key in actual and _subset(value, actual[key], exact=exact)
                   for key, value in expected.items())
    if isinstance(expected, list):
        return (isinstance(actual, list) and len(expected) == len(actual)
                and all(_subset(value, observed, exact=True) for value, observed in zip(expected, actual)))
    return expected == actual


def _score(case:dict,response:str,judge:Callable|None):
    mode=case["mode"]
    expected=case["expected"]
    if mode=="exact":
        success=response.strip()==expected.strip()
    elif mode=="contains":
        success=expected.casefold() in response.casefold()
    elif mode=="numeric":
        try:
            value=Decimal(response.strip())
            target=Decimal(expected.strip())
            tolerance=Decimal(str(case.get("tolerance","0")))
            if not all(x.is_finite() for x in (value,target,tolerance)) or tolerance<0:
                raise InvalidOperation()
            success=abs(value-target)<=tolerance
        except (InvalidOperation,TypeError):
            success=False
    elif mode=="json_subset":
        try:
            actual=json.loads(response)
            success=isinstance(actual,dict) and _subset(expected,actual)
        except (json.JSONDecodeError,ValueError):
            success=False
    else:
        if judge is None:
            return "unverified", ""
        outcome=judge(case,response)
        if not isinstance(outcome,dict) or type(outcome.get("passed")) is not bool:
            raise ValueError("external_judge_must_return_boolean_receipt")
        proof=outcome.get("evidence_sha256","")
        if not isinstance(proof,str) or not _SHA.fullmatch(proof):
            raise ValueError("external_judge_evidence_required")
        return ("passed" if outcome["passed"] else "failed"),proof
    return ("passed" if success else "failed"),""


def run_batch(file:str|Path,model_revision:str,provider:Callable,
              *,batch_limit:int=100,external_judge:Callable|None=None,
              execution_identity:dict|None=None)->dict:
    """Execute at most batch_limit real model queries and persist their scores.

    No paid provider is instantiated here; supplied provider should be the
    already authorized local loopback model. A missing external verifier never
    results in a fake pass. One batch can be called repeatedly for 50k+ cases.
    """
    if not isinstance(model_revision,str) or not _MODEL.fullmatch(model_revision):
        raise ValueError("invalid_model_revision")
    bound=execution_identity is not None
    if bound:
        execution_identity=dict(execution_identity)
        if execution_revision(execution_identity)!=model_revision:
            raise ValueError("evaluation_revision_execution_mismatch")
        identity_json=json.dumps(execution_identity,sort_keys=True,separators=(",",":"))
    elif model_revision.startswith(_BOUND_PREFIX):
        raise ValueError("bound_evaluation_requires_execution_identity")
    if not isinstance(batch_limit,int) or not 1<=batch_limit<=500:
        raise ValueError("invalid_batch_limit")
    if not callable(provider):
        raise TypeError("real_model_provider_required")
    path=_dataset_path(file)
    report=inspect(path)
    suite=report["suite_sha256"]
    pending=[]
    with _LOCK:
        db=_db()
        try:
            prior={row[0] for row in db.execute(
                """SELECT case_id FROM evaluations WHERE suite_sha256=? AND model_revision=?
                   AND verdict IN ('passed','failed')""",
                (suite,model_revision))}
        finally:db.close()
    selected_digest=hashlib.sha256()
    for case in _read_cases(path,selected_digest):
        if len(pending)>=batch_limit or case["id"] in prior:
            continue
        if case["mode"]=="external" and external_judge is None:
            continue
        pending.append(case)
    # Freeze the selected cases against the admitted suite before inference.
    # Completed cases are committed individually; cancellation or process death
    # cannot discard earlier scores from a long-running batch.
    if selected_digest.hexdigest()!=suite:
        raise RuntimeError("evaluation_dataset_changed_before_run")
    with _LOCK:
        db=_db()
    try:
        for case in pending:
            contract = ":typed-json" if case["mode"] == "json_subset" else ""
            ident="eval-"+hashlib.sha256(
                (suite+":"+model_revision+":"+case["id"]+contract).encode()).hexdigest()[:40]
            began=time.perf_counter()
            execution_row=None
            try:
                output=provider(case["prompt"],ident)
                if not isinstance(output,dict) or not isinstance(
                    output.get("content"),str):
                    raise ValueError("actual_model_text_required")
                answer=output["content"]
                if bound:
                    # Reject stale or substituted model/adapter/runtime responses.
                    # The trusted local provider must return its actual generation
                    # receipt, not merely echo the selected foundation name.
                    observed=output.get("execution_identity")
                    if observed!=execution_identity or execution_revision(observed)!=model_revision:
                        raise ValueError("actual_execution_identity_mismatch")
                    if output.get("request_id")!=ident:
                        raise ValueError("actual_execution_request_mismatch")
                    receipt=output.get("execution_receipt_sha256")
                    if not isinstance(receipt,str) or not _SHA.fullmatch(receipt):
                        raise ValueError("actual_execution_receipt_required")
                if not answer.strip() or len(answer)>500000:
                    raise ValueError("invalid_model_response_length")
                verdict,external_proof=_score(case,answer,external_judge)
                answer_sha=hashlib.sha256(answer.encode()).hexdigest()
                evidence=external_proof or hashlib.sha256(
                    (suite+case["id"]+answer_sha+verdict+contract).encode()).hexdigest()
                if bound:
                    execution_row=(suite,model_revision,case["id"],identity_json,
                                   ident,answer,answer_sha,receipt)
            except Exception:
                verdict="error"
                answer_sha=""
                evidence=""
            elapsed=round((time.perf_counter()-began)*1000,3)
            row=(suite,model_revision,case["id"],case["category"],
                 case["split"],case["mode"],verdict,answer_sha,
                 evidence,elapsed,time.time_ns()//1000000)
            # Autocommit + FULL synchronous WAL: no transaction is held during
            # generation, and a persisted score is available for a later batch.
            with _LOCK:
                db.execute("BEGIN IMMEDIATE")
                try:
                    written=db.execute("""INSERT INTO evaluations
                        (suite_sha256,model_revision,case_id,category,split,mode,verdict,
                         response_sha256,evidence_sha256,latency_ms,scored_at_ms)
                         VALUES(?,?,?,?,?,?,?,?,?,?,?)
                        ON CONFLICT(suite_sha256,model_revision,case_id) DO UPDATE SET
                          verdict=excluded.verdict, response_sha256=excluded.response_sha256,
                          evidence_sha256=excluded.evidence_sha256, latency_ms=excluded.latency_ms,
                          scored_at_ms=excluded.scored_at_ms
                        WHERE evaluations.verdict NOT IN ('passed','failed')""",row)
                    if bound and written.rowcount:
                        # Commit raw response and scored result together. An
                        # interruption cannot leave a credited orphan score.
                        if execution_row is None:
                            db.execute("""DELETE FROM evaluation_execution
                                WHERE suite_sha256=? AND model_revision=? AND case_id=?""",row[:3])
                        else:
                            db.execute("""INSERT OR REPLACE INTO evaluation_execution VALUES(?,?,?,?,?,?,?,?)""",
                                       execution_row)
                    db.execute("COMMIT")
                except BaseException:
                    db.execute("ROLLBACK")
                    raise
    finally:
        db.close()
    # The previously captured cases remain bound to the original hash; never
    # report completion of a different file if it changed during generation.
    with path.open("rb") as source:
        current=hashlib.file_digest(source,"sha256").hexdigest()
    if current!=suite:
        raise RuntimeError("evaluation_dataset_changed_during_run")
    return _summary(report,model_revision)


def summary(file:str|Path,model_revision:str)->dict:
    if not isinstance(model_revision,str) or not _MODEL.fullmatch(model_revision):
        raise ValueError("invalid_model_revision")
    return _summary(inspect(file),model_revision)


def _summary(report:dict,model_revision:str)->dict:
    with _LOCK:
        db=_db()
        try:
            rows=[dict(zip(["category","verdict","count"],x))
                  for x in db.execute("""SELECT category,verdict,COUNT(*)
                      FROM evaluations WHERE suite_sha256=? AND model_revision=?
                      GROUP BY category,verdict ORDER BY category,verdict""",
                      (report["suite_sha256"],model_revision))]
            split_counts={split:count for split,count in db.execute("""
                SELECT split,COUNT(*) FROM evaluations
                WHERE suite_sha256=? AND model_revision=? AND verdict IN ('passed','failed')
                GROUP BY split""",(report["suite_sha256"],model_revision))}
            bound_counts={split:count for split,count in db.execute("""
                SELECT e.split,COUNT(*) FROM evaluations e
                JOIN evaluation_execution x ON x.suite_sha256=e.suite_sha256
                    AND x.model_revision=e.model_revision AND x.case_id=e.case_id
                    AND x.response_sha256=e.response_sha256
                WHERE e.suite_sha256=? AND e.model_revision=?
                    AND e.verdict IN ('passed','failed')
                GROUP BY e.split""",(report["suite_sha256"],model_revision))}
        finally:db.close()
    passed=sum(x["count"] for x in rows if x["verdict"]=="passed")
    failed=sum(x["count"] for x in rows if x["verdict"]=="failed")
    errors=sum(x["count"] for x in rows if x["verdict"]=="error")
    assessed=passed+failed
    return {"suite_sha256":report["suite_sha256"],"model_revision":model_revision,
            "total_cases":report["total_cases"],"assessed":assessed,
            "passed":passed,"failed":failed,"model_errors":errors,
            "remaining":report["total_cases"]-assessed,
            "unattempted":report["total_cases"]-assessed-errors,
            "assessed_by_split":{k:split_counts.get(k,0) for k in report["splits"]},
            "training_overlap_checked":report["training_overlap_checked"],
            "execution_identity_bound":model_revision.startswith(_BOUND_PREFIX),
            "identity_bound_assessed":sum(bound_counts.values()),
            "identity_bound_by_split":bound_counts,
            "verified_accuracy":round(passed/(passed+failed),5) if passed+failed else None,
            "categories":rows,
            "fully_evaluated":assessed==report["total_cases"],
            "model_weights_trained":False,
            "evaluations_are_real":True}
