package com.asterion.control;
import org.json.*;
import static com.asterion.control.ControlCognitiveTasksTest.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.function.DoubleBinaryOperator;

/** Controlled development measurements. No independent or device evidence. */
public final class ControlLawSearchTest {
    private static JSONObject port(String id)throws Exception{
        return new JSONObject().put("id",id).put("meaning",id).put("unit","count");
    }
    private static JSONObject request(String root,DoubleBinaryOperator law)throws Exception{
        JSONArray rows=new JSONArray();
        for(int i=-2;i<=2;i++)for(int j=-2;j<=2;j++)observation(rows,root,"fit",i,j,law);
        observation(rows,root,"development",3,-5,law);
        observation(rows,root,"development",-4,6,law);
        observation(rows,root,"retention",0,0,law);
        return new JSONObject().put("operation",ControlLawSearch.OP).put("project","example").put("degree",2)
            .put("rounds",2).put("tolerance",1e-10).put("inputPorts",new JSONArray().put(port("affectedUnits")).put(port("dependencies")))
            .put("outputPort",port("allocations")).put("observations",rows)
            .put("grant",new JSONObject().put("memoryBytes",1<<24).put("steps",2).put("primitiveWork",1000000));
    }
    private static void observation(JSONArray rows,String root,String split,double x,double y,DoubleBinaryOperator law)throws Exception{
        rows.put(new JSONObject().put("id",root+"-"+rows.length()).put("sourceRoot",root+"-"+split).put("partition",split)
            .put("input",new JSONArray().put(x).put(y)).put("target",law.applyAsDouble(x,y)));
    }
    private static JSONObject study(JSONObject q)throws Exception{
        JSONObject cursor=new JSONObject();
        for(int i=0;i<100;i++){
            JSONObject move=ControlLawSearch.slice(q,cursor,()->false);
            if(move.getBoolean("complete"))return move;
            check(!move.has("blocker"));
            check(!move.getJSONObject("progress").getBoolean("zeroProgress"));
            cursor=new JSONObject(move.getJSONObject("checkpoint").toString());
        }
        throw new AssertionError("cursor did not advance");
    }
    private static void check(boolean value){if(!value)throw new AssertionError();}
    // Exercise real durable slices. Pause after a committed frontier, reopen
    // and fail at the native boundary so no fake receipt releases the result.
    private static void scheduled(String revision)throws Exception{
        java.io.File file=java.nio.file.Files.createTempDirectory("law-recovery").toFile();
        CountDownLatch reached=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger calls=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            if(calls.incrementAndGet()==3){reached.countDown();release.await(10,TimeUnit.SECONDS);e.checkCancelled();}
            return ControlNativeCognition.runComputation(r.put("requestId","test-"+e.attempt()),e,
                slice->ControlLawSearch.run(slice,e::cancelled,child->{
                    check("cognition.development.numerical.prepare".equals(child.getString("operation")));
                    check(child.getJSONObject("model").getJSONArray("parameters").length()==2);
                    throw new IllegalStateException("native_boundary_intentionally_unavailable");
                })).put("ok",true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(file,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health());tasks.setExecutionAvailable(true);
            tasks.submit(new JSONObject().put("id","discover").put("objective","Compare observed allocations")
                .put("request",request("a",(x,y)->2*x+3*x*y)).put("memoryBytes",64L<<20).put("replaySafe",true));
            if(!reached.await(5,TimeUnit.SECONDS))throw new AssertionError(tasks.task("discover"));tasks.pause("discover");release.countDown();
            JSONObject row=awaitState(tasks,"discover","paused");
            check(row.getJSONObject("checkpoint").getJSONObject("nativeProgress").getInt("trials")==4);
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(file,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.resume("discover");
            JSONObject row=awaitState(tasks,"discover","failed");
            JSONObject state=row.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint");
            check(state.getInt("trials")==12&&revision.equals(state.getJSONObject("comparison").get("candidateRevision")));
            check(!row.optBoolean("objectiveComplete")&&!row.has("completedAt")&&calls.get()==8);
            System.out.println("Durable search restored trial 4, reached 12 with identical candidate and stopped before unavailable native verification");
        }
    }
    // A fixed developmental distribution, never a protected evaluation.
    // Include candidates outside the grammar in the same denominator.
    private static void sweep()throws Exception{
        java.util.Random random=new java.util.Random(7120948L);
        int matched=0,unseen=0,wrong=0,rejected=0;
        for(int i=0;i<32;i++){
            int a=random.nextInt(9)+1,b=random.nextInt(9)+1,c=random.nextInt(9)+1;
            DoubleBinaryOperator law=i<24?(x,y)->a*x-b*y+c*x*y:(x,y)->a*x-b*y+c*x*x*y;
            JSONObject spec=request("sweep"+i,law).put("rounds",3);
            // Bound every comparison to three rounds and degree two.
            JSONObject trial=study(spec);
            if(!trial.getBoolean("reusableForDevelopment")){rejected++;continue;}
            matched++;
            for(int j=0;j<16;j++){
                double x=7+random.nextInt(40),y=8+random.nextInt(40);
                if((j&1)==0)y=-y;
                double observed=ControlLawSearch.apply(trial.getJSONObject("candidate").getJSONArray("terms"),new double[]{x,y},-1);
                unseen++;if(Math.abs(observed-law.applyAsDouble(x,y))>1e-8)wrong++;
            }
        }
        check(matched==24&&rejected==8&&wrong==0);
        System.out.println("Synthetic degree-two search on 32 tasks, "+matched+" retained, "+rejected+" unsupported cubic tasks rejected, "+
            unseen+" fresh predictions, "+wrong+" errors beyond tolerance");
    }
    public static void main(String[] args)throws Exception{
        sweep();
        String data="fit a 1m 20ms\nfit a 200cm 0.04s\ndevelopment b 3 60\nretention c 0 0\nprobe 4";
        JSONObject scaled=ControlLawSearch.workRequest(null,"units","length m","latency ms",data,"1 1 0.001ms");
        JSONObject comparison=study(scaled.put("grant",new JSONObject().put("memoryBytes",1L<<23)));
        check(comparison.getBoolean("reusableForDevelopment")&&comparison.getJSONObject("diagnosis")
            .getJSONObject("proposedMeasurement").getDouble("candidatePrediction")==80);
        try{ControlLawSearch.workRequest(null,"units","length m","latency ms",data.replace("200cm","200kg"),"1 1 0");
            throw new AssertionError("incompatible measurement");}catch(IllegalArgumentException expected){}
        JSONObject saved=new JSONObject().put("id","first").put("request",scaled).put("result",comparison);
        JSONObject follow=ControlLawSearch.workRequest(saved,"ignored","","",data,"2 1 0.01");
        check(follow.getString("reuseTask").equals("first")&&follow.getString("project").equals("units")&&!follow.has("retainedLaw"));
        System.out.println("Work form unit conversion, incompatible dimension rejection and prior scope retained");
        JSONObject q=request("a",(x,y)->2*x+3*x*y),a=study(q);
        check(a.getJSONObject("diagnosis").getBoolean("jointOnlyOnMeasuredConditions"));
        check(!a.getJSONObject("diagnosis").getBoolean("causeEstablished"));
        check(a.getBoolean("reusableForDevelopment"));
        check(a.getLong("trials")==12);
        scheduled(a.getString("candidateRevision"));
        q.getJSONObject("grant").put("steps",99);
        check(a.getString("candidateRevision").equals(study(q).getString("candidateRevision")));
        JSONObject b=study(request("b",(x,y)->2*x+3*x*y+y*y).put("rounds",1).put("retainedLaw",a.get("candidate")));
        JSONObject negative=study(request("b",(x,y)->2*x+3*x*y+y*y).put("rounds",1));
        check(!negative.getBoolean("reusableForDevelopment")&&b.getBoolean("reusableForDevelopment"));
        double predicted=ControlLawSearch.apply(b.getJSONObject("candidate").getJSONArray("terms"),new double[]{7,11},-1);
        check(predicted==366);
        // A non-orthogonal design. One greedy sweep recovers the right
        // basis but the wrong coefficients. Joint fitting recovers both.
        JSONObject correlated=request("corr",(x,y)->3*x+2*y);
        JSONArray examples=correlated.getJSONArray("observations");
        for(int i=0;i<25;i++){
            JSONObject row=examples.getJSONObject(i);JSONArray input=row.getJSONArray("input");
            double x=input.getDouble(0),y=input.getDouble(1)+0.4*x;
            input.put(1,y);row.put("target",3*x+2*y);
        }
        correlated.put("prospectiveInputs",new JSONArray("[[0,0],[1,1],[9,-7]]"));
        JSONObject refit=study(correlated),diagnosis=refit.getJSONObject("diagnosis");
        JSONObject qr=diagnosis.getJSONObject("optimizerComparison");
        check(qr.getBoolean("selected")&&!qr.getJSONObject("greedy").getBoolean("passes"));
        check(refit.getBoolean("reusableForDevelopment")&&qr.getJSONObject("refitted").getBoolean("passes"));
        JSONObject proposed=diagnosis.getJSONObject("proposedMeasurement");
        check(!proposed.getBoolean("outcomeObserved")&&proposed.getJSONArray("input").getInt(0)==9);
        check(Math.abs(proposed.getDouble("candidatePrediction")-13)<1e-10);
        System.out.println("Correlated observations, greedy failures "+qr.getJSONObject("greedy").getJSONArray("failed").length()+
            ", refit failures 0, proposed [9,-7], prediction "+proposed.get("candidatePrediction"));
        JSONArray received=new JSONArray(),old=refit.getJSONObject("candidate").getJSONArray("sourceRoots");
        observation(received,"corr","development",9,-7,(x,y)->13);
        check("awaiting-fresh-observation".equals(ControlLawSearch.review(proposed,received,old,()->false).get("state")));
        observation(received,"later","development",9,-7,(x,y)->13);
        check("candidate-supported".equals(ControlLawSearch.review(proposed,received,old,()->false).get("state")));
        observation(received,"dispute","development",9,-7,(x,y)->99);
        check("conflicting-observations".equals(ControlLawSearch.review(proposed,received,old,()->false).get("state")));
        JSONArray suspects=new JSONArray();
        for(String name:java.util.List.of("read","parse","count","show")){
            JSONArray hits=new JSONArray().put("failed-full");
            if(name.equals("read")||name.equals("parse"))hits.put("failed-prefix");
            suspects.put(new JSONObject().put("node",new JSONObject().put("id",name)).put("failedTraces",hits)
                .put("passingTraces",name.equals("show")?new JSONArray().put("passed"):new JSONArray()));
        }
        JSONObject plan=ControlLawSearch.investigateCoverage(new JSONObject().put("rootCauseHypotheses",suspects)
            .put("regressionObligations",new JSONArray()).put("snapshotDigest","development only"),()->false);
        check(plan.getInt("separatedPairs")==4&&plan.getString("contrastTrace").equals("failed-prefix"));
        check(!plan.getBoolean("defectProven")&&plan.getJSONArray("indistinguishable").length()==1);
        check(plan.getJSONArray("retainPassingTraces").getString(0).equals("passed"));
        System.out.println("Proposed measurement review excluded exposed data, preserved conflict and separated 4 synthetic coverage pairs");
        JSONObject forget=request("forget",(x,y)->x*y);
        forget.getJSONArray("observations").getJSONObject(27).put("input",new JSONArray().put(7).put(2));
        JSONObject bad=study(forget);check(!bad.getBoolean("reusableForDevelopment"));
        check(bad.getJSONObject("joint").getJSONArray("retentionRegressions").length()==1);
        JSONObject contradictory=request("conflict",(x,y)->x*y);
        observation(contradictory.getJSONArray("observations"),"conflict","fit",2,2,(x,y)->19);
        check(study(contradictory).getJSONObject("diagnosis").getJSONArray("conflictingFitIds").length()==2);
        JSONObject leak=request("a",(x,y)->x+y).put("retainedLaw",a.get("candidate"));
        try{study(leak);throw new AssertionError("exposed evaluation reused");}catch(IllegalArgumentException expected){check(expected.getMessage().contains("contaminated"));}
        AtomicInteger polls=new AtomicInteger();
        try{ControlLawSearch.slice(q,new JSONObject(),()->polls.incrementAndGet()>30);throw new AssertionError("stop ignored");}catch(InterruptedException expected){}
        JSONObject mismatch=request("c",(x,y)->x+y).put("retainedLaw",a.get("candidate"));
        mismatch.getJSONObject("outputPort").put("unit","seconds");
        try{study(mismatch);throw new AssertionError("unit mismatch");}catch(IllegalArgumentException expected){check(expected.getMessage().contains("incompatible"));}
        q.getJSONObject("grant").put("primitiveWork",1);
        check(ControlLawSearch.slice(q,new JSONObject(),()->false).getJSONObject("progress").getBoolean("zeroProgress"));
        System.out.println("Law search joint 12 trials, restored exact frontier, second generation "+predicted+
            ", no-reuse hard failures "+negative.getJSONObject("joint").getJSONArray("failed").length()+", retention regression detected");
    }
}
