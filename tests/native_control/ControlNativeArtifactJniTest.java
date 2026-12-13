package com.asterion.control;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.nio.charset.StandardCharsets;
import org.json.JSONObject;

/** Host-only JSON-line driver of the actual product Java/JNI artifact boundary.
 * No Android services, source files, permissions or pixel values are simulated. */
public final class ControlNativeArtifactJniTest {
    public static void main(String[] args)throws Exception {
        if(!NativeControlKernel.available())throw new IllegalStateException("Native library unavailable");
        try(BufferedReader input=new BufferedReader(new InputStreamReader(System.in,StandardCharsets.UTF_8))){
            for(String line;(line=input.readLine())!=null;){
                JSONObject envelope=new JSONObject();
                try{
                    JSONObject call=new JSONObject(line);
                    JSONObject request=call.getJSONObject("request");
                    JSONObject result=switch(call.getString("route")){
                        case "artifact"->NativeControlKernel.callArtifactHost(request);
                        case "public"->NativeControlKernel.call(request);
                        case "continuation"->NativeControlKernel.callAuthenticatedContinuation(request);
                        default->throw new IllegalArgumentException("Unknown host route");
                    };
                    envelope.put("ok",true).put("result",result);
                }catch(Exception failure){
                    envelope.put("ok",false).put("error",failure.getMessage());
                }
                System.out.println(envelope);
            }
        }
    }
}
