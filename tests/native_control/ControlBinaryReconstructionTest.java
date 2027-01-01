package com.asterion.control;
import org.json.JSONObject;
import org.json.JSONArray;

/** Host contract cases for selection identity and exact native candidate export.
 * Requires a real org.json runtime; Android's compile stub is not execution. */
public final class ControlBinaryReconstructionTest {
    static void require(boolean value){if(!value)throw new AssertionError();}
    static JSONObject report(String root,JSONObject a)throws Exception{return new JSONObject().put("schema","asterion.control.static-artifact-analysis/1").put("originalSha256",root).put("analysis",a).put("observedFromOriginalBytes",true).put("executed",false).put("externalEffectsAuthorized",false);}
    static JSONObject function(String symbol,long offset)throws Exception{return new JSONObject().put("symbol",symbol).put("sourceOffset",offset).put("declaredBytes",8).put("originalFunctionAddress",offset+128);}
    static JSONObject dexMethod(long index,String name)throws Exception{return new JSONObject().put("methodIndex",index).put("owner","Lexample/Thing;").put("name",name).put("actualCodeItemPresent",true);}
    public static void main(String[] args)throws Exception{
        byte[] raw={1,2,3};String root=NexusLibraryProtocol.hash(raw),member="a".repeat(64);
        JSONObject elf=new JSONObject().put("format","ELF").put("machineCode",183).put("byteOrder","little").put("sourceBoundControlTransferDecode",new JSONObject().put("functionControlFlow",new JSONArray().put(function("unique",4)).put(function("unique",4)).put(function("ambiguous",20)).put(function("ambiguous",28))));
        var choices=ControlBinaryReconstruction.selections(report(root,elf));require(choices.size()==1&&choices.get(0).symbol().equals("unique"));
        var selected=choices.get(0);JSONObject q=ControlBinaryReconstruction.request(selected,raw,"test");require(q.getString("artifactHex").equals("010203")&&q.getString("symbol").equals("unique"));
        try{ControlBinaryReconstruction.request(selected,new byte[]{9},"test");throw new AssertionError();}catch(SecurityException expected){}
        JSONObject dex=new JSONObject().put("format","DEX").put("actualMethodDefinitions",new JSONArray().put(dexMethod(1,"same")).put(dexMethod(2,"same")));
        JSONObject archive=new JSONObject().put("format","APK").put("boundedNestedAnalysis",new JSONArray().put(new JSONObject().put("name","classes2.dex").put("originalEntrySha256",member).put("analysis",dex)));
        var managed=ControlBinaryReconstruction.selections(report(root,archive));require(managed.size()==2&&managed.get(1).method()==2);q=ControlBinaryReconstruction.request(managed.get(1),raw,"test");require(q.getLong("managedMethodIndex")==2&&q.getString("managedArtifactEntrySha256").equals(member)&&q.getString("managedArtifactEntryName").equals("classes2.dex"));
        JSONObject result=new JSONObject().put("schema","asterion.control.dex-static-source-candidate-reconstruction/1").put("state","native-original-managed-source-candidate-unqualified").put("originalArtifactSha256",root).put("originalDexArtifactSha256",member).put("originalManagedArchiveEntryName","classes2.dex").put("actualOriginalBinaryExecuted",false).put("actualOriginalSourceRecovered",false).put("actualIndependentBehaviorQualified",false).put("productionActivationAuthorized",false).put("externalEffectsAuthorized",false).put("actualOriginalManagedMethodIdentity",dexMethod(2,"same"));
        String source="def process():\n    return 7\n";result.put("generatedFiles",new JSONArray().put(new JSONObject().put("path","main.py").put("source",source).put("sha256",NexusLibraryProtocol.hash(source.getBytes(java.nio.charset.StandardCharsets.UTF_8)))));
        require(ControlBinaryReconstruction.validatedFiles(managed.get(1),result).size()==1);
        try{ControlBinaryReconstruction.validatedFiles(managed.get(0),result);throw new AssertionError();}catch(SecurityException expected){}
        result.put("actualIndependentBehaviorQualified",true);try{ControlBinaryReconstruction.validatedFiles(managed.get(1),result);throw new AssertionError();}catch(SecurityException expected){}
    }
}
