package com.asterion.control;

import android.content.Context;
import android.os.Bundle;
import org.json.JSONObject;

/** Read the live main-process route witness through the existing private
 * same-UID adapter. Do not inspect isolated Browser process tunnel statics
 * or cached owner route preferences as if they were the service's state. */
final class BrowserDownloadRouteClient {
    private BrowserDownloadRouteClient(){}
    record Review(String identity,long networkHandle,boolean protectedRoute){}
    static Review decode(JSONObject receipt){
        if(receipt==null||!Boolean.TRUE.equals(receipt.opt("ok")))return null;
        Object identity=receipt.opt("identity"),handle=receipt.opt("network_handle");
        if(!(identity instanceof String token)||!(handle instanceof Integer||handle instanceof Long))return null;
        long network=((Number)handle).longValue();
        if("ordinary".equals(receipt.opt("mode"))&&"ordinary".equals(token)&&network==0)
            return new Review(token,network,false);
        if("protected".equals(receipt.opt("mode"))&&token.matches("[a-f0-9]{64}")&&network>0)
            return new Review(token,network,true);
        return null;
    }
    static Review read(Context context){
        try{
            Bundle reply=context.getContentResolver().call(BrowserDownloadProvider.uri(context),"local_route",null,new Bundle());
            if(reply==null)return null;
            String value=reply.getString("result_json");
            return value==null?null:decode(new JSONObject(value));
        }catch(Exception|LinkageError unavailable){return null;}
    }
    static boolean matches(Context context,Review reviewed){return reviewed!=null&&reviewed.equals(read(context));}
    static boolean ordinary(Context context){
        Review review=read(context);
        return review!=null&&!review.protectedRoute();
    }
}
