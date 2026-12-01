"""Restartable owner-authenticated native WSS SSH forwarding.

This is NOT a ChatGPT plugin or an MCP gateway. It forwards the existing
public phone WSS hostname to the native phone-only relay on localhost:8995.
Reuses the ORIGINAL SSH identity and pinned host key without rotation.
"""
from __future__ import annotations
import json
import os
import re
import shutil
import subprocess
import threading
import time
from pathlib import Path

import httpx

STATE=Path(os.environ["LOCALAPPDATA"])/"AsterionControl"
FLAG=STATE/"native-wss-enabled.flag"
# Historical *filenames* must be reused to preserve the original SSH identity.
KEY=STATE/"mcp-stable-ssh-ed25519"
KNOWN=STATE/"mcp-stable-known-hosts"
LOCK=STATE/"native-wss-ssh-supervisor.lock"
LOG=STATE/"native-wss-ssh.log"
HOST="proxy.tunnl.gg"
PUBLIC="https://wise-eagle-c8b55706.tunnl.gg"
LOCAL="http://127.0.0.1:8995/healthz"
EXPECTED_FINGERPRINT="SHA256:5uQ6VobmUpY4wyMmm5jnAwFtt3aX06WYDDM4ER+2WUw"

def emit(message):
    LOG.parent.mkdir(parents=True,exist_ok=True)
    if LOG.exists() and LOG.stat().st_size>1024*1024:
        LOG.replace(LOG.with_suffix(".log.old"))
    with LOG.open("a",encoding="utf-8") as output:
        output.write(time.strftime("%Y-%m-%d %H:%M:%S ")+message+"\n")

def local_ready():
    try:
        with httpx.Client(timeout=3,trust_env=False) as client:
            r=client.get(LOCAL)
        return r.status_code==200 and r.json().get("service")=="asterion-native-phone-wss"
    except (httpx.HTTPError,ValueError,KeyError):
        return False

def public_ready():
    try:
        with httpx.Client(timeout=5,trust_env=False,follow_redirects=False) as client:
            r=client.get(PUBLIC+"/healthz")
        return r.status_code==200 and r.json().get("service")=="asterion-native-phone-wss"
    except (httpx.HTTPError,ValueError,KeyError):
        return False

# Only fixed categories are retained: never log raw SSH output, credentials,
# arbitrary server messages, key paths, or public endpoint alternatives.
SSH_FAILURE_MARKERS = (
    ("host_key_mismatch", ("remote host identification has changed", "host key verification failed")),
    ("authentication_refused", ("permission denied", "too many authentication failures", "authentication failed", "no supported authentication methods")),
    ("forwarding_refused", ("remote port forwarding failed", "remote forward failure", "administratively prohibited", "forwarding request failed")),
    ("dns_failure", ("could not resolve hostname", "name or service not known", "temporary failure in name resolution")),
    ("connection_timeout", ("connection timed out", "operation timed out", "connection timeout")),
    ("connection_refused", ("connection refused",)),
    ("transport_closed", ("connection closed", "connection reset", "broken pipe", "connection aborted")),
    ("protocol_mismatch", ("no matching host key type", "no matching key exchange method", "no matching cipher", "protocol major versions differ")),
)

def classify_ssh_failure(line):
    normalized = line.casefold()
    return next((kind for kind, markers in SSH_FAILURE_MARKERS
                 if any(marker in normalized for marker in markers)), None)


def child_exit_observation(code, kinds):
    # A child which exits before its public endpoint verifies is a real
    # failure, even if the SSH server returned status zero.
    allowed = {kind for kind, _ in SSH_FAILURE_MARKERS}
    observed = sorted(set(kinds) & allowed)
    return ("NATIVE_WSS_SSH_CHILD_EXIT code=" + str(code) +
            " categories=" + (",".join(observed) if observed else "unclassified"))


def observe_forwarding(child, advertised, *, enabled, local_probe, public_probe,
                       sleep=time.sleep, report=emit, interval=15, failure_limit=3):
    """Observe the original child until exit, stop, or confirmed stale forwarding.

    A running SSH process is not proof of a functioning public route. Restart
    only our own child after repeated public failures while the local relay
    responds correctly. A local outage is a different failure: keep the
    existing tunnel and let the established local watchdog recover the relay.
    """
    failures=0
    healthy=False
    while enabled() and child.poll() is None:
        if advertised and any(url != PUBLIC for url in tuple(advertised)):
            return "hostname_mismatch"
        if not local_probe():
            failures=0
            healthy=False
            report("NATIVE_WSS_LOCAL_RELAY_NOT_READY")
        elif public_probe():
            if not healthy:
                report("NATIVE_WSS_PUBLIC_ENDPOINT_VERIFIED")
            healthy=True
            failures=0
        else:
            healthy=False
            failures+=1
            report("NATIVE_WSS_PUBLIC_ENDPOINT_UNVERIFIED count="+str(failures))
            if failures>=failure_limit:
                return "stale_public_forwarding"
        if not enabled() or child.poll() is not None:
            break
        sleep(interval)
    return "disabled" if not enabled() else "child_exited"


