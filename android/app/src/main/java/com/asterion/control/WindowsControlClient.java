package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.Network;
import org.json.JSONObject;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.ConnectException;
import java.net.NoRouteToHostException;
import java.net.SocketTimeoutException;
import java.net.UnknownHostException;
import java.net.URL;
import java.nio.charset.StandardCharsets;

/** Reuse the saved Windows pairing over the private LAN or pinned relay. */
final class WindowsControlClient {
    private WindowsControlClient() {}

    static final class WindowsRequestFailure extends IOException {
        final int status;
        WindowsRequestFailure(int code,String detail){
            super("HTTP "+code+": "+detail);
            status=code;
        }
    }

    private static SharedPreferences pairing(Context context){
        return context.getSharedPreferences("control",Context.MODE_PRIVATE);
    }
    static boolean configured(Context context){
        SharedPreferences saved=pairing(context);
        return !saved.getString("url","").isEmpty()&&!saved.getString("token","").isEmpty();
    }
    static JSONObject request(Context context,String path,String method,JSONObject body)throws Exception{
        SharedPreferences saved=pairing(context);
        String base=saved.getString("url","").replaceAll("/+$","");
        String token=saved.getString("token","");
        if(base.isEmpty()||token.isEmpty())throw new IllegalStateException("Windows not paired");
        if(!path.startsWith("/api/v1/")||path.contains(".."))throw new IllegalArgumentException("Invalid Windows operation");
        if(PhoneDirectMcp.relayRoute(context)){
            JSONObject reply=PhoneDirectMcp.windowsRequest(method,path,token,body);
            return checked(reply.getInt("status"),reply.getJSONObject("value"));
        }
        Network attemptedNetwork=PhoneDirectMcp.defaultNetwork(context);
        HttpURLConnection conn=(HttpURLConnection)new URL(base+path).openConnection();
        try{
            conn.setConnectTimeout(4000);
            conn.setReadTimeout(9000);
            conn.setInstanceFollowRedirects(false);
            conn.setRequestMethod(method);
            conn.setRequestProperty("Authorization","Bearer "+token);
            if(body!=null){
                conn.setDoOutput(true);
                conn.setRequestProperty("Content-Type","application/json");
                try(OutputStream out=conn.getOutputStream()){
                    out.write(body.toString().getBytes(StandardCharsets.UTF_8));
                }
            }
            int code=conn.getResponseCode();
            InputStream response=code<400?conn.getInputStream():conn.getErrorStream();
            byte[] raw;
            if(response==null)raw=new byte[]{'{','}'};
            else try(InputStream input=response){raw=input.readNBytes(500001);}
            if(raw.length>500000)throw new IOException("Windows response exceeds limit");
            try{
                return checked(code,new JSONObject(new String(raw,StandardCharsets.UTF_8)));
            }catch(org.json.JSONException unreadable){
                if(code<200||code>=300)throw new WindowsRequestFailure(code,"request refused");
                throw unreadable;
            }
        }catch(ConnectException|NoRouteToHostException|SocketTimeoutException|UnknownHostException failure){
            // A failure of the small read-only probe can select the paired
            // relay for later requests without replaying an uncertain action.
            if("GET".equals(method)&&("/api/v1/health".equals(path)||"/api/v1/device-health".equals(path)))
                PhoneDirectMcp.privateRouteFailed(context,attemptedNetwork);
            throw failure;
        }finally{conn.disconnect();}
    }
    private static JSONObject checked(int status,JSONObject response)throws WindowsRequestFailure{
        if(status>=200&&status<300)return response;
        JSONObject detail=response.optJSONObject("detail");
        throw new WindowsRequestFailure(status,detail==null?response.optString("detail","request refused"):
            detail.optString("message",detail.optString("code","request refused")));
    }
}
