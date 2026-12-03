"""No-subscription local LLM adapter for the independent Control cycle engine.

Uses ONLY an explicitly configured loopback OpenAI-compatible inference server
(e.g. llama.cpp on owner's Windows machine). No cloud fallback, payment, model
download, auto-installation, hidden remote access or shell execution.

This provider returns generated TEXT for an independently authorized executor;
generated claims are NOT proof of project progress or permission to run tools.
"""
from __future__ import annotations

import hashlib
import json
import re
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass


_MODEL = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.:/-]{0,127}$")
_LOCAL = {"127.0.0.1", "::1", "localhost"}
MAX_PROMPT_CHARS = 24000
_RECOVERABLE_EDIT_OUTPUT = {
    "incomplete_or_multiple_native_tool_calls",
    "invalid_native_tool_call",
    "invalid_native_tool_arguments",
    "duplicate_native_tool_argument",
    "invalid_native_tool_fields",
}


class RejectedNativeOutput(ValueError):
    """A returned native completion had no usable edit proposal."""

    def __init__(self, reason, receipt, response_sha256):
        super().__init__(reason)
        self.receipt = receipt
        self.response_sha256 = response_sha256

# Fixed proposals consumed by the reviewed-source executor, not executable
# commands. Tool calling is opt-in for other users of this transport.
def _object(fields):
    return {"type": "object", "additionalProperties": False,
            "required": list(fields), "properties": fields}


_STRING = {"type": "string"}
_EDIT_TOOLS = [
    {"type": "function", "function": {"name": "submit_edits",
     "description": "Submit exact nonoverlapping replacements in the current reviewed candidate source.",
     "parameters": _object({"task_id": _STRING, "next_work": _STRING,
        "edits": {"type": "array", "minItems": 1, "maxItems": 16,
                  "items": _object({key: _STRING for key in ("path", "before", "after")})}})}},
    {"type": "function", "function": {"name": "read_sources",
     "description": "Request original source pages within the approved committed repository scope.",
     "parameters": _object({"read_sources": {"type": "array", "minItems": 1, "maxItems": 4,
        "items": _object({"path": _STRING, "first_line": {"type": "integer"},
                         "last_line": {"type": "integer"}})}})}},
]


