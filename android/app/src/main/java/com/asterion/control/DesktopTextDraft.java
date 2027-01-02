package com.asterion.control;

/** Legacy single-message limit and exact draft acknowledgement consumption rule. New staged transport has no total character cap. */
final class DesktopTextDraft {
  static final int MAX_CHARS=131072,MAX_WIRE_BYTES=1000000;
  final String value;
  final long revision;
  DesktopTextDraft(String value,long revision){
    if(value==null||value.isEmpty())
      throw new IllegalArgumentException("Remote text length outside supported range");
    this.value=value;this.revision=revision;
  }
  boolean consume(CharSequence current,long currentRevision,boolean acknowledged){
    return acknowledged&&revision==currentRevision&&current!=null&&value.contentEquals(current);
  }
  long ackTimeout(){
    // The full bounded Unicode message may take substantially longer than a click.
    return Math.max(7000L,7000L+value.length()/2L);
  }
}
