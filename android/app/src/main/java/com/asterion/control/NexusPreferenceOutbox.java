package com.asterion.control;

import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Base64;
import javax.crypto.Cipher;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/** Retain only one exact, already reviewed answer until receipt settlement.
 * Private preference payloads are never stored as clear-text journal data. */
final class NexusPreferenceOutbox {
    private static final String ALIAS="asterion.nexus.reviewed-preference-outbox.v1",PREFIX="sealed-v1:";
    private NexusPreferenceOutbox(){}
    static boolean sealed(String value){return value!=null&&value.startsWith(PREFIX);}
    private static byte[] domain(String id){return (ALIAS+"\n"+id).getBytes(StandardCharsets.UTF_8);}
    static String seal(String id,JSONObject answer)throws Exception{return seal(NexusPreferenceOutboxKey.key(true),id,answer);}
    static JSONObject open(String id,String sealed)throws Exception{return open(NexusPreferenceOutboxKey.key(false),id,sealed);}
    static String seal(SecretKey key,String id,JSONObject answer)throws Exception{
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);cipher.updateAAD(domain(id));
        byte[] iv=cipher.getIV(),body=cipher.doFinal(answer.toString().getBytes(StandardCharsets.UTF_8)),bytes=new byte[iv.length+body.length];
        NexusLibraryProtocol.require(iv.length==12,"Unexpected preference seal nonce extent");
        System.arraycopy(iv,0,bytes,0,iv.length);System.arraycopy(body,0,bytes,iv.length,body.length);
        return PREFIX+Base64.getEncoder().encodeToString(bytes);
    }
    static JSONObject open(SecretKey key,String id,String sealed)throws Exception{
        NexusLibraryProtocol.require(sealed(sealed),"Invalid exact approved answer seal");
        byte[] bytes=Base64.getDecoder().decode(sealed.substring(PREFIX.length()));
        NexusLibraryProtocol.require(bytes.length>=28,"Invalid approved answer ciphertext");
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,bytes,0,12));cipher.updateAAD(domain(id));
        return new JSONObject(new String(cipher.doFinal(bytes,12,bytes.length-12),StandardCharsets.UTF_8));
    }
}
