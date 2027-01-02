"""Actual search continuation logic over wholly inert synthetic directory entries."""
from contextlib import contextmanager
import pathlib
import stat
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from fastapi import HTTPException
from asterion_remote import windows_file_search as s
from asterion_remote.windows_reverse_rpc import allowed

ROOT=pathlib.Path("/virtual/approved")
SCOPE="a"*64
OTHER="b"*64
BEARER="Bearer "+("c"*48)

def safe(value):
    p=pathlib.Path(value);return p if p.is_absolute() else ROOT/p
def relative(value):return value.relative_to(ROOT).as_posix()
def allow():pass

class Entry:
    def __init__(self,parent,name,mode,inode,reparse=False):
        self.name=name;self.path=str(parent/name)
        self.info=SimpleNamespace(st_mode=mode,st_dev=1,st_ino=inode,st_ctime_ns=3,st_mtime_ns=4,
                                  st_size=123,st_file_attributes=0x400 if reparse else 0)
    def stat(self,follow_symlinks=False):
        assert not follow_symlinks
        return self.info

class Iter:
    def __init__(self,entries):self.entries=iter(entries);self.closed=False
    def __next__(self):return next(self.entries)
    def close(self):self.closed=True

class WindowsSearch(unittest.TestCase):
    def setUp(self):
        s._searches.clear();self.addCleanup(s._searches.clear)
        self.keys={ROOT:(1,1,3,4),ROOT/"sub":(1,2,3,4)}
        self.tree={ROOT:[Entry(ROOT,"sub",stat.S_IFDIR,2),Entry(ROOT,"ignored-link",stat.S_IFDIR,9,True),
                         Entry(ROOT,"not.txt",stat.S_IFREG,3),Entry(ROOT,"Résumé.txt",stat.S_IFREG,4)],
                   ROOT/"sub":[Entry(ROOT/"sub","résumé second.txt",stat.S_IFREG,5),
                               Entry(ROOT/"sub","another.txt",stat.S_IFREG,6)]}
        self.root_key=(7,b"r"*16)
        @contextmanager
        def held(path,root,safe_path,root_key=None):
            self.assertEqual(root,ROOT)
            if root_key is not None and root_key!=self.root_key:raise s.RootChanged()
            yield self.root_key,self.keys[path]
        self.iterators=[]
        def scandir(path):
            instance=Iter(self.tree[path]);self.iterators.append(instance);return instance
        for obj,name,kwargs in [
            (s,"_held_directory",{"side_effect":held}),(s.os,"scandir",{"side_effect":scandir}),
            (s,"_schedule_expiry",{}),(s,"SLICE_ENTRIES",{"new":2}),(s,"SLICE_SECONDS",{"new":10}),
            (s.files.desktop,"_scope",{"return_value":SCOPE})]:
            p=patch.object(obj,name,**kwargs);m=p.start();self.addCleanup(p.stop)
            if name=="_scope":self.scope=m
    def start(self):
        return s.start(s.SearchRequest(directory=".",query="Résumé",scope_pin=SCOPE),BEARER,safe,relative,allow)
    def page(self,row,pin=SCOPE):
        return s.page(s.SearchPage(ticket=row["ticket"],after=row["sequence"],scope_pin=pin),BEARER,safe,relative,allow)
    def test_scoped_recursive_search_replay_and_no_junction(self):
        row=self.start();all_rows=[row]
        while row["state"]=="scanning":
            next_row=self.page(row)
            self.assertEqual(self.page(row),next_row) # lost reply: same page, no skipped entries
            all_rows.append(next_row);row=next_row
        self.assertEqual(row["state"],"complete")
        self.assertEqual([x["path"] for p in all_rows for x in p["items"]],["sub/résumé second.txt","Résumé.txt"])
        self.assertEqual(row["scanned"],6);self.assertEqual(row["excluded"],1)
        self.assertTrue(all(i.closed for i in self.iterators))
        self.assertTrue(row["read_only"])
    def test_original_pair_and_root_change(self):
        row=self.start()
        with self.assertRaises(HTTPException):self.page(row,OTHER)
        self.root_key=(7,b"x"*16)
        changed=self.page(row);self.assertEqual(changed["state"],"root_changed")
        self.assertTrue(all(i.closed for i in self.iterators))
    def test_close_only_original_session(self):
        row=self.start()
        with self.assertRaises(HTTPException):s.close(s.SearchClose(ticket=row["ticket"],scope_pin=OTHER),BEARER,allow)
        self.assertEqual(s.close(s.SearchClose(ticket=row["ticket"],scope_pin=SCOPE),BEARER,allow)["state"],"closed")
        self.assertTrue(all(i.closed for i in self.iterators))
        with self.assertRaises(HTTPException):self.page(row)
    def test_exact_reverse_routes(self):
        for suffix in ("search","search-page","search-close"):
            self.assertTrue(allowed("POST","/api/v1/phone/windows-files/"+suffix))
        self.assertFalse(allowed("GET","/api/v1/files/search"))
