package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Host artifact carrier regression: do not normalize the native JSON. */
public final class ControlPrivateSkillExportTest {
    public static void main(String[] args)throws Exception{
        String original="{\"body\":{\"number\":7.0,\"negativeZero\":-0.0,\"text\":\"é\"},\"digest\":\"source\"}";
        byte[] expected=original.getBytes(StandardCharsets.UTF_8);String pin=NexusLibraryProtocol.hash(expected);
        if(!Arrays.equals(expected,ControlPrivateLabSkill.portableBytes(original,pin)))throw new AssertionError("Exact capsule bytes changed");
        try{ControlPrivateLabSkill.portableBytes(original.replace("7.0","7"),pin);throw new AssertionError("Normalized numeric token accepted");}catch(SecurityException expectedRejection){}
        try{ControlPrivateLabSkill.portableBytes(original,"0".repeat(64));throw new AssertionError("Changed identity accepted");}catch(SecurityException expectedRejection){}
        if(!ControlPrivateLabSkill.portableLocalDestination("content","com.android.externalstorage.documents")||!ControlPrivateLabSkill.portableLocalDestination("content","com.android.providers.downloads.documents")||ControlPrivateLabSkill.portableLocalDestination("content","cloud.example.documents")||ControlPrivateLabSkill.portableLocalDestination("file","com.android.externalstorage.documents"))throw new AssertionError("Local-only provider binding changed");
        if(NexusVerifiedStream.verify(new java.io.ByteArrayInputStream(expected),expected.length,pin,()->{})!=expected.length)throw new AssertionError("Exact readback extent changed");
        byte[] damaged=expected.clone();damaged[damaged.length-2]=(byte)'x';try{NexusVerifiedStream.verify(new java.io.ByteArrayInputStream(damaged),damaged.length,pin,()->{});throw new AssertionError("Damaged readback accepted");}catch(SecurityException expectedRejection){}
        System.out.println("Exact portable native skill byte carrier, local destination and readback passed");
    }
}
