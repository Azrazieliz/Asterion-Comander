package com.asterion.control;

import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HexFormat;
import org.json.JSONObject;

public final class TransferTextPinTest{
    private static void check(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    public static void main(String[] args)throws Exception{
        byte[] raw="Original evidence: café\n".getBytes(StandardCharsets.UTF_8);
        String digest=HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(raw));
        String id="a".repeat(32),phone="b".repeat(32),name="evidence (1).txt",uri="content://media/external/downloads/42";
        JSONObject remoteResult=new JSONObject().put("name",name).put("size",raw.length).put("sha256",digest)
            .put("verified",true).put("android_uri",uri).put("location","Downloads/Asterion Control/"+name);
        JSONObject remote=new JSONObject().put("id",id).put("phone_transfer_id",phone).put("state","completed")
            .put("direction","pc_to_phone").put("worker_active",false).put("size",raw.length).put("bytes_sent",raw.length)
            .put("sha256",digest).put("result",remoteResult);
        TransferTextPin pin=TransferTextPin.reviewed(remote,id);
        check(pin!=null,"Completed exact forward transfer was not admitted as a review candidate");
        JSONObject localResult=new JSONObject().put("ok",true).put("name",name).put("size",raw.length).put("sha256",digest)
            .put("uri",uri).put("location","Downloads/Asterion Control/"+name);
        JSONObject local=new JSONObject().put("id",phone).put("phase","completed").put("verified",true).put("size",raw.length)
            .put("sha256",digest).put("result",localResult);
        check(pin.matchesLocal(local),"Matching local owner publication did not validate");
        check(!pin.matchesLocal(new JSONObject(local.toString()).put("phase","publishing")),"Pending local publication admitted a source");
        JSONObject changedLocal=new JSONObject(local.toString());changedLocal.getJSONObject("result").put("uri","content://media/external/downloads/43");
        check(!pin.matchesLocal(changedLocal),"Unrelated Android publication URI admitted a source");
        ProjectSourceText source=pin.read(new ByteArrayInputStream(raw));
        check(source.digest.equals(digest)&&source.text.equals(new String(raw,StandardCharsets.UTF_8))&&source.name.equals(name),"Exact text did not reach the existing project source parser");
        byte[] changed=raw.clone();changed[0]='X';
        boolean refused=false;try{pin.read(new ByteArrayInputStream(changed));}catch(SecurityException expected){refused=true;}
        check(refused,"Same-size changed transferred bytes were admitted");
        refused=false;try{pin.read(new ByteArrayInputStream(java.util.Arrays.copyOf(raw,raw.length-1)));}catch(java.io.IOException expected){refused=true;}
        check(refused,"Truncated transferred bytes were admitted");
        JSONObject unrelated=new JSONObject(remote.toString()).put("direction","phone_to_pc");
        check(TransferTextPin.reviewed(unrelated,id)==null,"A reverse transfer was admitted as an Android source");
        System.out.println("verified_transfer_text_source_passed");
    }
}
