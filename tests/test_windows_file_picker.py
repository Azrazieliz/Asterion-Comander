"""Actual paired transfer picker: bounded enumerations over authorized roots."""
from pathlib import Path
import json

from fastapi import HTTPException
from fastapi.testclient import TestClient
from asterion_remote import app as desktop
from asterion_remote import windows_file_picker as picker
from asterion_remote import windows_reverse_rpc


def test_paged_original_roots_and_exact_windows_paths(tmp_path,monkeypatch):
    root=tmp_path/"authorized";root.mkdir()
    other=tmp_path/"extra";other.mkdir()
    outside=tmp_path/"outside";outside.mkdir();(outside/"private.txt").write_text("private")
    folder=root/"Documents";folder.mkdir()
    for i in range(75):(root/f"file-{i:03}.txt").write_text("x")
    (root/"é § !.txt").write_text("test")
    (root/"link-outside").symlink_to(outside,target_is_directory=True)
    (root/"link-allowed").symlink_to(folder,target_is_directory=True)
    monkeypatch.setattr(desktop,"ROOT",root)
    monkeypatch.setattr(desktop,"EXTRA_ROOTS",[other])
    token="picker-test-"+("x"*40)
    monkeypatch.setenv("ASTERION_API_TOKEN",token)
    client=TestClient(desktop.app)
    headers={"Authorization":"Bearer "+token}
    route="/api/v1/phone/file-picker"
    # No lifespan/worker start, no actual device, no network external to ASGI.
    roots=client.post(route,json={"path":None},headers=headers)
    assert roots.status_code==200
    assert {row["path"] for row in roots.json()["items"]}=={".",str(other)}
    seen=[];after=None;requests=0
    while True:
        response=client.post(route,json={"path":".","mode":"files",**({"after":after} if after else {})},headers=headers)
        assert response.status_code==200 and len(response.content)<picker.PAGE_BYTES
        value=response.json();requests+=1
        assert value["path"]=="." and value["parent"] is None
        seen.extend(value["items"]);after=value["next"]
        if after is None:break
        assert requests<8
    assert requests==3 and len(seen)==77 and len({row["path"] for row in seen})==77
    assert seen[0]["path"]=="Documents" and seen[0]["directory"] is True
    assert any(row["name"]=="é § !.txt" and row["size"]==4 for row in seen)
    assert not any(row["name"].startswith("link-") for row in seen)
    only_dirs=client.post(route,json={"path":".","mode":"directories"},headers=headers).json()
    assert [row["path"] for row in only_dirs["items"]]==["Documents"]
    assert client.post(route,json={"path":"Documents"},headers=headers).json()["parent"]=="."
    assert client.post(route,json={"path":str(other)},headers=headers).json()["parent"] is None
    assert client.post(route,json={"path":str(outside)},headers=headers).status_code==403
    assert client.post(route,json={"path":"../outside"},headers=headers).status_code==403
    assert client.post(route,json={"path":"."}).status_code==401
    assert client.post(route,json={"path":".","action":"delete"},headers=headers).status_code==422
    assert windows_reverse_rpc.allowed("POST",route)
    assert not windows_reverse_rpc.allowed("POST",route+"/delete")
    assert (outside/"private.txt").read_text()=="private"
