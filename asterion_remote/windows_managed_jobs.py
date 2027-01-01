"""Contextual owner review of existing durable Control-started Windows jobs.

No arbitrary process IDs, shell submission, raw specifications, or new
execution mechanism is exposed. Status and explicit stop share the original
immutable job ledger and original Windows credential.
"""
from __future__ import annotations

import json
import time
from typing import Literal

from pydantic import BaseModel, ConfigDict, Field

from .durable_commands import JobConflict

PAGE_SIZE=24


class JobStop(BaseModel):
    model_config=ConfigDict(extra="forbid")
    request_fingerprint:str=Field(pattern=r"^[a-f0-9]{64}$")


def inventory(store,scope:Literal["active","history"],before=None):
    if scope not in ("active","history"):raise ValueError("Invalid job scope")
    # Keyset pagination applies to every row, including unresolved jobs.
    # The existing general inventory deliberately prepends all active jobs;
    # doing so for mobile would defeat both its frame and receipt budgets.
    phases=("phase IN ('finished','failed','cancelled')" if scope=="history" else
            "phase NOT IN ('finished','failed','cancelled')")
    def query(db):
        args=[]
        where=phases
        if before is not None:
            cursor=store.row(db,before)
            where+=" AND (created<? OR (created=? AND id<?))"
            args=[cursor["created"],cursor["created"],before]
        return db.execute("SELECT * FROM jobs WHERE "+where+
                          " ORDER BY created DESC,id DESC LIMIT ?",(*args,PAGE_SIZE+1)).fetchall()
    with store.transaction(False) as db:
        initial=query(db)
    if scope=="active":
        for row in initial:store.reconcile(row["id"])
    with store.transaction(False) as db:
        rows=query(db)
        return {"scope":scope,"items":[store.public(row) for row in rows[:PAGE_SIZE]],
                "next_before":rows[PAGE_SIZE-1]["id"] if len(rows)>PAGE_SIZE else None,
                "durable_contract":1}


def status(store,job_id,output=False):
    store.reconcile(job_id)
    with store.transaction(False) as db:
        result=store.public(store.row(db,job_id),output=output)
    # A hostile/unusual log may consist of JSON-escaped control characters.
    # Keep the original retained-tail API usable over the existing 256 KiB
    # bridge without claiming it is a complete log or changing job data.
    if output and isinstance(result.get("output"),str):
        text=result["output"]
        budget=160*1024
        if len(json.dumps(text,ensure_ascii=False).encode("utf-8"))>budget:
            lo,hi=0,len(text)
            while lo<hi:
                mid=(lo+hi)//2
                if len(json.dumps(text[mid:],ensure_ascii=False).encode("utf-8"))<=budget:hi=mid
                else:lo=mid+1
            result["output"]=text[lo:]
            result["output_truncated_for_transport"]=True
    return result


def stop(store,job_id,expected:JobStop):
    with store.transaction() as db:
        row=store.row(db,job_id)
        if row["digest"]!=expected.request_fingerprint:
            raise JobConflict("Selected Windows job fingerprint changed")
        if bool(row["stop"]) or row["phase"] not in ("waiting","claimed","recording","running"):
            claimed=False
        else:
            # The same durable withdrawal observed by the existing recorder.
            # Exact fingerprint and one-shot claim are indivisible; two
            # simultaneous controllers cannot issue separate Stop mutations.
            claimed=db.execute("UPDATE jobs SET stop=1,updated=? WHERE id=? AND digest=? AND stop=0",
                               (time.time(),job_id,expected.request_fingerprint)).rowcount==1
    deadline=time.monotonic()+8
    while True:
        observed=status(store,job_id)
        terminal=observed["phase"] in ("finished","failed","cancelled")
        if terminal or not claimed or observed["phase"]=="outcome_unknown" or time.monotonic()>=deadline:
            return {"ok":terminal,**observed}
        time.sleep(.1)
