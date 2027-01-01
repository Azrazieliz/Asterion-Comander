package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Tests actual lossless imported artifact carrier; native validation and
 * encrypted store admission require the integrated runtime. */
public final class ControlImportedPortableSkillTest {
    public static void main(String[] args)throws Exception{
        String raw="{\"number\":2.0,\"negativeZero\":-0.0,\"name\":\"é λ\"}\n";
        byte[] bytes=raw.getBytes(StandardCharsets.UTF_8);String decoded=ControlImportedPortableSkill.decodeExact(bytes);
        if(!raw.equals(decoded)||!Arrays.equals(bytes,decoded.getBytes(StandardCharsets.UTF_8)))throw new AssertionError("Native capsule byte carrier changed");
        try{ControlImportedPortableSkill.decodeExact(new byte[]{(byte)0xc3,0x28});throw new AssertionError("Malformed UTF-8 was accepted");}catch(java.nio.charset.CharacterCodingException expected){}
        try{ControlImportedPortableSkill.decodeExact(new byte[0]);throw new AssertionError("Empty capsule accepted");}catch(IllegalArgumentException expected){}
        System.out.println("Private imported native capsule exact UTF-8 carrier passed");
    }
}
