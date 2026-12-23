package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;

/** Owner-admitted, source-bound native dependency-corpus learning. Durable
 * requests hold immutable project references, not a second corpus or a
 * premade model. Fitting and selection inputs cannot overlap. */
final class ControlCorpusAcquisition {
    static final String OPERATION="cognition.language.learn";
    static final String READING_OPERATION="cognition.language.acquire_corpus_readings";
    private ControlCorpusAcquisition(){}
    static boolean retained(JSONObject request){
        return (OPERATION.equals(request.opt("operation"))||READING_OPERATION.equals(request.opt("operation")))&&Boolean.TRUE.equals(request.opt("retainedCorpus"));
    }
    static boolean resemblesCorpus(String content){
        if(content==null||content.isEmpty())return false;
        int marker=-1;
        for(int at=0;(at=content.indexOf("# text =",at))>=0;at+=8){
            if(at==0||content.charAt(at-1)=='\n'||content.charAt(at-1)=='\r'){marker=at;break;}
        }
        if(marker<0)return false;
        // Walk actual lines without producing a huge array for a full
        // treebank or excluding files with a long attribution header.
        for(int start=marker;start<content.length();){
            int end=start,tabs=0;
            while(end<content.length()&&content.charAt(end)!='\n'&&content.charAt(end)!='\r'){
                if(content.charAt(end++)=='\t')tabs++;
            }
            if(end>start&&Character.isDigit(content.charAt(start))&&tabs==9)return true;
            start=end+1;
        }
        return false;
    }
    private static String hash(String content)throws Exception{
        StringBuilder out=new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(content.getBytes(StandardCharsets.UTF_8)))
            out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static JSONObject requireProjectSource(ControlCognitiveStore store,String id,String project)throws Exception{
        JSONObject source=store.sourceSnapshot(id);
        if(source==null||!id.equals(source.opt("id"))||!"project".equals(source.opt("kind"))||
            !project.equals(source.opt("project"))||!source.optString("conversation_id","").isEmpty()||
            !source.optString("sha256","").matches("[a-f0-9]{64}")||source.optString("revision","").isBlank())
            throw new SecurityException("corpus_source_outside_owner_project");
        return source;
    }
    static JSONObject request(ControlCognitiveStore store,String project,String language,List<String> fit,List<String> selection)throws Exception{
        return request(store,project,language,fit,selection,false);
    }
    static JSONObject readingRequest(ControlCognitiveStore store,String project,List<String> fit)throws Exception{
        return request(store,project,"ja",fit,List.of(),true);
    }
    private static JSONObject request(ControlCognitiveStore store,String project,String language,List<String> fit,List<String> selection,boolean readings)throws Exception{
        if(project==null||project.isBlank()||language==null||!language.matches("[a-z]{2,3}")||fit==null||selection==null||
            (readings?fit.isEmpty()||!selection.isEmpty()||!"ja".equals(language):fit.size()<2||selection.isEmpty()))
            throw new IllegalArgumentException(readings?"Select original Japanese fit sources only":"Select at least two fit sources and one independent selection source");
        JSONArray references=new JSONArray(),dependencies=new JSONArray();Set<String> ids=new HashSet<>(),hashes=new HashSet<>();
        long bytes=0,lines=0,maxBlock=0,maxText=0;
        for(String partition:new String[]{"fit","selection"}){
            for(String id:partition.equals("fit")?fit:selection){
                if(id==null||!ids.add(id))throw new SecurityException("Corpus partitions contain the same source");
                JSONObject source=requireProjectSource(store,id,project);
                String content=source.getString("text"),digest=hash(content);
                if(!digest.equals(source.getString("sha256"))||!hashes.add(digest))
                    throw new SecurityException("Corpus partitions contain duplicate or changed original bytes");
                if(!resemblesCorpus(content))throw new IllegalArgumentException("Choose original annotated CoNLL-U text");
                long extent=content.getBytes(StandardCharsets.UTF_8).length;
                bytes=Math.addExact(bytes,extent);maxText=Math.max(maxText,extent);
                // Count original line/block extents without allocating an
                // array and duplicate String for every token in a large corpus.
                long block=0;boolean nonblank=false;
                for(int at=0;at<=content.length();at++){
                    char ch=at==content.length()?'\n':content.charAt(at);
                    if(ch=='\r'&&at+1<content.length()&&content.charAt(at+1)=='\n')continue;
                    if(ch=='\n'||ch=='\r'||ch=='\u0085'||ch=='\u2028'||ch=='\u2029'){
                        lines=Math.addExact(lines,1);
                        if(nonblank){block++;nonblank=false;}else{maxBlock=Math.max(maxBlock,block);block=0;}
                    }else if(!Character.isWhitespace(ch))nonblank=true;
                }
                maxBlock=Math.max(maxBlock,block);
                JSONObject reference=new JSONObject().put("sourceRoot",id).put("sourceRevision",source.getString("revision"))
                    .put("sourceSha256",digest).put("sourceBytes",extent).put("partition",partition)
                    .put("sourceWork","owner-retained-corpus:"+id).put("language",language);
                // The language-neutral factored representation has exact
                // source preservation verified on original German/Japanese
                // fit evidence. Pin it only for new tasks, never old cursors.
                if(!readings&&("de".equals(language)||"ja".equals(language)))
                    reference.put("constructionProfile","relational-adjacent-attachments-v2");
                references.put(reference);
                dependencies.put(id);
            }
        }
        if(readings)return new JSONObject().put("operation",READING_OPERATION).put("retainedCorpus",true).put("project",project)
            .put("corpusReferences",references).put("corpusBytes",bytes).put("sourceDependencies",dependencies)
            .put("policy",new JSONObject().put("maximumObservations",Math.max(256,lines)))
            .put("ownerCorpusPermission",true).put("automaticModelActivation",false);
        // Physical source-derived upper bounds, not a fixed number of
        // sentences or a relaxed held-out acceptance threshold.
        long nodes=Math.max(1024,Math.addExact(Math.multiplyExact(maxBlock,4),16));
        long grammarExtent=Math.max(8192,Math.multiplyExact(lines,2));
        long combinations=lines>3037000499L?Long.MAX_VALUE:Math.max(1_000_000L,lines*lines);
        JSONObject policy=new JSONObject().put("maximumObservations",Math.max(256,lines))
            .put("minimumFitWorks",2).put("minimumSelectionWorks",1).put("maximumRules",grammarExtent)
            .put("maximumLexemes",grammarExtent).put("costScale",1000).put("minimumSelectionExactFraction",1.0)
            .put("grammarLimits",new JSONObject().put("maximumNodes",nodes).put("maximumStatesPerNode",Math.max(4096,lines))
                .put("maximumCombinations",combinations).put("maximumSegments",Math.max(32,nodes))
                .put("maximumTextBytes",Math.max(65536,maxText)));
        return new JSONObject().put("operation",OPERATION).put("retainedCorpus",true).put("project",project)
            .put("corpusReferences",references).put("corpusBytes",bytes).put("sourceDependencies",dependencies)
            .put("policy",policy).put("grant",new JSONObject().put("checkpointAfterSources",true))
            .put("ownerCorpusPermission",true).put("automaticModelActivation",false);
    }
    private static void validate(JSONObject reference,JSONObject metadata,String project)throws Exception{
        if(metadata==null||!"project".equals(metadata.opt("kind"))||!project.equals(metadata.opt("project"))||
            !metadata.optString("conversation_id","").isEmpty()||!reference.getString("sourceRoot").equals(metadata.opt("id"))||
            !reference.getString("sourceRevision").equals(metadata.opt("revision"))||!reference.getString("sourceSha256").equals(metadata.opt("sha256")))
            throw new SecurityException("retained_corpus_revision_revoked");
    }
    static void validateCurrent(ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerCorpusPermission"))||
            !Boolean.FALSE.equals(request.opt("automaticModelActivation")))throw new SecurityException("Owner-admitted corpus required");
        JSONArray refs=request.getJSONArray("corpusReferences");
        java.util.ArrayList<String> requested=new java.util.ArrayList<>();for(int i=0;i<refs.length();i++)requested.add(refs.getJSONObject(i).getString("sourceRoot"));
        JSONObject metadata=store.sourceMetadataFor(requested);
        Set<String> ids=new HashSet<>(),hashes=new HashSet<>();int fit=0,selection=0;
        boolean readings=READING_OPERATION.equals(request.opt("operation"));
        for(int i=0;i<refs.length();i++){
            JSONObject row=refs.getJSONObject(i);
            String root=row.getString("sourceRoot"),digest=row.getString("sourceSha256");
            if(!ids.add(root)||!hashes.add(digest))throw new SecurityException("Duplicate corpus partition evidence");
            if("fit".equals(row.opt("partition")))fit++;else if("selection".equals(row.opt("partition")))selection++;
            else throw new SecurityException("Unknown corpus evidence partition");
            if(readings&&(!"ja".equals(row.opt("language"))||!"fit".equals(row.opt("partition"))))
                throw new SecurityException("Japanese reading acquisition permits fitting sources only");
            validate(row,metadata.optJSONObject(root),request.getString("project"));
        }
        if(readings?fit<1||selection!=0:fit<2||selection<1)throw new SecurityException("Invalid corpus evidence partitions");
    }
    static JSONArray hydrate(ControlCognitiveStore store,JSONObject request)throws Exception{
        validateCurrent(store,request);JSONArray docs=new JSONArray(),refs=request.getJSONArray("corpusReferences");long total=0;
        String project=request.getString("project");
        for(int i=0;i<refs.length();i++){
            JSONObject ref=refs.getJSONObject(i);String root=ref.getString("sourceRoot");
            JSONObject source=requireProjectSource(store,root,project);validate(ref,source,project);
            String content=source.getString("text");long extent=content.getBytes(StandardCharsets.UTF_8).length;
            if(extent!=ref.getLong("sourceBytes")||!hash(content).equals(ref.getString("sourceSha256")))
                throw new SecurityException("retained_corpus_original_bytes_changed");
            total=Math.addExact(total,extent);
            JSONObject document=new JSONObject().put("id",root).put("sourceWork",ref.getString("sourceWork"))
                .put("sourceRoots",new JSONArray().put(root)).put("sourceSha256",ref.getString("sourceSha256"))
                .put("partition",ref.getString("partition")).put("language",ref.getString("language")).put("text",content);
            if(ref.has("constructionProfile")){
                if(!"relational-adjacent-attachments-v2".equals(ref.opt("constructionProfile")))
                    throw new SecurityException("retained_corpus_construction_profile_changed");
                document.put("constructionProfile",ref.getString("constructionProfile"));
            }
            docs.put(document);
        }
        if(total!=request.getLong("corpusBytes"))throw new SecurityException("retained_corpus_extent_changed");
        return docs;
    }
}
