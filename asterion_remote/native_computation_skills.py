"""Durable, versioned storage for portable pure native computation skills.

This extends the existing owner Skill Studio identity and approval store. The
worker stores immutable capsule bytes and metadata; it never interprets the
native source, runs arbitrary Python/shell, or grants remote tool authority.
The paired native kernel must independently validate and execute the capsule.
"""
from __future__ import annotations

import hashlib
import json
import re
import time
from typing import Any

from . import skill_studio

CAPSULE_SCHEMA = "asterion.control.native-computation-skill/1"
KIND = "native-computation-capsule"
ARTIFACT_LIMIT = 16 * 1024 * 1024
_SHA = re.compile(r"^[a-f0-9]{64}$")


def _canonical(value: Any) -> bytes:
    # The worker pins these exact artifact bytes separately from the native
    # domain digest. The native kernel alone rechecks its domain digest and
    # pure closed program semantics before any execution.
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False,
                      allow_nan=False).encode("utf-8")


def _capsule_metadata(capsule: dict) -> dict:
    if not isinstance(capsule, dict) or set(capsule) != {"body", "digest"}:
        raise ValueError("invalid_native_computation_capsule")
    body, native_digest = capsule["body"], capsule["digest"]
    if (not isinstance(body, dict) or body.get("schema") != CAPSULE_SCHEMA or
            not isinstance(native_digest, str) or not _SHA.fullmatch(native_digest) or
            body.get("ambientCapabilitiesAllowed") is not False or
            body.get("externalEffectsAuthorized") is not False or
            body.get("publicationAuthorized") is not False or
            body.get("portableStandaloneExecution") is not True or
            body.get("independentQualificationEstablished") is not False):
        raise ValueError("native_capsule_authority_or_identity_invalid")
    stages = body.get("stages")
    if not isinstance(stages, list) or not 1 <= len(stages) <= 32:
        raise ValueError("invalid_native_capsule_stage_extent")
    programs = []
    for i, stage in enumerate(stages, 1):
        if (not isinstance(stage, dict) or stage.get("id") != f"step{i}" or
                not isinstance(stage.get("program"), dict) or
                not isinstance(stage.get("programDigest"), str) or
                not _SHA.fullmatch(stage["programDigest"])):
            raise ValueError("invalid_native_capsule_stage_identity")
        programs.append(stage["programDigest"])
    if not isinstance(body.get("links"), list):
        raise ValueError("invalid_native_capsule_links")
    return {"nativeCapsuleDigest": native_digest, "stageProgramDigests": programs,
            "stageCount": len(stages), "linkCount": len(body["links"]),
            "nativeSemanticValidationEstablishedByWorker": False,
            "externalEffectsAuthorized": False}


def _artifacts(db) -> None:
    db.execute("""CREATE TABLE IF NOT EXISTS native_skill_capsule_artifacts(
        artifact_sha256 TEXT PRIMARY KEY, capsule BLOB NOT NULL, created_ms INTEGER NOT NULL)
    """)


def _validate_definition(definition: dict, db=None) -> dict:
    if (not isinstance(definition, dict) or definition.get("schema_version") != 3 or
            definition.get("kind") != KIND or
            definition.get("externalEffectsAuthorized") is not False or
            not isinstance(definition.get("artifactSha256"), str) or
            not _SHA.fullmatch(definition["artifactSha256"])):
        raise ValueError("invalid_native_capsule_definition")
    owned = db is None
    if owned:
        db = skill_studio._db()
    try:
        _artifacts(db)
        row = db.execute("SELECT capsule FROM native_skill_capsule_artifacts WHERE artifact_sha256=?",
                         (definition["artifactSha256"],)).fetchone()
        if row is None:
            raise ValueError("native_capsule_artifact_not_retained")
        raw = bytes(row["capsule"])
        if hashlib.sha256(raw).hexdigest() != definition["artifactSha256"]:
            raise ValueError("native_capsule_artifact_identity_changed")
        capsule = json.loads(raw.decode("utf-8"))
        if _canonical(capsule) != raw:
            raise ValueError("native_capsule_artifact_not_canonical")
        metadata = _capsule_metadata(capsule)
        for key, value in metadata.items():
            if definition.get(key) != value:
                raise ValueError("native_capsule_metadata_changed")
        return capsule
    finally:
        if owned:
            db.close()


