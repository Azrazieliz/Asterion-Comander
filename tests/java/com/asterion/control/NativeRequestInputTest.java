package com.asterion.control;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.SocketTimeoutException;
import java.util.ArrayList;
import java.util.concurrent.atomic.AtomicLong;

public final class NativeRequestInputTest {
  private static int checks;
  private static void require(boolean value,String label){
    checks++;if(!value)throw new AssertionError(label);
  }
  interface Checked {void run()throws Exception;}
  private static void timeout(Checked action)throws Exception{
    checks++;
    try{action.run();throw new AssertionError("Deadline not enforced");}
    catch(SocketTimeoutException expected){}
  }
  public static void main(String[] args)throws Exception{
    AtomicLong clock=new AtomicLong(1000000000L);
    ArrayList<Integer> timeouts=new ArrayList<>();
    long accepted=clock.get();
    NativeRequestInput request=new NativeRequestInput(new ByteArrayInputStream(new byte[]{1,2,3}),
      timeouts::add,accepted,15000,clock::get);
    require(request.read()==1&&timeouts.get(0)==8500,"inactivity cap");
    clock.set(accepted+13000000000L);
    require(request.read()==2&&timeouts.get(1)==2000,"queue and elapsed request budget consumed");
    clock.set(accepted+14999999999L);
    require(request.read()==3&&timeouts.get(2)==1,"remaining deadline rounded up");
    clock.set(accepted+15000000000L);
    timeout(()->request.checkDeadline());
    timeout(()->request.read());

    // A trickle of bytes is not allowed to renew the request's lifetime.
    clock.set(accepted);
    InputStream trickle=new InputStream(){
      @Override public int read(){clock.addAndGet(4000000000L);return 9;}
      @Override public int read(byte[] b,int off,int len){if(len==0)return 0;b[off]=(byte)read();return 1;}
    };
    NativeRequestInput slow=new NativeRequestInput(trickle,timeouts::add,accepted,15000,clock::get);
    require(slow.read()==9&&slow.read()==9&&slow.read()==9,"early trickle bytes");
    timeout(()->slow.read());
    // Buffered data can still be present after parsing; the same absolute
    // deadline must be checked at dispatch even with no further socket read.
    clock.set(accepted);
    NativeRequestInput buffered=new NativeRequestInput(new ByteArrayInputStream(new byte[8]),
      timeouts::add,accepted,15000,clock::get);
    require(buffered.readNBytes(8).length==8,"complete bounded body");
    clock.set(accepted+15000000000L);
    timeout(()->buffered.checkDeadline());
    NativeRequestInput queued=new NativeRequestInput(new ByteArrayInputStream(new byte[]{1}),
      timeouts::add,accepted,15000,clock::get);
    timeout(()->queued.read());
    System.out.println("Native request receive deadline: "+checks+" assertions passed");
  }
}
