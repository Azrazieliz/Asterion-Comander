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
    private static native String invokeAuthenticatedContinuation(String request);
    private static native String invokeVoiceHost(String request);
    private static native String invokePerceptionHost(String request);
    private static native String invokeArtifactHost(String request);
    public static boolean available(){return AVAILABLE;}
    public static JSONObject availability(){
        try{return new JSONObject().put("available",AVAILABLE).put("reason",AVAILABLE?"loaded":"native_runtime_not_packaged_or_linked:"+FAILURE)
            .put("third_party_intelligence",false).put("empirical_qualification",false);}
        catch(Exception impossible){throw new IllegalStateException(impossible);}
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
    /** Transient audio work for the permission-aware native voice host only.
     * The native engine never starts capture or grants microphone permission. */
    static JSONObject callVoiceHost(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invokeVoiceHost(request.toString()));
    }
    /** Existing transient screen host only, after validating its capture grant.
     * The caller rechecks that same generation and freshness before publication. */
    static JSONObject callPerceptionHost(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invokePerceptionHost(request.toString()));
    }
    /** Borrowed artifact bytes after the caller establishes access. No URI,
     * file access, sensor activation or export permission is granted here. */
    static JSONObject callArtifactHost(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        return result(invokeArtifactHost(request.toString()));
    }
    private static JSONObject result(String encoded)throws Exception{
        JSONObject envelope=new JSONObject(encoded);
        if(!envelope.optBoolean("ok",false))throw new IllegalStateException(envelope.optString("error","native_computation_failed"));
        Object value=envelope.opt("result");return value instanceof JSONObject?(JSONObject)value:new JSONObject().put("value",value);
    }
}
