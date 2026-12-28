"""Versioned, approval-bound genuine reusable integration workflows.

The same Skill Studio database owns definitions and versions. A workflow is
typed dataflow over registered read services, never code, shell or arbitrary
URLs. A completed step yields an actual observation; an uncertain run is
never replayed as if it had not happened.
"""
from __future__ import annotations
import json,re,time,uuid,hashlib
from fastapi import HTTPException
from . import skill_studio,intelligence_services as integrations

SCHEMA="asterion.control.integration-skill/1"
STEP=re.compile(r"^[A-Za-z][A-Za-z0-9_:-]{0,80}$")
def _validate_workflow(workflow:dict):
    if not isinstance(workflow,dict) or workflow.get("schema")!=SCHEMA or workflow.get("externalEffectsAuthorized") is not False:
        raise ValueError("invalid_typed_skill_workflow")
    contract=workflow.get("inputSchema")
    if not isinstance(contract,dict) or contract.get("type")!="object" or not isinstance(contract.get("properties"),dict):
        raise ValueError("invalid_skill_input_contract")
    props=contract["properties"];required=set(contract.get("required",[]))
    if not required<=props.keys():raise ValueError("invalid_required_skill_fields")
    steps=workflow.get("steps")
    if not isinstance(steps,list) or not steps:raise ValueError("invalid_skill_step_extent")
    if len(integrations.canonical(workflow))>skill_studio._service_definition_capacity():raise ValueError("skill_workflow_exceeds_available_storage_or_memory")
    earlier=set()
    for step in steps:
        if not isinstance(step,dict) or set(step)!= {"id","capability","revision","bindings"}:raise ValueError("invalid_skill_step")
        name=step["id"];service=integrations.BY_ID.get(step["capability"])
        if not isinstance(name,str) or not STEP.fullmatch(name) or name in earlier or not service or step["revision"]!=service.descriptor()["revision"]:
            raise ValueError("unavailable_or_stale_integration_step")
        bindings=step["bindings"];schema=service.args.model_json_schema();fields=schema.get("properties",{})
        if not isinstance(bindings,dict) or not set(bindings)<=fields.keys() or not set(schema.get("required",[]))<=bindings.keys():
            raise ValueError("invalid_service_argument_bindings")
        for value in bindings.values():
            if not isinstance(value,dict) or len(value)!=1:raise ValueError("invalid_typed_binding")
            if "input" in value:
                if value["input"] not in props:raise ValueError("unknown_workflow_input")
            elif "result" in value:
                ref=value["result"]
                if not isinstance(ref,dict) or set(ref)!={"step","path"} or ref["step"] not in earlier or not isinstance(ref["path"],str) or not ref["path"].startswith("/"):
                    raise ValueError("invalid_previous_step_reference")
            elif "literal" not in value:raise ValueError("invalid_typed_binding")
        earlier.add(name)
    return workflow
def create(skill_id,description,workflow,expected_version=None):
    if not isinstance(description,str) or not 4<=len(description)<=180:raise ValueError("invalid_skill_description")
    checked=_validate_workflow(workflow)
    return skill_studio._save_definition(skill_id,{"schema_version":2,"description":description,"kind":"service-workflow","workflow":checked},expected_version)
def _field(value,path):
    for segment in path[1:].split("/"):
        key=segment.replace("~1","/").replace("~0","~")
        if isinstance(value,dict) and key in value:value=value[key]
        elif isinstance(value,list) and key.isdigit() and int(key)<len(value):value=value[int(key)]
        else:raise ValueError("previous_observation_field_unavailable")
    return value
def _resolve(bindings,inputs,results):
    out={}
    for key,spec in bindings.items():
        if "input" in spec:
            if spec["input"] in inputs:out[key]=inputs[spec["input"]]
        elif "literal" in spec:out[key]=spec["literal"]
        else:
            ref=spec["result"];out[key]=_field(results[ref["step"]],ref["path"])
    return out
