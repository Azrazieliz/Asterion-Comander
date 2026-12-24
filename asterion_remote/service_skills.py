"""Versioned, approval-bound genuine reusable integration workflows.

The same Skill Studio database owns definitions and versions. A workflow is
typed dataflow over registered read services, never code, shell or arbitrary
URLs. A completed step yields an actual observation; an uncertain run is
never replayed as if it had not happened.
"""
from __future__ import annotations
import json,re,time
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
    if not isinstance(steps,list) or not 1<=len(steps)<=64:raise ValueError("invalid_skill_step_extent")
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
      receipt TEXT NOT NULL,updated_ms INTEGER NOT NULL,skill_id TEXT NOT NULL DEFAULT '')""")
    if "skill_id" not in {row[1] for row in db.execute("PRAGMA table_info(service_skill_runs)")}:
        db.execute("ALTER TABLE service_skill_runs ADD COLUMN skill_id TEXT NOT NULL DEFAULT ''")
def run(skill_id,revision,version,approval_ms,request_id,inputs):
    # Approved exact version, plus request identity for the same input values.
    if not isinstance(request_id,str) or not re.fullmatch(r"[a-zA-Z0-9_-]{8,100}",request_id) or not isinstance(inputs,dict):
        raise ValueError("invalid_skill_invocation")
    entry=skill_studio.details(skill_id)
    if entry["state"]!="approved" or entry["version"]!=version or entry["sha256"]!=revision or entry["approved_ms"]!=approval_ms:
        raise PermissionError("exact_skill_approval_required")
    doc=entry["definition"]
    if doc.get("kind")!="service-workflow" or skill_studio.hashlib.sha256(skill_studio._canonical(doc).encode("utf-8")).hexdigest()!=revision:
        raise ValueError("service_skill_definition_integrity")
    workflow=_validate_workflow(doc["workflow"]);schema=workflow["inputSchema"]
    if not set(inputs)<=schema["properties"].keys() or not set(schema.get("required",[]))<=inputs.keys():
        raise ValueError("skill_input_contract_mismatch")
    # Validate direct arguments for every independent step before any work.
    for step in workflow["steps"]:
        if all("result" not in v for v in step["bindings"].values()):
            integrations.BY_ID[step["capability"]].args.model_validate(_resolve(step["bindings"],inputs,{}))
    identity=integrations.pin({"skill":skill_id,"revision":revision,"version":version,"approval":approval_ms,"inputs":inputs})
    receipt={"schema":"asterion.control.integration-skill-run/1","skillId":skill_id,"revision":revision,"version":version,"requestId":request_id,
             "state":"running","observations":[],"objectiveComplete":False,"externalEffectsAuthorized":False}
    with skill_studio._LOCK:
        db=skill_studio._db()
        try:
            _ensure_table(db);db.execute("BEGIN IMMEDIATE")
            existing=db.execute("SELECT * FROM service_skill_runs WHERE request_id=?",(request_id,)).fetchone()
            if existing:
                if existing["identity"]!=identity:raise PermissionError("service_skill_request_identity_conflict")
                db.commit();return json.loads(existing["receipt"])
            db.execute("INSERT INTO service_skill_runs(request_id,identity,state,receipt,updated_ms,skill_id) VALUES(?,?,?,?,?,?)",(request_id,identity,"running",integrations.canonical(receipt).decode(),time.time_ns()//1000000,skill_id));db.commit()
        finally:db.close()
    def save():
        with skill_studio._LOCK:
            db=skill_studio._db()
            try:
                _ensure_table(db);db.execute("UPDATE service_skill_runs SET state=?,receipt=?,updated_ms=? WHERE request_id=? AND identity=?",
                    (receipt["state"],integrations.canonical(receipt).decode(),time.time_ns()//1000000,request_id,identity))
            finally:db.close()
    results={}
    try:
        # Validate all resolvable Pydantic arguments before calling their
        # service. References may only address actual completed earlier output.
        for step in workflow["steps"]:
            current=skill_studio.details(skill_id)
            if current["state"]!="approved" or current["version"]!=version or current["sha256"]!=revision or current["approved_ms"]!=approval_ms:
                raise PermissionError("service_skill_approval_changed")
            args=_resolve(step["bindings"],inputs,results)
            step_request_id="skill-"+integrations.pin({"request":request_id,"step":step["id"]})[:32]
            observation=integrations.read(integrations.ReadRequest(capability=step["capability"],revision=step["revision"],inputs=args,request_id=step_request_id))
            results[step["id"]]=observation
            receipt["observations"].append({"step":step["id"],"observation":observation})
            save()
        receipt["state"]="observed"
    except (HTTPException,PermissionError,ValueError) as error:
        receipt["state"]="stopped";receipt["reason"]=type(error).__name__
    except Exception as error:
        receipt["state"]="outcome-unknown";receipt["reason"]=type(error).__name__
    save()
    if receipt["state"]=="observed":
        with skill_studio._LOCK:
            db=skill_studio._db()
            try:db.execute("UPDATE skills SET executions=executions+1 WHERE id=? AND version=? AND sha256=?",(skill_id,version,revision))
            finally:db.close()
    return receipt

def runs(skill_id,limit=40):
    skill_studio._valid_id(skill_id)
    if not 1<=limit<=100:raise ValueError("invalid_limit")
    with skill_studio._LOCK:
        db=skill_studio._db()
        try:
            _ensure_table(db)
            rows=db.execute("SELECT receipt FROM service_skill_runs WHERE skill_id=? ORDER BY updated_ms DESC LIMIT ?",(skill_id,limit)).fetchall()
            return {"ok":True,"skillId":skill_id,"kind":"service-workflow","runs":[json.loads(r["receipt"]) for r in rows]}
        finally:db.close()
