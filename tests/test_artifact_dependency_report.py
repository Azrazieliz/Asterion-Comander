"""Static-only independent declarations, exact selected byte identity and paired API."""
import asyncio
import hashlib
import json
import os
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch
from types import SimpleNamespace

from asterion_remote import artifact_inspection, artifact_dependency_report as report


def pe(provider):
    data=bytearray(2560); data[:2]=b"MZ"
    struct.pack_into("<I",data,60,64)
    struct.pack_into("<4sHHIIIHH",data,64,b"PE\0\0",0x8664,1,0,0,0,240,0x2000 if provider else 0)
    opt=88
    struct.pack_into("<H",data,opt,0x20b)
    struct.pack_into("<I",data,opt+60,352)
    struct.pack_into("<I",data,opt+108,16)
    struct.pack_into("<IIII",data,336,2048,0x1000,2048,512)
    def off(rva):return 512+rva-0x1000
    def put(rva,value):data[off(rva):off(rva)+len(value)]=value
    if provider:
        struct.pack_into("<II",data,opt+112,0x1000,0x180)
        struct.pack_into("<IIHHIIIIIII",data,512,0,0,0,0,0x1060,7,2,3,0x1030,0x1040,0x1050)
        struct.pack_into("<II",data,off(0x1030),0x1200,0x10e0)
        struct.pack_into("<III",data,off(0x1040),0x1080,0x10a0,0x10c0)
        struct.pack_into("<HHH",data,off(0x1050),0,0,1)
        for rva,value in ((0x1060,b"fixture.dll\0"),(0x1080,b"ImportA\0"),(0x10a0,b"AliasA\0"),
                          (0x10c0,b"ForwardA\0"),(0x10e0,b"another.Exported\0")):put(rva,value)
    else:
        struct.pack_into("<II",data,opt+120,0x1300,60)
        struct.pack_into("<II",data,opt+112+13*8,0x1600,32)
        struct.pack_into("<IIIII",data,off(0x1300),0x1480,0,0,0x1400,0x1480)
        struct.pack_into("<IIIII",data,off(0x1314),0x14b0,0,0,0x1420,0x14b0)
        put(0x1400,b"fixture.dll\0");put(0x1420,b"other.dll\0")
        struct.pack_into("<QQQQQ",data,off(0x1480),0x14e0,(1<<63)|7,(1<<63)|8,0x1500,0)
        struct.pack_into("<QQ",data,off(0x14b0),0x1520,0)
        put(0x14e0,b"\0\0ImportA\0");put(0x1500,b"\0\0MissingName\0");put(0x1520,b"\0\0OtherName\0")
    return bytes(data)


def elf(provider):
    data=bytearray(1024);data[:6]=b"\x7fELF\x02\x01"
    struct.pack_into("<HHIQQQIHHHHHH",data,16,3,183,1,0,0,64,0,64,0,0,64,4,0)
    strings=b"\0libfixture.so\0incoming\0optional\0"
    data[320:320+len(strings)]=strings
    struct.pack_into("<IIQQQQIIQQ",data,128,0,3,0,0,320,len(strings),0,0,1,0)
    struct.pack_into("<IIQQQQIIQQ",data,192,0,6,0,0,512,48,1,0,8,16)
    struct.pack_into("<IIQQQQIIQQ",data,256,0,11,0,0,640,48 if provider else 72,1,0,8,24)
    struct.pack_into("<qQqQqQ",data,512,14 if provider else 1,1,0 if provider else 0x6ffffffe,0 if provider else 1,0,0)
    struct.pack_into("<IBBHQQ",data,664,strings.index(b"incoming"),0x11 if provider else 0x12,0,2 if provider else 0,0,0)
    if not provider:struct.pack_into("<IBBHQQ",data,688,strings.index(b"optional"),0x22,0,0,0,0)
    return bytes(data)


def decode(envelope):
    assert envelope["receipt_sha256"]==hashlib.sha256(envelope["report_json"].encode()).hexdigest()
    result=json.loads(envelope["report_json"])
    assert all(result[key] is False for key in ("targetExecuted","sourceRecovered","loaderResolutionEstablished",
        "compatibilityCertified","behaviorEquivalent","externalEffectsAuthorized"))
    return result


class ArtifactDependencyReportTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name);self.scope="1"*64

    def write(self,name,data):
        path=self.root/name;path.write_bytes(data);return path

    def source(self,path):
        source=decode(report.describe(path,str(path),self.scope))["source"]
        return SimpleNamespace(path=str(path),expected_sha256=source["sha256"],locator_sha256=source["locatorSha256"])

    def test_pe_actual_module_ordinal_alias_forwarder_and_absence(self):
        consumer=self.write("consumer.exe",pe(False));provider=self.write("fixture.dll",pe(True))
        result=decode(report.compare(consumer,self.source(consumer),provider,self.source(provider),self.scope))
        self.assertTrue(result["sameMachine"])
        self.assertTrue(result["selectedModuleObserved"])
        self.assertEqual(result["otherOrdinaryDependencyCount"],1)
        self.assertEqual(result["providerStructure"]["exportsObserved"],3)
        rows={(row["name"],row["ordinal"]):row["state"] for row in result["symbolRows"]}
        self.assertEqual(rows,{("ImportA",None):"declared_name_or_ordinal_present",(None,7):"declared_name_or_ordinal_present",
                               (None,8):"forwarded_export_target_unresolved",("MissingName",None):"absent_from_complete_declared_exports"})
        self.assertIn("delay_loaded_imports_not_decoded",result["knownStructuralObstacles"])
        self.assertEqual(provider.read_bytes(),pe(True))

    def test_elf_actual_name_type_weak_version_without_attribution(self):
        consumer=self.write("consumer.so",elf(False));provider=self.write("libfixture.so",elf(True))
        result=decode(report.compare(consumer,self.source(consumer),provider,self.source(provider),self.scope))
        self.assertTrue(result["dependencySonameMatch"])
        self.assertTrue(result["dependencyFilenameMatch"])
        self.assertEqual({row["name"]:row["state"] for row in result["symbolRows"]},
                         {"incoming":"declared_symbol_type_difference","optional":"weak_name_absent_in_candidate"})
        self.assertIn("elf_symbol_versions_unresolved",result["knownStructuralObstacles"])
        self.assertIn("elf_undefined_symbols_not_attributed_to_one_needed_library",result["knownStructuralObstacles"])

    def test_exact_identity_no_path_substitution_or_changed_bytes(self):
        consumer=self.write("consumer.exe",pe(False));provider=self.write("fixture.dll",pe(True))
        cpin=self.source(consumer);ppin=self.source(provider)
        renamed=self.write("different.dll",pe(True))
        with self.assertRaisesRegex(ValueError,"locator_changed"):
            report.compare(consumer,cpin,renamed,ppin,self.scope)
        result=decode(report.compare(consumer,cpin,renamed,self.source(renamed),self.scope))
        self.assertFalse(result["selectedModuleObserved"])
        self.assertIn("candidate_export_module_name_differs_from_filename",result["knownStructuralObstacles"])
        provider.write_bytes(pe(True)[:-1]+b"X")
        with self.assertRaisesRegex(ValueError,"digest_mismatch"):
            report.compare(consumer,cpin,provider,ppin,self.scope)
        if os.name!="nt":
            alias=self.root/"alias";alias.symlink_to(consumer)
            with self.assertRaisesRegex(ValueError,"regular_file"):
                report.describe(alias,str(alias),self.scope)

    def test_malformed_identity_without_fabricated_metadata(self):
        path=self.write("broken.exe",b"MZ"+b"\0"*62)
        result=decode(report.describe(path,str(path),self.scope))
        self.assertEqual(result["source"]["sha256"],hashlib.sha256(path.read_bytes()).hexdigest())
        self.assertEqual(result["structure"]["interfaceState"],"unavailable")
        self.assertEqual(result["structure"]["importsObserved"],0)
        self.assertIsNone(result["structure"]["machine"])

    def test_paired_api_exact_scope_declined_invalid_and_changed_pairing(self):
        from fastapi import FastAPI,HTTPException
        from fastapi.testclient import TestClient
        from asterion_remote import control_v2_routes,windows_reverse_rpc
        import httpx
        consumer=self.write("consumer.exe",pe(False));provider=self.write("fixture.dll",pe(True))
        worker="w"*48;phone="p"*48
        binding=report.scope_pin(hashlib.sha256(phone.encode()).hexdigest(),hashlib.sha256(worker.encode()).hexdigest())
        authorized={"Authorization":"Bearer "+worker}
        def allowed_path(value):
            if value not in (str(consumer),str(provider)):raise HTTPException(403,"outside approved fixture scope")
            return Path(value)
        app=FastAPI();app.include_router(control_v2_routes.router)
        inv="/api/v1/v2/laboratory/artifacts/inventory";fit="/api/v1/v2/laboratory/artifacts/dependency-fit"
        with patch.dict(os.environ,{"ASTERION_API_TOKEN":worker}),patch.object(control_v2_routes,"_authorized_path",allowed_path),patch.object(report.phone_bridge,"load",return_value={"token":phone}) as pairing,TestClient(app) as client:
            body={"path":str(consumer),"scope_pin":binding}
            self.assertEqual(client.post(inv,json=body).status_code,401)
            self.assertEqual(client.post(inv,headers=authorized,json={**body,"scope_pin":"0"*64}).status_code,409)
            self.assertEqual(client.post(inv,headers=authorized,json={**body,"path":"outside"}).status_code,403)
            self.assertEqual(client.post(inv,headers=authorized,json={**body,"execute":True}).status_code,422)
            def pin(path):
                response=client.post(inv,headers=authorized,json={**body,"path":str(path)})
                self.assertEqual(response.status_code,200,response.text)
                source=decode(response.json())["source"]
                return {"path":str(path),"expected_sha256":source["sha256"],"locator_sha256":source["locatorSha256"]}
            compare={"consumer":pin(consumer),"provider":pin(provider),"scope_pin":binding}
            response=client.post(fit,headers=authorized,json=compare)
            self.assertEqual(response.status_code,200,response.text)
            self.assertTrue(decode(response.json())["selectedModuleObserved"])
            original=report.describe
            def revision(*args):
                result=original(*args);pairing.return_value={"token":"q"*48};return result
            with patch.object(report,"describe",side_effect=revision):
                self.assertEqual(client.post(inv,headers=authorized,json=body).status_code,409)
            pairing.return_value={"token":phone}
            real_client=httpx.AsyncClient
            def inert_client(**kwargs):
                return real_client(transport=httpx.ASGITransport(app=app),**kwargs)
            with patch.object(windows_reverse_rpc.httpx,"AsyncClient",side_effect=inert_client):
                result=asyncio.run(windows_reverse_rpc.dispatch({"method":"POST","path":fit,"bearer":worker,"body":compare},authorized=lambda:True))
                self.assertEqual(result["status"],200,result)
                self.assertTrue(decode(result["body"])["selectedModuleObserved"])
                invalid=asyncio.run(windows_reverse_rpc.dispatch({"method":"POST","path":fit,"bearer":worker,"body":{**compare,"execute":True}},authorized=lambda:True))
                self.assertEqual(invalid["status"],400,invalid)


if __name__=="__main__":unittest.main()
