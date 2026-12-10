package com.asterion.control;

/** Monotonic, bounded retry and stale-display policy. Never schedules input. */
final class DesktopReconnectPolicy {
  private long next=0;
  private int failures=0;
  void reset(){next=0;failures=0;}
  boolean ready(long now){return now>=next;}
  void failed(long now){
    long delay=Math.min(15000L,500L<<Math.min(failures,5));
    failures=Math.min(6,failures+1);
    next=now+delay;
  }
  static boolean fresh(long now,long frame,long opened){
    // Give authenticated connection setup its own deadline. Once a frame
    // exists, only a newly received frame can extend the display lifetime.
    long base=frame>0?frame:opened;
    return base>=0&&now>=base&&now-base<=(frame>0?3000L:12000L);
  }
}
