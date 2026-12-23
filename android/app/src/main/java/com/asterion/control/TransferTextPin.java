package com.asterion.control;

import java.io.InputStream;
import java.util.Arrays;
import java.util.Locale;
import org.json.JSONObject;

/** Exact source handoff from the existing verified transfer owner. A remote
 * receipt alone never authorizes reading an Android content URI. */
record TransferTextPin(String phoneId,String name,String sha256,long size,String uri){
    static TransferTextPin reviewed(JSONObject job,String expectedId){
        try{
            TransferReceiptCodec.Single state=TransferReceiptCodec.single(job,expectedId,"pc_to_phone");
            if(state==null||state.publication==null)return null;
            JSONObject receipt=state.publication;
            String id=job.getString("phone_transfer_id"),name=receipt.getString("name"),uri=receipt.getString("android_uri");
            long size=state.total;
            if(!id.matches("(?:[A-Za-z0-9_-]{24}|[a-f0-9]{32})")||size<1||size>ProjectSourceText.MAX_ARRAY_BYTES-1L||
                name.length()>160||!name.toLowerCase(Locale.ROOT).matches(".*\\.(txt|md|mdx|csv|tsv|json|jsonl|xml|yaml|yml|log|ini|toml|properties|py|java|kt|rs|js|ts|jsx|tsx|c|h|cpp|hpp|html|css|sql|gradle|sh|ps1|bat)")||
                !uri.startsWith("content://media/")||!state.digest.matches("[a-f0-9]{64}"))return null;
            return new TransferTextPin(id,name,state.digest,size,uri);
        }catch(Exception invalid){return null;}
    }
    private static boolean exactSize(JSONObject row,long expected){
        Object value=row.opt("size");return (value instanceof Integer||value instanceof Long)&&((Number)value).longValue()==expected;
    }
    boolean matchesLocal(JSONObject local){
        if(local==null||!phoneId.equals(local.opt("id"))||!"completed".equals(local.opt("phase"))||
            !Boolean.TRUE.equals(local.opt("verified"))||!sha256.equals(local.opt("sha256"))||!exactSize(local,size))return false;
        JSONObject receipt=local.optJSONObject("result");
        return receipt!=null&&Boolean.TRUE.equals(receipt.opt("ok"))&&name.equals(receipt.opt("name"))&&sha256.equals(receipt.opt("sha256"))&&
            uri.equals(receipt.opt("uri"))&&exactSize(receipt,size)&&("Downloads/Asterion Control/"+name).equals(receipt.opt("location"));
    }
    ProjectSourceText read(InputStream input)throws Exception{
        if(input==null||size<1||size>ProjectSourceText.MAX_ARRAY_BYTES-1L)throw new java.io.IOException("verified_transfer_source_extent");
        ProjectSourceText.admitWholeSource(size);
        byte[] raw=input.readNBytes(Math.toIntExact(size)+1);
        try{
            if(raw.length!=size)throw new java.io.IOException("verified_transfer_source_extent_changed");
            ProjectSourceText source=new ProjectSourceText(name,raw);
            if(!sha256.equals(source.digest))throw new SecurityException("verified_transfer_source_digest_changed");
            return source;
        }finally{Arrays.fill(raw,(byte)0);}
    }
}