def _ensure_table(db):
    db.execute("""CREATE TABLE IF NOT EXISTS service_skill_runs(
      request_id TEXT PRIMARY KEY,identity TEXT NOT NULL,state TEXT NOT NULL,
      receipt TEXT NOT NULL,updated_ms INTEGER NOT NULL,skill_id TEXT NOT NULL DEFAULT '',claim_token TEXT NOT NULL DEFAULT '')""")
    columns={row[1] for row in db.execute("PRAGMA table_info(service_skill_runs)")}
    if "skill_id" not in columns:db.execute("ALTER TABLE service_skill_runs ADD COLUMN skill_id TEXT NOT NULL DEFAULT ''")
    if "claim_token" not in columns:db.execute("ALTER TABLE service_skill_runs ADD COLUMN claim_token TEXT NOT NULL DEFAULT ''")
    db.execute("""CREATE TABLE IF NOT EXISTS service_skill_run_steps(
      request_id TEXT NOT NULL,step_index INTEGER NOT NULL,step_id TEXT NOT NULL,
      step_request_id TEXT NOT NULL,observation TEXT NOT NULL,observation_digest TEXT NOT NULL,
      PRIMARY KEY(request_id,step_index),UNIQUE(request_id,step_id))""")

_PROTOCOL="source-service-exact-step-journal/1"
def _step_request(request_id,step_id):return "skill-"+integrations.pin({"request":request_id,"step":step_id})[:32]
def _exact_observation(observation,step,request_id):
    raw=observation.get("payloadJson") if isinstance(observation,dict) else None
    if (not isinstance(raw,str) or observation.get("schema")!="asterion.control.integration-observation/1" or observation.get("requestId")!=_step_request(request_id,step["id"]) or observation.get("capability")!=step["capability"] or observation.get("revision")!=step["revision"] or observation.get("observedOnly") is not True or observation.get("externalEffectsAuthorized") is not False or hashlib.sha256(raw.encode("utf-8")).hexdigest()!=observation.get("payloadSha256") or integrations.canonical(observation.get("payload")).decode("utf-8")!=raw):
        raise ValueError("service_skill_original_observation_integrity")
    return observation

def _load_step(row,step,request_id):
    raw=row["observation"]
    if row["step_id"]!=step["id"] or row["step_request_id"]!=_step_request(request_id,step["id"]) or hashlib.sha256(raw.encode("utf-8")).hexdigest()!=row["observation_digest"]:
        raise ValueError("service_skill_step_journal_integrity")
    return _exact_observation(json.loads(raw),step,request_id)

def _current_definition(db,skill_id,revision,version,approval_ms):
    row=db.execute("SELECT state,version,sha256,approved_ms FROM skills WHERE id=?",(skill_id,)).fetchone()
    return bool(row and row["state"]=="approved" and row["version"]==version and row["sha256"]==revision and row["approved_ms"]==approval_ms)

def _materialize(db,receipt,request_id):
    if receipt.get("executionProtocol")!=_PROTOCOL:return receipt
    out=dict(receipt);observations=[];total=db.execute("SELECT COUNT(*) FROM service_skill_run_steps WHERE request_id=?",(request_id,)).fetchone()[0];limit=skill_studio._service_definition_capacity()*4;resident=0;last=-1
    for row in db.execute("SELECT step_index,step_id,observation,observation_digest FROM service_skill_run_steps WHERE request_id=? ORDER BY step_index",(request_id,)):
        raw=row["observation"]
        if hashlib.sha256(raw.encode("utf-8")).hexdigest()!=row["observation_digest"]:raise ValueError("service_skill_step_journal_integrity")
        extent=len(raw.encode("utf-8"))*3
        if resident+extent>limit:break
        resident+=extent;last=row["step_index"];observations.append({"step":row["step_id"],"observation":json.loads(raw)})
    out["observations"]=observations;out["actualDurableObservationCount"]=total;out["actualDeferredObservationCount"]=total-len(observations);out["nextObservationAfterIndex"]=last if total>len(observations) else None
    if out.get("activeStep") is not None:out["sameRequestWillNotReplayUnconfirmedStep"]=True
    return out

