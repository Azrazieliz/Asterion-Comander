"""Actual preview page/identity logic over inert in-memory synthetic bytes."""
from contextlib import contextmanager
import codecs
import hashlib
import pathlib
import unittest
from unittest.mock import patch
from fastapi import HTTPException
from pydantic import ValidationError

from asterion_remote import windows_file_preview as p
from asterion_remote.windows_reverse_rpc import allowed

ROOT=pathlib.Path("/virtual/approved")
PATH=ROOT/"selected.txt"
SCOPE="a"*64
OTHER="b"*64
BEARER="Bearer "+("c"*48)

def safe(value):
    path=pathlib.Path(value)
    return path if path.is_absolute() else ROOT/path

def relative(value):return value.relative_to(ROOT).as_posix()
def allow():pass

class WindowsTextPreview(unittest.TestCase):
    def setUp(self):
        p._sources.clear()
        scope=patch.object(p.files.desktop,"_scope",return_value=SCOPE)
        self.scope=scope.start();self.addCleanup(scope.stop);self.addCleanup(p._sources.clear)
        self.raw=b"";self.changed=17;self.identity=b"f"*16;self.parent=b"d"*16;self.stable=True
        @contextmanager
        def opened(path,safe_path):
            self.assertEqual(path,PATH)
            snap=p.files.Snapshot((42,self.identity),len(self.raw),23,9)
            revision=p.Revision(snap,((ROOT,(42,self.parent)),),self.changed)
            yield "inert_kernel","inert_handle",revision,lambda:self.stable
        opened_patch=patch.object(p,"_opened",side_effect=opened)
        reads_patch=patch.object(p,"_read_at",side_effect=lambda k,h,offset,count:self.raw[offset:offset+count])
        self.opened=opened_patch.start();self.reads=reads_patch.start()
        self.addCleanup(opened_patch.stop);self.addCleanup(reads_patch.stop)

    def start(self):
        return p.start(p.PreviewRequest(source=relative(PATH),scope_pin=SCOPE),BEARER,safe,relative,allow)

    def next(self,row,cursor=None,pin=SCOPE):
        return p.page(p.PageRequest(ticket=row["ticket"],cursor=cursor or row["next_cursor"],scope_pin=pin),
                      BEARER,safe,relative,allow)

    def check_bytes(self,row):
        raw=row["text"].encode(row["encoding"])
        self.assertEqual(raw,self.raw[row["start"]:row["end"]])
        self.assertEqual(hashlib.sha256(raw).hexdigest(),row["page_sha256"])
        self.assertTrue(row["read_only"])

    def test_utf8_split_code_point_and_previous_exact_page(self):
        text="a"*(p.PAGE_BYTES-1)+"📁é\r\n"+"z"*p.PAGE_BYTES
        self.raw=codecs.BOM_UTF8+text.encode("utf-8")
        first=self.start();self.assertEqual(first["bom_bytes"],3)
        self.assertEqual(first["end"]-first["start"],p.PAGE_BYTES-1)
        rows=[first];row=first
        while row["next_cursor"] is not None:
            row=self.next(row);rows.append(row)
        for row in rows:self.check_bytes(row)
        self.assertEqual("".join(row["text"] for row in rows),text)
        self.assertEqual(self.next(first,first["cursor"]),first)

    def test_utf16_both_endiannesses_split_surrogate(self):
        text="a"*(p.PAGE_BYTES//2-1)+"📁é\r\n"+"z"*16
        for codec,bom in (("utf-16-le",codecs.BOM_UTF16_LE),("utf-16-be",codecs.BOM_UTF16_BE)):
            self.raw=bom+text.encode(codec)
            first=self.start();second=self.next(first)
            self.assertEqual(first["encoding"],codec)
            self.assertEqual(first["end"]-first["start"],p.PAGE_BYTES-2)
            self.check_bytes(first);self.check_bytes(second)
            self.assertEqual(first["text"]+second["text"],text)
            self.assertIsNone(second["next_cursor"])

    def test_revision_and_original_pair_changes_refuse_before_read(self):
        self.raw=b"x"*(p.PAGE_BYTES+1)
        for name,value in (("changed",99),("identity",b"x"*16),("parent",b"x"*16)):
            row=self.start();old=getattr(self,name);setattr(self,name,value)
            count=self.reads.call_count
            with self.assertRaises(HTTPException):self.next(row)
            self.assertEqual(self.reads.call_count,count);setattr(self,name,old)
        row=self.start();count=self.reads.call_count
        with self.assertRaises(HTTPException):self.next(row,pin=OTHER)
        self.scope.return_value=OTHER
        with self.assertRaises(HTTPException):self.next(row)
        self.assertEqual(self.reads.call_count,count)
        self.scope.return_value=SCOPE
        bad="0000000000000001."+row["next_cursor"].split(".")[1]
        with self.assertRaises(HTTPException):self.next(row,bad)
        self.assertEqual(self.reads.call_count,count)

    def test_invalid_encoding_and_empty_exact_page(self):
        for raw in (b"\xff",codecs.BOM_UTF16_LE+b"a",codecs.BOM_UTF32_LE+b"abcd"):
            self.raw=raw
            with self.assertRaises(HTTPException):self.start()
        self.raw=b"";row=self.start()
        self.assertEqual(row["text"],"");self.assertEqual(row["total"],0);self.check_bytes(row)
        self.assertIsNone(row["next_cursor"])
        self.stable=False
        with self.assertRaises(HTTPException):self.start()

    def test_scope_and_exact_read_routes_not_direct_files_or_write(self):
        for name in ("text-preview","text-page"):
            path="/api/v1/phone/windows-files/"+name
            self.assertTrue(allowed("POST",path));self.assertFalse(allowed("PUT",path))
        self.assertFalse(allowed("GET","/api/v1/files/read"))
        self.assertFalse(allowed("PUT","/api/v1/files/write"))
        row=self.start()
        with self.assertRaises(ValidationError):p.PageRequest(ticket=row["ticket"],cursor=row["cursor"],scope_pin=SCOPE,source="other.txt")
