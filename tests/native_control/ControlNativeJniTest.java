package com.asterion.control;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;
import java.util.Random;
import org.json.JSONArray;
import org.json.JSONObject;
/** Host JVM/JNI execution of the actual application wrapper and linked kernel. */
public final class ControlNativeJniTest {
    private static int checks;
    private static void require(boolean value,String detail){checks++;if(!value)throw new AssertionError(detail);}
    private static JSONObject call(String operation)throws Exception{return new JSONObject().put("operation",operation);}
    private static JSONObject expr(String operation,Object... args)throws Exception{return new JSONObject().put("op",operation).put("args",new JSONArray(args));}
    private static JSONObject literal(long n)throws Exception{return new JSONObject().put("op","const").put("value",n);}
    private static JSONObject x()throws Exception{return new JSONObject().put("op","input").put("name","x");}
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available(),"actual JNI library failed to load");
        JSONObject identity=NativeControlKernel.call(call("foundation.inspect"));
        require(identity.getString("wp09Revision").equals("0fdb60ae13975f1c1f4b2d9d5e711a82123082fe"),"shared source identity");
        require(!identity.getBoolean("generalIntelligenceQualified"),"qualification must remain unclaimed");
        var inspection=NativeControlKernel.inspect();
        require(inspection.sharedRevision().equals(identity.getString("wp09Revision")),"status must bind both native reports");
        require(Boolean.FALSE.equals(inspection.external()),"unexpected external intelligence");
        require(Boolean.FALSE.equals(inspection.intelligenceQualified()),"loading cannot imply qualification");
        require(Boolean.FALSE.equals(inspection.deviceQualified()),"host was presented as a qualified phone");
        JSONObject cognition=NativeControlKernel.call(call("cognition.inspect"));
        JSONObject incomplete=new JSONObject(identity.toString()).put("voiceAcquired","true").put("sourceDirtyAtBuild","true");
        incomplete.remove("acceleration");
        var missingFields=NativeControlKernel.Inspection.from(incomplete,cognition);
        require(missingFields.voice()==null&&missingFields.acceleration()==null&&!Boolean.TRUE.equals(missingFields.pinned()),
            "malformed or absent status became verified");
        for(Object bad:new Object[]{"1",1.3,2,JSONObject.NULL}){
            require(!NativeControlKernel.compatible(identity.opt("schema"),bad),"coerced an incompatible ABI");
        }
        boolean mismatch=false;
        try{NativeControlKernel.Inspection.from(identity,new JSONObject(cognition.toString()).put("wp09Revision","0".repeat(40)));}
        catch(IllegalStateException expected){mismatch=true;}
        require(mismatch,"inconsistent revisions shown as the current runtime");
        JSONObject evaluated=NativeControlKernel.call(call("foundation.evaluate").put("source","map(values, item => item * factor)")
            .put("inputs",new JSONObject().put("values",new JSONArray(new long[]{11,-13,29})).put("factor",17)));
        require(evaluated.getJSONArray("result").toString().equals("[187,-221,493]"),"typed source computation did not cross JNI");
        JSONObject unicode=NativeControlKernel.call(call("foundation.evaluate").put("source","\"Élysium 👋 λ\""));
        require(unicode.getString("result").equals("Élysium 👋 λ"),"JNI Unicode preservation");
        Random random=new Random(92017);
        for(int sample=0;sample<12;sample++){
            int width=2+sample%4;JSONArray matrix=new JSONArray(),rhs=new JSONArray(),expected=new JSONArray();long[] solution=new long[width];
            for(int c=0;c<width;c++){solution[c]=random.nextInt(49)-24;expected.put(Long.toString(solution[c]));}
            for(int r=0;r<width;r++){
                JSONArray row=new JSONArray();long sum=0;
                for(int c=0;c<width;c++){long a=r==c?200+sample:random.nextInt(19)-9;row.put(a);sum+=a*solution[c];}
                matrix.put(row);rhs.put(sum);
            }
            JSONObject actual=NativeControlKernel.call(call("reasoning.solve_linear").put("matrix",matrix).put("rhs",rhs));
            require(actual.getString("status").equals("unique"),"native system rank");
            require(actual.getJSONArray("particular").toString().equals(expected.toString()),"native exact rational solution");
            require(actual.getJSONObject("verification").getBoolean("certificate_recomputed"),"missing recomputed solver certificate");
        }
        String requestId="jni-cancel-before-dispatch";
        NativeControlKernel.call(call("foundation.prepare").put("requestId",requestId));
        require(NativeControlKernel.call(call("foundation.cancel").put("requestId",requestId)).getBoolean("signalled"),"prepared cancellation lost");
        boolean cancelled=false;
        try{NativeControlKernel.call(call("foundation.evaluate").put("requestId",requestId).put("source","131 * 137"));}
        catch(IllegalStateException expected){cancelled=expected.getMessage().contains("CANCELLED");}
        require(cancelled,"pre-dispatch cancellation did not stop actual native execution");
        require(!NativeControlKernel.call(call("foundation.release").put("requestId",requestId)).getBoolean("released"),"native cancellation registry leaked");
        Path workspace=Files.createTempDirectory("control-jni-evolution-");long saved;
        try{
            JSONObject square=expr("mul",x(),x());
            JSONObject source=expr("add",expr("add",expr("mul",literal(3),square),expr("mul",literal(5),square)),expr("add",expr("mul",literal(-11),x()),literal(7)));
            JSONObject evolved=NativeControlKernel.call(call("evolution.optimize").put("workspace",workspace.toString()).put("expectedCurrent","").put("expression",source)
                .put("domain",new JSONObject().put("x",new JSONArray(new int[]{-25,31}))).put("challengeCount",17));
            saved=evolved.getLong("savedRuntimeSteps");require(evolved.getBoolean("improved")&&saved>0,"no independently measured native executable improvement");
            for(int n:new int[]{-21,-4,0,13,28}){
                JSONObject result=NativeControlKernel.call(call("evolution.invoke").put("workspace",workspace.toString()).put("inputs",new JSONObject().put("x",n)));
                require(result.getJSONObject("receipt").getLong("result")==8L*n*n-11L*n+7,"retained successor changed semantics");
            }
            JSONObject state=NativeControlKernel.call(call("evolution.inspect").put("workspace",workspace.toString()));
            require(state.getString("current").equals(evolved.getString("current")),"versioned native succession not durable");
            NativeControlKernel.call(call("evolution.rollback").put("workspace",workspace.toString()).put("expectedCurrent",state.getString("current")));
        }finally{try(var paths=Files.walk(workspace)){for(Path p:paths.sorted(Comparator.reverseOrder()).toList())Files.delete(p);}}
        boolean unknown=false;
        try{NativeControlKernel.call(call("unimplemented.general.intelligence"));}catch(IllegalStateException expected){unknown=expected.getMessage().contains("UNSUPPORTED");}
        require(unknown,"unsupported operation fabricated a result");
        System.out.println(new JSONObject().put("ok",true).put("jniRuntimeExecuted",true).put("checks",checks).put("independentlySavedRuntimeSteps",saved).put("phoneExecuted",false).put("generalIntelligenceQualified",false));
    }
}
