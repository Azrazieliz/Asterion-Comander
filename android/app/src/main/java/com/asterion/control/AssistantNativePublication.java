package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;

/** A verified native publication source is exported only through the user's
 * document picker, never interpreted as an Android execution request. */
final class AssistantNativePublication {
    private static String hash(String s)throws Exception{return java.util.HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8)));}
    private static boolean yes(JSONObject o,String k){return Boolean.TRUE.equals(o.opt(k));}
    private static boolean no(JSONObject o,String k){return Boolean.FALSE.equals(o.opt(k));}
    static JSONObject fromResult(JSONObject envelope,String exactQuestion){
        if(envelope==null)return null;
        try{
            JSONObject r="asterion.control.interaction-result/1".equals(envelope.opt("schema"))?envelope:envelope.optJSONObject("result");
            if(r==null||!"answered".equals(r.opt("state")))return null;JSONObject answers=r.optJSONObject("answers");if(answers==null)return null;
            JSONObject v=answers.optJSONObject("nativePublication"),safe=restore(v);if(safe==null)return null;
            if(exactQuestion!=null&&!exactQuestion.isBlank()&&!safe.optString("originalObjectiveSha256").equals(hash(exactQuestion))&&!safe.optString("originalObjectiveSha256").equals(hash(exactQuestion.strip())))return null;
            if(!answers.optString("reportDigest").equals(safe.optString("reportDigest")))return null;
            JSONArray traces=v.getJSONArray("sourceTrace"),blocks=v.getJSONArray("copyBlocks"),sections=answers.getJSONArray("sections");int expected=0;
            for(int i=0;i<sections.length();i++){JSONObject section=sections.getJSONObject(i);expected+=1+section.getJSONArray("paragraphs").length;}
            if(traces.length()!=expected||blocks.length()!=expected)return null;
            byte[] copy=v.getString("sourceCopy").getBytes(StandardCharsets.UTF_8);int offset=0;
            for(int i=0;i<traces.length();i++){
                JSONObject row=traces.getJSONObject(i),block=blocks.getJSONObject(i);String pointer=row.getString("pointer");if(!pointer.equals(block.getString("answerPointer"))||!pointer.matches("/answers/sections/[0-9]+/(title|paragraphs/[0-9]+)"))return null;
                String[] parts=pointer.split("/");JSONObject section=sections.getJSONObject(Integer.parseInt(parts[3]));String exact=parts[4].equals("title")?section.getString("title"):section.getJSONArray("paragraphs").getString(Integer.parseInt(parts[5]));if(!exact.equals(row.getString("originalValue")))return null;
                JSONArray span=block.getJSONArray("copyByteSpan");int start=span.getInt(0),end=span.getInt(1);if(start<0||end<=start||end>copy.length||start!=offset)return null;
                String text=new String(copy,start,end-start,StandardCharsets.UTF_8);if(!text.equals(block.getString("copyText"))||!text.equals((parts[4].equals("title")?"## ":"")+exact.strip().replaceAll("(?U)\\s+"," ")))return null;
                offset=end+(i+1<traces.length()?1:0);if(i+1<traces.length()&&(end>=copy.length||copy[end]!='\n'))return null;
            }
            if(offset!=copy.length)return null;return safe;
        }catch(Exception e){return null;}
    }
    static JSONObject restore(JSONObject v){
        if(v==null)return null;
        try{
            if(!"asterion.control.native-conversation-publication/1".equals(v.opt("schema"))||!yes(v,"actualSourceTraceVerified")||!yes(v,"allNativeSectionsPreserved")||!yes(v,"sourceAnswerPreserved")||!no(v,"originalObjectiveFulfillmentEstablished")||!no(v,"externalEffectsAuthorized")||!no(v,"publicationAuthorized"))return null;
            String root=v.getString("sourceRoot"),question=v.getString("originalObjectiveSha256"),report=v.getString("reportDigest");if(!root.matches("(utterance|transient):[0-9a-f]{64}")||!question.matches("[0-9a-f]{64}")||!report.matches("[0-9a-f]{64}"))return null;
            JSONObject candidate=v.getJSONObject("candidate");if(!"asterion.control.local-visual-document/1".equals(candidate.opt("schema"))||!"editorial-publication".equals(candidate.opt("sourceKind"))||!yes(candidate,"actualDocumentSourceCreated")||!no(candidate,"actualVisualRenderedInThisRequest")||!no(candidate,"externalEffectsAuthorized")||!no(candidate,"publicationAuthorized")||!root.equals(candidate.optString("sourceRoot")))return null;
            JSONArray files=candidate.getJSONArray("generatedFiles");if(files.length()!=1)return null;JSONObject file=files.getJSONObject(0);String source=file.getString("source");if(!"visual.html".equals(file.opt("path"))||!"text/html".equals(file.opt("mime"))||source.getBytes(StandardCharsets.UTF_8).length>262144||!hash(source).equals(file.getString("sha256")))return null;
            // Retain only the validated artifact and its source pin; original
            // answer evidence remains in the native answer and HTML manifest.
            return new JSONObject().put("schema",v.getString("schema")).put("sourceRoot",root).put("originalObjectiveSha256",question).put("reportDigest",report).put("candidate",candidate).put("actualSourceTraceVerified",true).put("allNativeSectionsPreserved",true).put("sourceAnswerPreserved",true).put("originalObjectiveFulfillmentEstablished",false).put("externalEffectsAuthorized",false).put("publicationAuthorized",false);
        }catch(Exception e){return null;}
    }
    static AssistantArtifact artifact(JSONObject v){JSONObject safe=restore(v);if(safe==null)return null;try{return AssistantArtifact.create("html",safe.getJSONObject("candidate").getJSONArray("generatedFiles").getJSONObject(0).getString("source"));}catch(Exception e){return null;}}
}
