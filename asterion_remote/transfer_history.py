"""Bounded read-only retained transfer history for one existing pairing.

The caller supplies the currently authenticated pairing's local digest, never
a user-supplied filter. This lists stored observations only, not live progress
or proof of publication. Exact receipt review remains the authoritative path.
"""
from __future__ import annotations

import json
import re
from . import session_journal as journal

_ID = re.compile(r"[a-f0-9]{32}\Z")
_PAIR = re.compile(r"[a-f0-9]{64}\Z")
_TERMINAL = frozenset(("completed","failed","cancelled","outcome_unknown"))

def _indices(db):
    journal._transfer_table(db)
    journal._transfer_batch_table(db)
    db.execute("""CREATE INDEX IF NOT EXISTS idx_transfer_history_pair
        ON transfer_receipts(json_extract(receipt,'$.pairing_key'),
            json_extract(receipt,'$.created_at') DESC,id DESC)""")
    db.execute("""CREATE INDEX IF NOT EXISTS idx_batch_history_pair
        ON transfer_batches(json_extract(receipt,'$.pairing_key'),
            json_extract(receipt,'$.created_at') DESC,id DESC)""")

def _count(value):
    return value if type(value) is int and 0<=value<=(1<<53)-1 else None

def _summary(raw,kind,stop):
    row=json.loads(raw)
    state=row.get("state","unknown")
    if state not in _TERMINAL:state="retained_nonterminal"
    direction=row.get("direction")
    if direction not in ("pc_to_phone","phone_to_pc"):direction="unknown"
    size=_count(row.get("size"))
    if kind=="batch":
        children=row.get("children")
        if not isinstance(children,list) or not 1<=len(children)<=64:raise ValueError("Invalid batch manifest")
        counts=[_count(c.get("bytes_sent")) for c in children]
        sent=sum(counts) if all(v is not None for v in counts) else None
        name="Multi-file transfer"
        files=len(children)
    else:
        sent=_count(row.get("bytes_sent"))
        name=row.get("android_name") or row.get("pc_name") or "File transfer"
        if not isinstance(name,str) or len(name)>180 or any(ord(c)<32 or c in "/\\\0" for c in name):
            name="File transfer"
        files=1
    if size is None or sent is None or sent>size:
        sent=None
    return {"id":row["id"],"kind":kind,"name":name,"direction":direction,
        "state":state,"size":size,"bytes_sent":sent,"files_total":files,
        "stop_requested":stop or row.get("stop_requested") is True,
        "evidence":"retained_receipt","requires_exact_review":True}

def recent(pairing,limit=20,before=None):
    if not isinstance(pairing,str) or not _PAIR.fullmatch(pairing):raise ValueError("Current pairing required")
    if type(limit) is not int or not 1<=limit<=50:raise ValueError("Invalid page size")
    if before is not None and (not isinstance(before,str) or not _ID.fullmatch(before)):
        raise ValueError("Invalid history cursor")
    with journal._GUARD:
        db=journal._connection()
        try:
            _indices(db)
            db.execute("BEGIN")
            try:
                bound=None
                if before is not None:
                    for table in ("transfer_receipts","transfer_batches"):
                        found=db.execute(f"""SELECT json_extract(receipt,'$.created_at')
                            FROM {table} WHERE id=? AND json_extract(receipt,'$.pairing_key')=?""",(before,pairing)).fetchone()
                        if found is not None:
                            bound=(found[0],before);break
                    if bound is None or type(bound[0]) not in (int,float):raise ValueError("Unknown paired history cursor")
                pages=[]
                for table,kind in (("transfer_receipts","single"),("transfer_batches","batch")):
                    clause="json_extract(receipt,'$.pairing_key')=? AND typeof(json_extract(receipt,'$.created_at')) IN ('integer','real')"
                    args=[pairing]
                    if bound is not None:
                        clause+=" AND (json_extract(receipt,'$.created_at'),id)<(?,?)"
                        args.extend(bound)
                    query=f"""SELECT id,json_extract(receipt,'$.created_at'),receipt FROM {table}
                        WHERE {clause} ORDER BY json_extract(receipt,'$.created_at') DESC,id DESC LIMIT ?"""
                    for ident,created,raw in db.execute(query,(*args,limit+1)):
                        if not _ID.fullmatch(ident):continue
                        stop=kind=="batch" and db.execute("SELECT 1 FROM transfer_batch_stops WHERE id=?",(ident,)).fetchone() is not None
                        summary=_summary(raw,kind,stop)
                        if summary["id"]!=ident:raise ValueError("Receipt identity mismatch")
                        pages.append((created,ident,summary))
                pages.sort(key=lambda item:(item[0],item[1]),reverse=True)
                selected=pages[:limit]
                result={"items":[row[2] for row in selected],
                    "next_before":selected[-1][1] if len(pages)>limit else None,
                    "source":"retained_local_history"}
                db.execute("COMMIT");return result
            except BaseException:
                db.execute("ROLLBACK");raise
        finally:db.close()
