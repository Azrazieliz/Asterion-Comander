"""Inert production contract tests; no actual file rename, deletion, or Windows APIs."""
from contextlib import contextmanager
import pathlib
import unittest
from unittest.mock import patch
from fastapi import HTTPException
from pydantic import ValidationError

from asterion_remote import windows_file_move as m
from asterion_remote.windows_reverse_rpc import allowed

ROOT=pathlib.Path("/virtual/approved")
SRC=ROOT/"folder"/"source.txt"
DST=ROOT/"target"/"épreuve 📁.txt"
SCOPE="a"*64
OTHER="b"*64
BEARER="Bearer "+("c"*48)
FILE=m.Snapshot((42,b"f"*16),812,13,9)
PARENTS=((ROOT,(42,b"r"*16)),(SRC.parent,(42,b"s"*16)),(DST.parent,(42,b"d"*16)))
PLAN=m.MovePlan(SRC,DST,FILE,PARENTS)

def safe(value):
    path=pathlib.Path(value)
    return path if path.is_absolute() else ROOT/path

def relative(value):
    return value.relative_to(ROOT).as_posix()

def allow():
    pass

def review_data():
    return m.MoveReview(source=relative(SRC),directory=relative(DST.parent),name=DST.name,scope_pin=SCOPE)

class WindowsFileMove(unittest.TestCase):
    def setUp(self):
        m._leases.clear()
        self.scope_patch=patch.object(m.desktop,"_scope",return_value=SCOPE)
        self.scope=self.scope_patch.start()
        self.addCleanup(self.scope_patch.stop)
        self.addCleanup(m._leases.clear)

    def reviewed(self):
        with patch.object(m,"_observe",return_value=PLAN) as observation:
            row=m.review(review_data(),BEARER,safe,relative,allow)
            observation.assert_called_once_with(SRC,DST)
        return m.MoveTicket(ticket=row["ticket"],scope_pin=SCOPE),row

    def test_exact_unicode_and_reserved_names(self):
        self.assertTrue(m.valid_name(DST.name))
        for bad in ("AUX.txt","COM¹.txt","LPT9","CON .txt","NUL","..","x.","x ","a:b","a/b","a\\b","a\0b","a"*256,"📁"*128,"\ud800"):
            self.assertFalse(m.valid_name(bad),repr(bad))
        self.assertEqual(m._canonical(review_data(),safe,relative),(SRC,DST))
        with self.assertRaises(HTTPException):m._canonical(review_data(),lambda value:DST if value==relative(SRC) else safe(value),relative)

    def test_one_use_pair_scope_and_receipt(self):
        ticket,row=self.reviewed()
        self.assertEqual(row["state"],"reviewed")
        self.assertEqual(row["source"],relative(SRC))
        self.assertEqual(row["destination"],relative(DST))
        self.assertFalse(row["overwrite"])
        self.assertEqual(m.status(ticket,BEARER,relative,allow),row)
        other=m.MoveTicket(ticket=ticket.ticket,scope_pin=OTHER)
        with patch.object(m,"_move") as effect:
            with self.assertRaises(HTTPException):m.execute(other,BEARER,safe,relative,allow)
            effect.assert_not_called()
        def effect(plan,authority,safe_path):
            authority();self.assertEqual(plan,PLAN)
            self.assertEqual(m.status(ticket,BEARER,relative,allow)["state"],"dispatching")
            return "verified_moved"
        with patch.object(m,"_move",side_effect=effect) as call:
            result=m.execute(ticket,BEARER,safe,relative,allow)
            self.assertEqual(result["state"],"verified_moved")
            with self.assertRaises(HTTPException):m.execute(ticket,BEARER,safe,relative,allow)
            call.assert_called_once()
        self.assertEqual(m.status(ticket,BEARER,relative,allow),result)
        self.scope.return_value=OTHER
        with self.assertRaises(HTTPException):m.status(ticket,BEARER,relative,allow)

    def test_unknown_receipt_never_replays(self):
        ticket,_=self.reviewed()
        with patch.object(m,"_move",side_effect=OSError("inert unknown")) as call:
            row=m.execute(ticket,BEARER,safe,relative,allow)
            self.assertEqual(row["state"],"outcome_unknown")
            self.assertEqual(m.status(ticket,BEARER,relative,allow),row)
            with self.assertRaises(HTTPException):m.execute(ticket,BEARER,safe,relative,allow)
            call.assert_called_once()

    def test_actual_move_logic_revalidates_exact_identity_and_authority(self):
        def held(plan):
            @contextmanager
            def context(source,target,rename):
                self.assertEqual((source,target,rename),(SRC,DST,True))
                yield "inert_kernel","inert_handle",plan
            return context
        for changed in (
            m.MovePlan(SRC,DST,m.Snapshot((42,b"x"*16),812,13,9),PARENTS),
            m.MovePlan(SRC,DST,FILE,PARENTS[:-1]+((DST.parent,(42,b"x"*16)),)),
            m.MovePlan(SRC,DST,m.Snapshot(FILE.identity,813,13,9),PARENTS),
        ):
            with patch.object(m,"_held_plan",held(changed)),patch.object(m,"_dispatch") as dispatch:
                with self.assertRaises(HTTPException):m._move(PLAN,allow,safe)
                dispatch.assert_not_called()
        with patch.object(m,"_held_plan",held(PLAN)),patch.object(m,"_dispatch") as dispatch:
            def revoked():raise HTTPException(403,"revoked")
            with self.assertRaises(HTTPException):m._move(PLAN,revoked,safe)
            dispatch.assert_not_called()
        with patch.object(m,"_held_plan",held(PLAN)),patch.object(m,"_dispatch",return_value=True) as dispatch,patch.object(m,"_snapshot",return_value=FILE),patch.object(m,"_final_path",return_value=DST):
            self.assertEqual(m._move(PLAN,allow,safe),"verified_moved")
            dispatch.assert_called_once_with("inert_kernel","inert_handle",DST)
        with patch.object(m,"_held_plan",held(PLAN)),patch.object(m,"_dispatch",return_value=True),patch.object(m,"_snapshot",return_value=FILE),patch.object(m,"_final_path",return_value=SRC):
            self.assertEqual(m._move(PLAN,allow,safe),"outcome_unknown")

    def test_exact_routes_and_request_schema(self):
        for suffix in ("review","apply","status"):
            endpoint="/api/v1/phone/windows-files/move-"+suffix
            self.assertTrue(allowed("POST",endpoint));self.assertFalse(allowed("GET",endpoint))
        self.assertFalse(allowed("POST","/api/v1/files/move"))
        with self.assertRaises(ValidationError):m.MoveTicket(ticket="0"*32,scope_pin=SCOPE,destination="rogue")
        with self.assertRaises(ValidationError):m.MoveTicket(ticket="0"*32)
