package com.asterion.control;
import org.json.*;
import java.util.*;
import java.security.Security;
import java.nio.file.Files;
import android.content.Context;
import static com.asterion.control.ControlAcceptedStorageTest.*;

/** Only for an isolated JNI host. Synthetic observations and test-only
 * signatures exercise a provisioning path without qualifying any ability. */
public final class ControlRelationJniTest {
    private static void acquire(ControlCognitionRuntime host,JSONArray rows,JSONObject pins,String split,int... inputs)throws Exception{
        JSONArray dataset=new JSONArray();
        for(int x:inputs)dataset.put(new JSONObject().put("id",split+"-"+x).put("input",new JSONArray().put(x))
            .put("target",2*x).put("partition",split));
        String source=host.execute(new JSONObject().put("operation","source.acquire").put("project",project)
            .put("content",dataset.toString()).put("retention","project").put("analyze_source",false)).getString("source_id");
        pins.put(source,host.snapshot().getJSONObject("sources").getJSONObject(source).getString("content_identity"));
        for(int i=0;i<dataset.length();i++)rows.put(dataset.getJSONObject(i).put("sourceRoot",source));
    }
    private static JSONObject finished(ControlCognitionRuntime host,String id)throws Exception{
        long end=System.nanoTime()+60_000_000_000L;
        while(System.nanoTime()<end){
            JSONArray tasks=host.snapshot().getJSONArray("tasks");
            for(int i=0;i<tasks.length();i++){
                JSONObject task=tasks.getJSONObject(i);
                if(!id.equals(task.get("id")))continue;
                if(task.optBoolean("objectiveComplete")&&"completed".equals(task.get("status")))return task.getJSONObject("result");
                if(Set.of("blocked","failed","cancelled").contains(task.getString("status")))throw new AssertionError(task.optString("reason"));
            }
            Thread.sleep(20);
        }
        throw new AssertionError("unfinished development task");
    }
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available());
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        ControlCognitionRuntime host=ControlCognitionRuntime.get(new Context(Files.createTempDirectory("relation-jni").toFile()));
        host.attach();
        try{
            ControlAcceptedStorageTest test=new ControlAcceptedStorageTest(ControlCognitionRuntime.acceptedRuntimeIdentity());
            JSONObject pins=new JSONObject(),ports=contract();JSONArray rows=new JSONArray();
            acquire(host,rows,pins,"fit",1,2,3);
            acquire(host,rows,pins,"development",5,6);
            acquire(host,rows,pins,"retention",0);
            JSONObject request=new JSONObject().put("operation",ControlLawSearch.OP).put("project",project)
                .put("inputPorts",ports.get("numericInputPorts")).put("outputPort",ports.getJSONArray("numericOutputPorts").getJSONObject(0))
                .put("observations",rows).put("rounds",1).put("degree",2).put("tolerance",0)
                .put("grant",new JSONObject().put("steps",1).put("primitiveWork",1000000).put("memoryBytes",8L<<20));
            String id=host.submit(new JSONObject().put("objective","Estimate time from observed lengths").put("request",request));
            JSONObject study=finished(host,id);
            require(study.getBoolean("reusableForDevelopment")&&study.getInt("verifiedRows")==rows.length());
            JSONObject body=NativeControlKernel.call(new JSONObject().put("operation","cognition.development.numerical.package")
                .put("model",study.get("model")).put("id","test-duration")).getJSONObject("mechanism");
            JSONObject q=test.qualify(body,"0".repeat(64),"").put("sourcePins",pins),d=test.decision("activate","",pin(q));
            String text="Estimate latency in ms for length of 4 m";
            require(!host.converse(question(text),()->false).has("acceptedRevision"));
            host.activateAcceptedMechanism(test.authority,q,test.sign(q),d,test.sign(d));
            JSONObject result=host.converse(question(text),()->false);
            require(pin(q).equals(result.getString("acceptedRevision"))&&result.getString("answer").contains("8.0 ms"));
            require(!host.converse(question("Estimate latency in ms for length of 12 m"),()->false).has("acceptedRevision"));
            host.execute(new JSONObject().put("operation","source.delete").put("id",rows.getJSONObject(0).getString("sourceRoot")));
            require(!host.converse(question(text),()->false).has("acceptedRevision"));
            System.out.println("JNI relation, isolated signed admission, scoped unseen estimate and source withdrawal passed");
        }finally{host.detach();}
    }
}
