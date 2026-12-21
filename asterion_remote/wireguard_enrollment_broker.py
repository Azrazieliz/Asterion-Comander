"""Optional, dedicated WireGuard enrollment broker; not part of Control's listener."""
from __future__ import annotations

import asyncio
import base64
import contextlib
import hmac
import ipaddress
import json
import os
import re
import sqlite3
import subprocess
import threading
import time
from dataclasses import dataclass
from pathlib import Path

from fastapi import FastAPI, HTTPException, Request
from fastapi.responses import JSONResponse

_ATTEMPT = re.compile(r"(?:[a-f0-9]{32}|[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12})")
_COUNTRY = re.compile(r"[A-Z]{2}")
_IFACE = re.compile(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,14}")
_TOKEN = re.compile(r"[A-Za-z0-9_-]{32,160}")
_V4_PRIVATE = tuple(ipaddress.ip_network(x) for x in ("10.0.0.0/8","172.16.0.0/12","192.168.0.0/16"))
_ULA = ipaddress.ip_network("fc00::/7")
_CONFIG_FIELDS = {"interface","peer_public_key","endpoint","country","ipv4_pool","ipv6_pool",
                  "dns","capacity","lease_seconds","record_limit","enrollment_token","revocation_token"}


def _key(value):
    if not isinstance(value,str) or len(value)!=44:
        raise ValueError("Invalid WireGuard public key")
    try: raw=base64.b64decode(value,validate=True)
    except ValueError as exc:raise ValueError("Invalid WireGuard public key") from exc
    if len(raw)!=32 or not any(raw) or base64.b64encode(raw).decode("ascii")!=value:
        raise ValueError("Invalid WireGuard public key")
    return value


def _public(addr):
    if not addr.is_global or addr.is_reserved or addr.is_multicast or addr.is_loopback or addr.is_link_local:
        return False
    return addr.version==4 or (
        addr in ipaddress.ip_network("2000::/3") and addr not in ipaddress.ip_network("2002::/16") and
        addr.teredo is None and addr.ipv4_mapped is None
    )


def _endpoint(value):
    if not isinstance(value,str) or len(value)>54:raise ValueError("Invalid literal endpoint")
    matched=re.fullmatch(r"(?:\[([a-f0-9:]+)\]|([0-9.]+)):([1-9][0-9]{0,4})",value)
    if matched is None:raise ValueError("A canonical public IP literal is required")
    host=matched[1] or matched[2]
    literal=ipaddress.ip_address(host)
    if str(literal)!=host or literal.version!=(6 if matched[1] else 4) or not _public(literal) or int(matched[3])>65535:
        raise ValueError("Invalid public endpoint")
    return value


@dataclass(frozen=True)
class BrokerConfig:
    interface: str
    peer_public_key: str
    endpoint: str
    country: str
    ipv4_pool: ipaddress.IPv4Network
    ipv6_pool: ipaddress.IPv6Network
    dns: tuple[str,...]
    capacity: int
    lease_seconds: int
    record_limit: int
    enrollment_token: str
    revocation_token: str

    @classmethod
    def from_mapping(cls,raw):
        if not isinstance(raw,dict) or set(raw)!=_CONFIG_FIELDS:
            raise ValueError("Invalid broker configuration fields")
        row=dict(raw)
        for field,pattern in (("interface",_IFACE),("country",_COUNTRY),
                              ("enrollment_token",_TOKEN),("revocation_token",_TOKEN)):
            if not isinstance(raw[field],str) or not pattern.fullmatch(raw[field]):
                raise ValueError("Invalid broker configuration: "+field)
        if hmac.compare_digest(raw["enrollment_token"],raw["revocation_token"]):
            raise ValueError("Enrollment and revocation credentials must be distinct")
        row["peer_public_key"]=_key(raw["peer_public_key"])
        row["endpoint"]=_endpoint(raw["endpoint"])
        ipv4=row["ipv4_pool"]=ipaddress.IPv4Network(raw["ipv4_pool"],strict=True)
        ipv6=row["ipv6_pool"]=ipaddress.IPv6Network(raw["ipv6_pool"],strict=True)
        if ipv4.num_addresses>4096 or not any(ipv4.subnet_of(n) for n in _V4_PRIVATE) or not ipv6.subnet_of(_ULA):
            raise ValueError("Use a bounded RFC1918 IPv4 and a ULA IPv6 pool")
        for field,minimum,maximum in (("capacity",1,4093),("lease_seconds",180,86400),
                                      ("record_limit",1,1_000_000)):
            n=raw[field]
            if type(n) is not int or not minimum<=n<=maximum:raise ValueError("Invalid "+field)
        if (row["capacity"]>ipv4.num_addresses-3 or row["capacity"]>ipv6.num_addresses-2 or
                row["record_limit"]<row["capacity"]):
            raise ValueError("Lease or journal capacity exceeds the configured pool")
        if not isinstance(raw["dns"],list) or not 1<=len(raw["dns"])<=4:
            raise ValueError("Use 1–4 literal DNS addresses")
        dns=[]
        for value in raw["dns"]:
            if not isinstance(value,str) or "%" in value:raise ValueError("Invalid DNS address")
            addr=ipaddress.ip_address(value)
            if (addr.is_multicast or addr.is_reserved or addr.is_unspecified or addr.is_loopback or addr.is_link_local or
                not (_public(addr) or (addr in ipv4 and int(addr)-int(ipv4.network_address)==1) or
                     (addr in ipv6 and int(addr)-int(ipv6.network_address)==1))):
                raise ValueError("DNS must be global or the relay's reserved overlay address")
            if str(addr) in dns:raise ValueError("Duplicate DNS address")
            dns.append(str(addr))
        row["dns"]=tuple(dns)
        return cls(**row)

    def addresses(self,slot):
        # .0 and .1 stay outside allocation (network and server); the final
        # IPv4 address stays reserved by the capacity check (broadcast).
        return (str(self.ipv4_pool.network_address+slot+2)+"/32",
                str(self.ipv6_pool.network_address+slot+2)+"/128")


