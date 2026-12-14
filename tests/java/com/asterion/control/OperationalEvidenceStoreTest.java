package com.asterion.control;
import java.nio.file.*;
import java.util.Arrays;

public final class OperationalEvidenceStoreTest {
  public static void main(String[] args)throws Exception{
    Path root=Files.createTempDirectory("eh02-evidence");
    Path file=root.resolve("history.bin");
    try{
      String paired=OperationalConnectionEvidence.opaque("fixture-pairing");
      OperationalConnectionEvidence e=new OperationalConnectionEvidence();
      e.scope("route-a",paired,100,100000);
      e.observe("route-a",OperationalConnectionEvidence.Capability.WINDOWS_API,OperationalConnectionEvidence.State.AVAILABLE,80,100,"authenticated telemetry request");
      e.observe("route-a",OperationalConnectionEvidence.Capability.NATIVE_WSS,OperationalConnectionEvidence.State.UNAVAILABLE,90,100,"authenticated native relay");
      OperationalEvidenceStore store=new OperationalEvidenceStore(file.toFile());
      assert store.write(e.snapshot(100,100000));
      long original=store.read().records.get(OperationalConnectionEvidence.Capability.WINDOWS_API).wall;
      assert original==99980;
      // Wall clock corrections must never re-age existing evidence.
      assert store.write(e.snapshot(150,900000));
      assert store.read().records.get(OperationalConnectionEvidence.Capability.WINDOWS_API).wall==original;
      assert !e.observe("route-a",OperationalConnectionEvidence.Capability.WINDOWS_API,
        OperationalConnectionEvidence.State.UNAVAILABLE,80,600000,"authenticated telemetry request",900000);
      assert e.state(OperationalConnectionEvidence.Capability.WINDOWS_API,181)==OperationalConnectionEvidence.State.STALE;
      assert e.observe("route-a",OperationalConnectionEvidence.Capability.PHONE_FRAME,
        OperationalConnectionEvidence.State.AVAILABLE,150,100,"untrusted external text",120000);
      assert store.write(e.snapshot(160,900010));
      assert store.read().records.get(OperationalConnectionEvidence.Capability.PHONE_FRAME).wall==120000;
      assert store.read().records.get(OperationalConnectionEvidence.Capability.PHONE_FRAME).source.equals("unrecognized observation source");
      OperationalConnectionEvidence fresh=new OperationalConnectionEvidence();
      fresh.scope("route-b",paired,200,100100);
      assert fresh.restore(store.read(),paired);
      assert fresh.state(OperationalConnectionEvidence.Capability.WINDOWS_API,200)==OperationalConnectionEvidence.State.STALE;
      assert fresh.state(OperationalConnectionEvidence.Capability.NATIVE_WSS,200)==OperationalConnectionEvidence.State.STALE;
      assert !fresh.observe("route-a",OperationalConnectionEvidence.Capability.WINDOWS_API,OperationalConnectionEvidence.State.AVAILABLE,201,100,"late");
      fresh.scope("route-c",OperationalConnectionEvidence.opaque("other-pairing"),210,100110);
      assert !fresh.restore(store.read(),OperationalConnectionEvidence.opaque("other-pairing"));
      assert fresh.state(OperationalConnectionEvidence.Capability.WINDOWS_API,210)==OperationalConnectionEvidence.State.UNKNOWN;
      byte[] corrupt=Files.readAllBytes(file);corrupt[5]^=1;Files.write(file,corrupt);
      boolean refused=false;try{store.write(e.snapshot(300,100200));}catch(Exception expected){refused=true;}
      assert refused&&Arrays.equals(corrupt,Files.readAllBytes(file));
      System.out.println("Operational evidence persistence assertions passed");
    }finally{Files.deleteIfExists(file);Files.deleteIfExists(root);}
  }
}
