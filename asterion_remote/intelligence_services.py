"""Typed intelligence access to existing worker-owned service mechanisms.

This is a narrow adapter, not an arbitrary HTTP forwarder or a new transport.
The original implementations, credentials, source constraints and receipts
remain authoritative. Catalog metadata never approves a mutation.
"""
from __future__ import annotations
from dataclasses import dataclass
from hashlib import sha256
import json
from typing import Callable
from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field, ValidationError
from . import browser_crawler, model_lab, skill_studio, control_services

SCHEMA="asterion.control.integration-catalog/1"
def canonical(v):return json.dumps(v,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode("utf-8")
def pin(v):return sha256(canonical(v)).hexdigest()

class Args(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
class SkillIndex(Args):
    limit:int=Field(default=40,ge=1,le=100)
class SkillIdentity(Args):
    skill_id:str=Field(pattern=r"^[a-z][a-z0-9_:-]{3,71}$")
class LabScope(Args):
    app:str=Field(default="",max_length=80)
class ReviewedContractJson(Args):
    url:str=Field(min_length=8,max_length=2048)
    same_origin:str=Field(min_length=8,max_length=512)
    request_digest:str=Field(pattern=r"^[a-f0-9]{64}$")
def reviewed_contract_read(a):
    from .reviewed_json_contract import one_read
    return one_read(a)
class ExactProductPlan(Args):
    repository:str=Field(min_length=1,max_length=512)
    revision:str=Field(pattern=r"^(?:[a-f0-9]{40}|[a-f0-9]{64})$")
    snapshot:str=Field(pattern=r"^[a-f0-9]{64}$")
    plan:str=Field(pattern=r"^[a-f0-9]{64}$")
class ExactProductReceipt(ExactProductPlan):
    receipt_sha:str=Field(pattern=r"^[a-f0-9]{64}$")
def previous_project_build(a):
    from . import project_verification_observations as records
    try:return (records.observe if isinstance(a,ExactProductReceipt) else records.choices)(**a.model_dump())
    except (OSError,records.sqlite3.Error) as exc:raise ValueError("Existing project evidence unavailable") from exc
class ExactWholeProjectCompilerPlan(Args):
    plan:str=Field(pattern=r"^[a-f0-9]{64}$")
    manifest:str=Field(pattern=r"^[a-f0-9]{64}$")
class ExactWholeProjectCompilerReceipt(ExactWholeProjectCompilerPlan):
    receipt_sha:str=Field(pattern=r"^[a-f0-9]{64}$")
def previous_whole_project_compiler(a):
    from . import whole_project_verification_observations as records
    try:return (records.observe if isinstance(a,ExactWholeProjectCompilerReceipt) else records.choices)(**a.model_dump())
    except (OSError,records.sqlite3.Error) as exc:raise ValueError("Existing whole-project compiler evidence unavailable") from exc
class ExactSelfUpgrade(Args):
    transport:str=Field(pattern=r"^[a-f0-9]{64}$")
    built_source:str=Field(pattern=r"^[a-f0-9]{64}$")
class ExactSelfUpgradeReceipt(ExactSelfUpgrade):
    receipt_sha:str=Field(pattern=r"^[a-f0-9]{64}$")
def previous_self_upgrade(a):
    from . import self_upgrade_observations as records
    try:return (records.observe if isinstance(a,ExactSelfUpgradeReceipt) else records.choices)(**a.model_dump())
    except (OSError,records.sqlite3.Error) as exc:raise ValueError("Existing self upgrade evidence unavailable") from exc
class ExactNexusImprovementReceipt(Args):
    profile:str=Field(min_length=1,max_length=64)
    report_id:str=Field(pattern=r"^[a-f0-9]{64}$")
    authorization_id:str=Field(pattern=r"^[a-f0-9-]{36}$")
    job_id:str=Field(pattern=r"^[A-Za-z0-9._:-]{1,200}$")
    result_digest:str=Field(pattern=r"^[a-f0-9]{64}$")
    candidate_digest:str=Field(pattern=r"^[a-f0-9]{64}$")
    after_sequence:int|None=Field(default=None,ge=0,le=3)
def previous_nexus_improvement(a):
    from . import nexus_improvement_gate as records
    try:return records.observe(**a.model_dump())
    except (OSError,records.sqlite3.Error) as exc:raise ValueError("Existing Nexus repair evidence unavailable") from exc
class Research(Args):
    urls:list[str]=Field(min_length=1,max_length=4)
    terms:list[str]=Field(default_factory=list,max_length=12)
    text_limit:int=Field(default=20000,ge=1000,le=50000)
class Capture(Args):
    url:str=Field(min_length=8,max_length=2048)
    text_limit:int=Field(default=20000,ge=1000,le=50000)

class ScopedCapture(Capture):
    same_origin:str=Field(min_length=8,max_length=512)

def scoped_capture(a:ScopedCapture):
    if browser_crawler.canonical_origin(a.same_origin)!=a.same_origin or browser_crawler.canonical_origin(a.url)!=a.same_origin:
        raise ValueError("exact owner-reviewed crawler origin changed")
    try:result=browser_crawler.capture_public(a.url,a.text_limit,same_origin=a.same_origin)
    except HTTPException as error:result={"ok":False,"original_url":a.url,"errorCode":error.status_code,"reason":str(error.detail),"sourceContentObserved":False}
    return {**result,"scopedOrigin":a.same_origin,"crossOriginRedirectsFollowed":False}

class DeviceHealth(Args):
    """No arbitrary device address or command: the existing paired worker."""

def device_health_projection():
    """Actual existing host telemetry, stripped of raw host/device identifiers.
    Quantities are observations, not an instruction to allocate resources."""
    sample=control_services.host_health()
    memory=sample["memory"]
    disks=sample["disks"]
    thermals=sample["thermals"]
    battery=sample.get("battery")
    return {"sampledAt":sample["sampled_at"],"cpuPercent":sample["cpu_percent"],
            "memory":{"totalBytes":memory["total"],"availableBytes":memory["available"],"usedBytes":memory["used"],"usedPercent":memory["percent"]},
            "disk":{"count":len(disks),"observedFreeBytes":sum(d["free"] for d in disks),"observedTotalBytes":sum(d["total"] for d in disks)},
            "network":sample["network"],
            "battery":None if battery is None else {"percent":battery["percent"],"plugged":battery["plugged"]},
            "thermal":{"available":thermals["available"],"sensorCount":len(thermals["sensors"]),"pressure":thermals["thermal_pressure"]},
            "gpuAvailable":bool(sample.get("gpu",{}).get("available",False)),
            "existingLocalHostObservation":True,"worldEffectsExecuted":False}

@dataclass(frozen=True)
class Service:
    ident:str
    title:str
    description:str
    category:str
    access:str
    args:type[Args]
    run:Callable
    roles:dict
    def descriptor(self):
        value={"id":self.ident,"provider":"paired-windows-worker","category":self.category,"title":self.title,
               "description":self.description,"access":self.access,"inputSchema":self.args.model_json_schema(),
               "argumentRoles":self.roles,"availableMechanism":True,"externalEffectsAuthorized":False,
               "independentlyQualified":False}
        if self.ident in ("contract.public_json_read","crawler.scoped_capture","projects.verification_choices","projects.verification_receipt","projects.self_upgrade_choices","projects.self_upgrade_receipt","projects.whole_project_compiler_choices","projects.whole_project_compiler_receipt","projects.nexus_improvement_receipt"):value["ownerScopeReviewRequired"]=True
        return {**value,"revision":pin(value)}

SERVICES=(
    Service("contract.public_json_read","Observe exactly one public JSON document","Read the single explicitly reviewed original URI without cookies, redirects or credentials. This descriptor does not grant any read. A new review is required for every subsequent URI.","connectors","public-source-read",ReviewedContractJson,reviewed_contract_read,{"url":"exact-owner-reviewed-concrete-get","same_origin":"exact-reviewed-public-origin","request_digest":"reviewed-get-identity"}),
    Service("projects.nexus_improvement_receipt","Observe exact reviewed Nexus correction","Read the retained owner-reviewed worker qualification or local source activation and rollback; never initiate a build, modify a repository, sign or install.","repository","local-read",ExactNexusImprovementReceipt,previous_nexus_improvement,{"profile":"exact-nexus-profile","report_id":"exact-report","authorization_id":"exact-review","job_id":"exact-work","result_digest":"exact-native-result","candidate_digest":"exact-candidate"}),
    Service("projects.verification_choices","Find existing build receipts","Read only the already retained verification identities for an exactly matched original project, baseline, snapshot and plan. Does not build or write anything.","repository","local-read",ExactProductPlan,previous_project_build,{"repository":"exact-reviewed-repository","revision":"exact-baseline-commit","snapshot":"exact-reviewed-snapshot","plan":"exact-reviewed-plan"}),
    Service("projects.verification_receipt","Read a previously authorized build","Retrieve an exact previously produced isolation receipt for that selected plan. Does not run any process or change a project.","repository","local-read",ExactProductReceipt,previous_project_build,{"repository":"exact-reviewed-repository","revision":"exact-baseline-commit","snapshot":"exact-reviewed-snapshot","plan":"exact-reviewed-plan","receipt_sha":"exact-reviewed-build-observation"}),
    Service("projects.whole_project_compiler_choices","Find exact prior whole-project compiler receipts","Read only retained previously authorized isolated compiler observations matching the exact approved plan and candidate source manifest. Does not launch a tool or change source.","repository","local-read",ExactWholeProjectCompilerPlan,previous_whole_project_compiler,{"plan":"exact-owner-reviewed-compiler-plan","manifest":"exact-candidate-source-manifest"}),
    Service("projects.whole_project_compiler_receipt","Observe exact prior whole-project compiler receipt","Retrieve exact actual previously authorized isolated compiler diagnostics and original acceptance outcomes. No new build, activation or write.","repository","local-read",ExactWholeProjectCompilerReceipt,previous_whole_project_compiler,{"plan":"exact-owner-reviewed-compiler-plan","manifest":"exact-candidate-source-manifest","receipt_sha":"exact-prior-worker-assessment"}),
    Service("projects.self_upgrade_choices","Find exact previous self-upgrade receipts","Read only an already observed original-source upgrade verification for the exact reviewed transport and built-source identity. Does not run a build or change source.","repository","local-read",ExactSelfUpgrade,previous_self_upgrade,{"transport":"exact-reviewed-self-upgrade-transport","built_source":"exact-original-built-source"}),
    Service("projects.self_upgrade_receipt","Observe selected self-upgrade verification","Read the exact previously authorized baseline and successor verification receipt, including actual failure/diagnostic evidence. No new build, activation or write.","repository","local-read",ExactSelfUpgradeReceipt,previous_self_upgrade,{"transport":"exact-reviewed-self-upgrade-transport","built_source":"exact-original-built-source","receipt_sha":"exact-prior-worker-assessment"}),
    Service("device.health","Observe paired device resource health","Measure the current paired computer CPU load, available memory bytes, disk capacity, network counters, battery and thermal sensor availability. This is actual read-only host telemetry, with no arbitrary device address or operation.","device","local-read",DeviceHealth,lambda a:device_health_projection(),{}),
    Service("skills.catalog","Discover reusable skills","List the owner-scoped Skill Studio definitions, current versions, approval status and execution history counts.","skills","local-read",SkillIndex,lambda a:skill_studio.index(a.limit),{}),
    Service("skills.inspect","Inspect an exact reusable skill","Read an existing skill definition, version, revision identity and approval state; does not execute or approve it.","skills","local-read",SkillIdentity,lambda a:skill_studio.details(a.skill_id),{"skill_id":"exact-skill-identity"}),
    Service("laboratory.inventory","Inspect laboratory model inventory","Discover locally registered model records, installed and upstream revision metadata, without choosing, downloading or executing any model.","laboratory","local-read",LabScope,lambda a:model_lab.list_models(a.app),{"app":"optional-application-identity"}),
    Service("laboratory.experiments","Inspect laboratory experiment evidence","Review actual registered candidate experiments, measured probes and adaptation lineage, compare observed performance and identify missing measurements.","laboratory","local-read",LabScope,lambda a:model_lab.candidate_matrix(a.app),{"app":"optional-application-identity"}),
    Service("crawler.capture","Capture an original public webpage","Retrieve a supplied public HTTPS source and extract original text, exact URL, content hash and provenance for native understanding.","research","public-source-read",Capture,lambda a:browser_crawler.capture_public(a.url,a.text_limit),{"url":"original-public-url"}),
    Service("crawler.scoped_capture","Observe an explicitly authorized same-origin research frontier","Retrieve one exact selected public HTTPS document, refusing every redirect outside the explicit authorized origin and retaining original link text witnesses.","research","public-source-read",ScopedCapture,scoped_capture,{"url":"original-public-url","same_origin":"previously-reviewed-exact-https-origin"}),
    Service("crawler.research","Research and compare public sources","Fetch explicitly supplied public HTTPS sources, compare passages and citations, preserve failures and evidence for independent reasoning.","research","public-source-read",Research,lambda a:browser_crawler.research_sources(a.urls,a.terms,a.text_limit),{"urls":"original-public-urls","terms":"comparison-terms"}),
)
BY_ID={s.ident:s for s in SERVICES}
# These are existing mechanisms with distinct authority and invocation rules.
# Their presence does not grant discovery or execution by the generic reader.
DELEGATED=(
    ("skills.execute","Execute exact approved reusable skill","skills","existing-version-approval-run-contract"),
    ("skills.create","Create a new deterministic skill draft","skills","existing-skill-studio-definition-review"),
    ("skills.creator","Create a reusable typed integration workflow","skills","versioned-service-workflow-draft-and-owner-approval"),
    ("skills.workflow.run","Run an exact approved integration workflow","skills","versioned-service-workflow-approval-and-input-identity"),
    ("repository.context","Investigate exact authorized repository source","engineering","existing-root-and-commit-bound-context"),
    ("artifact.inspect","Inspect an authorized artifact","laboratory","existing-authorized-file-scope"),
    ("automation.manage","Manage persistent scheduled and conditional work","automation","existing-distinct-owner-authority"),
    ("device.observe","Observe device state and screen","device","existing-authenticated-device-capability"),
    ("device.operate","Operate a paired device","device","existing-owner-scoped-action"),
    ("ecosystem.discover","Discover installed signed specialist connectors","connectors","existing-android-signer-pinned-app-bridge"),
    ("ecosystem.invoke","Propose an advertised specialist operation","connectors","existing-signed-partner-and-single-use-review"),
    ("native.science","Design and assess hypotheses and experiments","laboratory","existing-native-cognition-science-engine"),
    ("native.acquire","Acquire reusable knowledge from original evidence","learning","existing-native-source-acquisition"),
)
def catalog():
    descriptors=[s.descriptor() for s in SERVICES]
    delegated=[{"id":i,"title":t,"category":c,"authority":a,"access":"delegated","availableMechanism":True,
                "externalEffectsAuthorized":False,"independentlyQualified":False} for i,t,c,a in DELEGATED]
    body={"schema":SCHEMA,"provider":"paired-windows-worker","descriptors":descriptors,"delegated":delegated,
          "externalEffectsAuthorized":False,"catalogDoesNotAuthorizeExecution":True}
    return {**body,"catalogRevision":pin(body)}

class ReadRequest(Args):
    capability:str=Field(max_length=100)
    revision:str=Field(pattern=r"^[0-9a-f]{64}$")
    inputs:dict
    request_id:str=Field(pattern=r"^[a-zA-Z0-9_-]{8,100}$")

def read(request:ReadRequest):
    service=BY_ID.get(request.capability)
    if service is None:raise HTTPException(404,"Unknown or separately authorized intelligence service")
    descriptor=service.descriptor()
    if request.revision!=descriptor["revision"]:raise HTTPException(409,"Service contract revision changed")
    try:args=service.args.model_validate(request.inputs)
    except ValidationError as exc:raise HTTPException(422,"Intelligence service input does not match advertised contract") from exc
    # Public crawler endpoints validate DNS, HTTPS, robots and body limits.
    # No service accepts a general endpoint, bearer, environment or shell.
    try:result=service.run(args)
    except KeyError as exc:raise HTTPException(404,"Original service record unavailable") from exc
    except ValueError as exc:raise HTTPException(422,"Original service input rejected") from exc
    encoded=canonical(result)
    if len(encoded)>180000:raise HTTPException(413,"Service result requires narrower source scope")
    return {"schema":"asterion.control.integration-observation/1","requestId":request.request_id,
            "capability":service.ident,"revision":request.revision,"access":service.access,
            "payload":result,"payloadJson":encoded.decode("utf-8"),"payloadSha256":sha256(encoded).hexdigest(),
            "observedOnly":True,"generalTruthEstablished":False,"externalEffectsAuthorized":False}
