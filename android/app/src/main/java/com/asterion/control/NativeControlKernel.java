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
    public static boolean available(){return AVAILABLE;}
    public static JSONObject availability(){
        try{return new JSONObject().put("available",AVAILABLE).put("reason",AVAILABLE?"loaded":"native_runtime_not_packaged_or_linked:"+FAILURE)
            .put("third_party_intelligence",false).put("empirical_qualification",false);}
        catch(Exception impossible){throw new IllegalStateException(impossible);}
    }
    public static JSONObject call(JSONObject request)throws Exception{
        if(!AVAILABLE)throw new IllegalStateException("native_runtime_unavailable");
        JSONObject envelope=new JSONObject(invoke(request.toString()));
        if(!envelope.optBoolean("ok",false))throw new IllegalStateException(envelope.optString("error","native_computation_failed"));
        Object value=envelope.opt("result");return value instanceof JSONObject?(JSONObject)value:new JSONObject().put("value",value);
    }
}
