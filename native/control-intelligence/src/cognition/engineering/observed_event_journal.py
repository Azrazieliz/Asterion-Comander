"""Generic local event transport for the exact synthesized transition ABI.
No domain transition, hidden retry, external call or implicit execution."""
import asyncio
import hashlib
import json
import sqlite3
import os
import multiprocessing
from concurrent.futures import ProcessPoolExecutor
from contextlib import contextmanager
from pathlib import Path
from system import run, INPUT
from interfaces import shape

def canonical(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",", ":"))

def evaluate_source_transition(payload):
    # Independent process receives only immutable pure source ABI values.
    try:
        return {"result":run(payload),"error":None}
    except (ValueError, KeyError, TypeError, ArithmeticError, IndexError) as error:
        return {"result":None,"error":type(error).__name__}

class EventJournal:
    def __init__(self, path):
        contract = Path(__file__).with_name("event_journal_contract.json").read_bytes()
        if hashlib.sha256(contract).hexdigest() != EXPECTED_CONTRACT_SHA:
            raise ValueError("event journal contract identity changed")
        self.contract=json.loads(contract)
        self.path = str(path)
        with self._connect() as db:
            db.execute("CREATE TABLE IF NOT EXISTS metadata (id INTEGER PRIMARY KEY CHECK(id=1), contract TEXT NOT NULL)")
            db.execute("INSERT OR IGNORE INTO metadata VALUES(1,?)", (EXPECTED_CONTRACT_SHA,))
            if db.execute("SELECT contract FROM metadata WHERE id=1").fetchone()[0] != EXPECTED_CONTRACT_SHA:
                raise ValueError("stored journal belongs to another transition contract")
            db.execute("CREATE TABLE IF NOT EXISTS sessions (identity TEXT PRIMARY KEY, version INTEGER NOT NULL, state TEXT NOT NULL, initial TEXT NOT NULL)")
            db.execute("CREATE TABLE IF NOT EXISTS events (sequence INTEGER PRIMARY KEY AUTOINCREMENT, session TEXT NOT NULL REFERENCES sessions(identity), identity TEXT NOT NULL, argument TEXT NOT NULL, phase TEXT NOT NULL CHECK(phase IN ('queued','completed','rejected')), result TEXT, error TEXT, UNIQUE(session,identity))")

    @contextmanager
    def _connect(self):
        db = sqlite3.connect(self.path, timeout=30)
        db.execute("PRAGMA foreign_keys=ON")
        db.execute("PRAGMA busy_timeout=30000")
        try:
            with db:
                yield db
        finally:
            db.close()

    def initialize(self, identity, state):
        if not shape(INPUT["fields"]["state"], state):
            raise ValueError("initial state violates original typed interface")
        initial = canonical(state)
        with self._connect() as db:
            db.execute("BEGIN IMMEDIATE")
            row = db.execute("SELECT initial FROM sessions WHERE identity=?", (identity,)).fetchone()
            if row:
                if row[0] != initial:
                    raise ValueError("initial state conflicts with existing journal")
                return
            db.execute("INSERT INTO sessions VALUES(?,0,?,?)", (identity,initial,initial))

    def submit(self, session, event_identity, event):
        payload = canonical(event)
        with self._connect() as db:
            db.execute("BEGIN IMMEDIATE")
            row = db.execute("SELECT sequence,argument FROM events WHERE session=? AND identity=?", (session,event_identity)).fetchone()
            if row:
                if row[1] != payload:
                    raise ValueError("event identity reused with different body")
                return row[0]
            inserted = db.execute("INSERT INTO events(session,identity,argument,phase) VALUES(?,?,?,'queued')", (session,event_identity,payload))
            return inserted.lastrowid

    def process_one(self, session):
        # The synthesized transition is pure. Atomic source evaluation here
        # makes event ordering explicit even with competing local workers.
        with self._connect() as db:
            db.execute("BEGIN IMMEDIATE")
            prior = db.execute("SELECT version,state FROM sessions WHERE identity=?", (session,)).fetchone()
            if prior is None:
                raise ValueError("unknown session")
            row = db.execute("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT 1", (session,)).fetchone()
            if not row:
                return None
            try:
                result = run({"state": json.loads(prior[1]), "event": json.loads(row[2])})
                body = canonical(result["state"])
                outcome = canonical(result["result"])
            except (ValueError, KeyError, TypeError, ArithmeticError, IndexError) as error:
                # A rejected pure transition retains the previous state.
                # No invented domain recovery or automatic retry.
                db.execute("UPDATE events SET phase='rejected',error=? WHERE sequence=? AND phase='queued'", (type(error).__name__,row[0]))
                return {"identity":row[1],"phase":"rejected","error":type(error).__name__}
            updated = db.execute("UPDATE sessions SET version=version+1,state=? WHERE identity=? AND version=?", (body,session,prior[0]))
            if updated.rowcount != 1:
                raise RuntimeError("event journal revision conflict")
            db.execute("UPDATE events SET phase='completed',result=? WHERE sequence=? AND phase='queued'", (outcome,row[0]))
            return {"identity":row[1],"phase":"completed","result":result["result"]}

    def process_independent(self, session, workers):
        if type(workers) is not int or not 2<=workers<=(os.cpu_count() or 1):
            raise ValueError("explicit worker width must fit available local processors")
        plan=self.contract.get("actualOriginalParallelStateScheduling",{})
        eligible={frozenset(r["operations"]) for r in plan.get("actualOriginalParallelSourceOperationPairs",[]) if r.get("actualSourceParallelExecutionEligible")}
        commands={r["actualCommandIdentity"]:r for r in self.contract["actualOriginalCommandInterfaces"]}
        if not eligible:return {"phase":"original-parallel-source-admission-unresolved"}
        with self._connect() as db:
            prior=db.execute("SELECT version,state FROM sessions WHERE identity=?",(session,)).fetchone()
            if prior is None:raise ValueError("unknown session")
            queue=db.execute("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT ?",(session,workers)).fetchall()
        prefix=[];events=[]
        for row in queue:
            event=json.loads(row[2]);op=event.get("operation")
            if op not in commands or any(frozenset((op,e["operation"])) not in eligible for e in events):break
            prefix.append(row);events.append(event)
        if len(prefix)<2:return {"phase":"serial-processing-required","queuedPrefixExtent":len(prefix)}
        state=json.loads(prior[1])
        with ProcessPoolExecutor(max_workers=len(prefix),mp_context=multiprocessing.get_context("spawn")) as pool:
            outcomes=list(pool.map(evaluate_source_transition,({"state":state,"event":e} for e in events)))
        merged=dict(state);committed=0;receipts=[]
        for row,event,outcome in zip(prefix,events,outcomes):
            if outcome["error"] is not None:
                receipts.append({"identity":row[1],"phase":"rejected","error":outcome["error"]});continue
            result=outcome["result"];next_state=result["state"];writes=commands[event["operation"]]["actualOriginalStateSlotWrites"]
            if set(next_state)!=set(state) or any(canonical(next_state[k])!=canonical(state[k]) for k in state if k not in writes):
                raise RuntimeError("actual source write footprint violated; batch uncommitted")
            for key in writes:merged[key]=next_state[key]
            committed+=1;receipts.append({"identity":row[1],"phase":"completed","result":result["result"]})
        if not shape(self.contract["stateShape"],merged):raise RuntimeError("merged state shape violated; batch uncommitted")
        with self._connect() as db:
            db.execute("BEGIN IMMEDIATE")
            current=db.execute("SELECT version,state FROM sessions WHERE identity=?",(session,)).fetchone()
            current_queue=db.execute("SELECT sequence,identity,argument FROM events WHERE session=? AND phase='queued' ORDER BY sequence LIMIT ?",(session,len(prefix))).fetchall()
            if current!=prior or current_queue!=prefix:
                return {"phase":"stale-snapshot-no-commit","requiresExplicitRetry":True}
            updated=db.execute("UPDATE sessions SET version=version+?,state=? WHERE identity=? AND version=?",(committed,canonical(merged),session,prior[0]))
            if updated.rowcount!=1:raise RuntimeError("parallel source revision conflict")
            for row,receipt in zip(prefix,receipts):
                if receipt["phase"]=="rejected":
                    cursor=db.execute("UPDATE events SET phase='rejected',error=? WHERE sequence=? AND phase='queued'",(receipt["error"],row[0]))
                else:
                    cursor=db.execute("UPDATE events SET phase='completed',result=? WHERE sequence=? AND phase='queued'",(canonical(receipt["result"]),row[0]))
                if cursor.rowcount!=1:raise RuntimeError("parallel source queue revision conflict")
        return {"phase":"ordered-parallel-prefix-committed","originalSnapshotRevision":prior[0],"version":prior[0]+committed,"receipts":receipts}

    async def process_independent_async(self, session, workers):
        return await asyncio.to_thread(self.process_independent,session,workers)

    async def process_one_async(self, session):
        return await asyncio.to_thread(self.process_one, session)

    def snapshot(self, session, include_source_operation=False):
        with self._connect() as db:
            row = db.execute("SELECT version,state FROM sessions WHERE identity=?", (session,)).fetchone()
            if row is None:
                raise ValueError("unknown session")
            if include_source_operation:
                history = [{"identity":i,"phase":p,"result":json.loads(r) if r is not None else None,"error":e,"operation":json.loads(event).get("operation")} for i,p,r,e,event in db.execute("SELECT identity,phase,result,error,argument FROM events WHERE session=? ORDER BY sequence", (session,))]
            else:
                history = [{"identity":i,"phase":p,"result":json.loads(r) if r is not None else None,"error":e} for i,p,r,e in db.execute("SELECT identity,phase,result,error FROM events WHERE session=? ORDER BY sequence", (session,))]
            return {"version":row[0],"state":json.loads(row[1]),"history":history}
