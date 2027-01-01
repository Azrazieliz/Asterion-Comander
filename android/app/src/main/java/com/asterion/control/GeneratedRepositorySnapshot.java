package com.asterion.control;

import org.json.JSONArray;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

/** Exact source-only continuation of an already retained generated artifact.
 * This is a new owner-reviewed repository snapshot, not an original Git
 * checkout or evidence that the generated project compiles or works. */
final class GeneratedRepositorySnapshot {
    private GeneratedRepositorySnapshot(){}
    record Row(String path,String mime,String sha256,long extent,String omitted){
        boolean included(){return omitted==null;}
        String label(){return (included()?"Index: ":"Omit: ")+path+" · "+(included()?extent+" bytes · SHA-256 "+sha256:omitted);}
    }
    record Inventory(String repository,String revision,List<Row> rows,long bytes,long largest){
        long included(){return rows.stream().filter(Row::included).count();}
    }
    static String repository(String task){
        if(task==null||task.isBlank()||task.codePoints().anyMatch(Character::isISOControl))
            throw new IllegalArgumentException("Invalid generated Work identity");
        return "Control-generated-work:"+task;
    }
    static String revision(String resultDigest){
        if(resultDigest==null||!resultDigest.matches("[a-f0-9]{64}"))throw new IllegalArgumentException("Invalid generated result identity");
        return "generated-result-sha256:"+resultDigest;
    }
    static Inventory inspect(JSONArray files,String task,String resultDigest)throws Exception{return inspect(files,task,resultDigest,null);}
    static Inventory inspect(JSONArray files,String task,String resultDigest,String packagePin)throws Exception{
        if(packagePin!=null&&!packagePin.matches("[a-f0-9]{64}"))throw new IllegalArgumentException("Invalid generated candidate identity");
        List<GeneratedWorkFiles.Entry> entries=GeneratedWorkFiles.manifest(files);
        ArrayList<Row> rows=new ArrayList<>(entries.size());long bytes=0,largest=0;
        for(var file:entries){
            String omission=RepositoryFolderIntake.generatedSourceOmission(file.path(),file.textSource());
            boolean textual=file.textSource()||file.mime().startsWith("text/")||
                java.util.Set.of("application/json","application/xml","image/svg+xml").contains(file.mime());
            if(omission==null&&!textual)omission="binary asset; not a textual source";
            long extent=-1;
            if(omission==null){
                byte[] original=GeneratedWorkFiles.checkedBytes(file);
                try{extent=original.length;decode(file,original);bytes=Math.addExact(bytes,extent);largest=Math.max(largest,extent);}
                finally{java.util.Arrays.fill(original,(byte)0);}
            }
            rows.add(new Row(file.path(),file.mime(),file.sha256(),extent,omission));
        }
        return new Inventory(repository(task),revision(resultDigest)+(packagePin==null?"":"/candidate-sha256:"+packagePin),List.copyOf(rows),bytes,largest);
    }
    static Inventory inspectConversation(JSONArray files,String conversationId,String messageId,String artifactPin)throws Exception{
        if(conversationId==null||messageId==null||conversationId.isBlank()||messageId.isBlank())throw new IllegalArgumentException("Invalid generated conversation identity");
        Inventory source=inspect(files,"chat-"+conversationId+"-"+messageId,artifactPin);
        return new Inventory("Control-generated-chat:"+conversationId+":"+messageId,"generated-artifact-sha256:"+artifactPin,source.rows(),source.bytes(),source.largest());
    }
    private static String decode(GeneratedWorkFiles.Entry file,byte[] original)throws Exception{
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original)).toString();
        if(file.textSource()&&(!(file.original().opt("source") instanceof String declared)||!text.equals(declared)))
            throw new SecurityException("Generated source does not preserve exact UTF-8 text");
        return text;
    }
    static String read(GeneratedWorkFiles.Entry file,Row reviewed)throws Exception{
        if(!reviewed.included()||!reviewed.path().equals(file.path())||!reviewed.mime().equals(file.mime())||
            !reviewed.sha256().equals(file.sha256())||RepositoryFolderIntake.generatedSourceOmission(file.path(),file.textSource())!=null)
            throw new SecurityException("Generated source inventory changed");
        byte[] bytes=GeneratedWorkFiles.checkedBytes(file);
        try{
            if(bytes.length!=reviewed.extent())throw new SecurityException("Generated source extent changed");
            return decode(file,bytes);
        }finally{java.util.Arrays.fill(bytes,(byte)0);}
    }
    static List<String> modules(Inventory inventory,String importRoot)throws Exception{
        ArrayList<String> modules=new ArrayList<>();HashSet<String> seen=new HashSet<>();
        for(Row row:inventory.rows()){
            String module=row.included()?RepositoryFolderIntake.module(row.path(),importRoot):"";
            if(!module.isEmpty()&&!seen.add(module))throw new SecurityException("Duplicate Python module identity");
            modules.add(module);
        }
        if(importRoot!=null&&!importRoot.isBlank()&&seen.isEmpty())throw new IllegalArgumentException("No Python modules match the selected import root");
        return List.copyOf(modules);
    }
}
