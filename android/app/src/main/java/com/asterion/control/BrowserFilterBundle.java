package com.asterion.control;

import java.io.*;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.zip.GZIPInputStream;

/**
 * EasyList + EasyPrivacy by The EasyList authors (https://easylist.to/).
 * Original filter data licensed under CC BY-SA 3.0. See the accompanying
 * assets/browser/BrowserFilterLicenses.txt for sources and release hashes.
 * Data only: no scripts or executable code are loaded from these assets.
 */
final class BrowserFilterBundle {
    interface Source { InputStream open(String asset) throws IOException; }
    static final long VERSION=202612170945L, DOMAIN_VERSION=202612240752L;
    static final String CREDIT="EasyList and EasyPrivacy by The EasyList authors (https://easylist.to/). "+
        "CC BY-SA 3.0 · https://creativecommons.org/licenses/by-sa/3.0/\n"+
        "HaGeZi Multi PRO mini (https://github.com/hagezi/dns-blocklists), GPL-3.0, data only.";
    private static final String[] ASSETS={"browser/BrowserEasyList.gzip","browser/BrowserEasyPrivacy.gzip","browser/BrowserHageziProMini.gzip"};
    private static final int[] COMPRESSED={757970,453568,917364},ORIGINAL={2157430,1530354,2949079};
    private static final String[] PACK_SHA={
        "680b40670c4e28d13ed7657c452c2df4630723460a2fce70aec60d748568a926",
        "7357567840ec092adf555276d7360be54b3438051dfe1ea6dfbe0a793dac29d7",
        "b52ae842231a88b89fee4078b36872ea30cfdf0a02afd2720165c60f9ed72078"};
    private static final String[] ORIGINAL_SHA={
        "1f67a3167c6344591c25bf15242a5011103f07f3bec8e582a7cc12807bc48489",
        "a9a67fd6bd41e39520b1d8445be10cade446987823449686265675719a99327c",
        "298aafa4930fe0af02d780a977cf49054400f8a598f93db5d8286848953a474b"};
    private BrowserFilterBundle(){}

    /** Refuse corrupt, swapped, truncated or overlong assets before parsing.
     * Allocate only the exact pinned sizes, never a header-supplied length. */
    static InputStream open(Source source,int index)throws IOException{
        if(index<0||index>=ASSETS.length)throw new IOException("Unknown filter list");
        byte[] pack;
        try(InputStream in=source.open(ASSETS[index])){
            pack=checked(in,COMPRESSED[index],PACK_SHA[index]);
        }
        try(InputStream in=new GZIPInputStream(new ByteArrayInputStream(pack),32768)){
            return new ByteArrayInputStream(checked(in,ORIGINAL[index],ORIGINAL_SHA[index]));
        }
    }
    private static byte[] checked(InputStream input,int length,String digest)throws IOException{
        if(input==null)throw new IOException("Missing filter asset");
        byte[] data=new byte[length];
        new DataInputStream(input).readFully(data);
        if(input.read()!=-1)throw new IOException("Oversized filter asset");
        if(!digest.equals(hex(sha().digest(data))))throw new IOException("Unexpected filter asset");
        return data;
    }
    static MessageDigest sha(){
        try{return MessageDigest.getInstance("SHA-256");}
        catch(NoSuchAlgorithmException impossible){throw new IllegalStateException(impossible);}
    }
    static String hex(byte[] data){
        StringBuilder text=new StringBuilder(data.length*2);
        for(byte b:data)text.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return text.toString();
    }
}
