import json
import sqlite3
from .state import State
from .transitions import transition

class StateStore:
    """Atomic state/history commit. Rejected transitions leave old state intact."""
    def __init__(self, path: str):
        self.path = path
        with sqlite3.connect(path, timeout=10) as db:
            db.execute("CREATE TABLE IF NOT EXISTS current_state (singleton INTEGER PRIMARY KEY CHECK(singleton=1), body TEXT NOT NULL)")
            db.execute("CREATE TABLE IF NOT EXISTS event_history (revision TEXT PRIMARY KEY, event TEXT NOT NULL, body TEXT NOT NULL)")
            db.execute("INSERT OR IGNORE INTO current_state(singleton,body) VALUES(1,?)", (json.dumps(State().to_record()),))

    @staticmethod
    def _read(db) -> State:
        row = db.execute("SELECT body FROM current_state WHERE singleton=1").fetchone()
        if row is None:
            raise ValueError("stored state missing")
        return State.from_record(json.loads(row[0]))

    def read(self) -> State:
        with sqlite3.connect(self.path, timeout=10) as db:
            return self._read(db)

    def send(self, event: str) -> State:
        with sqlite3.connect(self.path, timeout=10) as db:
            db.execute("BEGIN IMMEDIATE")
            prior = self._read(db)
            next_state = transition(prior, event)
            body = json.dumps(next_state.to_record(), ensure_ascii=False)
            db.execute("UPDATE current_state SET body=? WHERE singleton=1", (body,))
            db.execute("INSERT INTO event_history(revision,event,body) VALUES(?,?,?)", (str(next_state.revision), event, body))
            return next_state
