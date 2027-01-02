"""Authenticated Asterion Control V2 services (Windows side, additive).

Existing control, pairing, WSS and Android endpoints remain unchanged.
No remote client may enable VPN or change Android policy through these routes.
Owner-approval secret is distinct from the regular paired bearer.
"""
from __future__ import annotations

import hmac
import os
from pathlib import Path
from typing import Literal
import subprocess

from fastapi import APIRouter, Depends, Header, HTTPException, Request
from pydantic import BaseModel, Field, StrictInt, ConfigDict, model_validator

from .security import require_token
from . import security_scanner,model_lab,skill_studio,workflow_automation,artifact_inspection,artifact_dependency_report
from .security import configured_token

router=APIRouter(prefix="/api/v1/v2",dependencies=[Depends(require_token)])

# Portable native computation capsules use the existing paired worker and
# Skill Studio owner approval; the worker never evaluates their program.
from . import native_computation_skill_routes
router.include_router(native_computation_skill_routes.router)


# Intelligence discovery reuses exactly the original authenticated worker.
from . import intelligence_services
@router.get("/intelligence/capabilities")
def intelligence_capabilities():
    return intelligence_services.catalog()

@router.post("/intelligence/read")
def intelligence_read(body:intelligence_services.ReadRequest):
    return intelligence_services.read(body)


