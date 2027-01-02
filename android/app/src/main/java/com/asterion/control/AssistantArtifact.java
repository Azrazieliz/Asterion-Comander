package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;

/** Real bounded UTF-8 artifact, never an executable action. Office/media formats
 * stay with their owning specialist engines; this is only native text export.
 */
final class AssistantArtifact {
    final String filename,mime;
    final boolean ownerEdited;
    private final byte[] bytes;
    private AssistantArtifact(String filename,String mime,byte[] bytes){this(filename,mime,bytes,false);}
    private AssistantArtifact(String filename,String mime,byte[] bytes,boolean ownerEdited){this.filename=filename;this.mime=mime;this.bytes=bytes;this.ownerEdited=ownerEdited;}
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
            case "svg":ext="svg";mime="image/svg+xml";break;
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
        byte[] bytes=content.getBytes(StandardCharsets.UTF_8);
        if(bytes.length==0||bytes.length>262144)return null;
        return new AssistantArtifact("asterion."+ext,mime,bytes);
    }
    static AssistantArtifact projectFile(String name,String source){
        String filename=new java.io.File(name.replace((char)92,'/')).getName();
        if(filename.isBlank()||filename.equals(".")||filename.equals(".."))throw new IllegalArgumentException("source_name");
        return new AssistantArtifact(filename,"text/plain",source.getBytes(StandardCharsets.UTF_8));
    }
    static AssistantArtifact nativeDocument(String filename,String mime,byte[] source){
        if(!AssistantNativeDocx.MIME.equals(mime)||filename==null||!filename.matches("[A-Za-z0-9][A-Za-z0-9._-]*\\.docx")||source==null||source.length==0)throw new IllegalArgumentException("exact native document bytes required");
        return new AssistantArtifact(filename,mime,source.clone());
    }
    static AssistantArtifact nativeOfficeDocument(String filename,String mime,byte[] source){
        String extension=switch(mime){case AssistantNativeDocx.MIME->"docx";case "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"->"xlsx";case "application/vnd.openxmlformats-officedocument.presentationml.presentation"->"pptx";case "text/markdown"->"md";case NativeReflowableBook.MIME->"epub";default->"";};
        if(extension.isEmpty()||filename==null||!filename.matches("[A-Za-z0-9][A-Za-z0-9._-]*\\."+extension)||source==null||source.length==0)throw new IllegalArgumentException("exact native office document bytes required");
        return new AssistantArtifact(filename,mime,source.clone());
    }
    static AssistantArtifact nativeVisualDocument(String filename,String content){
        if(!java.util.Set.of("visual.html","asterion.html").contains(filename)||content==null||content.isEmpty())return null;
        byte[] source=content.getBytes(StandardCharsets.UTF_8);return source.length==0?null:new AssistantArtifact(filename,"text/html",source);
    }
    static AssistantArtifact nativeSkillCapsule(String filename,String raw){
        if(filename==null||!filename.matches("native-skill-[A-Za-z0-9_:-]{1,72}\\.json")||raw==null||raw.isEmpty())throw new IllegalArgumentException("exact native skill capsule required");
        return new AssistantArtifact(filename,"application/json",raw.getBytes(StandardCharsets.UTF_8));
    }
    String editableText(){
        if(bytes.length>262144||ownerEdited)throw new IllegalArgumentException("text_artifact_editor_unavailable");
        try{return StandardCharsets.UTF_8.newDecoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
            .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(bytes)).toString();}
        catch(java.nio.charset.CharacterCodingException invalid){throw new IllegalArgumentException("text_artifact_editor_unavailable");}
    }
    AssistantArtifact editedCopy(String value){
        // Apply the original chat text-artifact staging allowance, never
        // truncate, normalize or silently replace a malformed character.
        try{
            byte[] updated;
            java.nio.ByteBuffer encoded=StandardCharsets.UTF_8.newEncoder().onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT).encode(java.nio.CharBuffer.wrap(value));
            if(encoded.remaining()>262144)throw new IllegalArgumentException("edited_artifact_size");
            updated=new byte[encoded.remaining()];encoded.get(updated);
            int dot=filename.lastIndexOf('.');
            String name=dot>0?filename.substring(0,dot)+"-edited"+filename.substring(dot):filename+"-edited";
            return new AssistantArtifact(name,mime,updated,true);
        }catch(java.nio.charset.CharacterCodingException invalid){throw new IllegalArgumentException("edited_artifact_encoding");}
    }
    String digest(){try{return java.util.HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));}catch(Exception unavailable){throw new IllegalStateException(unavailable);}}
    boolean same(AssistantArtifact other){return other!=null&&filename.equals(other.filename)&&mime.equals(other.mime)&&MessageDigest.isEqual(bytes,other.bytes);}
    byte[] data(){return bytes.clone();}
    int size(){return bytes.length;}
    boolean verified(byte[] actual){return actual!=null&&MessageDigest.isEqual(bytes,actual);}
}
