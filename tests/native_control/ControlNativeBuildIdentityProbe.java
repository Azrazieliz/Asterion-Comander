package com.asterion.control;

import org.json.JSONObject;

/** Read-only actual JNI identity probe; accepts no PCM, model or transcript. */
public final class ControlNativeBuildIdentityProbe {
    public static void main(String[] args) throws Exception {
        if (args.length != 0) throw new IllegalArgumentException("No request inputs accepted");
        System.out.println(NativeControlKernel.call(new JSONObject().put("operation", "foundation.inspect")));
    }
}