from . import service_skills
class ServiceSkillDraft(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    skill_id:str
    description:str
    workflow:dict
    expected_version:int|None=None

class ServiceSkillRun(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    skill_id:str
    revision:str
    version:int
    approval_ms:int
    request_id:str
    inputs:dict

@router.post("/intelligence/skills/draft")
def intelligence_skill_draft(body:ServiceSkillDraft):
    try:return service_skills.create(body.skill_id,body.description,body.workflow,body.expected_version)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc

@router.post("/intelligence/skills/run")
def intelligence_skill_run(body:ServiceSkillRun):
    try:return service_skills.run(body.skill_id,body.revision,body.version,body.approval_ms,body.request_id,body.inputs)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except PermissionError as exc:raise HTTPException(403,str(exc)) from exc


@router.get("/intelligence/skills/run/{request_id}/observations")
def intelligence_skill_observations(request_id:str,skill_id:str,after_index:int=-1,max_bytes:int|None=None):
    try:return service_skills.observations(skill_id,request_id,after_index,max_bytes)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc
    except KeyError as exc:raise HTTPException(404,"Skill run not found") from exc


def _owner_approval(value: str | None):
    expected=os.getenv("ASTERION_OWNER_APPROVAL_SECRET","")
    # On Windows, the owner must explicitly configure a second credential
    # before any privileged quarantine or skill activation is possible.
    if len(expected)<32 or not value or not hmac.compare_digest(
            value.encode("utf8"),expected.encode("utf8")):
        raise HTTPException(403,"Separate owner approval required")


def _authorized_path(value:str)->Path:
    # Reuse existing Control's configured roots, symlink checks and policy.
    from .app import safe_path
    return safe_path(value)


def _vault()->Path:
    root=Path(os.getenv("ASTERION_QUARANTINE_ROOT",str(
        Path(os.getenv("LOCALAPPDATA",str(Path.home())))/
        "AsterionControl"/"quarantine-v2")))
    root.mkdir(parents=True,exist_ok=True)
    return root


class ScanRequest(BaseModel):
    path:str=Field(min_length=1,max_length=2048)
    profile:str=Field(default="auto",pattern="^(auto|quick|standard|deep)$")


@router.post("/security/scan")
def security_scan(body:ScanRequest):
    try:
        return security_scanner.scan(_authorized_path(body.path),level=body.profile)
    except (ValueError,OSError) as exc:
        raise HTTPException(422,type(exc).__name__) from exc


class QuarantineRequest(BaseModel):
    path:str=Field(min_length=1,max_length=2048)
    file_sha256:str=Field(pattern=r"^[0-9a-f]{64}$")


@router.post("/security/quarantine")
def security_quarantine(body:QuarantineRequest,
                        x_owner_approval:str|None=Header(default=None)):
    _owner_approval(x_owner_approval)
    try:
        return security_scanner.quarantine(_authorized_path(body.path),_vault(),
                                           body.file_sha256)
    except (ValueError,OSError) as exc:
        raise HTTPException(409,type(exc).__name__) from exc


class RestoreRequest(BaseModel):
    quarantine_id:str=Field(pattern=r"^[0-9a-f]{32}$")


@router.post("/security/quarantine/restore")
def security_restore(body:RestoreRequest,
                     x_owner_approval:str|None=Header(default=None)):
    _owner_approval(x_owner_approval)
    try:
        # Revalidate current configured scope, not the historical grant.
        vault=_vault()
        original=security_scanner.original_destination(body.quarantine_id,vault)
        authorized=_authorized_path(str(original))
        if original.is_symlink() or authorized!=original:
            raise ValueError("restore_destination_identity_changed")
        return security_scanner.restore(body.quarantine_id,vault,authorized)
    except FileNotFoundError as exc:
        raise HTTPException(404,"Quarantine item not found") from exc
    except (ValueError,OSError) as exc:
        raise HTTPException(409,type(exc).__name__) from exc


@router.get("/security/quarantine")
def security_quarantine_inventory(limit:int=50):
    try:return security_scanner.inventory(_vault(),limit)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


class ArtifactInspectionRequest(BaseModel):
    path:str=Field(min_length=1,max_length=2048)
    expected_sha256:str=Field(pattern=r"^[a-f0-9]{64}$")

@router.post("/laboratory/artifacts/inspect")
def inspect_external_artifact(body:ArtifactInspectionRequest):
    try:
        return artifact_inspection.inspect(_authorized_path(body.path),body.expected_sha256)
    except ValueError as exc:
        raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:
        raise HTTPException(422,type(exc).__name__) from exc

class ArtifactInventoryRequest(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    path:str=Field(min_length=1,max_length=2048)
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class ArtifactDependencySource(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    path:str=Field(min_length=1,max_length=2048)
    expected_sha256:str=Field(pattern=r"^[a-f0-9]{64}$")
    locator_sha256:str=Field(pattern=r"^[a-f0-9]{64}$")


class ArtifactDependencyRequest(BaseModel):
    model_config=ConfigDict(extra="forbid",strict=True)
    consumer:ArtifactDependencySource
    provider:ArtifactDependencySource
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


@router.post("/laboratory/artifacts/inventory")
def inventory_selected_artifact(body:ArtifactInventoryRequest,authorization:str|None=Header(default=None)):
    artifact_dependency_report.require_scope(authorization,body.scope_pin)
    try:
        # Owner selects one original local file. The report carries only its
        # exact content identity and declared metadata, never file bytes.
        result=artifact_dependency_report.describe(_authorized_path(body.path),body.path,body.scope_pin)
    except ValueError as exc:raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:raise HTTPException(422,type(exc).__name__) from exc
    artifact_dependency_report.require_scope(authorization,body.scope_pin)
    return result


@router.post("/laboratory/artifacts/dependency-fit")
def compare_selected_artifact_dependency(body:ArtifactDependencyRequest,authorization:str|None=Header(default=None)):
    artifact_dependency_report.require_scope(authorization,body.scope_pin)
    try:
        result=artifact_dependency_report.compare(_authorized_path(body.consumer.path),body.consumer,
            _authorized_path(body.provider.path),body.provider,body.scope_pin)
    except ValueError as exc:raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:raise HTTPException(422,type(exc).__name__) from exc
    artifact_dependency_report.require_scope(authorization,body.scope_pin)
    return result


class ArtifactCompatibilityRequest(BaseModel):
    left:ArtifactInspectionRequest
    right:ArtifactInspectionRequest

@router.post("/laboratory/artifacts/compatibility")
def compare_external_artifact_interfaces(body:ArtifactCompatibilityRequest):
    try:
        return artifact_inspection.compatibility(_authorized_path(body.left.path),body.left.expected_sha256,
            _authorized_path(body.right.path),body.right.expected_sha256)
    except ValueError as exc:raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:raise HTTPException(422,type(exc).__name__) from exc

class ArtifactDisassemblyRequest(ArtifactInspectionRequest):
    section:StrictInt=Field(ge=0,lt=96)
    offset:StrictInt=Field(ge=0,le=64*1024*1024)
    length:StrictInt=Field(ge=1,le=16384)


class ArtifactControlFlowRequest(ArtifactDisassemblyRequest):
    entry_addresses:list[StrictInt]|None=Field(default=None,min_length=1,max_length=64)

@router.post("/laboratory/artifacts/control-flow")
def recover_external_artifact_control_flow(body:ArtifactControlFlowRequest):
    try:
        return artifact_inspection.control_flow(_authorized_path(body.path),body.expected_sha256,
            body.section,body.offset,body.length,body.entry_addresses)
    except ValueError as exc:raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:raise HTTPException(422,type(exc).__name__) from exc

@router.post("/laboratory/artifacts/disassemble")
def disassemble_external_artifact(body:ArtifactDisassemblyRequest):
    try:
        return artifact_inspection.disassemble(_authorized_path(body.path),body.expected_sha256,
            body.section,body.offset,body.length)
    except ValueError as exc:
        raise HTTPException(422,str(exc)[:120]) from exc
    except OSError as exc:
        raise HTTPException(422,type(exc).__name__) from exc


class RepositoryContextRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    root:str=Field(min_length=1,max_length=2048)
    project:str=Field(min_length=1,max_length=120)
    revision:str=Field(pattern=r"^[a-f0-9]{40}$")
    branch:str|None=Field(default=None,min_length=1,max_length=160)
    scopes:list[str]=Field(min_length=1,max_length=32)
    operation:Literal["catalog","read","symbols","find_symbol"]
    path:str|None=Field(default=None,max_length=1024)
    first_line:StrictInt|None=Field(default=None,ge=1)
    last_line:StrictInt|None=Field(default=None,ge=1)
    symbol:str|None=Field(default=None,max_length=120)
    after:str=Field(default="",max_length=1024)
    after_line:StrictInt=Field(default=0,ge=0)
    category:Literal["source","documentation","build","other"]|None=None
    limit:StrictInt=Field(default=50,ge=1,le=100)

    @model_validator(mode="after")
    def exact_operation(self):
        if any(not isinstance(p,str) or not 1<=len(p)<=1024 for p in self.scopes):
            raise ValueError("invalid_repository_scope")
        if (self.path is not None)!=(self.operation in ("read","symbols")):
            raise ValueError("exact_source_path_required")
        if (self.first_line is not None)!=(self.operation=="read") or (self.last_line is not None)!=(self.operation=="read"):
            raise ValueError("exact_source_page_required")
        if (self.symbol is not None)!=(self.operation=="find_symbol"):
            raise ValueError("exact_symbol_required")
        if self.operation!="catalog" and self.category is not None:
            raise ValueError("catalog_parameters_not_applicable")
        if (self.after and self.operation not in ("catalog","find_symbol")) or (
                self.after_line and (self.operation!="find_symbol" or not self.after)):
            raise ValueError("repository_cursor_not_applicable")
        return self


@router.post("/engineering/repository/context")
def engineering_repository_context(body:RepositoryContextRequest):
    # Reuse the same authorized filesystem roots; no checkout, credentials,
    # arbitrary Git arguments, uncommitted source, or remote repository access.
    from .repository_context import RepositoryContext
    root=_authorized_path(body.root)
    try:
        if not root.is_dir() or not (root/".git").exists():
            raise ValueError("authorized_repository_root_required")
        context=RepositoryContext(root,body.project,body.revision,body.scopes)
        ref=context.verify_branch(body.branch) if body.branch else None
        if body.operation=="catalog":
            result=context.catalog_page(body.after,body.limit,body.category)
        elif body.operation=="read":
            result=context.read(body.path,body.first_line,body.last_line)
        elif body.operation=="symbols":
            result={"items":context.symbols(body.path)[:body.limit]}
        else:result=context.find_symbol_page(body.symbol,body.limit,body.after,body.after_line)
        if body.branch:context.verify_branch(body.branch)
        return {**result,"project":body.project,"commit":context.commit,"branch_ref":ref,
                "operation":body.operation,"working_tree_modified":False}
    except ValueError as exc:raise HTTPException(422,str(exc)[:160]) from exc
    except (OSError,RuntimeError,subprocess.SubprocessError) as exc:
        raise HTTPException(409,"Exact committed repository context unavailable") from exc


class ModelWatch(BaseModel):
    app:str=Field(min_length=3,max_length=80)
    repo:str=Field(min_length=5,max_length=201)
    installed_sha:str=""


@router.get("/models")
def models(app:str=""):
    try:return model_lab.list_models(app)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/models/candidates")
def model_candidates(app:str=""):
    # Read-only view of the original laboratory, including immutable adapter
    # lineage. Metadata never grants deployment or execution permission.
    try:return model_lab.candidate_matrix(app)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.post("/models/watch")
def model_watch(body:ModelWatch):
    try:return model_lab.watch(body.app,body.repo,body.installed_sha)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.post("/models/refresh")
def model_refresh(body:ModelWatch):
    try:return model_lab.refresh(body.app,body.repo)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/models/recommendations/{app}")
def model_recommendations(app:str):
    try:return model_lab.recommendations(app)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


class ModelBenchmark(BaseModel):
    app:str
    repo:str
    sha:str
    task_score:float=Field(ge=0,le=1)
    latency_ms:float=Field(gt=0)
    ram_mb:float=Field(gt=0)
    thermal_ok:bool
    verified:bool
    evidence_sha256:str


@router.post("/models/benchmark")
def model_benchmark(body:ModelBenchmark):
    try:return model_lab.benchmark(**body.model_dump())
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


class SkillCreate(BaseModel):
    id:str=Field(min_length=4,max_length=72)
    description:str=Field(min_length=4,max_length=180)
    device:str
    steps:list[dict]=Field(min_length=1,max_length=80)
    timeout_s:int=Field(default=120,ge=2,le=300)
    expected_version:int|None=Field(default=None,ge=0)
    stop_on_error:bool=True


@router.post("/skills")
def create_skill(body:SkillCreate):
    try:return skill_studio.create(body.id,body.description,body.device,
                                   body.steps,body.timeout_s,body.expected_version,body.stop_on_error)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/skills")
def list_skills(limit:int=40):
    try:return skill_studio.index(limit)
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/skills/{skill_id}")
def get_skill(skill_id:str):
    try:return skill_studio.details(skill_id)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/skills/{skill_id}/versions")
def skill_versions(skill_id:str):
    try:return skill_studio.versions(skill_id)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.get("/skills/{skill_id}/versions/{version}")
def skill_historical_definition(skill_id:str,version:int):
    try:return skill_studio.historical_definition(skill_id,version)
    except KeyError as exc:raise HTTPException(404,"Skill version not found") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


@router.get("/skills/{skill_id}/runs")
def skill_runs(skill_id:str,limit:int=40,request_id:str|None=None):
    try:
        if skill_studio.details(skill_id)["definition"].get("kind")=="service-workflow":
            output=service_skills.runs(skill_id,limit)
            if request_id is not None:output["runs"]=[r for r in output["runs"] if r["requestId"]==request_id]
            return output
        return skill_studio.runs(skill_id,limit,request_id)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


class SkillRollback(BaseModel):
    version:int=Field(ge=1)
    current_sha256:str=Field(pattern=r"^[0-9a-f]{64}$")
    current_version:StrictInt|None=Field(default=None,ge=1)
    target_sha256:str|None=Field(default=None,pattern=r"^[0-9a-f]{64}$")


@router.post("/skills/{skill_id}/rollback")
def rollback_skill(skill_id:str,body:SkillRollback,x_owner_approval:str|None=Header(default=None)):
    _owner_approval(x_owner_approval)
    try:return skill_studio.rollback(skill_id,body.version,body.current_sha256,
        expected_current_version=body.current_version,expected_target_sha256=body.target_sha256)
    except KeyError as exc:raise HTTPException(404,"Skill version not found") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


class SkillApproval(BaseModel):
    sha256:str=Field(pattern=r"^[0-9a-f]{64}$")
    version:StrictInt|None=Field(default=None,ge=1)


@router.post("/skills/{skill_id}/approve")
def approve_skill(skill_id:str,body:SkillApproval,
                  x_owner_approval:str|None=Header(default=None)):
    _owner_approval(x_owner_approval)
    try:return skill_studio.approve(skill_id,body.sha256,expected_version=body.version)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


@router.post("/skills/{skill_id}/revoke")
def revoke_skill(skill_id:str,x_owner_approval:str|None=Header(default=None)):
    _owner_approval(x_owner_approval)
    try:return skill_studio.revoke(skill_id)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc


class SkillExecution(BaseModel):
    sha256:str=Field(pattern=r"^[0-9a-f]{64}$")
    request_id:str=Field(min_length=8,max_length=100,
        pattern=r"^[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}$")
    version:StrictInt|None=Field(default=None,ge=1)
    approval_ms:StrictInt|None=Field(default=None,gt=0)


@router.post("/skills/{skill_id}/run")
def execute_skill(skill_id:str,body:SkillExecution):
    if body.request_id.startswith("automation-"):
        raise HTTPException(403,"Reserved automation identity")
    if (body.version is None)!=(body.approval_ms is None):
        raise HTTPException(422,"Exact version and approval revision must be supplied together")
    try:return skill_studio.execute(skill_id,body.sha256,body.request_id,
        expected_version=body.version,expected_approval_ms=body.approval_ms)
    except KeyError as exc:raise HTTPException(404,"Skill not found") from exc
    except PermissionError as exc:raise HTTPException(403,str(exc)) from exc
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


class PhoneWorkflowCancellation(BaseModel):
    model_config={"extra":"forbid"}
    sha256:str=Field(pattern=r"^[a-f0-9]{64}$")
    version:StrictInt=Field(ge=1)
    approval_ms:StrictInt=Field(gt=0)
    session_id:str=Field(pattern=r"^[a-f0-9]{32}$")


@router.post("/skills/{skill_id}/runs/{request_id}/cancel")
def cancel_phone_workflow(skill_id:str,request_id:str,body:PhoneWorkflowCancellation):
    try:return skill_studio.cancel_exact_run(skill_id,request_id,body.sha256,body.version,body.approval_ms,body.session_id)
    except KeyError as exc:raise HTTPException(404,"Workflow run not found") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


def _automation_owner(request:Request,authorization:str|None=Header(default=None),
                      x_owner_approval:str|None=Header(default=None)):
    # A paired device key is not a standing grant to execute future work.
    import ipaddress
    from .pairing import private_peer
    supplied=authorization[7:] if authorization and authorization.startswith("Bearer ") else ""
    if not hmac.compare_digest(supplied.encode(),configured_token().encode()):
        raise HTTPException(403,"Owner host key required")
    if not request.client or not private_peer(request.client.host):
        raise HTTPException(403,"Private owner transport required")
    if request.url.scheme!="https" and not ipaddress.ip_address(request.client.host).is_loopback:
        raise HTTPException(403,"Use the local Windows dashboard or private HTTPS")
    _owner_approval(x_owner_approval)


@router.post("/automations",dependencies=[Depends(_automation_owner)])
def create_automation(body:workflow_automation.ScheduleRequest):
    try:return workflow_automation.create(body,_authorized_path)
    except KeyError as exc:raise HTTPException(404,"Workflow or prerequisite unavailable") from exc
    except PermissionError as exc:raise HTTPException(403,str(exc)) from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


@router.get("/automations",dependencies=[Depends(_automation_owner)])
def list_automations():
    return workflow_automation.list_schedules()


@router.get("/automations/{ident}",dependencies=[Depends(_automation_owner)])
def automation_status(ident:str):
    try:return workflow_automation.status(ident)
    except KeyError as exc:raise HTTPException(404,"Automation unavailable") from exc
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc


@router.post("/automations/{ident}/cancel",dependencies=[Depends(_automation_owner)])
def cancel_automation(ident:str):
    try:return workflow_automation.cancel(ident)
    except KeyError as exc:raise HTTPException(404,"Automation unavailable") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


@router.post("/automations/{ident}/pause",dependencies=[Depends(_automation_owner)])
def pause_automation(ident:str):
    try:return workflow_automation.pause(ident)
    except KeyError as exc:raise HTTPException(404,"Automation unavailable") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc


@router.post("/automations/{ident}/resume",dependencies=[Depends(_automation_owner)])
def resume_automation(ident:str):
    try:return workflow_automation.resume(ident)
    except KeyError as exc:raise HTTPException(404,"Automation unavailable") from exc
    except ValueError as exc:raise HTTPException(409,str(exc)) from exc
