package com.asterion.control;
import android.content.Context;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;
final class ControlDocumentAcquisitionJniTest {
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available(),"Missing native runtime");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("native-document-acquisition-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);
        runtime.attach();
        JSONObject original=new JSONObject().put("operation","source.acquire").put("project","Native document acquisition")
            .put("retention","project").put("title","notes.txt").put("language","en")
            .put("content","Nexus uses memory. Unknown qzx.");
        JSONObject imported=runtime.execute(original);
        String root=imported.getString("source_id");
        require("native_document_acquisition".equals(imported.opt("analysis_status")),
            "Ordinary import did not queue its interpretation: "+imported.optString("analysis_reason"));
        String id=imported.getString("analysis_task_id");
        java.lang.reflect.Field field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);
        ControlCognitiveTasks tasks=(ControlCognitiveTasks)field.get(runtime);
        JSONObject task=null;
        long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<deadline){
            JSONObject row=tasks.task(id);String state=row.optString("status");
            if(java.util.Set.of("completed","failed","cancelled").contains(state)||"blocked".equals(state)&&row.has("result")){task=row;break;}
            Thread.sleep(10);
        }
        require(task!=null,"Native acquisition did not return");
        require(!task.getJSONObject("request").has("sourceText"),"Queue duplicated source plaintext");
        JSONObject result=task.getJSONObject("result");
        require(result.optBoolean("conditionalClaimsRetained")&&!result.optBoolean("objectiveComplete"),"Native acquisition did not retain conditional claims: "+task.optString("error"));
        String recordId=result.getString("conditionalRecordId");
        JSONObject record=runtime.snapshot().getJSONObject("records").getJSONObject(recordId);
        require("hypothesis".equals(record.opt("epistemic"))&&record.getJSONObject("value").getJSONArray("facts").length()>0,
            "The original source did not produce conditional memory");
        require(id.equals(runtime.execute(original).getString("analysis_task_id")),"Duplicate intake created new work");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",root));
        require(!runtime.snapshot().getJSONObject("records").has(recordId),"Revocation retained the acquired claims");
        System.out.println("Actual native retained document acquisition and revocation passed");
    }
}
