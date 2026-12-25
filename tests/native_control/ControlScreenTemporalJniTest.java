package com.asterion.control;
import org.json.JSONObject;
import java.util.concurrent.atomic.AtomicInteger;
final class ControlScreenTemporalJniTest {
    static void check(boolean value,String message){if(!value)throw new AssertionError(message);}
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"native library unavailable");
        AtomicInteger calls=new AtomicInteger();
        ControlScreenTemporal.Worker worker=(request,stop)->{calls.incrementAndGet();return NativeControlKernel.callAuthenticatedContinuation(request);};
        ControlScreenTemporal temporal=new ControlScreenTemporal();
        temporal.accept(ControlScreenTemporalHost.sample(100,10,false),"Target",worker,()->false);
        check(calls.get()==1&&temporal.motionText().isEmpty(),"first observation");
        temporal.accept(ControlScreenTemporalHost.sample(200,12,false),"Target",worker,()->false);
        check(calls.get()==2&&!temporal.motionText().isEmpty(),"native association and motion");
        temporal.accept(ControlScreenTemporalHost.sample(300,13,true),"Target",worker,()->false);
        check(calls.get()==3&&temporal.motionText().isEmpty(),"duplicate target suppressed");
        temporal.restart();
        temporal.accept(ControlScreenTemporalHost.sample(400,10,false),"Target",worker,()->false);
        check(calls.get()==4&&temporal.motionText().isEmpty(),"new transient stream");
        temporal.retire(); temporal.accept(ControlScreenTemporalHost.sample(500,12,false),"Target",worker,()->false);
        check(calls.get()==4&&temporal.motionText().isEmpty(),"retired stream");
        System.out.println("Actual native temporal bridge passed");
    }
}