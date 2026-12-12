package com.asterion.control;

import com.asterion.control.ElysiumOverlayService.Observation;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.Executor;
import java.util.concurrent.FutureTask;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.TimeUnit;
import org.json.JSONObject;

/** Host-only synthetic reads. No Android service, screen or grant is opened. */
public final class ElysiumObservationLifecycleTest {
    private static int cases;
    private static void check(boolean value,String label){
        cases++;
        if(!value)throw new AssertionError(label);
    }

    private static final class Queue implements Executor {
        final ArrayDeque<Runnable> jobs=new ArrayDeque<>();
        boolean accepting=true;
        public void execute(Runnable job){jobs.add(job);}
        boolean post(Runnable job){jobs.add(job);return accepting;}
        void drain(){while(!jobs.isEmpty())jobs.remove().run();}
    }

    private final Observation observation=new Observation();
    private final Queue reads=new Queue(),ui=new Queue();
    private final ArrayList<JSONObject> displayed=new ArrayList<>();
    private int calls;

    private static JSONObject success() throws Exception {
        return new JSONObject().put("ok",true).put("pixels",new JSONObject().put("available",true));
    }

    private void request(Observation.Source source){
        observation.request(reads,ui::post,()->{calls++;return source.sample();},displayed::add);
    }

    private void run() throws Exception {
        JSONObject old=success(),current=success();
        request(()->old);
        check(reads.jobs.isEmpty(),"no observations before a visible session");
        observation.start();
        request(()->old);
        observation.stop();observation.start();
        reads.drain();ui.drain();
        check(calls==0&&displayed.isEmpty(),"stale queued read");
        request(()->old);
        reads.drain();
        observation.stop();observation.start();
        ui.drain();
        check(calls==1&&displayed.isEmpty(),"stale pending result");
        request(()->old);request(()->current);
        reads.drain();ui.drain();
        check(calls==2&&displayed.size()==1&&displayed.remove(0)==current,"latest queued request only");
        request(()->old);reads.drain();
        request(()->current);reads.drain();
        ui.jobs.remove().run();
        check(displayed.isEmpty(),"older callback consumed the new receipt");
        Runnable delivery=ui.jobs.remove();
        delivery.run();delivery.run();
        check(displayed.size()==1&&displayed.remove(0)==current,"exactly one delivery");

        CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);
        request(()->{
            entered.countDown();
            if(!release.await(5,TimeUnit.SECONDS))throw new AssertionError("blocked fixture");
            return old;
        });
        FutureTask<Void> worker=new FutureTask<>(reads.jobs.remove(),null);
        new Thread(worker,"synthetic-observation").start();
        try{
            check(entered.await(5,TimeUnit.SECONDS),"worker not started");
            observation.stop();observation.start();
            request(()->current);reads.drain();
        }finally{release.countDown();}
        worker.get(5,TimeUnit.SECONDS);ui.drain();
        check(displayed.size()==1&&displayed.remove(0)==current,"obsolete in-flight completion");

        for(JSONObject invalid:new JSONObject[]{null,new JSONObject(),success().put("ok",false),
                success().put("pixels",new JSONObject().put("available",false))}){
            request(()->invalid);
            reads.drain();ui.drain();
            check(displayed.size()==1&&displayed.remove(0)==null,"invalid receipt reached UI");
        }
        request(()->{throw new IllegalStateException("synthetic details");});
        reads.drain();ui.drain();
        check(displayed.size()==1&&displayed.remove(0)==null,"raw exception escaped");
        request(()->{throw new InterruptedException();});
        reads.drain();ui.drain();
        check(Thread.interrupted()&&displayed.isEmpty(),"interruption ignored or published");
        observation.request(job->{throw new RejectedExecutionException();},ui::post,()->old,displayed::add);
        check(displayed.isEmpty(),"executor rejection published");
        observation.request(reads,job->{throw new RejectedExecutionException();},()->old,displayed::add);
        reads.drain();
        check(displayed.isEmpty(),"UI queue rejection published");
        ui.accepting=false;
        request(()->old);reads.drain();
        // Keep a copy of the rejected callback to check that no receipt survives rejection.
        ui.drain();
        check(displayed.isEmpty(),"rejected delivery retained a receipt");
        ui.accepting=true;
        request(()->current);reads.drain();ui.drain();
        check(displayed.size()==1&&displayed.remove(0)==current,"active observation did not recover");
    }

    public static void main(String[] args) throws Exception {
        new ElysiumObservationLifecycleTest().run();
        System.out.println(cases+" one-shot lifecycle assertions passed");
    }
}
