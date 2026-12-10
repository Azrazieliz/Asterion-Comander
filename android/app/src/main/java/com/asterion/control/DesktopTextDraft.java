package com.asterion.control;

/** Shared composer limit and acknowledgement consumption rule. */
final class DesktopTextDraft {
  static final int MAX_CHARS=131072,MAX_WIRE_BYTES=1000000;
  final String value;
  final long revision;
  DesktopTextDraft(String value,long revision){
    if(value==null||value.isEmpty()||value.length()>MAX_CHARS)
      throw new IllegalArgumentException("Remote text length outside supported range");
    this.value=value;this.revision=revision;
  }
  boolean consume(String current,long currentRevision,boolean acknowledged){
    return acknowledged&&revision==currentRevision&&value.equals(current);
  }
  long ackTimeout(){
    // The full bounded Unicode message may take substantially longer than a click.
    return Math.max(7000L,Math.min(90000L,7000L+value.length()/2L));
  }
}