class EnrollmentEnded(RuntimeError):
    """The exact attempt and public key can never be admitted again."""


class PeerFailure(RuntimeError):
    """No public operation is confirmed by an unverified wg reply."""


class WireGuardPeers:
    def __init__(self,config,command="/usr/bin/wg",runner=subprocess.run):
        if not Path(command).is_absolute():raise ValueError("Use an absolute wg executable path")
        self.config,self.command,self.runner=config,command,runner

    def _run(self,*args):
        try:
            result=self.runner([self.command,*args],stdin=subprocess.DEVNULL,
                capture_output=True,text=True,timeout=4,check=True)
            return result.stdout.strip()
        except (OSError,ValueError,subprocess.SubprocessError) as exc:
            raise PeerFailure("Local WireGuard command failed") from exc

    def _observe(self):
        iface=self.config.interface
        if self._run("show",iface,"public-key")!=self.config.peer_public_key:
            raise PeerFailure("Configured relay interface identity does not match")
        observed={}
        try:
            for line in self._run("show",iface,"allowed-ips").splitlines():
                parts=line.replace(","," ").split()
                public=_key(parts[0])
                if public in observed:raise ValueError("Duplicate peer")
                observed[public]=frozenset() if parts[1:]==["(none)"] else frozenset(
                    ipaddress.ip_network(value,strict=True) for value in parts[1:])
        except (ValueError,IndexError) as exc:
            raise PeerFailure("Cannot verify live WireGuard peer identity") from exc
        return observed

    @staticmethod
    def _expected(addresses):
        return frozenset(ipaddress.ip_network(value,strict=True) for value in addresses)

    def _safe_peer(self,public,addresses,observed):
        wanted=self._expected(addresses)
        if public in observed and observed[public]!=wanted:
            raise PeerFailure("Live peer is not bound to the exact reserved addresses")
        for other,networks in observed.items():
            if other!=public and any(a.version==b.version and a.overlaps(b) for a in wanted for b in networks):
                raise PeerFailure("An unrelated peer already controls a reserved address")
        return wanted

    def check_new(self,public,addresses):
        observed=self._observe()
        if public in observed:raise PeerFailure("Public key already belongs to an unmanaged relay peer")
        self._safe_peer(public,addresses,observed)

    def install(self,public,addresses):
        observed=self._observe()
        expected=self._safe_peer(public,addresses,observed)
        if observed.get(public)!=expected:
            self._run("set",self.config.interface,"peer",public,"allowed-ips",",".join(addresses))
            observed=self._observe()
        if observed.get(public)!=expected or self._safe_peer(public,addresses,observed)!=expected:
            raise PeerFailure("WireGuard peer installation was not independently confirmed")

    def remove(self,public,addresses):
        observed=self._observe()
        if public not in observed:return
        if observed[public]!=self._expected(addresses):
            raise PeerFailure("Refusing to remove a changed WireGuard peer")
        self._run("set",self.config.interface,"peer",public,"remove")
        if public in self._observe():raise PeerFailure("WireGuard peer removal was not independently confirmed")


