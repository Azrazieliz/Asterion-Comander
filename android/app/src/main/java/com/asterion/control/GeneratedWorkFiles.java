package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.HexFormat;
import java.util.List;
import java.util.Locale;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source/product manifest shared by whole-package export and native
 * file inspection. A manifest is a candidate, not an installed application. */
final class GeneratedWorkFiles {
    private GeneratedWorkFiles(){}
    record Entry(String path,String sha256,String mime,JSONObject original) {
        String filename(){return path.substring(path.lastIndexOf('/')+1);}
        boolean textSource(){return original.opt("source") instanceof String;}
        String label(){return path+" · "+mime+" · "+sha256.substring(0,12);}
    }
    static List<Entry> manifest(JSONArray files)throws Exception{
        if(files==null||files.length()==0)throw new SecurityException("Generated source unavailable");
        HashSet<String> seen=new HashSet<>();ArrayList<Entry> entries=new ArrayList<>(files.length());
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);
            String path=row.getString("path"),sha=row.getString("sha256");
            if(path.startsWith("/")||path.contains("\\")||!seen.add(path)||!sha.matches("[a-f0-9]{64}"))
                throw new SecurityException("Noncanonical generated source identity");
            for(String part:path.split("/",-1))if(part.isEmpty()||part.equals(".")||part.equals("..")||!part.matches("[A-Za-z0-9_.-]+"))
                throw new SecurityException("Noncanonical generated source path");
            if(!(row.opt("source") instanceof String)&&row.optJSONArray("bytes")==null)
                throw new SecurityException("Generated artifact bytes unavailable");
            entries.add(new Entry(path,sha,mime(path,row),row));
        }
        return List.copyOf(entries);
    }
    static byte[] checkedBytes(Entry file)throws Exception{
        byte[] bytes;
        if(file.original().opt("source") instanceof String text)bytes=text.getBytes(StandardCharsets.UTF_8);
        else{
            JSONArray binary=file.original().getJSONArray("bytes");
            // Preserve the existing generated binary export admission.
            if(binary.length()>4*1024*1024)throw new SecurityException("Generated artifact too large");
            bytes=new byte[binary.length()];
            for(int i=0;i<binary.length();i++){
                Object raw=binary.get(i);
                if(!(raw instanceof Integer||raw instanceof Long)||((Number)raw).longValue()<0||((Number)raw).longValue()>255)
                    throw new SecurityException("Invalid generated document byte");
                bytes[i]=(byte)((Number)raw).intValue();
            }
        }
        String digest=HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));
        if(!digest.equals(file.sha256()))throw new SecurityException("Generated source bytes changed");
        return bytes;
    }
    static String previewText(Entry file,byte[] bytes){
        String mime=file.mime();
        if(!file.textSource()&&!mime.startsWith("text/")&&!"application/json".equals(mime)&&!"application/xml".equals(mime))return null;
        try{return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();}
        catch(java.nio.charset.CharacterCodingException invalid){return null;}
    }
    static int pageEnd(String text,int start,int width){
        if(start<0||start>text.length()||width<2)throw new IllegalArgumentException("Invalid text page");
        int end=(int)Math.min((long)text.length(),(long)start+width);
        if(end<text.length()&&end>start&&Character.isSurrogatePair(text.charAt(end-1),text.charAt(end)))end--;
        return end;
    }
    private static String mime(String path,JSONObject row){
        String declared=row.optString("mime","");
        if(declared.matches("[A-Za-z0-9.+_-]+/[A-Za-z0-9.+_-]+"))return declared.toLowerCase(Locale.ROOT);
        String lower=path.toLowerCase(Locale.ROOT);
        if(lower.endsWith(".html")||lower.endsWith(".htm"))return "text/html";
        if(lower.endsWith(".css"))return "text/css";
        if(lower.endsWith(".gif"))return "image/gif";
        if(lower.endsWith(".svg"))return "image/svg+xml";
        if(lower.endsWith(".png"))return "image/png";
        if(lower.endsWith(".jpg")||lower.endsWith(".jpeg"))return "image/jpeg";
        if(lower.endsWith(".webp"))return "image/webp";
        if(lower.endsWith(".pdf"))return "application/pdf";
        if(lower.endsWith(".docx"))return "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
        if(lower.endsWith(".xlsx"))return "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
        if(lower.endsWith(".pptx"))return "application/vnd.openxmlformats-officedocument.presentationml.presentation";
        if(lower.endsWith(".json"))return "application/json";
        if(lower.endsWith(".xml"))return "application/xml";
        if(lower.endsWith(".csv"))return "text/csv";
        return row.opt("source") instanceof String?"text/plain":"application/octet-stream";
    }
}
