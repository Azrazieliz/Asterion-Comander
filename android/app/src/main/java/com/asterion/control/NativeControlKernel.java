package com.asterion.control;

import org.json.JSONObject;

/** Phone-local JNI boundary. There is no conventional-model or external intelligence fallback. */
public final class NativeControlKernel {
    private static final boolean AVAILABLE;
    private static final String FAILURE;
    static {
        boolean available=false;String failure="";
        try{System.loadLibrary("control_intelligence");available=true;}
        catch(LinkageError|SecurityException unavailable){failure=unavailable.getClass().getSimpleName();}
        AVAILABLE=available;FAILURE=failure;
    }
    private NativeControlKernel(){}
    private static native String invoke(String request);
    private static native String invokeArtifactHost(byte[] original,String originalSha,byte[] candidate,String candidateSha,String objective,String requestId);
    private static native String invokeVoiceHost(String request);
    private static native String voiceHostManifestPin();
    private static native long voiceHostModelFileLimit(long availableMemoryBytes);
    static long releaseVoiceModelFileLimit(long actualAvailable){return AVAILABLE?voiceHostModelFileLimit(actualAvailable):0;}
    private static native String provisionVoiceHost(byte[] manifest,byte[][] models,android.content.Context application);
    static String releaseVoiceManifestPin(){return AVAILABLE?voiceHostManifestPin():"";}
    static JSONObject provisionReleaseVoiceHost(byte[] manifest,byte[][] models,android.content.Context app)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_voice_runtime_unavailable");
        // Exact trusted host transport only: a native measured resource
        // refusal may be retried on a later explicit readiness call.
        String encoded=provisionVoiceHost(manifest,models,app.getApplicationContext());
        JSONObject envelope=new JSONObject(encoded);
        Object error=envelope.opt("error");
        if(Boolean.FALSE.equals(envelope.opt("ok"))&&error instanceof String message&&message.startsWith("E_RESOURCE:"))
            throw new ProjectSourceText.ResourceLimit(message);
        return result(encoded);
    }

    private static native String invokeAuthenticatedContinuation(String request);
    public static boolean available(){return AVAILABLE;}
    public static JSONObject availability(){
        try{return new JSONObject().put("available",AVAILABLE).put("reason",AVAILABLE?"loaded":"native_runtime_not_packaged_or_linked:"+FAILURE)
            .put("third_party_intelligence",false).put("empirical_qualification",false);}
        catch(Exception impossible){throw new IllegalStateException(impossible);}
    }
    static boolean compatible(Object schema,Object abi){
        return "asterion.control.kernel/1".equals(schema)&&(Integer.valueOf(1).equals(abi)||Long.valueOf(1).equals(abi));
    }

    /** Read only the loaded kernel. Package inventory, cache entries and
     * historical jobs cannot establish the capabilities of this process. */
    static Inspection inspect()throws Exception{
        JSONObject foundation=call(new JSONObject().put("operation","foundation.inspect"));
        JSONObject cognition=call(new JSONObject().put("operation","cognition.inspect"));
        return Inspection.from(foundation,cognition);
    }
    record Inspection(String system,String architecture,String revision,String sharedRevision,
                      Boolean pinned,Boolean external,Boolean language,Boolean voice,Boolean acceleration,
                      Boolean deviceQualified,Boolean intelligenceQualified){
        private static Boolean flag(JSONObject object,String key){
            return object!=null&&object.opt(key) instanceof Boolean b?b:null;
        }
        private static String revision(JSONObject report,String key){
            return report.opt(key) instanceof String id&&id.matches("[0-9a-f]{40}")?id:null;
        }
        static Inspection from(JSONObject foundation,JSONObject cognition){
            if(!compatible(foundation.opt("schema"),foundation.opt("nativeAbi"))||
               !"asterion.control.cognition/1".equals(cognition.opt("schema")))
                throw new IllegalStateException("incompatible_native_report");
            String shared=revision(foundation,"wp09Revision");
            if(shared==null||!shared.equals(revision(cognition,"wp09Revision")))
                throw new IllegalStateException("inconsistent_native_revisions");
            JSONObject host=foundation.optJSONObject("host");
            String revision=revision(foundation,"controlSourceRevision");
            Boolean pinned=flag(foundation,"explicitSourceIdentityPin");
            if(Boolean.TRUE.equals(pinned)&&(revision==null||!"false".equals(foundation.opt("sourceDirtyAtBuild"))||
                revision(foundation,"controlSourceTree")==null))pinned=null;
            Boolean qualified=flag(foundation,"generalIntelligenceQualified");
            if(!java.util.Objects.equals(qualified,flag(cognition,"generalIntelligenceQualified")))qualified=null;
            return new Inspection(host==null?null:host.optString("os",null),host==null?null:host.optString("architecture",null),
                revision,shared,pinned,flag(cognition,"externalIntelligence"),flag(foundation,"languageAcquired"),
                flag(foundation,"voiceAcquired"),flag(foundation.optJSONObject("acceleration"),"actualDeviceQualified"),
                flag(cognition,"targetDeviceQualified"),qualified);
        }
    }
    public static JSONObject call(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invoke(request.toString()));
    }
    /** Only the trusted host adapter may resume state it authenticated or just produced. */
    static JSONObject callAuthenticatedContinuation(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invokeAuthenticatedContinuation(request.toString()));
    }
    /** Dedicated package-internal audio host; never route an untrusted action proposal here. */
    static JSONObject callVoiceHost(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_voice_runtime_unavailable");
        return result(invokeVoiceHost(request.toString()));
    }
    static JSONObject callArtifactHost(byte[] original,String originalSha,byte[] candidate,String candidateSha,String objective,String requestId)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invokeArtifactHost(original,originalSha,candidate,candidateSha,objective,requestId));
    }
    private static JSONObject result(String encoded)throws Exception{
        JSONObject envelope=new JSONObject(encoded);
        // The envelope establishes transport/operation return only. Keep
        // original completion semantics within the actual typed native
        // result, not a coerced generic success flag.
        if(!Boolean.TRUE.equals(envelope.opt("ok")))throw new IllegalStateException(envelope.optString("error","native_computation_failed"));
        Object value=envelope.opt("result");JSONObject result=value instanceof JSONObject?(JSONObject)value:new JSONObject().put("value",value);
        ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspect(result);
        if(outcome.present()&&!outcome.valid())throw new IllegalStateException("native_objective_outcome_invalid:"+outcome.diagnostic());
        return result;
    }
}