def stop_child(child):
    if child.poll() is None:
        child.terminate()
    try:
        child.wait(timeout=8)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait(timeout=8)


def main():
    if os.name!="nt":raise RuntimeError("Windows owner worker only")
    if not KEY.is_file() or not KNOWN.is_file():
        raise RuntimeError("Existing trusted SSH identity or known-host file missing; will not rotate")
    ssh=shutil.which("ssh")
    keygen=shutil.which("ssh-keygen")
    if not ssh or not keygen:
        raise RuntimeError("Existing Windows OpenSSH installation not available")
    check=subprocess.run([keygen,"-lf",str(KNOWN)],capture_output=True,text=True,timeout=8,
                         creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
    if EXPECTED_FINGERPRINT not in check.stdout:
        raise RuntimeError("Pinned SSH host key unexpectedly changed")
    import msvcrt
    with LOCK.open("a+b") as lock:
        # Windows denies reading another process's byte-range lock before
        # msvcrt.locking can detect the owner. Check size without reading.
        if os.fstat(lock.fileno()).st_size == 0:
            lock.write(b"0")
            lock.flush()
        lock.seek(0)
        try:msvcrt.locking(lock.fileno(),msvcrt.LK_NBLCK,1)
        except OSError:
            emit("NATIVE_WSS_SSH_ALREADY_SUPERVISED")
            return
        backoff=3
        while FLAG.is_file():
            if not local_ready():
                emit("NATIVE_WSS_LOCAL_RELAY_NOT_READY")
                time.sleep(3)
                continue
            cmd=[ssh,"-n","-tt","-i",str(KEY),
                 "-o","IdentitiesOnly=yes","-o","BatchMode=yes",
                 "-o","StrictHostKeyChecking=yes",
                 "-o","UserKnownHostsFile="+str(KNOWN),
                 "-o","ServerAliveInterval=25","-o","ServerAliveCountMax=3",
                 "-o","ExitOnForwardFailure=yes",
                 "-R","80:127.0.0.1:8995","stable@"+HOST]
            emit("NATIVE_WSS_STABLE_SSH_CONNECTING")
            proc=subprocess.Popen(cmd,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,
               stderr=subprocess.STDOUT,text=True,encoding="utf-8",errors="replace",
               creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
            urls=[]
            failures=set()
            def capture(child=proc, advertised=urls, categories=failures):
                if child.stdout is None:return
                for line in child.stdout:
                    match=re.search(r"https://[a-z0-9-]+\.tunnl\.gg",line,re.I)
                    if match and len(advertised)<5:advertised.append(match.group(0))
                    category=classify_ssh_failure(line)
                    if category is not None:categories.add(category)
            reader=threading.Thread(target=capture,daemon=True)
            reader.start()
            # Allow the original forwarding handshake to settle, then keep
            # observing actual public reachability throughout child lifetime.
            verified=False
            def observation(message):
                nonlocal verified
                if message=="NATIVE_WSS_PUBLIC_ENDPOINT_VERIFIED":verified=True
                emit(message)
            exit_code=None
            try:
                reason=observe_forwarding(proc,urls,enabled=FLAG.is_file,
                    local_probe=local_ready,public_probe=public_ready,report=observation)
                exit_code=proc.poll()
            finally:
                stop_child(proc)
                reader.join(timeout=2)
            if reason=="child_exited":
                emit(child_exit_observation(exit_code, failures))
            if reason=="hostname_mismatch":
                emit("NATIVE_WSS_HOSTNAME_MISMATCH_REFUSING_ROUTE")
                raise RuntimeError("Public stable WSS hostname changed")
            if reason=="stale_public_forwarding":
                emit("NATIVE_WSS_PUBLIC_FORWARDING_STALE_RECONNECTING")
            if verified:backoff=3
            if FLAG.exists():
                emit("NATIVE_WSS_SSH_RECONNECTING")
                time.sleep(backoff)
                backoff=min(45,backoff*2)
        emit("NATIVE_WSS_SSH_SUPERVISOR_STOPPED")

if __name__=="__main__":
    try:main()
    except Exception as exc:
        emit("NATIVE_WSS_SSH_FATAL="+type(exc).__name__)
        raise
