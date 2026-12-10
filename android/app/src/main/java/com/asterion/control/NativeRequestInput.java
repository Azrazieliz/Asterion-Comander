package com.asterion.control;

import java.io.InputStream;
import java.io.IOException;
import java.net.SocketTimeoutException;
import java.util.function.LongSupplier;

/** One absolute monotonic receive deadline, including time in the worker queue.
 * Per-read timeouts alone permit a slow client to occupy a worker indefinitely. */
final class NativeRequestInput extends InputStream {
  interface TimeoutSetter { void set(int milliseconds)throws IOException; }
  private final InputStream source;
  private final TimeoutSetter timeout;
  private final LongSupplier clock;
  private final long started,limitNanos;
  NativeRequestInput(InputStream source,TimeoutSetter timeout,long acceptedNanos,long limitMillis){
    this(source,timeout,acceptedNanos,limitMillis,System::nanoTime);
  }
  NativeRequestInput(InputStream source,TimeoutSetter timeout,long acceptedNanos,long limitMillis,LongSupplier clock){
    if(limitMillis<1||limitMillis>60000)throw new IllegalArgumentException("Invalid receive deadline");
    this.source=source;this.timeout=timeout;this.clock=clock;this.started=acceptedNanos;
    limitNanos=limitMillis*1000000L;
  }
  void checkDeadline()throws SocketTimeoutException{
    long elapsed=clock.getAsLong()-started;
    if(elapsed<0||elapsed>=limitNanos)throw new SocketTimeoutException("Native request receive deadline exceeded");
  }
  private void prepare()throws IOException{
    checkDeadline();
    long remaining=limitNanos-(clock.getAsLong()-started);
    if(remaining<=0)throw new SocketTimeoutException("Native request receive deadline exceeded");
    timeout.set((int)Math.min(8500L,Math.max(1L,(remaining+999999L)/1000000L)));
  }
  @Override public int read()throws IOException{
    prepare();int value=source.read();checkDeadline();return value;
  }
  @Override public int read(byte[] b,int offset,int length)throws IOException{
    if(length==0)return 0;
    prepare();int count=source.read(b,offset,length);checkDeadline();return count;
  }
  @Override public void close()throws IOException{source.close();}
}
