"""Owner-configured specialist portfolio for the existing verified development Cycle.

A provider is a proposal generator, not a permission grant or source of truth.
Different pretrained models or adapters can supply independent proposals against
the same reviewed Git parent and exact candidate state. Only the existing
CandidateExecutor and independent tests can accept an edit.

All model endpoints retain the existing loopback-only transport. A separately
self-hosted service may be reached through the existing owner's worker setup,
not arbitrary model-provided URLs. No downloading, cloud routing, starting
services, credential changes, or parallel model residency is performed here.
"""
from __future__ import annotations

from dataclasses import dataclass
import urllib.error
import re
from .local_model_provider import LocalModelConfig

_DIGEST = re.compile(r"[a-f0-9]{64}")
_ID = re.compile(r"[a-z][a-z0-9_-]{2,63}")


@dataclass(frozen=True)
class Specialist:
    identity: str
    components: tuple[str, ...]
    config: LocalModelConfig
    base_sha256: str
    adapter_sha256: str | None
    evidence_sha256: str
    priority: int

    def provenance(self):
        # A reviewed manifest binds these identities. This is not a live
        # measurement of the service's loaded model.
        return {"id": self.identity, "model": self.config.model,
                "declared_base_sha256": self.base_sha256,
                "declared_adapter_sha256": self.adapter_sha256,
                "reviewed_evidence_sha256": self.evidence_sha256,
                "loaded_weight_identity_verified": False}


def reviewed_specialists(entries, approved, *, native_source_reads=False):
    """Match runtime configuration to versioned, explicitly reviewed identities.

    The reviewed manifest owns task-component scope and provenance. The local
    owner configuration supplies service locations only; a model cannot choose
    an endpoint or expand the approved component scope.
    """
    if not isinstance(entries, list) or not 1 <= len(entries) <= 8:
        raise ValueError("invalid_specialist_runtime_configuration")
    if not isinstance(approved, dict):
        raise ValueError("reviewed_specialists_required")
    output = []
    seen = set()
    for entry in entries:
        if not isinstance(entry, dict) or set(entry) != {"id", "endpoint"}:
            raise ValueError("invalid_specialist_endpoint_configuration")
        identity = entry["id"]
        if not isinstance(identity, str) or not _ID.fullmatch(identity) or identity in seen:
            raise ValueError("invalid_specialist_identity")
        seen.add(identity)
        item = approved.get(identity)
        if not isinstance(item, dict) or set(item) != {
            "components", "model", "base_sha256", "adapter_sha256",
            "evidence_sha256", "priority", "max_tokens", "timeout_s"
        }:
            raise ValueError("unreviewed_specialist")
        components = item["components"]
        if (not isinstance(components, list) or not components or len(components)>32 or
                any(not isinstance(c,str) or not 2<=len(c)<=80 for c in components) or
                len(set(components))!=len(components)):
            raise ValueError("invalid_specialist_component_scope")
        for field in ("base_sha256", "evidence_sha256"):
            if not isinstance(item[field],str) or not _DIGEST.fullmatch(item[field]):
                raise ValueError("invalid_specialist_provenance")
        adapter = item["adapter_sha256"]
        if adapter is not None and (not isinstance(adapter,str) or not _DIGEST.fullmatch(adapter)):
            raise ValueError("invalid_specialist_adapter_identity")
        if type(item["priority"]) is not int or not 0<=item["priority"]<=9:
            raise ValueError("invalid_specialist_priority")
        if type(item["max_tokens"]) is not int or type(item["timeout_s"]) is not int:
            raise ValueError("invalid_specialist_compute_budget")
        config = LocalModelConfig(endpoint=entry["endpoint"], model=item["model"],
                                  max_tokens=item["max_tokens"], timeout_s=item["timeout_s"],
                                  native_edit_tools=True, native_source_reads=native_source_reads)
        output.append(Specialist(identity, tuple(components), config,
                                  item["base_sha256"],adapter,item["evidence_sha256"],item["priority"]))
    return tuple(sorted(output, key=lambda x:(x.priority,x.identity)))


class ProposalPortfolio:
    """Bounded sequential compute; no textual majority vote or self-certification."""
    def __init__(self, primary, specialists, provider_factory, task):
        self.primary = primary
        self.entries = tuple(s for s in specialists if task["component"] in s.components)
        self.factory = provider_factory
        self.used = set()
        self.current = None
        self.provider = primary

    def choose(self):
        for specialist in self.entries:
            if specialist.identity not in self.used:
                self.used.add(specialist.identity)
                self.current = specialist
                self.provider = self.factory(specialist.config)
                return
        self.current = None
        self.provider = self.primary

    def __call__(self, prompt, request, *, primary_override=None):
        unavailable=[]
        while True:
            try:
                provider = primary_override if self.current is None and primary_override is not None else self.provider
                result = provider(prompt, request)
                break
            except urllib.error.URLError as error:
                # A refused TCP connect did not dispatch inference. Do not
                # retry a timeout, partial response or ambiguous live request.
                if self.current is None or not isinstance(error.reason,ConnectionRefusedError):
                    raise
                unavailable.append(self.current.provenance())
                self.choose()
        provenance = self.current.provenance() if self.current else {
            "id":"primary", "loaded_weight_identity_verified":False}
        return {**result, "proposal_provider":provenance,
                "undispatched_specialists":unavailable}
