"""Authenticated paired-worker routes for portable native Skill Studio artifacts.
The parent Control V2 router retains its existing auth; this router also
requires the original paired bearer when mounted independently in a fixture.
"""
from fastapi import APIRouter, Depends, HTTPException
from pydantic import BaseModel, ConfigDict, Field
from .security import require_token
from . import native_computation_skills as skills

router = APIRouter(prefix="/intelligence/native-skills", dependencies=[Depends(require_token)])

class Draft(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    skill_id: str
    description: str
    capsule: dict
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
        return skills.create(body.skill_id, body.description, body.capsule, body.expected_version)
    except ValueError as exc:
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
