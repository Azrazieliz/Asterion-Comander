"""Generic local event transport for the exact synthesized transition ABI.
No domain transition, hidden retry, external call or implicit execution."""
import asyncio
import hashlib
import json
import sqlite3
from contextlib import contextmanager
from pathlib import Path
from system import run, INPUT
from interfaces import shape

def canonical(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True, separators=(",", ":"))

class EventJournal:
    def __init__(self, path):
        contract = Path(__file__).with_name("event_journal_contract.json").read_bytes()
        if hashlib.sha256(contract).hexdigest() != EXPECTED_CONTRACT_SHA:
            raise ValueError("event journal contract identity changed")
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

    async def process_one_async(self, session):
        return await asyncio.to_thread(self.process_one, session)

    def snapshot(self, session):
        with self._connect() as db:
            row = db.execute("SELECT version,state FROM sessions WHERE identity=?", (session,)).fetchone()
            if row is None:
                raise ValueError("unknown session")
            history = [{"identity":i,"phase":p,"result":json.loads(r) if r is not None else None,"error":e} for i,p,r,e in db.execute("SELECT identity,phase,result,error FROM events WHERE session=? ORDER BY sequence", (session,))]
            return {"version":row[0],"state":json.loads(row[1]),"history":history}
