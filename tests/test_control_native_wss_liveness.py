"""Exercise the actual original native forwarding supervisor recovery policy."""
from collections import deque
import subprocess
import tempfile
from unittest.mock import patch

# These policy tests inject their probes and never start the Windows supervisor.
with tempfile.TemporaryDirectory() as state, patch.dict("os.environ", {"LOCALAPPDATA": state}):
    from scripts import start_native_wss_tunnel as tunnel


class Child:
    def __init__(self):
        self.code = None
        self.terminations = 0
        self.kills = 0
        self.waits = 0

    def poll(self):
        return self.code

    def terminate(self):
        self.terminations += 1
        self.code = 0

    def wait(self, timeout):
        self.waits += 1
        return self.code


def observe(local, public, *, advertised=None):
    child = Child()
    events = []
    remaining = deque(zip(local, public))
    sample = [None]
    calls = []

    def local_probe():
        sample[0] = remaining.popleft()
        calls.append("local")
        return sample[0][0]

    def public_probe():
        calls.append("public")
        return sample[0][1]

    outcome = tunnel.observe_forwarding(
        child, [] if advertised is None else advertised,
        enabled=lambda: bool(remaining), local_probe=local_probe,
        public_probe=public_probe, sleep=lambda seconds: None, report=events.append,
    )
    return outcome, events, calls, child


def test_running_child_recovers_lost_public_route():
    result, events, calls, child = observe([True]*5, [True, False, False, False, True])
    assert result == "stale_public_forwarding"
    assert events[0] == "NATIVE_WSS_PUBLIC_ENDPOINT_VERIFIED"
    assert events[-1] == "NATIVE_WSS_PUBLIC_ENDPOINT_UNVERIFIED count=3"
    assert calls.count("public") == 4
    assert child.terminations == 0  # only caller owns teardown


def test_initial_unavailable_public_mapping_is_not_accepted_forever():
    result, events, _, _ = observe([True]*4, [False]*4)
    assert result == "stale_public_forwarding"
    assert len(events) == 3


def test_transient_public_failure_recovers_and_resets_counter():
    result, events, _, _ = observe([True]*7, [False, False, True, False, False, True, True])
    assert result == "disabled"
    assert events.count("NATIVE_WSS_PUBLIC_ENDPOINT_VERIFIED") == 2
    assert not any("count=3" in event for event in events)


def test_local_outage_never_causes_public_tunnel_recovery():
    result, events, calls, _ = observe([True, True, False, False, False, True, True],
                                        [False]*7)
    assert result == "disabled"
    assert events.count("NATIVE_WSS_LOCAL_RELAY_NOT_READY") == 3
    assert calls.count("public") == 4
    assert events[-1].endswith("count=2")


def test_original_hostname_remains_binding():
    result, _, calls, child = observe([True], [True], advertised=[tunnel.PUBLIC, "https://other.invalid"])
    assert result == "hostname_mismatch"
    assert not calls
    assert child.terminations == 0


def test_teardown_only_owned_child_and_already_exited_child():
    child = Child()
    tunnel.stop_child(child)
    assert (child.terminations, child.kills, child.waits) == (1, 0, 1)
    tunnel.stop_child(child)
    assert child.terminations == 1


def test_teardown_waits_for_exact_child_after_timeout():
    class SlowChild(Child):
        def terminate(self):
            self.terminations += 1

        def wait(self, timeout):
            self.waits += 1
            if self.code is None:
                raise subprocess.TimeoutExpired("owned child", timeout)
            return self.code

        def kill(self):
            self.kills += 1
            self.code = -1

    child = SlowChild()
    tunnel.stop_child(child)
    assert (child.terminations, child.kills, child.waits) == (1, 1, 2)


def test_ssh_exit_diagnostics_are_categorical_and_do_not_disclose_raw_output():
    examples = {
        "WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!": "host_key_mismatch",
        "Host key verification failed.": "host_key_mismatch",
        "stable@example: Permission denied (publickey).": "authentication_refused",
        "Error: remote port forwarding failed for listen port 80": "forwarding_refused",
        "ssh: Could not resolve hostname proxy.example: No such host": "dns_failure",
        "ssh: connect to host proxy.example port 22: Connection timed out": "connection_timeout",
        "Connection refused": "connection_refused",
        "Connection reset by peer": "transport_closed",
        "Unable to negotiate: no matching host key type found": "protocol_mismatch",
    }
    for line, expected in examples.items():
        assert tunnel.classify_ssh_failure(line) == expected
    assert tunnel.classify_ssh_failure("arbitrary server data and credentials") is None
    assert tunnel.child_exit_observation(255, {"authentication_refused", "raw-secret", "dns_failure"}) == (
        "NATIVE_WSS_SSH_CHILD_EXIT code=255 categories=authentication_refused,dns_failure")
    assert tunnel.child_exit_observation(0, set()) == (
        "NATIVE_WSS_SSH_CHILD_EXIT code=0 categories=unclassified")
