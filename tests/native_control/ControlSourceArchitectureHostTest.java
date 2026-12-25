package com.asterion.control;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import javax.crypto.spec.SecretKeySpec;
import org.json.*;

/** One process per phase; durable state is exclusively the actual encrypted store. */
public final class ControlSourceArchitectureHostTest {
    static final String P="ControlArchitectureProof";
    static void must(boolean v,String m){if(!v)throw new AssertionError(m);}
    static JSONObject load(Path p)throws Exception{return new JSONObject(Files.readString(p));}
    static JSONObject copy(JSONObject o)throws Exception{return new JSONObject(o.toString());}
    static JSONObject run(String kernel,JSONObject q)throws Exception {
        Process p=new ProcessBuilder(kernel,"--host-continuation").redirectError(ProcessBuilder.Redirect.INHERIT).start();
        try(var w=new OutputStreamWriter(p.getOutputStream(),StandardCharsets.UTF_8);var r=new BufferedReader(new InputStreamReader(p.getInputStream(),StandardCharsets.UTF_8))){
            w.write(q.toString());w.write("\n");w.flush();String line=r.readLine();must(line!=null,"kernel returned no result");JSONObject v=new JSONObject(line);must(v.optBoolean("ok"),v.optString("error"));return v.getJSONObject("result");
        }finally{p.getOutputStream().close();p.waitFor();}
    }
    static String hash(String s)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(s.getBytes(StandardCharsets.UTF_8)));}
    static JSONObject prepareSources(ControlCognitiveStore store,JSONObject phase,String project)throws Exception{
        JSONObject req=copy(phase).put("project",project),snapshot=req.getJSONObject("snapshot");String rev=snapshot.getString("revision");
        JSONArray fs=snapshot.getJSONArray("files"),pins=new JSONArray();for(int i=0;i<fs.length();i++){JSONObject f=fs.getJSONObject(i);String s=f.getString("source"),sha=hash(s),id="arch-reviewed:"+hash(project+"\n"+snapshot.getString("repositoryId")+"\n"+rev+"\n"+f.getString("path")+"\n"+sha);
            store.apply("source.put",new JSONObject().put("id",id).put("kind","project").put("project",project).put("revision",rev).put("text",s).put("sha256",sha),"project:"+project);
            pins.put(new JSONObject().put("id",id).put("revision",rev).put("sha256",sha));}
        return req.put("architectureSourcePins",pins);
    }
    static void rejects(ControlCognitiveStore store,JSONObject req,ControlSourceCompetence.WorkReceipt tasks,String name)throws Exception{
        boolean failed=false;try{ControlSourceCompetence.prepare(store,req,tasks,name,new JSONObject());}catch(SecurityException ex){failed=true;}must(failed,name+" not rejected");
    }
    public static void main(String[] args)throws Exception{
        String phase=args[0],kernel=args[1];Path folder=Path.of(args[2]);JSONObject f=load(folder.resolve("fixture.json"));
        var store=new ControlCognitiveStore(folder.resolve("store").toFile(),new SecretKeySpec(new byte[32],"AES"));
        ControlSourceCompetence.WorkReceipt tasks=id->copy(f.getJSONObject("tasks").getJSONObject(id));
        if(phase.startsWith("acquire")||phase.equals("solve")){
            JSONObject req=prepareSources(store,f.getJSONObject(phase),P);var adm=ControlSourceCompetence.prepare(store,req,tasks,phase,new JSONObject());
            JSONObject ledger=req.optJSONObject("architectureCompetence");int expected=phase.equals("acquire-one")?0:phase.equals("acquire-two")?1:2;
            must((ledger==null?0:ledger.getJSONObject("body").getJSONArray("observations").length())==expected,"fresh host did not load expected native observations");
            JSONObject cold=null;if(phase.equals("solve")){JSONObject q=copy(req);q.remove("architectureCompetence");cold=run(kernel,q);}
            JSONObject nativeResult=run(kernel,req);
            if(phase.equals("solve")){
                must(nativeResult.optString("state").equals("native-autonomously-selected-qualified-source-architecture"),nativeResult.optString("state"));
                must(nativeResult.getBoolean("actualPreviouslyLearnedArchitectureExperienceUsed")&&!nativeResult.getBoolean("callerSuppliedArchitectureStrategy"),"retained prior observations not used");
                must(!nativeResult.getBoolean("productionActivationAuthorized")&&!nativeResult.getBoolean("sourcePublicationAuthorized"),"incorrect source authority");
                JSONArray warm=nativeResult.getJSONArray("actualArchitectureStrategyRanking"),base=cold.getJSONArray("actualArchitectureStrategyRanking");boolean changed=false;
                for(int i=0;i<warm.length();i++)for(int j=0;j<base.length();j++){JSONObject a=warm.getJSONObject(i),b=base.getJSONObject(j);if(a.getString("mode").equals(b.getString("mode"))&&a.getInt("actualCompatibleArchitectureExperienceCount")>0&&a.getDouble("learnedRankScore")!=b.getDouble("learnedRankScore"))changed=true;}
                must(changed,"same source warm/cold architecture scores did not differ");Files.writeString(folder.resolve("cold.json"),cold.toString(2));
            }else must(nativeResult.optString("state").equals("native-architecture-experience-acquired"),nativeResult.optString("state"));
            JSONObject pub=ControlSourceCompetence.publish(store,adm,tasks,copy(nativeResult));must(pub.getBoolean("hostPersistentArchitectureCompetence")&&!pub.has("architectureCompetenceCandidate"),"raw state exposed or not persisted");
            JSONObject replay=ControlSourceCompetence.publish(store,adm,tasks,copy(nativeResult));must(replay.getString("architectureCompetenceRecordId").equals(pub.getString("architectureCompetenceRecordId")),"replay changed head");
            Files.writeString(folder.resolve(phase+".json"),pub.toString(2));return;
        }
        JSONObject base=f.getJSONObject("solve"),req=prepareSources(store,base,P);JSONArray targetPins=req.getJSONArray("architectureSourcePins");
        if(phase.equals("isolate")){
            JSONObject other=prepareSources(store,base,P+"Unrelated");ControlSourceCompetence.prepare(store,other,tasks,"other",new JSONObject());must(other.isNull("architectureCompetence"),"cross-project knowledge transfer without authority");
            rejects(store,copy(req).put("architectureCompetence",new JSONObject()),tasks,"raw-ledger");
            rejects(store,copy(req).put("actualNativeRefactoringReceipt",f.getJSONObject("tasks").getJSONObject("actual-B19").getJSONObject("result")),tasks,"raw-receipt");
            // New repository/revision labels on the same implementation do not count as transfer.
            JSONObject first=f.getJSONObject("acquire-one"),renamed=copy(first.getJSONObject("snapshot")).put("revision","renamed-revision").put("repositoryId","fixture/renamed-copy");
            JSONObject challenge=copy(base).put("snapshot",renamed).put("entry",first.getJSONObject("discoveryEntry"));
            JSONObject admitted=prepareSources(store,challenge,P);ControlSourceCompetence.prepare(store,admitted,tasks,"no-false-transfer",new JSONObject());
            JSONObject lookup=run(kernel,admitted);String digest=load(folder.resolve("acquire-one.json")).getJSONObject("actualLearnedArchitectureExperience").getString("experienceDigest");boolean excluded=false;
            JSONArray ranks=lookup.getJSONArray("actualArchitectureStrategyRanking");for(int i=0;i<ranks.length();i++){JSONArray ex=ranks.getJSONObject(i).getJSONArray("actualSourceOverlapOrUnestablishedEvidenceExcluded");for(int j=0;j<ex.length();j++){JSONObject why=ex.getJSONObject(j);if(why.getString("experienceDigest").equals(digest)&&why.getString("reason").equals("byte-identical-original-Rust-function-body"))excluded=true;}}
            must(excluded,"renamed baseline was incorrectly credited as independent learning evidence");
            JSONArray recall=store.recall("architecture competence",P,100,"");for(int i=0;i<recall.length();i++)must(!ControlSourceCompetence.ARCHITECTURE_PREDICATE.equals(recall.getJSONObject(i).opt("predicate")),"raw native memory in chat");
        }else if(phase.equals("revoke")){
            String targetId=targetPins.getJSONObject(1).getString("id");store.deleteSource(targetId);
            // Inspect the remaining live native ledger through admission of a different (still pinned) source.
            JSONObject prior=f.getJSONObject("acquire-one");JSONObject challenge=copy(base).put("snapshot",prior.getJSONObject("snapshot"));
            JSONObject after=prepareSources(store,challenge,P);ControlSourceCompetence.prepare(store,after,tasks,"after-target-deletion",new JSONObject());JSONObject afterTarget=after.getJSONObject("architectureCompetence");
            must(afterTarget.getJSONObject("body").getJSONArray("observations").length()==2,"revoking solution source did not remove only its experience");
            JSONObject source=prepareSources(store,prior,P);store.deleteSource(source.getJSONArray("architectureSourcePins").getJSONObject(1).getString("id"));
            JSONObject rest=prepareSources(store,copy(base).put("snapshot",f.getJSONObject("acquire-two").getJSONObject("snapshot")),P);
            ControlSourceCompetence.prepare(store,rest,tasks,"after-training-deletion",new JSONObject());must(rest.isNull("architectureCompetence"),"revoked training source still supports a checkpoint");
        }else throw new IllegalArgumentException(phase);
        Files.writeString(folder.resolve(phase+".json"),new JSONObject().put("verified",true).put("phase",phase).toString(2));
    }
}
