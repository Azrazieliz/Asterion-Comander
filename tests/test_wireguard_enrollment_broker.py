"""Broker contracts against durable SQLite and a simulated wg interface."""
import base64
import sqlite3
import subprocess

from fastapi import HTTPException
from fastapi.testclient import TestClient

from asterion_remote.wireguard_enrollment_broker import BrokerConfig, EnrollmentBroker, EnrollmentEnded, PeerFailure, WireGuardPeers, create_app


def _key(seed):
    return base64.b64encode(bytes([seed])*32).decode()


CLIENT_A,CLIENT_B,SERVER=map(_key,(7,8,9))
FIRST,SECOND="a"*32,"b"*32
ENROLL_TOKEN="U"*48
REVOKE_TOKEN="R"*48


class WireGuardFixture:
    def __init__(self):
        self.peers={}
        self.commands=[]
        self.lose_add=False
        self.fail_remove=False

    def __call__(self,argv,**kwargs):
        self.commands.append(argv)
        assert kwargs["check"] is True and kwargs.get("shell",False) is False
        assert argv[0]=="/usr/bin/wg" and argv[2]=="asterion0"
        if argv[1:]==["show","asterion0","public-key"]:out=SERVER+"\n"
        elif argv[1:]==["show","asterion0","allowed-ips"]:
            out="\n".join(f"{key}\t{', '.join(addrs)}" for key,addrs in self.peers.items())
        else:
            assert argv[1]=="set" and argv[3]=="peer"
            key=argv[4]
            if argv[5]=="allowed-ips":
                assert len(argv)==7
                self.peers[key]=tuple(argv[6].split(","))
                if self.lose_add:
                    self.lose_add=False
                    raise subprocess.TimeoutExpired(argv,4)
            else:
                assert argv[5:]==["remove"]
                if self.fail_remove:raise subprocess.TimeoutExpired(argv,4)
                self.peers.pop(key,None)
            out=""
        return subprocess.CompletedProcess(argv,0,stdout=out,stderr="")


def _environment(tmp_path,*,capacity=2):
    wg=WireGuardFixture()
    config=BrokerConfig.from_mapping({"interface":"asterion0","peer_public_key":SERVER,
        "endpoint":"8.8.8.8:51820","country":"FR","ipv4_pool":"10.12.0.0/29",
        "ipv6_pool":"fd42:10::/64","dns":["10.12.0.1","fd42:10::1"],"capacity":capacity,
        "lease_seconds":180,"record_limit":16,"enrollment_token":ENROLL_TOKEN,"revocation_token":REVOKE_TOKEN})
    now=[1000]
    db=tmp_path/"leases.sqlite3"
    def reopen():
        return EnrollmentBroker(config,db,WireGuardPeers(config,runner=wg),lambda:now[0])
    return wg,now,reopen,db


def _headers(token=ENROLL_TOKEN):
    return {"Authorization":"Bearer "+token,"X-Forwarded-Proto":"https"}


def _request(attempt=FIRST,public=CLIENT_A,country="FR"):
    return {"attempt_id":attempt,"public_key":public,"country":country}


def test_https_bearer_exact_fields_and_independent_peer_registration(tmp_path):
    wg,_,reopen,_=_environment(tmp_path)
    with TestClient(create_app(reopen())) as client:
        assert client.post("/v1/enroll",json=_request()).status_code==403
        assert client.post("/v1/enroll",json=_request(),headers=_headers(REVOKE_TOKEN)).status_code==401
        assert client.post("/v1/revoke",json={"public_key":CLIENT_A},headers=_headers()).status_code==401
        assert client.post("/v1/enroll",json={**_request(),"extra":"forged"},headers=_headers()).status_code==422
        assert client.post("/v1/enroll",json=_request(country="US"),headers=_headers()).status_code==422
        assert wg.commands==[]
        response=client.post("/v1/enroll",json=_request(),headers=_headers())
        assert response.status_code==200 and response.headers["cache-control"]=="no-store"
        assert response.json()=={**_request(),"peer_public_key":SERVER,"endpoint":"8.8.8.8:51820",
            "client_ipv4":"10.12.0.2/32","client_ipv6":"fd42:10::2/128","dns":["10.12.0.1","fd42:10::1"],
            "expires_at_ms":181000}
        from asterion_remote.vpn_regional_broker import _validate_reply
        assert _validate_reply(response.json(),{"attempt_id":FIRST,"public_key":CLIENT_A},"FR",1000)==response.json()
        assert wg.peers=={CLIENT_A:("10.12.0.2/32","fd42:10::2/128")}
        assert sum(argv[1]=="set" for argv in wg.commands)==1


def test_lost_command_reply_reconciles_exact_attempt_after_restart(tmp_path):
    wg,_,reopen,db=_environment(tmp_path)
    wg.lose_add=True
    with TestClient(create_app(reopen())) as client:
        assert client.post("/v1/enroll",json=_request(),headers=_headers()).status_code==503
    assert CLIENT_A in wg.peers
    with sqlite3.connect(db) as con:
        assert con.execute("SELECT state FROM enrollment WHERE attempt_id=?",(FIRST,)).fetchone()==("reserved",)
    with TestClient(create_app(reopen())) as client:
        response=client.post("/v1/enroll",json=_request(),headers=_headers())
        assert response.status_code==200 and response.json()["expires_at_ms"]==181000
        assert client.post("/v1/enroll",json=_request(public=CLIENT_B),headers=_headers()).status_code==409
        assert client.post("/v1/enroll",json=_request(attempt=SECOND),headers=_headers()).status_code==409
    assert sum(argv[1]=="set" for argv in wg.commands)==1


