package com.asterion.control;
public final class OperationalConnectionEvidenceTest {
  public static void main(String[] args){
    OperationalConnectionEvidence e=new OperationalConnectionEvidence();e.scope("A");
    e.observe("A",OperationalConnectionEvidence.Capability.NATIVE_WSS,OperationalConnectionEvidence.State.AVAILABLE,10,100,"wire");
    e.observe("A",OperationalConnectionEvidence.Capability.WINDOWS_API,OperationalConnectionEvidence.State.UNAVAILABLE,10,20,"probe");
    assert e.state(OperationalConnectionEvidence.Capability.NATIVE_WSS,40)==OperationalConnectionEvidence.State.AVAILABLE;
    assert e.state(OperationalConnectionEvidence.Capability.WINDOWS_API,40)==OperationalConnectionEvidence.State.STALE;
    assert e.state(OperationalConnectionEvidence.Capability.DESKTOP_FRAME,40)==OperationalConnectionEvidence.State.UNKNOWN;
    assert !e.observe("A",OperationalConnectionEvidence.Capability.NATIVE_WSS,OperationalConnectionEvidence.State.AVAILABLE,9,100,"old");
    e.details(100);
    assert e.state(OperationalConnectionEvidence.Capability.NATIVE_WSS,111)==OperationalConnectionEvidence.State.STALE;
    e.scope("B");
    assert !e.observe("A",OperationalConnectionEvidence.Capability.WINDOWS_API,OperationalConnectionEvidence.State.AVAILABLE,112,100,"late");
    assert e.state(OperationalConnectionEvidence.Capability.NATIVE_WSS,112)==OperationalConnectionEvidence.State.UNKNOWN;
  }
}
