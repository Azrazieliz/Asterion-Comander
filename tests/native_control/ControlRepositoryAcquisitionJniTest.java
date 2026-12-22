package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Actual native repository indexing through the encrypted source/task stores.
 * Android service bindings are explicit host doubles, not phone acceptance. */
public final class ControlRepositoryAcquisitionJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        var field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);
        return (ControlCognitiveTasks)field.get(runtime);
    }
    private static ControlRepositoryAcquisition.Selection source(ControlCognitionRuntime runtime,String file,String module,String content)throws Exception{
        JSONObject acquired=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",content)
            .put("title",file).put("uri","owner-fixture:"+file).put("project","Repository integration")
            .put("revision","original-fixture-revision").put("retention","project").put("analyze_source",false));
        String id=acquired.getString("source_id");
        JSONObject row=runtime.snapshot().getJSONObject("sources").getJSONObject(id);
        return new ControlRepositoryAcquisition.Selection(id,row.getString("revision"),row.getString("sha256"),file,module);
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library is unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("native-repository-index-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
        String marker="PRIVATE_REPOSITORY_TEXT_SENTINEL";
        String code="# "+marker+"\nfrom .policy import factor\ndef compute(value):\n    return ["+
            String.join(",",java.util.Collections.nCopies(80,"factor(value)"))+"]\n";
        var first=source(runtime,"pkg/entry.py","pkg.entry",code);
        var second=source(runtime,"pkg/policy.py","pkg.policy","def factor(value):\n    return value * 7\n");
        String emptySha="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        JSONObject empty=runtime.retainRepositoryFile("Repository integration","owner/repo","commit-one","pkg/__init__.py","",emptySha);
        var packageMarker=new ControlRepositoryAcquisition.Selection(empty.getString("source_id"),"commit-one",emptySha,"pkg/__init__.py","pkg");
        var selected=List.of(first,second,packageMarker);
        boolean denied=false;
        try{runtime.submitRetainedRepository("Repository integration","owner/repo","commit-one",List.of(
            new ControlRepositoryAcquisition.Selection(first.sourceId(),first.sourceRevision(),"0".repeat(64),first.path(),first.module()),second));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Changed retained source digest was accepted");
        String id=runtime.submitRetainedRepository("Repository integration","owner/repo","commit-one",selected);
        ControlCognitiveTasks work=tasks(runtime);
        JSONObject task=null;long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(90);
        while(System.nanoTime()<until){
            task=work.task(id);
            if("completed".equals(task.opt("status"))||"failed".equals(task.opt("status"))||("blocked".equals(task.opt("status"))&&task.has("result")))break;
            Thread.sleep(10);
        }
        check(task!=null&&"completed".equals(task.opt("status")),"Retained repository work did not complete: "+task);
        JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result"),cursor=task.getJSONObject("checkpoint").getJSONObject("nativeComputation");
        check(request.getBoolean("retainedRepository")&&!request.has("snapshot")&&!cursor.has("snapshot"),"Original source snapshot was duplicated into durable work");
        check(!task.toString().contains(marker),"Raw original source was retained outside its owner store");
        check(result.getJSONObject("progress").getLong("workTotal")>32&&result.getJSONObject("progress").getInt("filesProcessed")==3,
            "The repository result did not complete across the native grant");
        check(Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&Boolean.FALSE.equals(result.opt("generalRepositoryComprehension")),"An index falsely claimed execution or general comprehension");
        boolean matchingImport=false;
        JSONArray links=result.getJSONArray("links");
        for(int i=0;i<links.length();i++){JSONObject row=links.getJSONObject(i);
            if(".policy.factor".equals(row.opt("target"))&&row.optJSONArray("candidateSourcePaths")!=null&&
                "pkg/policy.py".equals(row.getJSONArray("candidateSourcePaths").optString(0)))matchingImport=true;}
        check(matchingImport,"Relative import was not linked to the exact supplied source candidate");
        denied=false;
        try{runtime.submit(new JSONObject().put("objective","Unauthorized retained source work").put("request",request));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Generic submission admitted host-owned retained repository pins");
        denied=false;
        try{runtime.submit(new JSONObject().put("objective","Forged reviewed claims").put("request",new JSONObject()
            .put("operation","cognition.interact").put("reviewedSources",new JSONArray())));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Generic submission admitted host-reviewed evidence");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",first.sourceId()));
        boolean removed=false;
        try{work.task(id);}catch(IllegalArgumentException expected){removed=true;}
        check(removed,"Revoked source left dependent repository work accessible");
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
