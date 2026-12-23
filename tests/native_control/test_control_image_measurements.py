"""Run production sRGB measurement and cancellation code with independent frames."""
from pathlib import Path
import shutil
import subprocess

import pytest


def test_native_pixel_measurement_precision_and_uncertainty(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    root = Path(__file__).resolve().parents[2]
    measurement = root / "android/app/src/main/java/com/asterion/control/ControlImageMeasurements.java"
    harness = tmp_path / "PixelHost.java"
    harness.write_text(r"""
package com.asterion.control;
import java.util.concurrent.atomic.AtomicInteger;
class PixelHost {
    static void check(boolean ok,String label){if(!ok)throw new AssertionError(label);}
    static ControlImageMeasurements.Result read(String q,int w,int h,byte[] pixels)throws Exception{
        return ControlImageMeasurements.inspect(q,w,h,w,h,pixels,()->false);
    }
    public static void main(String[] args)throws Exception{
        byte[] stripe={0,0,0, -1,-1,-1, 0,0,0, -1,-1,-1};
        var a=read(ControlImageMeasurements.DEFAULT_QUESTION,2,2,stripe);
        check(a.complete()&&a.answer().contains("Mean luma 127.5 / 255")&&a.answer().contains("contrast 127.5 / 255"),
            "independent equal areas of black and white");
        check(a.answer().contains("#000000 · 50.0% · middle left")&&a.answer().contains("#FFFFFF · 50.0% · middle right"),
            "spatial centroids must not round into another region");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_luma_moments")
            &&o.values().equals(java.util.List.of(510L,130050L,4))),"exact luma moments lost in structured perception");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_palette_group")
            &&o.values().equals(java.util.List.of(4095,2,510L,510L,510L,2L,1L))),"sample palette geometry lost in structured perception");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_region_graph_scope")&&o.values().equals(java.util.List.of(2,2,true,true))),
            "A normal image prompt did not admit its actual full small region graph");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_region_boundary_adjacency")&&o.values().equals(java.util.List.of(0,1,2))),
            "Shared boundary edges of actual adjacent regions were not measured");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_region_strictly_left_of")&&o.values().equals(java.util.List.of(0,1))),
            "Separated spatial bounds were not expressed as a measured relation");
        check(a.observations().stream().anyMatch(o->o.predicate().equals("sample_region_moments")&&o.values().equals(java.util.List.of(1,2L,1L,2L,1L,1L,2))),
            "Exact visual region moments were lost");
        var unfamiliar=read("How should I interpret this scene?",2,2,stripe);
        check(!unfamiliar.complete()&&unfamiliar.observations().stream().anyMatch(o->o.predicate().equals("sample_region_boundary_adjacency")),
            "An unfamiliar image question lost the general measured spatial graph or fabricated understanding");

        byte[] colors={1,2,3, 5,6,7, 9,10,11, -1,0,0};
        var grouped=read("Palette",2,2,colors);
        check(grouped.complete()&&grouped.answer().contains("#050607 · 75.0%"),"bin mean lost precision");
        var point=read("What colour is pixel (0, 1)?",2,2,colors);
        check(point.complete()&&point.answer().contains("#090A0B"),"coordinate is not row-major");
        check(point.observations().get(0).values().equals(java.util.List.of(0,1,9,10,11)),"original pixel coordinates or channels lost");
        for(String q:new String[]{"Pixel (2,1)","Pixel (0,0","Pixel (-1,0)","Pixel (1,1) then send it","Read all the text"}){
            check(!read(q,2,2,colors).complete(),"unsupported question treated as verified");
        }
        var down=ControlImageMeasurements.inspect("pixel 1,0",4000,4000,2,2,colors,()->false);
        check(!down.complete()&&!down.answer().contains("#")&&down.evidence().contains("Sampled"),"invented source pixel");
        var original=ControlImageMeasurements.inspect("dimensions",4000,4000,2,2,colors,()->false);
        check(original.complete()&&original.answer().equals("4000 × 4000 px"),"reported sampled size as original");
        var flat=read("contrast",2,1,new byte[]{-1,-1,-1,-1,-1,-1});
        check(flat.answer().contains("contrast 0.0")&&flat.answer().contains("middle center"),"constant field");
        byte[] columns={-1,0,0, 0,0,-1, -1,0,0, -1,0,0, 0,0,-1, -1,0,0};
        var regions=read("connected color regions",3,2,columns);
        check(regions.complete()&&regions.answer().contains("3 connected color regions"),"disconnected same colors merged");
        check(regions.answer().contains("bounds (0,0) to (0,1)")&&regions.answer().contains("bounds (2,0) to (2,1)"),"wrong spatial bounds");
        check(regions.answer().contains("not recognized objects")&&regions.evidence().contains("4-neighbor"),"unsupported object inference");
        check(regions.observations().stream().filter(o->o.predicate().equals("sample_region_boundary_adjacency")).count()==2&&
            regions.observations().stream().noneMatch(o->o.predicate().equals("sample_region_boundary_adjacency")&&o.values().equals(java.util.List.of(0,2,2))),
            "Disconnected same-color regions were incorrectly made adjacent");

        byte[] diagonal={-1,0,0, 0,0,-1, 0,0,-1, -1,0,0};
        var separate=read("image regions",2,2,diagonal);
        check(separate.complete()&&separate.answer().contains("4 connected color regions"),"diagonal pixels joined");
        var sampled=ControlImageMeasurements.inspect("region bounds",4000,4000,2,2,diagonal,()->false);
        check(sampled.answer().contains("sampled image coordinates")&&sampled.answer().contains("not exact original pixels"),"sample bounds misrepresented");
        check(sampled.observations().stream().anyMatch(o->o.predicate().equals("sample_connected_color_region_count")&&o.values().equals(java.util.List.of(4))),"component count was not transported as typed evidence");
        check(down.observations().isEmpty(),"downsampled original pixel invented");
        AtomicInteger regionPolls=new AtomicInteger();
        boolean regionStopped=false;
        try{ControlImageMeasurements.inspect("connected color regions",128,128,128,128,new byte[128*128*3],()->regionPolls.incrementAndGet()==3);}
        catch(InterruptedException expected){regionStopped=true;}
        check(regionStopped,"cancellation lost during connected region traversal");
        String identity="a".repeat(64),evidence=ControlImageMeasurements.bindFrameEvidence("Local pixel measurements · Sampled",identity);
        check(evidence.endsWith(identity)&&ControlImageMeasurements.displayEvidence(evidence).endsWith("sample "+"a".repeat(12)),
            "exact sample identity lost or displayed as original-file identity");
        boolean incorrectIdentity=false;
        try{ControlImageMeasurements.bindFrameEvidence("evidence","wrong");}catch(IllegalArgumentException expected){incorrectIdentity=true;}
        check(incorrectIdentity,"unverified frame digest admitted");
        boolean stopped=false;
        AtomicInteger polls=new AtomicInteger();
        try{ControlImageMeasurements.inspect("palette",2,2,2,2,colors,()->polls.incrementAndGet()==3);}
        catch(InterruptedException expected){stopped=true;}
        check(stopped,"cancellation lost mid-frame");
        boolean invalid=false;
        try{read("palette",3,2,colors);}catch(IllegalArgumentException expected){invalid=true;}
        check(invalid,"short pixel buffer");
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "--release", "17", "-encoding", "UTF-8", "-d", tmp_path, measurement, harness],
                   check=True, timeout=30)
    subprocess.run([java, "-cp", tmp_path, "com.asterion.control.PixelHost"], check=True, timeout=15)