def create(skill_id: str, description: str, capsule: dict, expected_version: int) -> dict:
    """Store a portable artifact and draft through existing exact versions.

    expected_version=0 admits a new skill. A changed definition always needs
    its own existing owner approval; never silently replace a concurrent edit.
    """
    skill_studio._valid_id(skill_id)
    if not isinstance(description, str) or not 4 <= len(description) <= 180:
        raise ValueError("invalid_native_capsule_description")
    if type(expected_version) is not int or expected_version < 0:
        raise ValueError("native_capsule_expected_version_required")
    metadata = _capsule_metadata(capsule)
    raw = _canonical(capsule)
    if not raw or len(raw) > ARTIFACT_LIMIT:
        raise ValueError("native_capsule_artifact_too_large")
    artifact_sha = hashlib.sha256(raw).hexdigest()
    definition = {"schema_version": 3, "kind": KIND, "description": description,
                  "artifactSha256": artifact_sha, **metadata}
    # The content is immutable and separately pinned. A version CAS failure
    # may leave an unreferenced blob, never an approved or overwritten skill.
    with skill_studio._LOCK:
        db = skill_studio._db()
        try:
            _artifacts(db)
            db.execute("BEGIN IMMEDIATE")
            current = db.execute("SELECT version, definition FROM skills WHERE id=?", (skill_id,)).fetchone()
            if (current["version"] if current else 0) != expected_version:
                raise ValueError("definition_changed_before_save")
            if current is not None and json.loads(current["definition"]).get("kind") != KIND:
                raise ValueError("native_capsule_cannot_replace_other_skill_kind")
            db.execute("INSERT OR IGNORE INTO native_skill_capsule_artifacts VALUES(?,?,?)",
                       (artifact_sha, raw, time.time_ns() // 1_000_000))
            _validate_definition(definition, db)
            db.commit()
        except BaseException:
            if db.in_transaction:
                db.rollback()
            raise
        finally:
            db.close()
        saved = skill_studio._save_definition(skill_id, definition, expected_version)
    return {**saved, "artifactSha256": artifact_sha, "nativeCapsuleDigest": metadata["nativeCapsuleDigest"],
            "nativeSemanticValidationEstablishedByWorker": False,
            "nativeProgramExecutedByWorker": False, "externalEffectsAuthorized": False}


def load(skill_id: str, version: int, revision: str) -> dict:
    """Read exact current bytes for owner review, not execution admission."""
    skill_studio._valid_id(skill_id)
    if type(version) is not int or version < 1 or not isinstance(revision, str) or not _SHA.fullmatch(revision):
        raise ValueError("invalid_native_capsule_version_identity")
    with skill_studio._LOCK:
        entry = skill_studio.details(skill_id)
        if entry["version"] != version or entry["sha256"] != revision:
            raise ValueError("native_capsule_version_changed")
        definition = entry["definition"]
        if hashlib.sha256(skill_studio._canonical(definition).encode("utf8")).hexdigest() != revision:
            raise ValueError("native_capsule_definition_identity_changed")
        capsule = _validate_definition(definition)
    return {"schema": "asterion.control.registered-native-computation-skill/1", "skillId": skill_id,
            "version": version, "revision": revision, "state": entry["state"], "approvalMs": entry["approved_ms"],
            "artifactSha256": definition["artifactSha256"], "capsule": capsule,
            "nativeSemanticValidationRequired": True, "nativeProgramExecutedByWorker": False,
            "externalEffectsAuthorized": False}


def load_approved(skill_id: str, version: int, revision: str, approval_ms: int) -> dict:
    """Pin the exact existing approved version for paired native execution.

    This is storage admission only. It does not execute anything or grant
    privileges to the native program or the device; the existing native host
    validates purity and input evidence before execution.
    """
    if type(approval_ms) is not int or approval_ms < 1:
        raise PermissionError("exact_native_capsule_owner_approval_required")
    with skill_studio._LOCK:
        result = load(skill_id, version, revision)
        if result["state"] != "approved" or result["approvalMs"] != approval_ms:
            raise PermissionError("exact_native_capsule_owner_approval_required")
    return {**result, "exactApprovedPortableDefinitionObserved": True}
