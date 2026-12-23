"""Both production folder codecs, in both directions. No SAF, network or owner data."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import zipfile

import pytest

from asterion_remote import folder_bundle as bundle, folder_operations as ops
from asterion_remote import native_transfer as transfer, native_transfer_batch as batches
from test_folder_bundle import snapshot, tree
from test_native_transfer_batch import BATCH, Immediate, env


@pytest.fixture(scope="module")
def android_roundtrip(tmp_path_factory):
    java = os.environ.get("JAVA") or shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    root = Path(__file__).resolve().parents[1] / "android/app/src"
    package = Path("java/com/asterion/control")
    codec = root / "main" / package / "FolderBundle.java"
    probe = (root / "androidTest" / package / "FolderBundleProbe.java").read_text(encoding="utf-8")
    # Use the same confined, real-file adapter as the Android probe, without its Context.
    start = probe.index("    private static final class LocalTree implements FolderBundle.Destination {")
    adapter = probe[start:probe.index("\n    }\n", start) + len("\n    }")]
    out = tmp_path_factory.mktemp("folder_codec")
    runner = out / "FolderExchange.java"
    runner.write_text("""package com.asterion.control;
import java.io.*;
import java.util.*;
final class FolderExchange {
""" + adapter + """
    public static void main(String[] args) throws Exception {
        File parent=new File(args[1]).getCanonicalFile(), result=new File(args[2]);
        LocalTree tree=new LocalTree(parent);
        if(args.length==4){
            File note=tree.file(args[2]);
            boolean[] edited={false};
            try{
                var receipt=FolderBundle.restore(new File(args[0]),tree,parent.getPath(),(phase,checked)->{
                    if(!edited[0]&&phase.equals("checking restored bytes")&&checked>256*1024){
                        long modified=note.lastModified();
                        if(note.length()!=4)throw new AssertionError("Expected the earlier root file");
                        try(var save=new FileOutputStream(note)){save.write(args[3].getBytes(java.nio.charset.StandardCharsets.UTF_8));}
                        // A longer save may land in the same timestamp tick.
                        long stamp=note.length()==4?modified+2000:modified;
                        if(!note.setLastModified(stamp))throw new AssertionError("Test timestamp unavailable");
                        edited[0]=true;
                    }
                });
                throw new AssertionError("Accepted changed output: "+receipt.description()+"; edited="+edited[0]);
            }catch(IOException expected){
                if(!edited[0]||!"Restored file changed before completion".equals(expected.getMessage()))throw expected;
            }
            return;
        }
        var receipt=FolderBundle.restore(new File(args[0]),tree,parent.getPath(),null);
        File source=new File(parent,receipt.root).getCanonicalFile();
        if(receipt.restored==null||!receipt.restored.rootId().equals(source.getPath())||!receipt.restored.manifestSha256().matches("[0-9a-f]{64}"))
            throw new AssertionError("Actual verified restore lost its exact live destination identity");
        LocalTree restoredTree=new LocalTree(source);
        var inventory=RepositoryFolderIntake.inventory(restoredTree,source.getPath(),()->true);
        if(!RepositoryFolderIntake.matchesRestored(inventory,receipt.restored))
            throw new AssertionError("Actual restored folder source inventory differs from original verified manifest");
        if(!result.createNewFile())throw new AssertionError("Expected new private archive");
        var packed=FolderBundle.pack(new LocalTree(source),source.getPath(),result,null);
        if(!receipt.same(packed))throw new AssertionError("Folder summary changed");
    }
}
""", encoding="utf-8")
    subprocess.run([java, "-m", "jdk.compiler/com.sun.tools.javac.Main", "-source", "17", "-target", "17",
                    "-encoding", "UTF-8", "-proc:none", "-cp", jar, "-d", str(out), str(codec), str(codec.with_name("RepositoryFolderIntake.java")), str(runner)],
                   check=True, timeout=30)
    return [java, "-cp", str(out) + os.pathsep + jar, "com.asterion.control.FolderExchange"]


@pytest.mark.parametrize("shape", ["ordinary", "early-zip64", "empty-root"])
def test_current_windows_android_folder_exchange(android_roundtrip, tmp_path, monkeypatch, shape):
    source, staging, destination, safe = tree(tmp_path)
    if shape == "empty-root":
        source = tmp_path / "Projet vide"
        source.mkdir()
    original = snapshot(source)
    windows = staging / ("windows" + bundle.SUFFIX)
    android = staging / ("android" + bundle.SUFFIX)
    java_tree = tmp_path / "java-tree"
    java_tree.mkdir()
    with monkeypatch.context() as limits:
        if shape == "early-zip64":
            limits.setattr(zipfile, "ZIP64_LIMIT", 128)
        prepared = bundle.prepare(source, windows, safe)
    assert prepared["verified"] is True
    if shape == "early-zip64":
        assert b"PK\x06\x06" in windows.read_bytes()[-200:]
    subprocess.run([*android_roundtrip, str(windows), str(java_tree), str(android)], check=True, timeout=30)
    assert hashlib.sha256(windows.read_bytes()).hexdigest() == prepared["bundle_sha256"]
    assert snapshot(java_tree / source.name) == original
    assert bundle.inspect(android) == {k: prepared[k] for k in ("root", "files", "directories", "bytes")}
    assert bundle.restore(android, destination, safe)["verified"] is True
    for parent in (java_tree, destination):
        assert list(parent.iterdir()) == [parent / source.name] and (parent / source.name).is_dir()
    assert snapshot(destination / source.name) == original == snapshot(source)


@pytest.mark.parametrize("change", ["edit", "locally updated"])
def test_android_rejects_an_earlier_output_edited_during_later_readback(android_roundtrip, tmp_path, change):
    source, staging, destination, safe = tree(tmp_path)
    original = snapshot(source)
    windows = staging / ("windows" + bundle.SUFFIX)
    prepared = bundle.prepare(source, windows, safe)
    restored = destination / source.name
    subprocess.run([*android_roundtrip, str(windows), str(destination), str(restored / "same.bin"), change],
                   check=True, timeout=30)
    assert snapshot(restored) == {**original, "same.bin": change.encode("utf-8")}
    assert snapshot(source) == original
    assert hashlib.sha256(windows.read_bytes()).hexdigest() == prepared["bundle_sha256"]


def test_prepared_folder_crosses_both_byte_engines_and_restores_exactly(env, android_roundtrip, monkeypatch):
    """The codec must consume the bytes actually delivered, not a local shortcut."""
    peer, safe, source_parent, received, _, _ = env
    source, staging, destination, _ = tree(source_parent)
    original = snapshot(source)
    monkeypatch.setattr(ops, "_worker", Immediate())
    monkeypatch.setattr(ops, "_active", {})

    def folder(ident, action, src, dest):
        job = ops.FolderRequest(request_id=ident, action=action, source_path=str(src), destination_folder=str(dest))
        row = ops.start(job, safe)
        assert row["state"] == "completed" and not row["worker_active"] and row["result"]["verified"]
        return row["result"]

    def deliver(ident, direction, **selection):
        job = batches.BatchRequest(request_id=ident, direction=direction, **selection)
        assert batches.start(job, safe)["id"] == ident
        transfer._jobs.clear()  # Read only persisted child and parent evidence.
        row = batches.status(ident)
        assert row["state"] == "completed" and not row["worker_active"] and row["files_verified"] == 1
        child = transfer.transfer_status(row["children"][0]["id"])
        assert child["source"] == "durable_transfer_receipt" and child["state"] == "completed"
        assert child["bytes_sent"] == row["size"] == row["bytes_sent"] > transfer.CHUNK
        assert child["result"]["verified"] and child["result"]["sha256"] == row["children"][0]["sha256"]
        return child

    prepared = folder("c" * 32, "prepare", source, staging)
    sent = deliver(BATCH, "pc_to_phone", paths=[prepared["bundle_path"]])
    assert peer.started == peer.finished == [sent["id"]]
    incoming = staging / ("incoming" + bundle.SUFFIX)
    incoming.write_bytes(peer.received[sent["id"]])
    assert hashlib.sha256(incoming.read_bytes()).hexdigest() == sent["prepared_bundle_sha256"] == prepared["bundle_sha256"]

    java_tree = source_parent / "java-tree"
    java_tree.mkdir()
    export_id = "e" * 32
    returned = staging / ("Control-" + export_id + bundle.SUFFIX)
    subprocess.run([*android_roundtrip, str(incoming), str(java_tree), str(returned)], check=True, timeout=30)
    assert snapshot(java_tree / source.name) == original
    peer.offer(export_id, returned.name, returned.read_bytes())
    back = deliver("b" * 32, "phone_to_pc", export_ids=[export_id], destination_folder=str(received))
    assert peer.reads == [(export_id, 0), (export_id, transfer.CHUNK)]
    local = received / back["result"]["name"]
    assert local.read_bytes() == returned.read_bytes()
    assert hashlib.sha256(local.read_bytes()).hexdigest() == back["prefix_sha256"] == back["expected_export_sha256"]
    restored = folder("d" * 32, "restore", local, destination)
    assert snapshot(Path(restored["restored_path"])) == original == snapshot(source)
