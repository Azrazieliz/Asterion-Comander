"""Authenticated journal read-back is not a replay of a phone mutation."""

import httpx
import pytest
from fastapi import HTTPException

from asterion_remote import native_routes, phone_bridge


class PairedTransport:
    def __init__(self, relay_status, relay_state):
        self.relay_status = relay_status
        self.relay_state = relay_state
        self.calls = []
        self.pairing = {
            "token": "p" * 32,
            "base_url": "http://192.168.10.11:8973",
        }

    def post(self, url, *, json, headers, timeout):
        self.calls.append(("wss", url, json, headers))
        return httpx.Response(
            self.relay_status,
            json={"detail": {"dispatched": True, "state": self.relay_state}},
        )

    def request(self, method, url, *, json, headers, timeout):
        self.calls.append((method, url, json, headers))
        return httpx.Response(200, json={"events": [{"seq": 44}], "next_sequence": 44})


def paired_transport(monkeypatch, relay_status, relay_state):
    transport = PairedTransport(relay_status, relay_state)
    monkeypatch.setattr(phone_bridge, "_phone_http", transport)
    monkeypatch.setattr(phone_bridge, "load", lambda: dict(transport.pairing))
    return transport


@pytest.mark.parametrize("http_status,state", [(503, "relay_error"), (504, "outcome_unknown")])
def test_bounded_journal_read_recovers_on_existing_pairing(monkeypatch, http_status, state):
    transport = paired_transport(monkeypatch, http_status, state)
    result = native_routes.phone_diagnostic_events(since=43, limit=1)
    assert result == {"events": [{"seq": 44}], "next_sequence": 44}
    via_wss, via_lan = transport.calls
    assert via_wss[2]["path"] == "/diagnostics/events"
    assert via_lan == (
        "POST",
        transport.pairing["base_url"] + "/diagnostics/events",
        {"since": 43, "limit": 1},
        via_wss[3],
    )


@pytest.mark.parametrize("http_status,state,expected", [
    (403, "denied", 403),
    (503, "android_tool_failure", 503),
])
def test_journal_does_not_retry_authenticated_denials_or_tool_errors(
    monkeypatch, http_status, state, expected
):
    transport = paired_transport(monkeypatch, http_status, state)
    with pytest.raises(HTTPException) as error:
        native_routes.phone_diagnostic_events(since=43, limit=1)
    assert error.value.status_code == expected
    assert len(transport.calls) == 1


@pytest.mark.parametrize("payload", [
    {"since": 43}, {"since": True, "limit": 1}, {"since": 43, "limit": True},
    {"since": 2**62, "limit": 1}, {"since": 43, "limit": 201},
    {"since": 43, "limit": 1, "clear": True},
])
def test_only_literal_bounded_post_is_an_observation(payload):
    assert not phone_bridge._read_only_phone_operation("/diagnostics/events", "POST", payload)
