"""Actual CPU/identity/page logic over synthetic, non-operating OS objects."""
from contextlib import nullcontext
import time
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from fastapi import HTTPException
from asterion_remote import windows_system_inventory as i
from asterion_remote.windows_reverse_rpc import allowed

SCOPE="a"*64;OTHER="b"*64;BEARER="Bearer "+("c"*48)

def allow():pass

class FakeError(Exception):pass

class Process:
    def __init__(self,pid):self.pid=pid
    def oneshot(self):return nullcontext()
    def create_time(self):return 10.25 if self.pid==7 else 20.25
    def name(self):return "Editor.exe" if self.pid==7 else "ServiceHost.exe"
    def status(self):return "running"
    def memory_info(self):return SimpleNamespace(rss=8192)
    def cpu_times(self):return SimpleNamespace(user=2.0,system=.5)
    def cmdline(self):raise AssertionError("Command line must not be read")
    def username(self):raise AssertionError("Username must not be read")
    def exe(self):raise AssertionError("Executable path must not be read")

class Service:
    def name(self):return "FixtureSvc"
    def display_name(self):return "Fixture Service"
    def status(self):return "running"
    def start_type(self):return "automatic"
    def pid(self):return 7
    def binpath(self):raise AssertionError("Service command path must not be read")
    def username(self):raise AssertionError("Service account must not be read")

class WindowsSystemInventory(unittest.TestCase):
    def setUp(self):
        i._snapshots.clear();self.addCleanup(i._snapshots.clear)
        p=patch.object(i.desktop,"_scope",return_value=SCOPE);self.scope=p.start();self.addCleanup(p.stop)

    def test_actual_observation_fields_do_not_read_commands_or_credentials(self):
        fake=SimpleNamespace(Error=FakeError,pids=lambda:[7,8],Process=Process,win_service_iter=lambda:[Service()])
        sampled,count,unavailable=i._processes(fake,allow,clock=lambda:1.)
        self.assertEqual((count,unavailable),(2,0))
        self.assertEqual(sampled[0].started_us,10_250_000)
        self.assertEqual(sampled[0].cpu_seconds,2.5)
        services,available,partial=i._services(fake,allow)
        self.assertTrue(available);self.assertEqual(partial,0)
        self.assertEqual((services[0].name,services[0].status,services[0].pid),("FixtureSvc","running",7))

    def snapshot(self):
        first=[i.Process(7,10,"Editor","running",100,2.,1.),
               i.Process(8,20,"Previous","running",100,2.,1.),
               i.Process(9,30,"Unknown CPU","running",100,None,1.)]
        second=[i.Process(7,10,"Editor","running",200,2.5,2.),
                i.Process(8,21,"Replacement","running",300,2.5,2.),
                i.Process(9,30,"Unknown CPU","running",400,None,2.)]
        services=[i.Service("One","First","running","automatic",7,1000),
                  i.Service("Two","Reused PID","running","manual",8,1000),
                  i.Service("Three","Stopped","stopped","manual",0,1000)]
        processes,linked=i._join(first,second,services,4)
        return i.Snapshot(SCOPE,1000,1000,4,3,1,True,0,processes,linked,time.monotonic())

    def test_cpu_uses_same_actual_start_identity_and_measured_interval(self):
        snapshot=self.snapshot();editor,replaced,unknown=snapshot.processes
        self.assertEqual((editor["cpu_core_percent"],editor["cpu_total_percent"],editor["cpu_sample_ms"]),(50.,12.5,1000))
        self.assertIsNone(replaced["cpu_total_percent"])
        self.assertIsNone(unknown["cpu_total_percent"])
        self.assertEqual(editor["linked_service_count"],1)
        self.assertEqual(snapshot.services[0]["process_started_us"],10)
        self.assertIsNone(snapshot.services[1]["process_started_us"])
        self.assertIsNone(snapshot.services[2]["process_started_us"])

    def test_same_snapshot_pages_exact_association_no_new_os_observation(self):
        with patch.object(i,"observe",return_value=self.snapshot()) as observation:
            first=i.start(i.Selection(scope_pin=SCOPE),BEARER,allow)
            self.assertEqual(first["items"][0]["pid"],7)
            linked=i.page(i.Page(scope_pin=SCOPE,snapshot=first["snapshot"],view="services",sort="name",pid=7,started_us=10),BEARER,allow)
            self.assertEqual([x["name"] for x in linked["items"]],["One"])
            wrong=i.page(i.Page(scope_pin=SCOPE,snapshot=first["snapshot"],view="services",sort="name",pid=8,started_us=20),BEARER,allow)
            self.assertEqual(wrong["items"],[])
            filtered=i.page(i.Page(scope_pin=SCOPE,snapshot=first["snapshot"],view="processes",sort="name",query="replacement"),BEARER,allow)
            self.assertEqual([x["pid"] for x in filtered["items"]],[8])
            observation.assert_called_once()
            self.assertTrue(linked["read_only"])
            with self.assertRaises(HTTPException):i.page(i.Page(scope_pin=OTHER,snapshot=first["snapshot"]),BEARER,allow)
            self.scope.return_value=OTHER
            with self.assertRaises(HTTPException):i.page(i.Page(scope_pin=SCOPE,snapshot=first["snapshot"]),BEARER,allow)

    def test_exact_native_routes_have_no_process_or_service_effects(self):
        for suffix in ("snapshot","page"):
            self.assertTrue(allowed("POST","/api/v1/phone/windows-system/"+suffix))
            self.assertFalse(allowed("GET","/api/v1/phone/windows-system/"+suffix))
        self.assertFalse(allowed("POST","/api/v1/processes/7/terminate"))
        self.assertFalse(allowed("POST","/api/v1/services/example/start"))