class EnrollmentBroker:
    def __init__(self,config,db_path,peers,clock=lambda:time.time_ns()//1_000_000):
        self.config,self.clock,self.peers=config,clock,peers
        self.path=Path(db_path)
        self.guard=threading.RLock()
        self.sweep_cursor=""
        with self._connection() as db:
            db.executescript("""
                CREATE TABLE IF NOT EXISTS broker_meta(identity TEXT NOT NULL);
                CREATE TABLE IF NOT EXISTS enrollment(
                    attempt_id TEXT PRIMARY KEY, public_key TEXT NOT NULL, slot INTEGER NOT NULL,
                    expires_at_ms INTEGER NOT NULL, state TEXT NOT NULL CHECK(
                       state IN ('reserved','active','retiring','expired','revoked')),
                    retirement TEXT CHECK(retirement IN ('expired','revoked'))
                );
                CREATE UNIQUE INDEX IF NOT EXISTS live_enrollment_addresses ON enrollment(slot)
                    WHERE state IN ('reserved','active','retiring');
                CREATE UNIQUE INDEX IF NOT EXISTS live_enrollment_keys ON enrollment(public_key)
                    WHERE state IN ('reserved','active','retiring');
            """)
            identity=json.dumps({"interface":config.interface,"peer":config.peer_public_key,
                "country":config.country,"endpoint":config.endpoint,"capacity":config.capacity,
                "ipv4":str(config.ipv4_pool),"ipv6":str(config.ipv6_pool),"dns":config.dns},sort_keys=True)
            prior=db.execute("SELECT identity FROM broker_meta").fetchall()
            if prior and (len(prior)!=1 or prior[0][0]!=identity):
                raise ValueError("Existing leases belong to a different relay configuration")
            if not prior:db.execute("INSERT INTO broker_meta VALUES(?)",(identity,))

    @contextlib.contextmanager
    def _connection(self):
        db=sqlite3.connect(self.path,timeout=5)
        db.row_factory=sqlite3.Row
        try:
            db.execute("PRAGMA journal_mode=WAL")
            db.execute("PRAGMA synchronous=FULL")
            with db:yield db
        finally:db.close()

    def _set(self,attempt,state,retirement=None):
        with self._connection() as db:
            db.execute("UPDATE enrollment SET state=?, retirement=? WHERE attempt_id=?",
                       (state,retirement,attempt))

    def _retire(self,row,target):
        ident=row["attempt_id"]
        # The durable intent blocks enrollment and address recycling even if
        # wg removed the peer but its acknowledgement went missing.
        self._set(ident,"retiring",target)
        self.peers.remove(row["public_key"],self.config.addresses(row["slot"]))
        self._set(ident,target)

    def sweep(self,*,limit=32):
        with self.guard:
            def eligible(db,after,maximum):
                return db.execute("""SELECT * FROM enrollment WHERE attempt_id>? AND
                    (state='retiring' OR (state IN ('active','reserved') AND expires_at_ms<=?))
                    ORDER BY attempt_id LIMIT ?""",(after,self.clock(),maximum)).fetchall()
            with self._connection() as db:
                rows=eligible(db,self.sweep_cursor,limit)
                if not rows and self.sweep_cursor:
                    rows=eligible(db,"",limit)
            failed=0
            for row in rows:
                # A failed peer blocks only its own slot; it cannot starve
                # later cleanup candidates on repeated sweep calls.
                self.sweep_cursor=row["attempt_id"]
                try:self._retire(row,row["retirement"] or "expired")
                except PeerFailure:failed+=1
            return len(rows),failed

    def enroll(self,attempt,public,country):
        config=self.config
        if country!=config.country:raise HTTPException(422,"Relay does not serve the requested country")
        if public==config.peer_public_key:raise HTTPException(422,"Client key must differ from relay key")
        with self.guard:
            with self._connection() as db:
                row=db.execute("SELECT * FROM enrollment WHERE attempt_id=?",(attempt,)).fetchone()
                if row is not None:
                    if row["public_key"]!=public:
                        raise HTTPException(409,"Attempt ID already belongs to a different client")
                    lease=dict(row)
                else:
                    if db.execute("SELECT 1 FROM enrollment WHERE public_key=? AND state IN ('reserved','active','retiring')",
                                  (public,)).fetchone():
                        raise HTTPException(409,"Client key already has a current enrollment")
                    if db.execute("SELECT COUNT(*) FROM enrollment").fetchone()[0]>=config.record_limit:
                        raise HTTPException(503,"Durable enrollment ledger is at capacity")
                    taken={row[0] for row in db.execute("SELECT slot FROM enrollment WHERE state IN ('reserved','active','retiring')")}
                    slot=next((x for x in range(config.capacity) if x not in taken),None)
                    if slot is None:raise HTTPException(503,"Relay address pool is full")
                    self.peers.check_new(public,config.addresses(slot))
                    expires=self.clock()+config.lease_seconds*1000
                    db.execute("INSERT INTO enrollment VALUES(?,?,?,?,?,NULL)",
                               (attempt,public,slot,expires,"reserved"))
                    lease={"slot":slot,"expires_at_ms":expires}
            # A terminal receipt permits Android to abandon its original ID.
            # Do not send it until the durable peer-removal barrier is settled.
            # Perform this outside the read transaction; keep the broker guard.
            if row is not None:
                state=lease["state"]
                if state in ("expired","revoked"):
                    raise EnrollmentEnded("Enrollment is no longer active")
                if state=="retiring" or lease["expires_at_ms"]<=self.clock():
                    self._retire(lease,lease["retirement"] or "expired")
                    raise EnrollmentEnded("Enrollment is no longer active")
            addresses=config.addresses(lease["slot"])
            self.peers.install(public,addresses)
            if lease["expires_at_ms"]<=self.clock():
                self._retire(dict(lease,attempt_id=attempt,public_key=public),"expired")
                raise EnrollmentEnded("Enrollment expired before peer confirmation")
            self._set(attempt,"active")
            return {"attempt_id":attempt,"public_key":public,"country":config.country,
                "peer_public_key":config.peer_public_key,"endpoint":config.endpoint,
                "client_ipv4":addresses[0],"client_ipv6":addresses[1],
                "dns":list(config.dns),"expires_at_ms":lease["expires_at_ms"]}

    def revoke(self,public):
        with self.guard:
            with self._connection() as db:
                row=db.execute("""SELECT * FROM enrollment WHERE public_key=?
                    ORDER BY CASE WHEN state IN ('reserved','active','retiring') THEN 0 ELSE 1 END,
                    expires_at_ms DESC LIMIT 1""",(public,)).fetchone()
            if row is None:raise HTTPException(404,"Unknown client")
            if row["state"] not in ("expired","revoked"):self._retire(row,"revoked")
            return {"public_key":public,"inactive":True}


def _unique_pairs(pairs):
    out={}
    for key,value in pairs:
        if key in out:raise ValueError("Duplicate JSON field")
        out[key]=value
    return out


def _authenticate(request,token):
    # The executable only listens on a protected Unix socket. The
    # administrator's TLS proxy must overwrite this header on every request.
    if request.headers.getlist("x-forwarded-proto")!=["https"]:
        raise HTTPException(403,"Broker requires its configured HTTPS terminator")
    bearer=request.headers.getlist("authorization")
    if len(bearer)!=1 or not hmac.compare_digest(bearer[0].encode("latin-1"),("Bearer "+token).encode("ascii")):
        raise HTTPException(401,"Invalid broker credential")


async def _json(request,fields):
    content_type=request.headers.getlist("content-type")
    if len(content_type)!=1 or content_type[0].split(";",1)[0].strip().lower()!="application/json":
        raise HTTPException(415,"Expected a JSON request")
    data=bytearray()
    async for chunk in request.stream():
        if len(chunk)+len(data)>1024:raise HTTPException(413,"Request too large")
        data.extend(chunk)
    try:body=json.loads(data.decode("utf-8"),object_pairs_hook=_unique_pairs)
    except (ValueError,RecursionError) as exc:raise HTTPException(422,"Invalid JSON request") from exc
    if not isinstance(body,dict) or set(body)!=fields or any(not isinstance(x,str) for x in body.values()):
        raise HTTPException(422,"Invalid request fields")
    return body


def create_app(broker):
    @contextlib.asynccontextmanager
    async def lifespan(_):
        async def cleanup():
            while True:
                try:await asyncio.to_thread(broker.sweep)
                except (sqlite3.Error,OSError):
                    # Retry with bounded work; a failed write cannot free an address.
                    pass
                await asyncio.sleep(10)
        task=asyncio.create_task(cleanup())
        try:yield
        finally:
            task.cancel()
            await asyncio.gather(task,return_exceptions=True)

    app=FastAPI(lifespan=lifespan,docs_url=None,redoc_url=None,openapi_url=None)
    slots=asyncio.Semaphore(8)

    async def operation(call,*args):
        try:await asyncio.wait_for(slots.acquire(),0.15)
        except asyncio.TimeoutError as exc:raise HTTPException(429,"Broker busy; retry the original request") from exc
        # Keep the capacity slot until the durable worker really finishes,
        # even if a disconnected request is cancelled while wg is running.
        worker=asyncio.create_task(asyncio.to_thread(call,*args))
        def settled(task):
            slots.release()
            if not task.cancelled():task.exception()
        worker.add_done_callback(settled)
        try:result=await asyncio.shield(worker)
        except (PeerFailure,sqlite3.Error,OSError) as exc:
            raise HTTPException(503,"Relay operation not confirmed; retry the original request") from exc
        return JSONResponse(result,headers={"Cache-Control":"no-store"})

    @app.post("/v1/enroll")
    async def enroll(request:Request):
        _authenticate(request,broker.config.enrollment_token)
        body=await _json(request,{"attempt_id","public_key","country"})
        if not _ATTEMPT.fullmatch(body["attempt_id"]) or not _COUNTRY.fullmatch(body["country"]):
            raise HTTPException(422,"Invalid enrollment coordinates")
        try:public=_key(body["public_key"])
        except ValueError as exc:raise HTTPException(422,"Invalid client public key") from exc
        try:
            return await operation(broker.enroll,body["attempt_id"],public,body["country"])
        except EnrollmentEnded:
            return JSONResponse({"attempt_id":body["attempt_id"],"public_key":public,
                                 "state":"enrollment_ended"},status_code=410,
                                headers={"Cache-Control":"no-store"})

    @app.post("/v1/revoke")
    async def revoke(request:Request):
        _authenticate(request,broker.config.revocation_token)
        body=await _json(request,{"public_key"})
        try:public=_key(body["public_key"])
        except ValueError as exc:raise HTTPException(422,"Invalid client public key") from exc
        return await operation(broker.revoke,public)

    return app


def main():
    import argparse
    import fcntl
    import stat
    import uvicorn

    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config",required=True,type=Path)
    parser.add_argument("--state-dir",required=True,type=Path)
    parser.add_argument("--socket",required=True,type=Path)
    args=parser.parse_args()
    # Configuration and state are private to the dedicated service account.
    try:
        secret=args.config.lstat()
        state=args.state_dir.lstat()
        socket_parent=args.socket.parent.lstat()
        if (not stat.S_ISREG(secret.st_mode) or secret.st_uid!=os.getuid() or secret.st_mode&0o077 or
            not stat.S_ISDIR(state.st_mode) or state.st_uid!=os.getuid() or state.st_mode&0o077 or
            not stat.S_ISDIR(socket_parent.st_mode) or socket_parent.st_uid!=os.getuid() or
            socket_parent.st_mode&0o027 or not args.socket.is_absolute() or args.socket.is_symlink()):
            raise ValueError("Use owner-protected secret, state and Unix socket paths")
        if args.config.stat().st_size>8192:raise ValueError("Configuration file too large")
        config=BrokerConfig.from_mapping(json.loads(args.config.read_text("utf-8"),object_pairs_hook=_unique_pairs))
    except (OSError,ValueError) as exc:
        # Never print the supplied bearer or contents on configuration errors.
        parser.error("Invalid broker configuration or private service paths")
    os.umask(0o077)
    lock=os.open(args.state_dir/"broker.lock",os.O_CREAT|os.O_RDWR|os.O_NOFOLLOW,0o600)
    try:
        try:fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        except BlockingIOError:parser.error("The enrollment state is already in use")
        broker=EnrollmentBroker(config,args.state_dir/"leases.sqlite3",WireGuardPeers(config))
        uvicorn.run(create_app(broker),uds=str(args.socket),proxy_headers=False,
                    access_log=False,workers=1)
    finally:os.close(lock)


if __name__=="__main__":
    main()
