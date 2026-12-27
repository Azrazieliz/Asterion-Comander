package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Set;

/** Prior generated source systems can include virtual operator identities,
 * not virtual files. Reuse requires their exact original source closure and,
 * for retained executable experience, the still-active owner project record.
 * This only verifies a selected source's declared closure; native replay and
 * the host project competence store establish actual executable evidence. */
final class ControlPriorSourceCompositeClosure {
    private static final String RETAINED="retained-native-experience:";
    private static final String ABSTRACT="native-cross-source-abstraction:";
    private ControlPriorSourceCompositeClosure(){}
    record Scope(Set<String> repositoryRoots,JSONArray requiredNativePins){}
    private static String hash(JSONObject v)throws Exception{return ControlCognitiveTasks.requestSha256(v);}
    private static String identity(String root,String port,String digest)throws Exception{
        return hash(new JSONObject().put("root",root).put("port",port).put("programDigest",digest));
    }
    private static String identity(JSONObject v)throws Exception{
        return identity(v.getString("root"),v.getString("port"),v.getString("programDigest"));
    }
    private static String originalIdentity(JSONObject v)throws Exception{
        return identity(v.getString("actualOriginalSourceRoot"),v.getString("actualOriginalSourcePort"),v.getString("actualOriginalProgramDigest"));
    }
    static Scope inspect(JSONObject artifact)throws Exception{
        JSONArray inventory=artifact.getJSONArray("originalOperatorPortsInventoried"),multilingual=artifact.optJSONArray("originalMultilingualSourcePorts");
        JSONObject prior=artifact.optJSONObject("actualReviewedNativeExperienceSourceCorpus");
        JSONObject caps=prior==null?new JSONObject():prior.getJSONObject("capsules");
        JSONArray pins=prior==null?new JSONArray():prior.getJSONArray("capsulePins");
        JSONArray abstractions=artifact.optJSONArray("actualSourceBearingCrossLanguageAbstractions");
        LinkedHashMap<String,JSONObject> byIdentity=new LinkedHashMap<>(),required=new LinkedHashMap<>();
        LinkedHashSet<String> roots=new LinkedHashSet<>(),nativeAliases=new LinkedHashSet<>();
        for(int i=0;i<inventory.length();i++){JSONObject row=inventory.getJSONObject(i);if(byIdentity.put(identity(row),row)!=null)throw new SecurityException("Duplicate exact original source port.");}
        for(int i=0;i<inventory.length();i++){JSONObject row=inventory.getJSONObject(i);String root=row.getString("root"),port=row.getString("port"),program=row.getString("programDigest");
            if(root.startsWith(RETAINED)){
                if(multilingual==null)throw new SecurityException("Retained prior native source witness missing.");
                JSONObject binding=null;
                for(int j=0;j<multilingual.length();j++){JSONObject m=multilingual.getJSONObject(j);if(root.equals(m.optString("root"))&&port.equals(m.optString("port"))){if(binding!=null)throw new SecurityException("Ambiguous retained native source witness.");binding=m.getJSONObject("sourceBinding");}}
                if(binding==null)throw new SecurityException("Exact retained native source binding missing.");
                String capDigest=binding.getString("actualRetainedCapsuleDigest"),stageId=binding.getString("actualOriginalStage"),resultPin=binding.getString("actualReviewedProjectOriginResultPin");
                if(!NexusLibraryProtocol.sha(capDigest)||!NexusLibraryProtocol.sha(resultPin)||!root.equals(RETAINED+capDigest+":"+stageId)||!port.endsWith(":"+stageId))throw new SecurityException("Exact prior native source stage identity changed.");
                String alias=port.substring(0,port.length()-stageId.length()-1);JSONObject cap=caps.optJSONObject(alias);
                if(cap==null||!capDigest.equals(cap.optString("digest")))throw new SecurityException("Original retained native source capsule not represented.");
                JSONArray stages=cap.getJSONObject("body").getJSONArray("stages");boolean found=false;
                for(int j=0;j<stages.length();j++){JSONObject stage=stages.getJSONObject(j);if(stageId.equals(stage.optString("id"))&&program.equals(stage.optString("programDigest")))found=true;}
                if(!found)throw new SecurityException("Exact prior native source program changed.");
                JSONObject exact=null;
                for(int j=0;j<pins.length();j++){JSONObject p=pins.getJSONObject(j);if(capDigest.equals(p.optString("artifactDigest"))&&resultPin.equals(p.optString("originResultPin"))&&(!p.has("nativeCatalogAlias")||alias.equals(p.optString("nativeCatalogAlias")))){if(exact!=null&&!hash(exact).equals(hash(p)))throw new SecurityException("Ambiguous prior native retained record identity.");exact=p;}}
                if(exact==null)throw new SecurityException("Prior learned native source has no original retained record.");
                JSONObject previous=required.put(exact.getString("recordId"),exact);if(previous!=null&&!hash(previous).equals(hash(exact)))throw new SecurityException("Prior native retained record scope conflicts.");
                nativeAliases.add(alias);
            }else if(root.startsWith(ABSTRACT)){
                JSONObject priorAbstract=null;String digest=root.substring(ABSTRACT.length());
                if(!NexusLibraryProtocol.sha(digest)||!port.equals("shared_source_relation_"+digest.substring(0,16)))throw new SecurityException("Prior source-derived abstraction identity changed.");
                for(int j=0;abstractions!=null&&j<abstractions.length();j++){JSONObject a=abstractions.getJSONObject(j);if(digest.equals(a.optString("digest"))){if(priorAbstract!=null)throw new SecurityException("Duplicate prior source abstraction.");priorAbstract=a.getJSONObject("body");}}
                if(priorAbstract==null||!program.equals(priorAbstract.optString("frozenProgramDigest"))||!Boolean.FALSE.equals(priorAbstract.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(priorAbstract.opt("actualIndependentOriginalTargetMeaningEstablished"))||!Boolean.TRUE.equals(priorAbstract.opt("actualSourceDerivedReservedReplayMatched")))throw new SecurityException("Original source abstraction qualification missing.");
                JSONArray pair=priorAbstract.getJSONArray("sourceImplementations");if(pair.length()!=2)throw new SecurityException("Original source comparison closure missing.");
                for(String key:new String[]{"sourceImplementations","auxiliaryOriginalMechanisms"}){JSONArray original=priorAbstract.getJSONArray(key);for(int j=0;j<original.length();j++){JSONObject source=original.getJSONObject(j);if(source.getString("actualOriginalSourceRoot").startsWith(ABSTRACT)||!byIdentity.containsKey(originalIdentity(source)))throw new SecurityException("Original source abstraction requires exact nonvirtual or retained-native source closure.");}}
            }else roots.add(root);
        }
        // Every embedded retained capsule and pin must correspond to exact
        // admitted inventory; unused unrelated memory is not inherited.
        if(nativeAliases.size()!=caps.length()||required.size()!=pins.length())throw new SecurityException("Prior retained native source closure is not exact.");
        return new Scope(roots,new JSONArray(required.values()));
    }
    static void verifyLive(JSONObject priorArtifact,JSONObject live)throws Exception{
        Scope scope=inspect(priorArtifact);JSONObject embedded=priorArtifact.optJSONObject("actualReviewedNativeExperienceSourceCorpus");
        if(scope.requiredNativePins.length()==0)return;
        JSONObject currentCaps=live.getJSONObject("capsules"),oldCaps=embedded.getJSONObject("capsules");JSONArray currentPins=live.getJSONArray("capsulePins");
        for(int i=0;i<scope.requiredNativePins.length();i++){JSONObject required=scope.requiredNativePins.getJSONObject(i);boolean found=false;
            for(int j=0;j<currentPins.length();j++)if(hash(required).equals(hash(currentPins.getJSONObject(j))))found=true;
            if(!found)throw new SecurityException("Prior composite retained native original record is no longer active in this authorized project scope.");}
        for(var it=oldCaps.keys();it.hasNext();){String alias=it.next();JSONObject current=currentCaps.optJSONObject(alias);if(current==null||!hash(current).equals(hash(oldCaps.getJSONObject(alias))))throw new SecurityException("Prior composite exact retained native program changed.");}
    }
}
