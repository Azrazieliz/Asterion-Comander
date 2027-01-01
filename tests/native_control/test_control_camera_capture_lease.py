"""Actual private camera output file lifecycle; Android grants need device QA."""
from pathlib import Path
import shutil
import subprocess

import pytest


def test_camera_capture_lease_is_scoped_frozen_and_discarded(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    root = Path(__file__).resolve().parents[2]
    source = root / "android/app/src/main/java/com/asterion/control/ControlCameraCaptureLease.java"
    harness = tmp_path / "CameraLeaseHost.java"
    harness.write_text(r"""
package com.asterion.control;
import java.io.*;
import java.nio.file.*;
import java.util.Arrays;

class CameraLeaseHost {
    interface Checked { void run() throws Exception; }
    static void check(boolean value,String issue){if(!value)throw new AssertionError(issue);}
    static void denied(Checked operation)throws Exception{
        try{operation.run();throw new AssertionError("unapproved access");}
        catch(IOException expected){}
    }
    public static void main(String[] args)throws Exception{
        File root=new File(args[0],"captures");
        ControlCameraCaptureLease lease=new ControlCameraCaptureLease(root);
        String photo=lease.issue();
        check(ControlCameraCaptureLease.nameAllowed(photo),"not an opaque source token");
        denied(()->lease.open("../private.db",false,"r"));
        denied(()->lease.open("photo-00000000000000000000000000000000.jpg",false,"rw"));
        denied(()->lease.open(photo,true,"r"));
        check(!lease.ready(photo),"empty unreviewed output treated as ready");

        byte[] exact={1,2,3,4,5};
        try(RandomAccessFile external=new RandomAccessFile(lease.open(photo,false,"rw"),"rw")){
            external.write(exact);
            lease.review(photo);
            check(lease.ready(photo),"reviewed capture unavailable");
            denied(()->lease.open(photo,false,"rw"));
            denied(()->lease.metadata(photo,false));
            denied(()->lease.open(photo,true,"r"));
            lease.freeze(photo,()->false);
            check(!lease.ready(photo),"sealed snapshot reopened as pending capture");
            check(lease.sealedReady(photo),"exact sealed camera preview source not available");
            external.seek(0);external.write(new byte[]{9,9,9,9,9});
            lease.freeze(photo,()->false); // Analyze must reuse the already sealed preview inode, never copy again.
            check(Arrays.equals(Files.readAllBytes(lease.open(photo,true,"r").toPath()),exact),
                "old external descriptor rewrote the captured snapshot");
            denied(()->lease.open(photo,false,"r"));
            denied(()->lease.open(photo,true,"rw"));
            check(lease.discard(photo),"capture was not disposed");
            denied(()->lease.open(photo,true,"r"));
        }

        String cancelled=lease.issue();
        Files.write(lease.open(cancelled,false,"w").toPath(),exact);
        lease.review(cancelled);
        boolean stopped=false;
        try{lease.freeze(cancelled,()->true);}catch(InterruptedException expected){stopped=true;}
        check(stopped,"cancellation lost");
        denied(()->lease.open(cancelled,true,"r"));
        check(lease.discard(cancelled),"cancelled file retained");

        File unrelated=new File(root,"unrelated.txt");Files.write(unrelated.toPath(),exact);
        File orphan=new File(root,"photo-00000000000000000000000000000000.jpg");Files.write(orphan.toPath(),exact);
        lease.clearOrphans();
        check(unrelated.isFile()&&!orphan.exists(),"orphan cleanup crossed source ownership");
        System.out.println("Camera lease checks passed");
    }
}
""", encoding="utf-8")
    classes = tmp_path / "classes"
    classes.mkdir()
    subprocess.run([javac, "-d", str(classes), str(source), str(harness)], check=True)
    subprocess.run([java, "-cp", str(classes), "com.asterion.control.CameraLeaseHost", str(tmp_path)], check=True)
