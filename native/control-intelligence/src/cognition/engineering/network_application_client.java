package @PACKAGE@;

import java.net.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import org.json.*;

/** Explicit endpoint, pinned computational identity, durable job protocol. */
public final class NativeServiceClient {
    private static final int LIMIT=2*1024*1024;
    private final URI endpoint;
    private final String programDigest;
    public static final class Rejected extends IOException {
        public final int status;
        Rejected(int status,String detail){super("HTTP "+status+": "+detail);this.status=status;}
    }
    public NativeServiceClient(String address,String digest)throws Exception{
        endpoint=new URI(address.trim());String host=endpoint.getHost(),scheme=endpoint.getScheme();
        if(host==null||endpoint.getRawUserInfo()!=null||endpoint.getRawQuery()!=null||endpoint.getRawFragment()!=null||
            (endpoint.getRawPath()!=null&&!endpoint.getRawPath().isEmpty()&&!endpoint.getRawPath().equals("/")))
            throw new IllegalArgumentException("Enter a server origin without credentials or path.");
        boolean local=host.equalsIgnoreCase("localhost")||host.equals("127.0.0.1")||host.equals("10.0.2.2")||host.equals("[::1]");
        if(!"https".equalsIgnoreCase(scheme)&&!("http".equalsIgnoreCase(scheme)&&local))
            throw new IllegalArgumentException("Cleartext allowed only for explicit loopback development endpoints.");
        if(!digest.matches("[a-f0-9]{64}"))throw new IllegalArgumentException("Invalid program identity");
        programDigest=digest;
    }
    private JSONObject request(String method,String path,JSONObject body)throws Exception{
        URI target=new URI(endpoint.getScheme(),null,endpoint.getHost(),endpoint.getPort(),path,null,null);
        HttpURLConnection conn=(HttpURLConnection)target.toURL().openConnection();
        conn.setConnectTimeout(5000);conn.setReadTimeout(10000);conn.setInstanceFollowRedirects(false);
        conn.setRequestMethod(method);conn.setRequestProperty("Accept","application/json");
        try{
            if(body!=null){byte[] data=body.toString().getBytes(StandardCharsets.UTF_8);if(data.length>LIMIT)throw new IOException("Input too large");
                conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");conn.setFixedLengthStreamingMode(data.length);
                try(OutputStream out=conn.getOutputStream()){out.write(data);}}
            int code=conn.getResponseCode();InputStream stream=code>=200&&code<300?conn.getInputStream():conn.getErrorStream();
            if(stream==null)throw new Rejected(code,"No response body");
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            try(InputStream in=stream){byte[] buffer=new byte[8192];int n;while((n=in.read(buffer))!=-1){if(bytes.size()+n>LIMIT)throw new IOException("Response too large");bytes.write(buffer,0,n);}}
            JSONObject value=new JSONObject(new String(bytes.toByteArray(),StandardCharsets.UTF_8));
            if(code<200||code>=300)throw new Rejected(code,value.optString("error","Request rejected"));
            if(!programDigest.equals(value.optString("programDigest")))throw new IOException("Server program identity does not match app.");
            return value;
        }finally{conn.disconnect();}
    }
    public JSONObject connect()throws Exception{
        JSONObject health=request("GET","/health",null);
        if(!"ready".equals(health.optString("status")))throw new IOException("Server is not ready");
        return request("GET","/schema",null);
    }
    private static void identity(String id){if(id==null||!id.matches("[A-Za-z0-9_-]{8,100}"))throw new IllegalArgumentException("Invalid job identity");}
    public JSONObject submit(String id,JSONObject input)throws Exception{
        identity(id);JSONObject result=request("POST","/jobs",new JSONObject().put("requestId",id).put("input",input));
        if(!id.equals(result.optString("requestId")))throw new IOException("Mismatched job receipt");
        return result;
    }
    public JSONObject status(String id)throws Exception{
        identity(id);JSONObject result=request("GET","/jobs/"+id,null);
        if(!id.equals(result.optString("requestId")))throw new IOException("Mismatched job receipt");
        return result;
    }
}