def run(skill_id,revision,version,approval_ms,request_id,inputs):
    # Exact approved definition and immutable invocation identity. An interrupted
    # read is never replayed without an original receipt. Completed source
    # steps are independently durable and can be resumed at a proven boundary.
    if not isinstance(request_id,str) or not re.fullmatch(r"[a-zA-Z0-9_-]{8,100}",request_id) or not isinstance(inputs,dict):
        raise ValueError("invalid_skill_invocation")
    entry=skill_studio.details(skill_id)
    if entry["state"]!="approved" or entry["version"]!=version or entry["sha256"]!=revision or entry["approved_ms"]!=approval_ms:
        raise PermissionError("exact_skill_approval_required")
    doc=entry["definition"]
    if doc.get("kind")!="service-workflow" or skill_studio.hashlib.sha256(skill_studio._canonical(doc).encode("utf-8")).hexdigest()!=revision:
        raise ValueError("service_skill_definition_integrity")
    workflow=_validate_workflow(doc["workflow"]);schema=workflow["inputSchema"];steps=workflow["steps"]
    if not set(inputs)<=schema["properties"].keys() or not set(schema.get("required",[]))<=inputs.keys():
        raise ValueError("skill_input_contract_mismatch")
    for step in steps:
        if all("result" not in v for v in step["bindings"].values()):
            integrations.BY_ID[step["capability"]].args.model_validate(_resolve(step["bindings"],inputs,{}))
    identity=integrations.pin({"skill":skill_id,"revision":revision,"version":version,"approval":approval_ms,"inputs":inputs})
    receipt={"schema":"asterion.control.integration-skill-run/1","executionProtocol":_PROTOCOL,"skillId":skill_id,"revision":revision,"version":version,"requestId":request_id,
             "state":"running","observations":[],"activeStep":None,"completedStepCount":0,"resumeState":"completed-step-boundary","objectiveComplete":False,"externalEffectsAuthorized":False}
    with skill_studio._LOCK:
        db=skill_studio._db()
        try:
            _ensure_table(db);db.execute("BEGIN IMMEDIATE")
            existing=db.execute("SELECT * FROM service_skill_runs WHERE request_id=?",(request_id,)).fetchone()
            if existing:
                if existing["identity"]!=identity:raise PermissionError("service_skill_request_identity_conflict")
                receipt=json.loads(existing["receipt"])
                if receipt.get("executionProtocol")!=_PROTOCOL or receipt["state"]!="running" or receipt.get("activeStep") is not None:
                    db.commit();return _materialize(db,receipt,request_id)
            else:
                db.execute("INSERT INTO service_skill_runs(request_id,identity,state,receipt,updated_ms,skill_id) VALUES(?,?,?,?,?,?)",(request_id,identity,"running",integrations.canonical(receipt).decode(),time.time_ns()//1000000,skill_id))
            db.commit()
        finally:db.close()
    while True:
        # A step claim and its exact input pin are persisted before the read.
        # Competing invocations cannot claim or duplicate the same step. An
        # old process can disappear after a completed boundary; the original
        # approved same-request invocation then continues from that boundary.
        token=uuid.uuid4().hex;step=None;args=None
        with skill_studio._LOCK:
            db=skill_studio._db()
            try:
                _ensure_table(db);db.execute("BEGIN IMMEDIATE")
                row=db.execute("SELECT * FROM service_skill_runs WHERE request_id=? AND identity=?",(request_id,identity)).fetchone()
                if not row:raise ValueError("service_skill_run_journal_missing")
                receipt=json.loads(row["receipt"])
                if receipt["state"]!="running" or receipt.get("activeStep") is not None:
                    db.commit();return _materialize(db,receipt,request_id)
                if not _current_definition(db,skill_id,revision,version,approval_ms):
                    receipt.update(state="stopped",reason="service_skill_approval_changed",resumeState="approval-changed")
                    db.execute("UPDATE service_skill_runs SET state=?,receipt=?,updated_ms=? WHERE request_id=? AND identity=?",(receipt["state"],integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity));db.commit();return _materialize(db,receipt,request_id)
                prefix=db.execute("SELECT step_index,step_id FROM service_skill_run_steps WHERE request_id=? ORDER BY step_index",(request_id,)).fetchall();index=len(prefix)
                if index!=receipt.get("completedStepCount") or index>len(steps) or any(row["step_index"]!=i or row["step_id"]!=steps[i]["id"] for i,row in enumerate(prefix)):
                    raise ValueError("service_skill_step_journal_prefix_integrity")
                if index==len(steps):
                    receipt.update(state="observed",resumeState="all-approved-source-steps-observed")
                    db.execute("UPDATE service_skill_runs SET state='observed',receipt=?,updated_ms=? WHERE request_id=? AND identity=?",(integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity))
                    db.execute("UPDATE skills SET executions=executions+1 WHERE id=? AND version=? AND sha256=?",(skill_id,version,revision));db.commit();return _materialize(db,receipt,request_id)
                step=steps[index];needed={v["result"]["step"] for v in step["bindings"].values() if "result" in v};results={}
                for name in needed:
                    prior=db.execute("SELECT * FROM service_skill_run_steps WHERE request_id=? AND step_id=?",(request_id,name)).fetchone()
                    if not prior or prior["step_index"]>=index:raise ValueError("service_skill_previous_observation_unavailable")
                    results[name]=_load_step(prior,steps[prior["step_index"]],request_id)
                try:
                    args=_resolve(step["bindings"],inputs,results)
                    integrations.BY_ID[step["capability"]].args.model_validate(args)
                except Exception as error:
                    receipt.update(state="stopped",reason=type(error).__name__,resumeState="unresolved-actual-source-argument");db.execute("UPDATE service_skill_runs SET state=?,receipt=?,updated_ms=? WHERE request_id=? AND identity=?",(receipt["state"],integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity));db.commit();return _materialize(db,receipt,request_id)
                receipt["activeStep"]={"step":step["id"],"stepIndex":index,"capability":step["capability"],"revision":step["revision"],"exactInputDigest":integrations.pin(args),"requestId":_step_request(request_id,step["id"]),"actualOutcomeKnown":False}
                receipt["resumeState"]="active-or-unconfirmed-step-no-replay";claimed=db.execute("UPDATE service_skill_runs SET claim_token=?,receipt=?,updated_ms=? WHERE request_id=? AND identity=? AND claim_token=''",(token,integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity));
                if claimed.rowcount!=1:raise ValueError("service_skill_step_claim_conflict")
                db.commit()
            finally:db.close()
        # Only the claimed read operation on the current exact service may
        # execute. Approval is checked again by the current registry path.
        observation=None;state="running";failure=None
        try:
            current=skill_studio.details(skill_id)
            if current["state"]!="approved" or current["version"]!=version or current["sha256"]!=revision or current["approved_ms"]!=approval_ms:raise PermissionError("service_skill_approval_changed")
            observation=_exact_observation(integrations.read(integrations.ReadRequest(capability=step["capability"],revision=step["revision"],inputs=args,request_id=_step_request(request_id,step["id"]))),step,request_id)
        except (HTTPException,PermissionError,ValueError) as error:state="stopped";failure=type(error).__name__
        except Exception as error:state="outcome-unknown";failure=type(error).__name__
        with skill_studio._LOCK:
            db=skill_studio._db()
            try:
                _ensure_table(db);db.execute("BEGIN IMMEDIATE");row=db.execute("SELECT * FROM service_skill_runs WHERE request_id=? AND identity=?",(request_id,identity)).fetchone()
                if not row or row["claim_token"]!=token:raise ValueError("service_skill_step_claim_lost")
                receipt=json.loads(row["receipt"]);active=receipt.get("activeStep")
                if not active or active["stepIndex"]!=index or active["step"]!=step["id"] or active["exactInputDigest"]!=integrations.pin(args):raise ValueError("service_skill_original_step_claim_integrity")
                if observation is not None:
                    raw=integrations.canonical(observation).decode("utf-8");db.execute("INSERT INTO service_skill_run_steps(request_id,step_index,step_id,step_request_id,observation,observation_digest) VALUES(?,?,?,?,?,?)",(request_id,index,step["id"],_step_request(request_id,step["id"]),raw,hashlib.sha256(raw.encode("utf-8")).hexdigest()));receipt["completedStepCount"]=index+1;receipt["activeStep"]=None;receipt["resumeState"]="completed-step-boundary"
                else:
                    receipt.update(state=state,reason=failure,resumeState="unconfirmed-step-stopped-no-replay");receipt["activeStep"]["actualOutcomeKnown"]=False
                db.execute("UPDATE service_skill_runs SET state=?,receipt=?,updated_ms=?,claim_token='' WHERE request_id=? AND identity=? AND claim_token=?",(receipt["state"],integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity,token));db.commit()
                if receipt["state"]!="running":return _materialize(db,receipt,request_id)
            finally:db.close()

def observations(skill_id,request_id,after_index=-1,max_bytes=None):
    """Resume the original exact source observation journal by physical
    extent, without re-executing any previous service or loading every step."""
    skill_studio._valid_id(skill_id)
    if not isinstance(request_id,str) or not re.fullmatch(r"[a-zA-Z0-9_-]{8,100}",request_id) or not isinstance(after_index,int) or after_index< -1:raise ValueError("invalid_skill_observation_cursor")
    capacity=skill_studio._service_definition_capacity()*4
    if max_bytes is not None and (not isinstance(max_bytes,int) or max_bytes<=0):raise ValueError("invalid_skill_observation_grant")
    capacity=min(capacity,max_bytes) if max_bytes is not None else capacity
    with skill_studio._LOCK:
        db=skill_studio._db()
        try:
            _ensure_table(db);run=db.execute("SELECT receipt FROM service_skill_runs WHERE request_id=? AND skill_id=?",(request_id,skill_id)).fetchone()
            if not run:raise KeyError("skill_run_not_found")
            receipt=json.loads(run["receipt"])
            if receipt.get("executionProtocol")!=_PROTOCOL:raise ValueError("legacy_skill_run_has_embedded_observations")
            selected=[];resident=0;next_index=after_index;minimum=None
            for row in db.execute("SELECT step_index,step_id,observation,observation_digest FROM service_skill_run_steps WHERE request_id=? AND step_index>? ORDER BY step_index",(request_id,after_index)):
                raw=row["observation"];extent=len(raw.encode("utf-8"))*3
                if hashlib.sha256(raw.encode("utf-8")).hexdigest()!=row["observation_digest"]:raise ValueError("service_skill_step_journal_integrity")
                if resident+extent>capacity:minimum=extent;break
                resident+=extent;next_index=row["step_index"];selected.append({"stepIndex":next_index,"step":row["step_id"],"observation":json.loads(raw)})
            return {"schema":"asterion.control.integration-skill-observation-page/1","requestId":request_id,"skillId":skill_id,"observations":selected,"nextAfterIndex":next_index if minimum is not None else None,"minimumNextObservationMemoryBytes":minimum,"actualCurrentDurableObservationPrefixComplete":minimum is None,"sourceExecutionReplayed":False,"externalEffectsAuthorized":False}
        finally:db.close()

def runs(skill_id,limit=40):
    skill_studio._valid_id(skill_id)
    if not 1<=limit<=100:raise ValueError("invalid_limit")
    with skill_studio._LOCK:
        db=skill_studio._db()
        try:
            _ensure_table(db)
            rows=db.execute("SELECT receipt,request_id FROM service_skill_runs WHERE skill_id=? ORDER BY updated_ms DESC LIMIT ?",(skill_id,limit)).fetchall()
            return {"ok":True,"skillId":skill_id,"kind":"service-workflow","runs":[_materialize(db,json.loads(r["receipt"]),r["request_id"]) for r in rows]}
        finally:db.close()
