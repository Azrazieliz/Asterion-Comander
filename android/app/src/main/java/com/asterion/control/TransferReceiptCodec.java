package com.asterion.control;

import java.io.InputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.charset.CodingErrorAction;
import java.util.HashSet;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact bounded receipt decoder used by the Android transfer workspace. */
final class TransferReceiptCodec {
    static final int MAX_RESPONSE=256*1024;
    private static final long MAX_EXACT=(1L<<53)-1;
    private static final java.util.Set<String> CHILD_STATES=java.util.Set.of(
        "pending","dispatching","queued","hashing","starting","transferring","verifying",
        "publishing","cancelling","completed","cancelled","failed","outcome_unknown","not_submitted");
    static JSONObject read(InputStream input)throws Exception{
        if(input==null)return new JSONObject();
        byte[] raw;
        try(InputStream stream=input){raw=stream.readNBytes(MAX_RESPONSE+1);}
        if(raw.length>MAX_RESPONSE)throw new IOException("Transfer receipt exceeds bounded response size");
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
        return new JSONObject(text);
    }
    private static long integer(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof Integer||value instanceof Long))
            throw new IllegalStateException("Expected exact integer: "+field);
        long number=((Number)value).longValue();
        if(number<0||number>MAX_EXACT)throw new IllegalStateException("Invalid receipt extent");
        return number;
    }
    private static String text(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof String))throw new IllegalStateException("Expected text: "+field);
        return (String)value;
    }
    private static boolean bool(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof Boolean))throw new IllegalStateException("Expected boolean: "+field);
        return (Boolean)value;
    }
    private static boolean safeName(String name){
        if(name.isEmpty()||name.length()>180||name.startsWith(".")||
           name.indexOf('/')>=0||name.indexOf('\\')>=0||name.indexOf(':')>=0)return false;
        for(int i=0;i<name.length();i++)if(name.charAt(i)<32||name.charAt(i)==127)return false;
        return true;
    }
    static String summarizeBatch(JSONObject job)throws Exception{
        if(!"batch".equals(text(job,"kind"))||!text(job,"id").matches("[a-f0-9]{32}"))
            throw new IllegalStateException("Expected batch receipt");
        bool(job,"worker_active");
        JSONArray files=job.getJSONArray("children");
        String direction=text(job,"direction"),state=text(job,"state");
        if(files.length()<1||files.length()>64||integer(job,"files_total")!=files.length()||
           !("pc_to_phone".equals(direction)||"phone_to_pc".equals(direction))||
           !java.util.Set.of("queued","transferring","completed","failed","cancelled","outcome_unknown").contains(state))
            throw new IllegalStateException("Invalid batch manifest");
        HashSet<String> ids=new HashSet<>();
        long total=0,sent=0;int verified=0;
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);
            String id=text(row,"id"),phase=text(row,"state"),name=text(row,"name");
            long size=integer(row,"size"),bytes=integer(row,"bytes_sent");
            if(!id.matches("[a-f0-9]{32}")||!ids.add(id)||bytes>size||
               !safeName(name)||!CHILD_STATES.contains(phase))
                throw new IllegalStateException("Invalid individual file progress");
            total=Math.addExact(total,size);sent=Math.addExact(sent,bytes);
            if(bool(row,"verified")){
                JSONObject result=row.getJSONObject("result");
                String digest=text(row,"sha256"),actualName=text(result,"name");
                boolean valid="completed".equals(phase)&&bytes==size&&bool(result,"verified")&&
                    integer(result,"size")==size&&digest.matches("[a-f0-9]{64}")&&digest.equals(text(result,"sha256"))&&safeName(actualName);
                if("phone_to_pc".equals(direction))valid&=direction.equals(text(result,"direction"))&&name.equals(actualName);
                else valid&=text(result,"android_uri").startsWith("content://")&&
                    text(result,"location").equals("Downloads/Asterion Control/"+actualName);
                if(!valid)throw new IllegalStateException("Individual completion unverified");
                verified++;
            }else if("completed".equals(phase))throw new IllegalStateException("Missing file verification");
        }
        if(total!=integer(job,"size")||sent!=integer(job,"bytes_sent")||verified!=integer(job,"files_verified")||
           ("completed".equals(state)!=(verified==files.length())))
            throw new IllegalStateException("Inconsistent batch totals");
        return verified+" / "+files.length()+" files verified · "+sent+" / "+total+" bytes";
    }
}
