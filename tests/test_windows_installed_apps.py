"""Actual paired registration review/activation orchestration; inert OS hooks."""
from contextlib import contextmanager
import dataclasses
import unittest
from unittest.mock import patch
from fastapi import HTTPException
from pydantic import ValidationError

from asterion_remote import windows_installed_apps as apps, windows_reverse_rpc, windows_desktop_windows as desk


class Registry:
    def __init__(self):
        self.rows=tuple(apps.Entry("packaged",f"Vendor.App_{i}!App",f"App {i}",f"Vendor.App_{i}_1.0_x64__vendor") for i in range(27))
        self.changed=False;self.calls=[];self.visible=False
    def inventory(self):return self.rows,True,False
    def review(self,entry):
        if self.changed:raise HTTPException(409,"Original package changed")
        return apps.Plan(entry)
    def launch(self,plan,authorize):
        if self.review(plan.entry)!=plan:raise HTTPException(409,"Original registration changed")
        authorize();self.calls.append(plan.entry)
        return True,self.visible,"matching_window_observed" if self.visible else "activation_accepted_window_unverified"


class InstalledAppsTests(unittest.TestCase):
    def test_paged_exact_owner_review_pair_and_one_activation(self):
        registry=Registry();phone={"token":"p"*48};bearer="Bearer "+"w"*48
        with patch.object(desk.phone_bridge,"load",lambda:phone),patch.object(apps,"_pages",{}),patch.object(apps,"_selections",{}),patch.object(apps,"_reviews",{}):
            observed=apps.observe(apps.AppPage(),bearer,engine=registry)
            assert len(observed["apps"])==24 and not observed["classic_available"]
            page=apps.observe(apps.AppPage(after=observed["next_after"]),bearer,engine=registry)
            assert len(page["apps"])==3 and page["next_after"] is None
            first=observed["apps"][0]
            assert "id" not in first and "target" not in first and not registry.calls
            with self.assertRaises(HTTPException):apps.review(apps.AppSelection(ticket=first["ticket"]),"Bearer "+"x"*48,engine=registry)
            review=apps.review(apps.AppSelection(ticket=first["ticket"]),bearer,engine=registry)
            assert not review["activation_authorized"] and not review["arguments"] and not registry.calls
            with self.assertRaises(HTTPException):apps.review(apps.AppSelection(ticket=first["ticket"]),bearer,engine=registry)
            with self.assertRaises(HTTPException):apps.activate(apps.AppSelection(ticket=review["ticket"]),"Bearer "+"x"*48,engine=registry)
            phone["token"]="q"*48
            with self.assertRaises(HTTPException):apps.activate(apps.AppSelection(ticket=review["ticket"]),bearer,engine=registry)
            phone["token"]="p"*48
            receipt=apps.activate(apps.AppSelection(ticket=review["ticket"]),bearer,engine=registry)
            assert receipt["submitted"] and not receipt["matching_window_observed"] and not receipt["replay_allowed"]
            assert len(registry.calls)==1
            with self.assertRaises(HTTPException):apps.activate(apps.AppSelection(ticket=review["ticket"]),bearer,engine=registry)
            # A package replacement after review cannot inherit the activation.
            review=apps.review(apps.AppSelection(ticket=observed["apps"][1]["ticket"]),bearer,engine=registry)
            registry.changed=True
            with self.assertRaises(HTTPException):apps.activate(apps.AppSelection(ticket=review["ticket"]),bearer,engine=registry)
            registry.changed=False
            assert len(registry.calls)==1
            review=apps.review(apps.AppSelection(ticket=observed["apps"][2]["ticket"]),bearer,engine=registry)
            def denied():raise HTTPException(401,"revoked")
            with self.assertRaises(HTTPException):apps.activate(apps.AppSelection(ticket=review["ticket"]),bearer,engine=registry,authority=denied)
            assert len(registry.calls)==1
            with self.assertRaises(ValidationError):apps.AppSelection(ticket="a"*32,path="C:\\bad.exe")
            with self.assertRaises(ValidationError):apps.AppSelection(ticket="a"*32,args=["/c","whoami"])
            for suffix in ("observe","review","activate"):assert windows_reverse_rpc.allowed("POST","/api/v1/phone/windows-apps/"+suffix)
            assert not windows_reverse_rpc.allowed("POST","/api/v1/phone/windows-apps/command")

    def test_actual_classic_launch_dispatch_only_exact_verified_target_no_arguments(self):
        engine=apps.WindowsInstalledApps()
        entry=apps.Entry("classic","C:\\Start Menu\\App.lnk","App","C:\\Start Menu\\App.lnk")
        plan=apps.Plan(entry,"C:\\Apps\\App.exe","C:\\Apps","a"*64,"b"*64,"123:456")
        current=plan;calls=[];authorized=[]
        @contextmanager
        def exact(ignored):
            assert ignored==entry
            yield current
        class Process:pid=42
        def spawn(args,**kwargs):
            calls.append((args,kwargs));return Process()
        class Observed:
            def list(self):return (desk.Window(1,42,1,123,"Window","App","App.exe",False),),1
        with patch.object(engine,"_classic_plan",exact),patch.object(apps.subprocess,"Popen",spawn),patch.object(apps,"_process_stamp",lambda pid,proof:123),patch.object(desk,"WindowsDesktop",Observed):
            current=dataclasses.replace(plan,executable_sha256="c"*64)
            with self.assertRaises(HTTPException):engine.launch(plan,lambda:authorized.append(True))
            assert not calls and not authorized
            current=plan
            def denied():raise HTTPException(401,"revoked")
            with self.assertRaises(HTTPException):engine.launch(plan,denied)
            assert not calls
            receipt=engine.launch(plan,lambda:authorized.append(True))
            assert receipt==(True,True,"matching_window_observed")
            assert calls==[([plan.target],dict(executable=plan.target,cwd=plan.working_directory,shell=False,close_fds=True))]
            assert authorized==[True]

    def test_actual_packaged_launch_uses_only_registered_identity(self):
        engine=apps.WindowsInstalledApps()
        entry=apps.Entry("packaged","Vendor.App_vendor!App","App","Vendor.App_1.0_x64__vendor")
        plan=apps.Plan(entry);calls=[]
        def activate(aumid,authorize):
            authorize();calls.append(aumid);return True,77
        with patch.object(engine,"review",lambda selected:apps.Plan(selected)),patch.object(apps,"_activate_packaged",activate),patch.object(apps,"_process_stamp",lambda pid,proof:None):
            receipt=engine.launch(plan,lambda:None)
            assert receipt==(True,False,"activation_accepted_window_unverified") and calls==[entry.id]


if __name__=="__main__":unittest.main()
