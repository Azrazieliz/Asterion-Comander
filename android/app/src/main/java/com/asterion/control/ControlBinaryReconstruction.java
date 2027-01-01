package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** The reviewed selection is an exact static observation, not an inferred
 * permission to run a binary or activate its reconstructed source. */
final class ControlBinaryReconstruction {
    private ControlBinaryReconstruction(){}
    record Selection(String root,String member,String memberSha,long method,String owner,String symbol,String label,long offset,long size,long address) {
        boolean managed(){return method>=0;}
    }
    static List<Selection> selections(JSONObject report)throws Exception{
        String root=report.getString("originalSha256");
        if(!"asterion.control.static-artifact-analysis/1".equals(report.opt("schema"))||!pin(root)||
           !Boolean.TRUE.equals(report.opt("observedFromOriginalBytes"))||!Boolean.FALSE.equals(report.opt("executed"))||
           !Boolean.FALSE.equals(report.opt("externalEffectsAuthorized")))return List.of();
        JSONObject analysis=report.getJSONObject("analysis");List<Selection> out=new ArrayList<>();
        if("ELF".equals(analysis.opt("format"))&&analysis.optInt("machineCode")==183&&"little".equals(analysis.opt("byteOrder"))){
            JSONObject decode=analysis.optJSONObject("sourceBoundControlTransferDecode");JSONArray rows=decode==null?null:decode.optJSONArray("functionControlFlow");
            Map<String,Selection> unique=new LinkedHashMap<>();java.util.HashSet<String> ambiguous=new java.util.HashSet<>();
            if(rows!=null)for(int i=0;i<rows.length();i++){
                JSONObject row=rows.getJSONObject(i);String symbol=row.optString("symbol","");long offset=row.optLong("sourceOffset",-1),size=row.optLong("declaredBytes",-1),address=row.optLong("originalFunctionAddress",-1);
                if(symbol.isBlank()||offset<0||size<=0||address<0||offset%4!=0||size%4!=0)continue;
                Selection s=new Selection(root,"","",-1,"",symbol,symbol+" · byte "+offset+" · "+size+" bytes",offset,size,address);
                Selection prior=unique.putIfAbsent(symbol,s);if(prior!=null&&!prior.equals(s))ambiguous.add(symbol);
            }
            for(Selection s:unique.values())if(!ambiguous.contains(s.symbol()))out.add(s);
        }else if("DEX".equals(analysis.opt("format")))methods(out,root,"",root,analysis);
        else if(java.util.Set.of("APK","ZIP").contains(analysis.optString("format"))){
            JSONArray nested=analysis.optJSONArray("boundedNestedAnalysis");Map<String,JSONObject> members=new LinkedHashMap<>();java.util.HashSet<String> duplicate=new java.util.HashSet<>();
            if(nested!=null)for(int i=0;i<nested.length();i++){
                JSONObject row=nested.getJSONObject(i);String name=row.optString("name","");if(name.isEmpty())continue;
                if(members.putIfAbsent(name,row)!=null)duplicate.add(name);
            }
            for(Map.Entry<String,JSONObject> entry:members.entrySet()){
                JSONObject row=entry.getValue(),member=row.optJSONObject("analysis");String sha=row.optString("originalEntrySha256","");
                if(!duplicate.contains(entry.getKey())&&pin(sha)&&member!=null&&"DEX".equals(member.opt("format")))methods(out,root,entry.getKey(),sha,member);
            }
        }
        return List.copyOf(out);
    }
    private static void methods(List<Selection> out,String root,String member,String sha,JSONObject dex)throws Exception{
        JSONArray definitions=dex.optJSONArray("actualMethodDefinitions");if(definitions==null)return;
        Map<Long,Selection> unique=new LinkedHashMap<>();java.util.HashSet<Long> duplicate=new java.util.HashSet<>();
        for(int i=0;i<definitions.length();i++){
            JSONObject row=definitions.getJSONObject(i);long n=row.optLong("methodIndex",-1);String owner=row.optString("owner",""),name=row.optString("name","");
            if(n<0||owner.isEmpty()||name.isEmpty()||!Boolean.TRUE.equals(row.opt("actualCodeItemPresent")))continue;
            String label=(member.isEmpty()?"":member+" · ")+owner+"::"+name+" · #"+n+" · "+row.opt("prototype");
            Selection s=new Selection(root,member,sha,n,owner,name,label,-1,-1,-1);if(unique.putIfAbsent(n,s)!=null)duplicate.add(n);
        }
        for(Selection s:unique.values())if(!duplicate.contains(s.method()))out.add(s);
    }
    static JSONObject request(Selection selected,byte[] original,String id)throws Exception{
        if(!selected.root.equals(NexusLibraryProtocol.hash(original)))throw new SecurityException("The selected original software bytes changed; inspect it again.");
        JSONObject request=new JSONObject().put("operation","cognition.reverse.reconstruct").put("requestId",id)
            .put("artifactSha256",selected.root).put("artifactHex",HexFormat.of().formatHex(original));
        if(selected.managed()){
            request.put("managedMethodIndex",selected.method).put("targetLanguage","python");
            if(!selected.member.isEmpty())request.put("managedArtifactEntryName",selected.member).put("managedArtifactEntrySha256",selected.memberSha);
        }else request.put("symbol",selected.symbol);
        return request;
    }
    static List<GeneratedWorkFiles.Entry> validatedFiles(Selection selected,JSONObject result)throws Exception{
        if(!selected.root.equals(result.opt("originalArtifactSha256"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
           !Boolean.FALSE.equals(result.opt("productionActivationAuthorized")))throw new SecurityException("Native reconstruction source identity changed");
        String schema=result.optString("schema"),state=result.optString("state");boolean candidate;
        if(selected.managed()){
            if(!"asterion.control.dex-static-source-candidate-reconstruction/1".equals(schema)||!selected.memberSha.equals(result.opt("originalDexArtifactSha256"))||
                (selected.member.isEmpty()? !result.isNull("originalManagedArchiveEntryName"):!selected.member.equals(result.opt("originalManagedArchiveEntryName")))||
                !Boolean.FALSE.equals(result.opt("actualOriginalBinaryExecuted"))||!Boolean.FALSE.equals(result.opt("actualOriginalSourceRecovered"))||
                !Boolean.FALSE.equals(result.opt("actualIndependentBehaviorQualified")))throw new SecurityException("Native managed reconstruction identity changed");
            JSONObject actual=result.optJSONObject("actualOriginalManagedMethodIdentity");if(actual!=null&&(selected.method!=actual.optLong("methodIndex",-1)||!selected.owner.equals(actual.opt("owner"))||!selected.symbol.equals(actual.opt("name"))))
                throw new SecurityException("Native reconstruction selected a different managed method");
            candidate="native-original-managed-source-candidate-unqualified".equals(state)&&actual!=null;
        }else{
            if(!java.util.Set.of("asterion.control.aarch64-scalar-source-reconstruction/1","asterion.control.original-closed-scalar-tail-source-reconstruction/1").contains(schema)||
               !selected.symbol.equals(result.opt("originalSymbol"))||!Boolean.FALSE.equals(result.opt("actualOriginalTargetExecuted"))||!Boolean.FALSE.equals(result.opt("originalSourceRecovered")))
                throw new SecurityException("Native function reconstruction identity changed");
            if("asterion.control.aarch64-scalar-source-reconstruction/1".equals(schema)&&result.optLong("originalSourceOffset",-1)!=selected.offset)throw new SecurityException("Native function range changed");
            candidate=java.util.Set.of("native-original-scalar-source-candidate-unqualified","native-original-closed-source-candidate-unqualified").contains(state)&&Boolean.FALSE.equals(result.opt("actualBinaryRuntimeEquivalenceEstablished"));
        }
        JSONArray files=result.optJSONArray("generatedFiles");if(!candidate||files==null||files.length()==0)return List.of();
        List<GeneratedWorkFiles.Entry> entries=GeneratedWorkFiles.manifest(files);for(GeneratedWorkFiles.Entry file:entries){if(!file.textSource())throw new SecurityException("Non-source generated reconstruction artifact");GeneratedWorkFiles.checkedBytes(file);}
        return entries;
    }
    private static boolean pin(String value){return value!=null&&value.matches("[a-f0-9]{64}");}
}
