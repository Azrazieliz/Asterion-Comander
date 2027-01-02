package com.asterion.control;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.regex.Pattern;

/** App-specific password identity. No mapping between a website origin and
 * an Android application, and no signing-history fallback after replacement. */
final class ControlAppCredentialIdentity {
    private static final Pattern PACKAGE=Pattern.compile("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}");
    private ControlAppCredentialIdentity(){}
    record Identity(String packageName,String signerSet){
        Identity{
            if(packageName==null||!PACKAGE.matcher(packageName).matches()||packageName.length()>255||
                signerSet==null||!signerSet.matches("[0-9a-f]{64}"))throw new IllegalArgumentException("Invalid signed app identity");
        }
        String key(){return "app://"+packageName+"/"+signerSet;}
    }
    static Identity parse(String value){
        if(value==null||!value.startsWith("app://"))return null;
        int split=value.indexOf('/',6);
        if(split<0)return null;
        try{
            Identity app=new Identity(value.substring(6,split),value.substring(split+1));
            return app.key().equals(value)?app:null;
        }catch(IllegalArgumentException invalid){return null;}
    }
    static String signerSet(byte[][] certificates)throws Exception{
        if(certificates==null||certificates.length==0)throw new SecurityException("No verified current app signer");
        List<String> hashes=new ArrayList<>();
        for(byte[] certificate:certificates){
            if(certificate==null||certificate.length==0)throw new SecurityException("Invalid app signer");
            String hash=hex(MessageDigest.getInstance("SHA-256").digest(certificate));
            if(hashes.contains(hash))throw new SecurityException("Ambiguous signer set");
            hashes.add(hash);
        }
        Collections.sort(hashes);
        MessageDigest combined=MessageDigest.getInstance("SHA-256");
        combined.update("Asterion Control app credential signer-set v1\n".getBytes(StandardCharsets.US_ASCII));
        for(String hash:hashes)combined.update((hash+"\n").getBytes(StandardCharsets.US_ASCII));
        return hex(combined.digest());
    }
    private static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    static Identity installed(Context context,String pkg)throws Exception{
        if(pkg==null||pkg.equals(context.getPackageName())||!PACKAGE.matcher(pkg).matches())
            throw new SecurityException("Select a different installed app");
        PackageInfo info=context.getPackageManager().getPackageInfo(pkg,PackageManager.GET_SIGNING_CERTIFICATES);
        if(info==null||!pkg.equals(info.packageName)||info.signingInfo==null)
            throw new SecurityException("Current app signing identity unavailable");
        Signature[] signatures=info.signingInfo.getApkContentsSigners();
        if(signatures==null||signatures.length==0)throw new SecurityException("Current app signing identity unavailable");
        byte[][] certs=new byte[signatures.length][];
        for(int i=0;i<signatures.length;i++)certs[i]=signatures[i].toByteArray();
        return new Identity(pkg,signerSet(certs));
    }
    static boolean current(Context context,Identity reviewed){
        if(reviewed==null)return false;
        try{return reviewed.equals(installed(context,reviewed.packageName()));}
        catch(Exception unavailable){return false;}
    }
    static String label(String key){
        Identity app=parse(key);
        return app==null?key:app.packageName()+" (signed Android app)";
    }
}