def test_expiry_failure_holds_slot_and_revocation_recycles_only_after_removal(tmp_path):
    wg,now,reopen,_=_environment(tmp_path,capacity=1)
    broker=reopen()
    with TestClient(create_app(broker)) as client:
        assert client.post("/v1/enroll",json=_request(),headers=_headers()).status_code==200
        now[0]=181000
        wg.fail_remove=True
        assert broker.sweep()==(1,1)
        assert client.post("/v1/enroll",json=_request(SECOND,CLIENT_B),headers=_headers()).status_code==503
        assert client.post("/v1/revoke",json={"public_key":CLIENT_A},headers=_headers(REVOKE_TOKEN)).status_code==503
        wg.fail_remove=False
        assert broker.sweep()==(1,0) and CLIENT_A not in wg.peers
        ended=client.post("/v1/enroll",json=_request(),headers=_headers())
        assert ended.status_code==410
        request=_request()
        assert ended.json()=={"attempt_id":request["attempt_id"],"public_key":request["public_key"],
                              "state":"enrollment_ended"}
        fresh=client.post("/v1/enroll",json=_request(SECOND,CLIENT_B),headers=_headers())
        assert fresh.status_code==200 and fresh.json()["client_ipv4"]=="10.12.0.2/32"
        assert client.post("/v1/revoke",json={"public_key":CLIENT_B},headers=_headers(REVOKE_TOKEN)).json()=={
            "public_key":CLIENT_B,"inactive":True}
        assert wg.peers=={}


def test_preexisting_peer_cannot_be_overwritten_or_removed(tmp_path):
    wg,now,reopen,_=_environment(tmp_path)
    wg.peers[CLIENT_B]=("10.12.0.2/32",)
    with TestClient(create_app(reopen())) as client:
        assert client.post("/v1/enroll",json=_request(),headers=_headers()).status_code==503
        assert all(argv[1]=="show" for argv in wg.commands)
        wg.peers.clear()
        assert client.post("/v1/enroll",json=_request(),headers=_headers()).status_code==200
        wg.peers[CLIENT_A]=("10.12.0.5/32",) # changed by an external interface administrator
        assert client.post("/v1/revoke",json={"public_key":CLIENT_A},headers=_headers(REVOKE_TOKEN)).status_code==503
        assert wg.peers[CLIENT_A]==("10.12.0.5/32",)
        assert all(argv[-1]!="remove" for argv in wg.commands)



def test_expired_peer_needs_independent_removal_before_android_may_replace_attempt(tmp_path):
    wg, now, reopen, db = _environment(tmp_path, capacity=1)
    with TestClient(create_app(reopen())) as client:
        granted = client.post("/v1/enroll", json=_request(), headers=_headers())
        assert granted.status_code == 200 and granted.json()["expires_at_ms"] == 181000
        # A near-expiry replay by another tab must not cut off a still-valid
        # tunnel, allocate another peer, or extend the original reservation.
        now[0] = 170000
        short = client.post("/v1/enroll", json=_request(), headers=_headers())
        assert short.status_code == 200 and short.json() == granted.json()
        assert sum(argv[1] == "set" for argv in wg.commands) == 1

    # Restart into a genuinely expired request, with no background sweep.
    # A failed removal must keep the original ID and capacity fenced; no
    # terminal receipt should tell Android to create a replacement yet.
    now[0] = 181000
    wg.fail_remove = True
    broker = reopen()
    try:
        broker.enroll(FIRST, CLIENT_A, "FR")
    except PeerFailure:
        pass
    else:
        raise AssertionError("an unconfirmed peer removal was reported as terminal")
    assert wg.peers == {CLIENT_A: ("10.12.0.2/32", "fd42:10::2/128")}
    with sqlite3.connect(db) as con:
        assert con.execute("SELECT state,retirement FROM enrollment WHERE attempt_id=?", (FIRST,)).fetchone() == (
            "retiring", "expired")
    try:
        broker.enroll(SECOND, CLIENT_B, "FR")
    except HTTPException as rejected:
        assert rejected.status_code == 503
    else:
        raise AssertionError("an unconfirmed peer address was reused")

    wg.fail_remove = False
    # No sleep/sweep required now. The exact original request after restart
    # finishes the durable removal before emitting 410.
    broker = reopen()
    try:
        broker.enroll(FIRST, CLIENT_A, "FR")
    except EnrollmentEnded:
        pass
    else:
        raise AssertionError("expired attempt became active again")
    assert wg.peers == {}
    with sqlite3.connect(db) as con:
        assert con.execute("SELECT state FROM enrollment WHERE attempt_id=?", (FIRST,)).fetchone() == ("expired",)
    fresh = broker.enroll(SECOND, CLIENT_B, "FR")
    assert fresh["client_ipv4"] == granted.json()["client_ipv4"]
    assert wg.peers == {CLIENT_B: ("10.12.0.2/32", "fd42:10::2/128")}
