package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;

/** Real bounded UTF-8 artifact, never an executable action. Office/media formats
 * stay with their owning specialist engines; this is only native text export.
 */
final class AssistantArtifact {
    static final int MAX_TEXT_BYTES=256*1024;
    final String filename,mime,sha256,parentSha256;
    private final byte[] bytes;
    private AssistantArtifact(String filename,String mime,byte[] bytes,String parent){
        this.filename=filename;this.mime=mime;this.bytes=bytes;sha256=digest(bytes);parentSha256=parent;
    }
    static String digest(byte[] raw){
        try{
            byte[] hash=MessageDigest.getInstance("SHA-256").digest(raw);
            StringBuilder result=new StringBuilder(64);
            for(byte b:hash)result.append(String.format(Locale.ROOT,"%02x",b&255));
            return result.toString();
        }catch(java.security.NoSuchAlgorithmException impossible){throw new IllegalStateException(impossible);}
    }
    /** Exact edited bytes from the native CSV codec, not a reconstruction of
     * an on-screen table. Parent identifies content, not a signer or grant. */
    static AssistantArtifact editedCsv(AssistantArtifact parent,byte[] result,String expected){
        if(parent==null||!"text/csv".equals(parent.mime)||result==null||result.length==0||
            result.length>1024*1024||!digest(result).equals(expected))
            throw new IllegalArgumentException("Invalid edited CSV revision");
        return new AssistantArtifact("asterion-edited.csv","text/csv",result.clone(),parent.sha256);
    }
    static byte[] exactUtf8(String value){
        if(value==null||value.indexOf(0)>=0||!StandardCharsets.UTF_8.newEncoder().canEncode(value))
            throw new IllegalArgumentException("Invalid UTF-8 text");
        byte[] raw=value.getBytes(StandardCharsets.UTF_8);
        if(raw.length==0||raw.length>MAX_TEXT_BYTES)throw new IllegalArgumentException("Text artifact byte extent");
        return raw;
    }
    boolean editableText(){
        return java.util.Set.of("text/plain","text/markdown","text/html","text/css","application/json","application/xml",
            "text/tab-separated-values").contains(mime);
    }
    String inertText(){
        if(!editableText())throw new IllegalArgumentException("Not a text artifact");
        String text=new String(bytes,StandardCharsets.UTF_8);
        if(!verified(exactUtf8(text)))throw new SecurityException("Invalid original text bytes");
        return text;
    }
    static AssistantArtifact editedText(AssistantArtifact parent,byte[] result,String expected,String ownerText){
        if(parent==null||!parent.editableText()||result==null||!digest(result).equals(expected)||
            !MessageDigest.isEqual(result,exactUtf8(ownerText)))
            throw new SecurityException("Edited text differs from the exact owner revision");
        int dot=parent.filename.lastIndexOf('.');
        if(dot<=0)throw new IllegalArgumentException("Artifact filename");
        return new AssistantArtifact(parent.filename.substring(0,dot)+"-edited"+parent.filename.substring(dot),
            parent.mime,result.clone(),parent.sha256);
    }
    static AssistantArtifact create(String language,String content){
        String ext,mime;
        switch(language.toLowerCase(Locale.ROOT)){
            case "":case "text":case "txt":ext="txt";mime="text/plain";break;
            case "markdown":case "md":ext="md";mime="text/markdown";break;
            case "json":ext="json";mime="application/json";break;
            case "csv":ext="csv";mime="text/csv";break;
            case "tsv":ext="tsv";mime="text/tab-separated-values";break;
            case "xml":ext="xml";mime="application/xml";break;
            case "yaml":case "yml":ext="yaml";mime="text/plain";break;
            case "html":ext="html";mime="text/html";break;
            case "css":ext="css";mime="text/css";break;
            case "js":case "javascript":ext="js";mime="text/plain";break;
            case "ts":case "typescript":ext="ts";mime="text/plain";break;
            case "py":case "python":ext="py";mime="text/plain";break;
            case "java":ext="java";mime="text/plain";break;
            case "cpp":case "c++":ext="cpp";mime="text/plain";break;
            case "c":ext="c";mime="text/plain";break;
            case "kotlin":case "kt":ext="kt";mime="text/plain";break;
            case "sql":ext="sql";mime="text/plain";break;
            default:return null;
        }
        if(!StandardCharsets.UTF_8.newEncoder().canEncode(content))return null;
        byte[] bytes=content.getBytes(StandardCharsets.UTF_8);
        if(bytes.length==0||bytes.length>262144)return null;
        return new AssistantArtifact("asterion."+ext,mime,bytes,"");
    }
    byte[] data(){return bytes.clone();}
    int size(){return bytes.length;}
    boolean verified(byte[] actual){return actual!=null&&MessageDigest.isEqual(bytes,actual);}
}