def _strict_object(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError("duplicate_native_tool_argument")
            result[key] = value
        return result
    value = json.loads(raw, object_pairs_hook=pairs)
    if not isinstance(value, dict):
        raise ValueError("invalid_native_tool_arguments")
    return value


def _native_reply(choice):
    """Preserve the actual model proposal; never execute a provider tool call."""
    message = choice["message"]
    calls = message.get("tool_calls")
    finish = choice.get("finish_reason")
    if calls is None or calls == []:
        if finish == "tool_calls":
            raise ValueError("incomplete_or_multiple_native_tool_calls")
        if finish not in (None, "stop"):
            raise ValueError("native_model_completion_not_final")
        return message.get("content"), "text"
    if (finish not in ("stop", "tool_calls") or
            not isinstance(calls, list) or len(calls) != 1 or
            not isinstance(calls[0], dict) or calls[0].get("type") != "function"):
        raise ValueError("incomplete_or_multiple_native_tool_calls")
    function = calls[0].get("function")
    if not isinstance(function, dict) or not isinstance(function.get("arguments"), str):
        raise ValueError("invalid_native_tool_call")
    name = function.get("name")
    allowed = {"submit_edits": {"task_id", "edits", "next_work"}, "read_sources": {"read_sources"}}
    if not isinstance(name, str) or name not in allowed:
        raise ValueError("unoffered_native_tool_call")
    arguments = _strict_object(function["arguments"])
    if set(arguments) != allowed[name]:
        raise ValueError("invalid_native_tool_fields")
    return json.dumps(arguments, ensure_ascii=False, separators=(",", ":")), name




class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


@dataclass(frozen=True)
class LocalModelConfig:
    endpoint: str = "http://127.0.0.1:8080/v1/chat/completions"
    model: str = "local"
    timeout_s: int = 90
    max_tokens: int = 2048
    temperature: float = 0.2
    native_edit_tools: bool = False
    native_source_reads: bool = False

    def __post_init__(self):
        parsed = urllib.parse.urlsplit(self.endpoint)
        if (parsed.scheme != "http" or parsed.hostname not in _LOCAL or
                parsed.username is not None or parsed.password is not None or
                parsed.path != "/v1/chat/completions" or
                parsed.query or parsed.fragment or
                parsed.port is None or not (1 <= parsed.port <= 65535)):
            raise ValueError("local_inference_endpoint_must_be_loopback")
        if not _MODEL.fullmatch(self.model):
            raise ValueError("invalid_local_model_id")
        if not 5 <= self.timeout_s <= 600:
            raise ValueError("invalid_local_timeout")
        if not 16 <= self.max_tokens <= 8192:
            raise ValueError("invalid_output_token_budget")
        if (type(self.native_edit_tools) is not bool or type(self.native_source_reads) is not bool or
                (self.native_source_reads and not self.native_edit_tools)):
            raise ValueError("invalid_native_edit_tools_configuration")
        if not 0 <= self.temperature <= 1:
            raise ValueError("invalid_temperature")


class LocalModelProvider:
    """Callable provider compatible with overnight_supervisor.advance_once."""

    def __init__(self, config: LocalModelConfig):
        self.config = config
        # Never honor HTTP(S)_PROXY, which could turn a local request into an
        # unexpected external paid/privacy-sensitive network operation.
        self.opener = urllib.request.build_opener(
            urllib.request.ProxyHandler({}), urllib.request.HTTPHandler(), _NoRedirect())

    def __call__(self, prompt: str, request_id: str) -> dict:
        if not isinstance(prompt, str) or not 20 <= len(prompt) <= MAX_PROMPT_CHARS:
            raise ValueError("invalid_local_model_prompt")
        if not isinstance(request_id, str) or not re.fullmatch(
            r"[A-Za-z][A-Za-z0-9_.-]{7,99}", request_id):
            raise ValueError("invalid_model_turn_request_id")
        # Actual inference is never simulated. If the local server is absent,
        # this raises and the supervisor marks dispatch outcome as uncertain.
        payload = {
            "model": self.config.model,
            "stream": False,
            "temperature": self.config.temperature,
            "max_tokens": self.config.max_tokens,
            "messages": [
                {"role": "system", "content":
                 "You are Asterion's locally hosted development reasoning model. "
                 "Only tool receipts and independent tests establish completed work. "
                 "Do not fabricate files, commits, builds, installs or tool results."},
                {"role": "user", "content": prompt},
            ],
        }
        if self.config.native_edit_tools:
            payload["tools"] = _EDIT_TOOLS if self.config.native_source_reads else _EDIT_TOOLS[:1]
            payload["tool_choice"] = "auto"
        data = json.dumps(payload, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        req = urllib.request.Request(
            self.config.endpoint, data=data, method="POST",
            headers={"Content-Type": "application/json",
                     "Accept": "application/json",
                     "X-Asterion-Request-ID": request_id})
        with self.opener.open(req, timeout=self.config.timeout_s) as resp:
            if resp.status != 200:
                raise RuntimeError("local_model_http_error")
            limit = 2_000_000
            raw = resp.read(limit + 1)
            if len(raw) > limit:
                raise ValueError("local_model_output_too_large")
        obj = json.loads(raw)
        if not isinstance(obj, dict):
            raise ValueError("invalid_local_model_response")
        choices = obj.get("choices")
        if not isinstance(choices, list) or not choices:
            raise ValueError("local_model_missing_choices")
        first = choices[0]
        if not isinstance(first, dict) or not isinstance(first.get("message"), dict):
            raise ValueError("local_model_missing_message")
        response_sha256 = hashlib.sha256(raw).hexdigest()
        receipt = obj.get("id")
        if not isinstance(receipt, str) or not 8 <= len(receipt) <= 200:
            # Actual complete bytes can still supply a unique durable receipt
            # when a standards-compatible local engine omits optional "id".
            receipt = "local-sha256-" + hashlib.sha256(
                request_id.encode("utf-8") + b"\0" + raw).hexdigest()
        if self.config.native_edit_tools:
            if first.get("finish_reason") == "length":
                raise RejectedNativeOutput("native_output_token_limit", receipt, response_sha256)
            try:
                answer, transport = _native_reply(first)
            except json.JSONDecodeError as error:
                raise RejectedNativeOutput("invalid_native_tool_json", receipt, response_sha256) from error
            except ValueError as error:
                if str(error) not in _RECOVERABLE_EDIT_OUTPUT:
                    raise
                raise RejectedNativeOutput(str(error), receipt, response_sha256) from error
            if transport == "read_sources" and not self.config.native_source_reads:
                raise ValueError("unoffered_native_source_read")
            if answer is None or (isinstance(answer, str) and not answer.strip()):
                raise RejectedNativeOutput("empty_native_edit_output", receipt, response_sha256)
        else:
            answer, transport = first["message"].get("content"), "text"
        if not isinstance(answer, str) or not answer.strip() or len(answer) > 500000:
            raise ValueError("local_model_no_text_response")
        return {"message_id": receipt, "content": answer,
                "origin": "owner_local_loopback_inference",
                "model": self.config.model, "paid_cloud_used": False,
                "transport": transport, "native_response_sha256": response_sha256}
