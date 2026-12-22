package com.asterion.control;

import org.json.JSONObject;

/** Actual native document dispatch, trusted transient continuation and exact
 * source display boundary. No Android device or independent truth claim. */
public final class ControlDocumentQuestionJniTest {
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    public static void main(String[] args)throws Exception{
        require(NativeControlKernel.available(),"Missing actual native runtime");
        String source="Nexus uses memory. Unknown qzx.",id="source:document-native-host";
        JSONObject request=new JSONObject().put("operation","cognition.language.document.question")
            .put("sourceRoot",id).put("sourceRevision","1").put("sourceSha256",DocumentLookup.sourceDigest(source))
            .put("sourceText",source).put("language","en").put("question","Does Nexus use memory?")
            .put("questionLanguage","en").put("questionSource","question:document-native-host")
            .put("memory_bytes",1L<<30);
        JSONObject result=ControlNativeCognition.runTransientDocument(request,NativeControlKernel::callAuthenticatedContinuation,
            ()->false,null);
        require("completed".equals(result.opt("state")),"Native source question unresolved: "+result.opt("blocker"));
        require("conditional".equals(result.getJSONObject("answer").opt("status")),"Source was not retained as conditional");
        DocumentLookup.Answer reading=DocumentLookup.nativeEvidence(source,id,result);
        require(reading!=null&&reading.text().contains("Nexus uses memory.")&&reading.text().contains("not independently verified")&&!reading.complete(),
            "Native proof was not connected to its original source passage");
        require(!reading.text().contains("Unknown qzx"),"Unresolved unrelated source passage presented as evidence");
        require(DocumentLookup.nativeEvidence(source+" Changed",id,result)==null,"Changed source received prior answer");
        require(DocumentLookup.nativeEvidence(source,"other-source",result)==null,"Wrong source received prior answer");
        String joinedSource="Nexus uses memory. Nexus uses source.";
        JSONObject joinedRequest=new JSONObject(request.toString())
            .put("sourceText",joinedSource).put("sourceSha256",DocumentLookup.sourceDigest(joinedSource))
            .put("question","What does Nexus use?");
        JSONObject joined=ControlNativeCognition.runTransientDocument(joinedRequest,NativeControlKernel::callAuthenticatedContinuation,
            ()->false,null);
        require("completed".equals(joined.opt("state")),"Open question unresolved: "+joined.opt("blocker"));
        JSONObject joinedAnswer=joined.getJSONObject("answer");
        require(joinedAnswer.getJSONArray("solutions").length()==0&&joinedAnswer.getJSONArray("conditionalSolutions").length()==2,
            "Conditional bindings were not kept separate from trusted facts");
        DocumentLookup.Answer joinedReading=DocumentLookup.nativeEvidence(joinedSource,id,joined);
        require(joinedReading!=null&&!joinedReading.complete()&&joinedReading.text().contains("Nexus uses memory.")
            &&joinedReading.text().contains("Nexus uses source."),"Shared conditional witnesses were not displayed");
        boolean stopped=false;
        try{ControlNativeCognition.runTransientDocument(request,q->{throw new AssertionError("Cancelled request dispatched");},()->true,null);}
        catch(InterruptedException expected){stopped=true;}
        require(stopped,"Document Stop ignored");
        require(DocumentLookup.nativeQuestion("Does Nexus use memory?")&&!DocumentLookup.nativeQuestion("Quote page 3"),"Explicit lookup route changed");
        String code="class Calculator { int add(int left, int right) { return left+right; } int twice(int x) { return add(x,x); } }";
        JSONObject structure=NativeControlKernel.call(new JSONObject().put("operation","reasoning.analyze_source")
            .put("files",new org.json.JSONArray().put(new JSONObject().put("path","selected-source").put("language","java").put("source",code))));
        require(SourceStructureLookup.requested("List functions","Calculator.java")&&!SourceStructureLookup.requested("Replace add","Calculator.java"),
            "Code source query was not clearly separated from editing");
        DocumentLookup.Answer inventory=SourceStructureLookup.present(code,"selected-source","java","List functions",structure);
        require(inventory!=null&&inventory.complete()&&inventory.text().contains("function add")&&
            inventory.text().contains("function twice")&&inventory.text().contains("not compiler-resolved")&&
            inventory.text().contains("candidate"),"Native source structure was not presented with lexical limits");
        require(SourceStructureLookup.present(code+" ", "selected-source","java","List functions",structure)==null,
            "Changed source received prior code structure");
        System.out.println("Actual native document question and source readback passed");
    }
}
