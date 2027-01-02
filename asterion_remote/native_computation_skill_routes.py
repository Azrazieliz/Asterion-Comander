"""Authenticated paired-worker routes for portable native Skill Studio artifacts.
The parent Control V2 router retains its existing auth; this router also
requires the original paired bearer when mounted independently in a fixture.
"""
import hashlib
import json
from fastapi import APIRouter, Depends, HTTPException
from pydantic import BaseModel, ConfigDict, Field
from .security import require_token
from . import native_computation_skills as skills

router = APIRouter(prefix="/intelligence/native-skills", dependencies=[Depends(require_token)])

class Draft(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    skill_id: str
    description: str
    capsule: dict | None = None
    capsule_json: str | None = None
    original_artifact_sha256: str | None = None
    exact_encoding: bool = False
    expected_version: int = Field(ge=0)

class Version(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    skill_id: str
    version: int = Field(ge=1)
    revision: str

class ApprovedVersion(Version):
    approval_ms: int = Field(ge=1)
    exact_encoding: bool = False

@router.post("/draft")
def create_draft(body: Draft):
    try:
        if body.capsule_json is None:
            if body.capsule is None or body.original_artifact_sha256 is not None or body.exact_encoding:
                raise ValueError("exact_native_capsule_source_required")
            return skills.create(body.skill_id, body.description, body.capsule, body.expected_version)
        # Exact private source transport: avoid Android reserialization of the
        # nested typed numbers. The immutable worker artifact follows the
        # existing canonical storage contract, with an actual reopened receipt.
        if body.capsule is not None or not body.exact_encoding:
            raise ValueError("exact_native_capsule_transport_conflict")
        raw = body.capsule_json.encode("utf-8")
        if not raw or len(raw) > skills.ARTIFACT_LIMIT or hashlib.sha256(raw).hexdigest() != body.original_artifact_sha256:
            raise ValueError("exact_native_capsule_original_bytes_changed")
        def unique_object(pairs):
            obj = {}
            for key, value in pairs:
                if key in obj:
                    raise ValueError("duplicate_native_capsule_json_key")
                obj[key] = value
            return obj
        def nonfinite(_):
            raise ValueError("nonfinite_native_capsule_json_number")
        capsule = json.loads(raw.decode("utf-8"), object_pairs_hook=unique_object, parse_constant=nonfinite)
        if not isinstance(capsule, dict):
            raise ValueError("invalid_native_computation_capsule")
        canonical = skills._canonical(capsule)
        # The existing paired JSON response is limited to 500,000 bytes.
        # Fail before any write if the exact returned artifact cannot fit.
        from .windows_reverse_rpc import MAX_REPLY
        if len(json.dumps(canonical.decode("utf-8"), ensure_ascii=False).encode("utf-8")) + 4096 > MAX_REPLY:
            raise ValueError("exact_native_capsule_draft_receipt_exceeds_transport")
        draft = skills.create(body.skill_id, body.description, capsule, body.expected_version)
        observed = skills.load(body.skill_id, draft["version"], draft["sha256"])
        reopened = skills._canonical(observed["capsule"])
        if (observed["state"] != "draft" or observed["approvalMs"] != 0 or
                observed["artifactSha256"] != draft["artifactSha256"] or
                hashlib.sha256(reopened).hexdigest() != draft["artifactSha256"] or
                reopened != canonical):
            raise ValueError("exact_native_capsule_reopened_draft_changed")
        return {**draft, "originalArtifactSha256": body.original_artifact_sha256,
                "capsuleJson": reopened.decode("utf-8"), "actualReopenedDraftArtifactVerified": True}
    except (ValueError, KeyError) as exc:
        raise HTTPException(422, str(exc)) from exc

@router.post("/load")
def load(body: Version):
    try:
        return skills.load(body.skill_id, body.version, body.revision)
    except KeyError as exc:
        raise HTTPException(404, "Native computation skill not found") from exc
    except ValueError as exc:
        raise HTTPException(422, str(exc)) from exc

@router.post("/load-approved")
def load_approved(body: ApprovedVersion):
    try:
        result = skills.load_approved(body.skill_id, body.version, body.revision, body.approval_ms)
        if body.exact_encoding:
            # Android JSON writers can change decimal token types. Preserve
            # the verified artifact bytes; do not send a duplicate parsed copy.
            result["capsuleJson"] = skills._canonical(result.pop("capsule")).decode("utf-8")
        return result
    except KeyError as exc:
        raise HTTPException(404, "Native computation skill not found") from exc
    except PermissionError as exc:
        raise HTTPException(403, str(exc)) from exc
    except ValueError as exc:
        raise HTTPException(422, str(exc)) from exc
