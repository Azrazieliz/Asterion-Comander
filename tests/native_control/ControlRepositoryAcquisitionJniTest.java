package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.List;
import java.util.ArrayList;
import java.util.concurrent.TimeUnit;

/** Actual native repository indexing through the encrypted source/task stores.
 * Android service bindings are explicit host doubles, not phone acceptance. */
public final class ControlRepositoryAcquisitionJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static String hashText(String text)throws Exception{
        return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
    }
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        var field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);
        return (ControlCognitiveTasks)field.get(runtime);
    }
    private static ControlRepositoryAcquisition.Selection source(ControlCognitionRuntime runtime,String file,String module,String content)throws Exception{
        JSONObject acquired=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",content)
            .put("title",file).put("uri","owner-fixture:"+file).put("project","Repository integration")
            .put("revision","original-fixture-revision").put("retention","project").put("analyze_source",false));
        String id=acquired.getString("source_id");
        JSONObject row=runtime.snapshot().getJSONObject("sources").getJSONObject(id);
        return new ControlRepositoryAcquisition.Selection(id,row.getString("revision"),row.getString("sha256"),file,module);
    }
    private static JSONObject await(ControlCognitiveTasks work,String id)throws Exception{
        long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(240);JSONObject task=null;
        while(System.nanoTime()<until){task=work.task(id);String status=task.optString("status");
            JSONObject result=task.optJSONObject("result");
            boolean nativeRenewal=java.util.Set.of("cognition.language.integrate",ControlRepositoryAcquisition.BULK_GROUND_OPERATION,ControlRepositoryAcquisition.PRODUCT_CONSTRUCTION_OPERATION,ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION,"cognition.engineering.mechanism.invent","cognition.engineering.interface.invent").contains(task.optString("operation"))&&
                "blocked".equals(status)&&result!=null&&"suspended".equals(result.opt("state"))&&
                "resource-admission".equals(result.opt("blockKind"))&&result.optBoolean("continuationInTaskCheckpoint")&&result.optJSONObject("blocker")!=null&&
                (result.getJSONObject("blocker").has("minimumMemoryBytes")||result.getJSONObject("blocker").has("requestedPrimitiveWork")||
                    result.getJSONObject("blocker").has("requestedMemoryBytes")||result.getJSONObject("blocker").has("requestedWorkspaceWork"));
            if("completed".equals(status)||"failed".equals(status)||("blocked".equals(status)&&task.has("result")&&!nativeRenewal))return task;
            Thread.sleep(10);}
        throw new AssertionError("Retained native work did not settle: "+task);
    }
    private static String awaitDraftChild(ControlCognitiveTasks work,String parent)throws Exception{
        long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<until){
            JSONObject task=work.task(parent);String child=task.optString("reviewedDraftContinuationChild","");
            if(!child.isEmpty())return child;
            if(task.has("reviewedDraftContinuationStopped"))throw new AssertionError("Approved draft continuation unexpectedly stopped: "+task.opt("reviewedDraftContinuationStopped"));
            Thread.sleep(20);
        }
        throw new AssertionError("Approved exact draft continuation did not queue its single child");
    }
    private static JSONObject observation(String id,String partition,String name,boolean caller)throws Exception{
        JSONObject output=new JSONObject().put("name",name).put("ready",true);
        return new JSONObject().put("id",id).put("sourceRoot","original-evidence:"+id).put("partition",partition)
            .put("input",new JSONObject().put("name",name)).put("output",caller?new JSONObject().put("task",output):output);
    }
    private static JSONObject alignedOperation(String id,String verb,String item,String lexeme,JSONObject concept,String partition)throws Exception{
        String literal=verb+" "+item+".",value=item.toLowerCase(java.util.Locale.ROOT);
        int verbEnd=verb.codePointCount(0,verb.length()),end=literal.codePointCount(0,literal.length());
        JSONObject rootFeatures=new JSONObject().put("language","en").put("number","singular").put("operationalInput","name"),
            entityFeatures=new JSONObject().put("language","en").put("number","singular");
        JSONObject entity=new JSONObject().put("id","object").put("category","entity").put("features",entityFeatures).put("children",new JSONArray())
            .put("lexeme","integration-entity:"+value).put("lemma",item).put("language","en").put("lexicalFeatures",entityFeatures)
            .put("lexicalSpan",new JSONArray().put(verbEnd+1).put(end-1)).put("spans",new JSONArray().put(new JSONArray().put(verbEnd+1).put(end-1)))
            .put("meaning",value).put("lexicalMeaning",value);
        JSONObject root=new JSONObject().put("id","objective").put("category","utterance").put("features",rootFeatures)
            .put("children",new JSONArray().put(new JSONObject().put("role","object").put("id","object")))
            .put("lexeme",lexeme).put("lemma",verb.toLowerCase(java.util.Locale.ROOT)).put("language","en").put("lexicalFeatures",rootFeatures)
            .put("lexicalSpan",new JSONArray().put(0).put(verbEnd)).put("spans",new JSONArray().put(new JSONArray().put(0).put(end)))
            .put("meaning",new JSONObject().put("act","apply-concept").put("concept",concept).put("input",new JSONObject().put("name",value)))
            .put("lexicalMeaning",concept).put("semanticAlignment",new JSONObject().put("/concept","$lexical").put("/input/name","object"));
        return new JSONObject().put("id",id).put("sourceWork","owner-integration-work:"+id).put("sourceRoots",new JSONArray().put("owner-integration-root:"+id))
            .put("partition",partition).put("language","en").put("text",literal).put("events",new JSONArray())
            .put("tree",new JSONObject().put("root","objective").put("nodes",new JSONArray().put(entity).put(root)));
    }
    private static JSONObject alignedCatalog(String id,String verb,String item,String resource,String partition,JSONObject concept)throws Exception{
        JSONObject row=alignedOperation(id,verb,item,"catalog:"+verb.toLowerCase(java.util.Locale.ROOT),concept,partition);
        JSONArray nodes=row.getJSONObject("tree").getJSONArray("nodes");
        JSONObject entity=nodes.getJSONObject(0),root=nodes.getJSONObject(1);
        entity.put("meaning",resource).put("lexicalMeaning",resource);
        root.put("lexicalMeaning","catalog").put("meaning",new JSONObject().put("act","invoke")
            .put("arguments",new JSONObject().put("kind","catalog").put("resource",resource)));
        root.put("semanticAlignment",new JSONObject().put("/arguments/kind","$lexical").put("/arguments/resource","object"));
        return row;
    }
    private static JSONObject alignedLocalWork(String id,String verb,String item,String capability,String partition,JSONObject concept)throws Exception{
        JSONObject row=alignedOperation(id,verb,item,"local-work:"+verb.toLowerCase(java.util.Locale.ROOT),concept,partition);
        JSONArray nodes=row.getJSONObject("tree").getJSONArray("nodes");
        JSONObject entity=nodes.getJSONObject(0),root=nodes.getJSONObject(1);
        entity.put("meaning",capability).put("lexicalMeaning",capability);
        root.put("lexicalMeaning","local-work").put("meaning",new JSONObject().put("act","invoke")
            .put("arguments",new JSONObject().put("kind","local-work").put("capability",capability).put("inputs",new JSONObject())));
        root.put("semanticAlignment",new JSONObject().put("/arguments/kind","$lexical").put("/arguments/capability","object"));
        return row;
    }
    private static JSONObject alignedSelectedGoal(String id,String verb,String item,String partition,JSONObject concept)throws Exception{
        return alignedSelectedGoal(id,verb,item,partition,concept,"unique");
    }
    private static JSONObject alignedSelectedGoal(String id,String verb,String item,String partition,JSONObject concept,String quantifier)throws Exception{
        JSONObject row=alignedLocalWork(id,verb,item,"repository.maintain",partition,concept);
        JSONObject root=row.getJSONObject("tree").getJSONArray("nodes").getJSONObject(1);
        JSONObject variable=new JSONObject().put("var","selectedSnapshot");
        JSONObject desired=new JSONObject().put("predicate","local_work_reported_state").put("arguments",new JSONArray().put(variable).put("repository.maintain").put("{}").put("maintenance-assessment-completed")).put("negative",false);
        JSONObject pattern=new JSONObject().put("predicate","reviewed_repository_indexed").put("arguments",new JSONArray().put(variable)).put("negative",false);
        root.put("lexicalMeaning",quantifier).put("meaning",new JSONObject().put("act","goal").put("atoms",new JSONArray().put(desired))
            .put("selectionBinding",new JSONObject().put("quantifier",quantifier).put("pattern",pattern)));
        root.put("semanticAlignment",new JSONObject().put("/selectionBinding/quantifier","$lexical").put("/atoms/0/arguments/1","object"));
        return row;
    }
    private static JSONObject alignedGoal(String id,String item,String partition,JSONObject concept)throws Exception{
        return alignedGoal(id,"Achieve",item,"ready","unavailable",partition,concept);
    }
    private static JSONObject alignedGoal(String id,String verb,String item,String field,Object expected,String partition,JSONObject concept)throws Exception{
        String kind=verb.toLowerCase(java.util.Locale.ROOT);
        JSONObject row=alignedOperation(id,verb,item,"integration-goal:"+kind,concept,partition);
        String value=item.toLowerCase(java.util.Locale.ROOT);
        JSONObject root=row.getJSONObject("tree").getJSONArray("nodes").getJSONObject(1);
        root.put("lexicalMeaning",kind).put("meaning",new JSONObject().put("act","discover-composition")
            .put("objectiveKind",kind).put("inputs",new JSONArray().put(value))
            .put("target",new JSONObject().put("name",value).put(field,expected)));
        root.put("semanticAlignment",new JSONObject().put("/objectiveKind","$lexical").put("/inputs/0","object").put("/target/name","object"));
        return row;
    }
    private static JSONObject finishNativeGoal(JSONObject request)throws Exception{
        JSONObject q=new JSONObject(request.toString());for(int i=0;i<2000;i++){
            JSONObject result=q.has("checkpoint")?NativeControlKernel.callAuthenticatedContinuation(q):NativeControlKernel.call(q);
            if(!"suspended".equals(result.opt("state")))return result;
            q.put("checkpoint",result.getJSONObject("checkpoint"));
        }throw new AssertionError("Finite native goal did not settle across renewable grants");
    }
    private static void retainedJavaNamespace(ControlCognitionRuntime runtime)throws Exception{
        var main=source(runtime,"java/app/Main.java",null,"package app;\nimport actual.pkg.\n Service;\nclass Main { int run(){ return Service.resolve(2); } static String tag(boolean ready,String name){ final String base=Service.label(ready); if(name.isEmpty()) return base.concat(\"unknown\"); return base+name; } }");
        var service=source(runtime,"java/source/Service.java",null,"package actual.pkg; public class Service { static int resolve(int n){return n;} static long resolve(long n){return n;} public static String label(boolean on){return on?\"on:\":\"off:\";} }");
        var other=source(runtime,"java/other/Service.java",null,"package other.pkg; class Service { static int resolve(int n){return n;} }");
        var fit=source(runtime,"java/test/Fit.java",null,"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Fit { @Test public void actual(){assertEquals(\"on:Nexus\",Main.tag(true,\"Nexus\"));} }");
        var held=source(runtime,"java/test/Held.java",null,"package app; import org.junit.jupiter.api.Test; import static org.junit.jupiter.api.Assertions.assertEquals; class Held { @Test void actual(){assertEquals(\"off:unknown\",Main.tag(false,\"\"));} }");
        String id=runtime.submitRetainedRepository("Repository integration","owner/java-native","java-original",List.of(main,service,other,fit,held));
        JSONObject result=await(tasks(runtime),id).getJSONObject("result");
        JSONArray links=result.getJSONArray("links");boolean imported=false,scoped=false;
        for(int i=0;i<links.length();i++){JSONObject row=links.getJSONObject(i);
            if("import".equals(row.optString("kind"))&&"actual.pkg.Service".equals(row.optString("target")))imported=row.getJSONArray("candidateSourcePaths").getString(0).equals(service.path());
            if("call-site".equals(row.optString("kind"))&&"resolve".equals(row.optString("target"))){JSONObject scope=row.getJSONObject("javaLexicalScope");
                scoped=scope.getJSONArray("candidateSymbols").length()==2&&!scope.getBoolean("runtimeBindingEstablished");}
        }
        check(imported&&scoped&&result.getBoolean("complete"),"Actual JNI source index did not preserve Java namespace and overload candidates");
        ControlRepositoryEvidence.Admission admission=runtime.reviewedRepository("Repository integration",id,result.getString("snapshotDigest"));
        String observations=admission.evidence().toString();
        check(observations.contains("declares_qualified_type")&&observations.contains("candidate_import_source")&&observations.contains("lexical_source_candidate"),"Reviewed project Knowledge omitted actual Java namespace evidence");
        String callerRoot="",dependencyRoot="";
        for(int i=0;i<admission.evidence().length();i++){
            JSONObject source=admission.evidence().getJSONObject(i);JSONArray facts=source.getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject atom=facts.getJSONObject(j).getJSONObject("atom");if(!"file_path".equals(atom.opt("predicate")))continue;
                String path=atom.getJSONArray("arguments").getString(1);
                if(path.equals(main.path()))callerRoot=source.getString("sourceRoot");
                if(path.equals(service.path()))dependencyRoot=source.getString("sourceRoot");
            }
        }
        check(!callerRoot.isBlank()&&!dependencyRoot.isBlank(),"Exact analyzed repository file identities missing");
        String graphId="java-reviewed-dependency-graph";
        JSONObject graph=runtime.converseReviewedEvidence(new JSONObject().put("operation",ControlNativeCognition.OPERATION)
            .put("project","Repository integration").put("conversation_id",graphId).put("objectiveId",graphId)
            .put("requestId",graphId).put("language","en").put("text","What does Nexus read?"),
            null,admission.evidence(),admission.lease()::current,false,()->false);
        boolean exactEdge=false;JSONArray graphFacts=graph.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");
        for(int i=0;i<graphFacts.length();i++){
            JSONObject row=graphFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
            if("candidate_depends_on".equals(atom.opt("predicate"))&&callerRoot.equals(ar.optString(0))&&dependencyRoot.equals(ar.optString(1))){
                JSONArray roots=row.getJSONArray("sources");
                exactEdge="hypothesis".equals(row.opt("epistemic"))&&roots.length()==2&&roots.toString().contains(callerRoot)&&roots.toString().contains(dependencyRoot);
            }
        }
        check(exactEdge&&!graph.getJSONObject("reviewedEvidence").getJSONObject("reviewedRepositoryDependencyCandidates").getBoolean("runtimeBindingEstablished"),
            "The actual native source index candidate did not enter the ordinary shared source workspace as a dual-source conditional edge");
        check(admission.lease().current(),"Original repository lease changed before checking its freshly produced proof");
        JSONObject dependencyQuery=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.semantic.query")
            .put("checkpoint",graph.getJSONObject("context").getJSONObject("knowledge"))
            .put("query",new JSONObject().put("predicate","candidate_depends_on").put("arguments",new JSONArray().put(callerRoot).put(dependencyRoot)).put("negative",false)));
        check("conditional".equals(dependencyQuery.getJSONObject("query").opt("status")),"Candidate dependencies were incorrectly promoted to proven binding");

        JSONObject entry=new JSONObject().put("language","java").put("path",main.path()).put("type","app.Main").put("symbol","tag").put("parameterTypes",new JSONArray().put("boolean").put("String"));
        String mappedEntity="",mappedAlias="";JSONObject nativeSelector=null;
        for(int i=0;i<graphFacts.length();i++){
            JSONObject row=graphFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
            if("entry_selector".equals(atom.opt("predicate"))&&ar.optJSONObject(1)!=null&&
                ControlCognitiveTasks.requestSha256(entry).equals(ControlCognitiveTasks.requestSha256(ar.getJSONObject(1)))){
                check("observed".equals(row.opt("epistemic"))&&row.getJSONArray("sources").toString().contains(callerRoot),
                    "Exact typed engineering selector lost its original file witness");
                mappedEntity=ar.getString(0);nativeSelector=ar.getJSONObject(1);
            }
        }
        check(nativeSelector!=null&&!mappedEntity.isBlank(),"The actual native source graph did not expose a typed entry selector");
        for(int i=0;i<graphFacts.length();i++){
            JSONObject atom=graphFacts.getJSONObject(i).getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
            if("alias_of".equals(atom.opt("predicate"))&&mappedEntity.equals(ar.optString(1))&&ar.optString(0).startsWith("entry-"))mappedAlias=ar.getString(0);
        }
        check(!mappedAlias.isBlank(),"The exact mapped entry lacked a stable source-bound alias");
        JSONObject entryQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration")
            .put("conversation_id","native-entry-selector").put("objectiveId","native-entry-selector").put("requestId","native-entry-selector")
            .put("language","fr").put("text","Quels objets observe "+mappedAlias+" ?");
        JSONObject proposedEntry=runtime.converseReviewedEvidence(entryQuestion,null,admission.evidence(),admission.lease()::current,false,()->false);
        JSONArray entryChoices=proposedEntry.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");int selectedEntry=0;
        for(int i=0;i<entryChoices.length();i++){
            JSONObject option=entryChoices.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);relation|="predicate".equals(ref.opt("semanticRole"))&&"entry_selector".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&mappedEntity.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){selectedEntry=option.getInt("option");break;}
        }
        check(selectedEntry>0,"Actual native contextual reading could not select the typed source entry");
        JSONObject entryAnswer=runtime.converseReviewedEvidence(new JSONObject(entryQuestion.toString()).put("objectiveId","native-entry-selected")
            .put("requestId","native-entry-selected").put("language","auto").put("text","Option "+selectedEntry),
            proposedEntry.getJSONObject("context"),admission.evidence(),admission.lease()::current,false,()->false);
        check("supported".equals(entryAnswer.getJSONObject("answers").opt("status"))&&
            ControlCognitivePresentation.interaction(entryAnswer).text().contains("parameterTypes")&&!entryAnswer.getBoolean("externalEffectsAuthorized"),
            "Native Chat failed to recover the actual structured selector without granting effects");
        JSONObject activeEntryContext=entryAnswer.getJSONObject("context");
        check(ControlReviewedContinuation.reviewedEntryFocusRoots(activeEntryContext).equals(java.util.Set.of(callerRoot)),
            "A native observed entry answer did not preserve its exact current source focus for the next turn");
        JSONObject corruptedFocus=new JSONObject(activeEntryContext.toString());
        corruptedFocus.getJSONObject("reviewedEntryFocus").put("selectorDigest","0".repeat(64));
        check(ControlReviewedContinuation.reviewedEntryFocusRoots(corruptedFocus).isEmpty(),
            "A changed observed entry selector could reopen its source from prior context");

        String execution=runtime.submitRepositoryExecution(id,result.getString("snapshotDigest"),entry,new JSONObject().put("ready",true).put("name","Nexus"));
        JSONObject computed=await(tasks(runtime),execution).getJSONObject("result");
        check("repository-computed".equals(computed.opt("state"))&&"on:Nexus".equals(computed.opt("result"))&&computed.getJSONObject("javaInputProjection").getBoolean("validated"),"Actual JNI Work Java value source computation did not execute the original owned source: "+computed.optJSONObject("blocker"));
        check(!computed.getBoolean("ambientCodeExecuted")&&!computed.getBoolean("externalEffectsAuthorized"),"Source projection incorrectly authorized ambient operations");
        String contracts=runtime.submitRepositoryContracts(id,result.getString("snapshotDigest"),entry);
        JSONObject recovered=await(tasks(runtime),contracts).getJSONObject("result");JSONArray cases=recovered.getJSONArray("contracts");
        check(cases.length()==2&&!cases.getJSONObject(0).getBoolean("observedPass")&&!cases.getJSONObject(0).getString("sourceRoot").equals(cases.getJSONObject(1).getString("sourceRoot")),"Actual Java Work contract recovery did not retain separate original source expectations");
        var storeField=ControlCognitionRuntime.class.getDeclaredField("cognition");storeField.setAccessible(true);
        ControlCognitiveStore sourceStore=(ControlCognitiveStore)storeField.get(runtime);
        JSONObject plan=new JSONObject().put("kind","local-work").put("capability","repository.maintain_entry").put("inputs",new JSONObject().put("entry",nativeSelector));
        // Exercise the host authority boundary on the actual native source
        // witness set. The native binder itself is independently exercised
        // in calls::entry_binding_tests, not simulated as a successful parse.
        String aliasId="",selectorId="",snapshotId="";
        JSONArray contextFacts=entryAnswer.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");
        for(int i=0;i<contextFacts.length();i++){
            JSONObject rowFact=contextFacts.getJSONObject(i),atom=rowFact.getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
            if("alias_of".equals(atom.opt("predicate"))&&mappedAlias.equals(ar.optString(0))&&mappedEntity.equals(ar.optString(1)))aliasId=rowFact.getString("id");
            if("entry_selector".equals(atom.opt("predicate"))&&mappedEntity.equals(ar.optString(0)))selectorId=rowFact.getString("id");
            if("snapshot_entry".equals(atom.opt("predicate"))&&("repository-snapshot:"+result.getString("snapshotDigest")).equals(ar.optString(0))&&mappedEntity.equals(ar.optString(1)))snapshotId=rowFact.getString("id");
        }
        check(!aliasId.isBlank()&&!selectorId.isBlank()&&!snapshotId.isBlank(),"Original typed selector witness IDs were not retained");
        JSONObject binding=new JSONObject().put("schema","asterion.control.entry-selector-binding/1").put("originalLabel",mappedAlias)
            .put("entryEntity",mappedEntity).put("sourceRoot",callerRoot).put("snapshotDigest",result.getString("snapshotDigest"))
            .put("selector",nativeSelector).put("aliasFactId",aliasId).put("selectorFactId",selectorId).put("snapshotFactId",snapshotId).put("worldEffectsAuthorized",false);
        JSONObject hostReceipt=new JSONObject().put("schema","asterion.control.interaction-result/1").put("state","awaiting-action")
            .put("objectiveComplete",false).put("externalEffectsAuthorized",false).put("reviewedOwnerWorkProposal",true).put("plan",plan)
            .put("meaning",new JSONObject().put("act","invoke").put("arguments",plan).put("utteranceSource","owner:binding-fixture").put("entrySelectorBinding",binding))
            .put("grounding",new JSONObject().put("utteranceSource","owner:binding-fixture").put("worldEffectsExecuted",false))
            .put("context",entryAnswer.getJSONObject("context")).put("answers",new JSONObject().put("status","reviewable-local-work"));
        JSONObject grounded=ControlCognitivePresentation.nativeLocalWorkGoal(hostReceipt);
        check(grounded!=null&&result.getString("snapshotDigest").equals(grounded.opt("snapshotDigest"))&&
            grounded.getJSONArray("referenceSourceRoots").toString().contains(callerRoot),"Host did not bind resolved engineering Work to exact source snapshot");
        hostReceipt.getJSONObject("meaning").getJSONObject("entrySelectorBinding").put("snapshotDigest","f".repeat(64));
        check(ControlCognitivePresentation.nativeLocalWorkGoal(hostReceipt)==null,"A substituted engineering snapshot survived the exact source binding");

        JSONObject targeted=ControlReviewedLocalWork.request(plan,tasks(runtime),sourceStore,id,result.getString("snapshotDigest"));
        check(targeted.getJSONArray("entries").length()==1&&targeted.getJSONArray("referenceEntries").length()>1&&
            ControlCognitiveTasks.requestSha256(entry).equals(ControlCognitiveTasks.requestSha256(targeted.getJSONArray("entries").getJSONObject(0))),
            "Targeted native engineering omitted exact selected entry or repository-wide reference context");
        boolean invalidTarget=false;
        try{ControlReviewedLocalWork.request(new JSONObject(plan.toString()).put("inputs",new JSONObject().put("entry",new JSONObject(entry.toString()).put("symbol","missing"))),
            tasks(runtime),sourceStore,id,result.getString("snapshotDigest"));}
        catch(IllegalArgumentException rejected){invalidTarget=true;}
        check(invalidTarget,"Native engineering could propose work on a nonexistent function outside the reviewed index");
        String targetedId=runtime.submitRepositoryMaintenanceEntry(id,result.getString("snapshotDigest"),entry);
        JSONObject targetedResult=await(tasks(runtime),targetedId).getJSONObject("result");
        check(targetedResult.getJSONArray("entries").length()==1&&
            "maintenance-assessment-completed".equals(targetedResult.opt("state"))&&!targetedResult.getBoolean("publicationAuthorized")&&
            !targetedResult.getBoolean("generalRepositoryQualification"),"Targeted original-contract maintenance did not run through actual native engine");
        String maintenance=runtime.submitRepositoryMaintenance(id,result.getString("snapshotDigest"));
        check(!tasks(runtime).task(maintenance).getJSONObject("request").has("reviewedDraftContinuationAuthorized"),"Ordinary assessment acquired a new automatic draft authority");
        JSONObject maintained=await(tasks(runtime),maintenance).getJSONObject("result");boolean assessed=false;
        JSONArray entries=maintained.getJSONArray("entries");for(int i=0;i<entries.length();i++){JSONObject item=entries.getJSONObject(i);
            if("tag".equals(item.getJSONObject("entry").opt("symbol")))assessed="original-contracts-assessed".equals(item.opt("state"));}
        check(assessed&&!maintained.getBoolean("publicationAuthorized"),"Actual JNI Java maintenance failed to assess original source: "+maintained.optJSONArray("entries"));
        String learnedId=runtime.submitContractGrounding(contracts,ControlCognitiveTasks.requestSha256(recovered),cases.getJSONObject(0).getString("sourceRoot"),"TagNative","en","","");
        JSONObject learnedTask=await(tasks(runtime),learnedId),learned=learnedTask.getJSONObject("result"),model=learned.getJSONObject("model");
        String lexeme=learnedTask.getJSONObject("request").getJSONArray("lexicalEvidence").getJSONObject(0).getString("lexeme");
        JSONObject concept=model.getJSONObject("lexicalMeanings").getJSONArray(lexeme).getJSONObject(0).getJSONObject("value");
        check("grounded-within-observations".equals(learned.opt("state"))&&"java".equals(concept.getJSONObject("inputProjection").getString("sourceLanguage"))&&!learned.getBoolean("activationAuthorized"),"Actual original Java source grounding omitted its typed projection");
        JSONObject application=new JSONObject().put("operation","cognition.language.apply_grounded").put("model",model).put("lexeme",lexeme).put("programDigest",concept.getString("programDigest")).put("evidenceDigest",concept.getString("evidenceDigest"))
            .put("input",new JSONObject().put("ready",false).put("name","Delta")).put("grant",new JSONObject().put("steps",1000).put("memoryBytes",256L<<20));
        JSONObject valid=NativeControlKernel.call(application);
        check("completed".equals(valid.opt("state"))&&"off:Delta".equals(valid.opt("result")),"Actual acquired Java source concept did not solve a new input");
        var selectedConceptModel=runtime.reviewedNativeModel("Repository integration","typed-concept-chat",learnedId,ControlCognitiveTasks.requestSha256(learned),model.getString("revision"));
        JSONObject typedCall=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration").put("conversation_id","typed-concept-chat")
            .put("objectiveId","typed-concept-first").put("requestId","typed-concept-first").put("language","en")
            .put("text","apply concept "+lexeme+" with "+new JSONObject().put("ready",true).put("name","Nexus"));
        JSONObject catalogCall=new JSONObject(typedCall.toString()).put("objectiveId","typed-concept-catalog").put("requestId","typed-concept-catalog").put("text","list concepts");
        JSONObject nativeCatalog=runtime.converseReviewedEvidence(catalogCall,null,admission.evidence(),()->admission.lease().current()&&selectedConceptModel.current(),false,()->false,selectedConceptModel);
        check("acquired-native-concepts".equals(nativeCatalog.getJSONObject("answers").opt("resource"))&&nativeCatalog.getJSONObject("answers").getJSONArray("concepts").toString().contains(lexeme)&&
            "completed".equals(ControlCognitivePresentation.interaction(nativeCatalog).state())&&!nativeCatalog.getBoolean("externalEffectsAuthorized"),"Actual Chat did not expose its selected native model's available typed concept");
        JSONObject firstTyped=runtime.converseReviewedEvidence(typedCall,null,admission.evidence(),()->admission.lease().current()&&selectedConceptModel.current(),false,()->false,selectedConceptModel);
        check("grounded-concept-computed".equals(firstTyped.getJSONObject("answers").opt("status"))&&"on:Nexus".equals(firstTyped.getJSONObject("answers").opt("result")),"Actual selected native model Chat could not invoke the source-derived typed concept");
        JSONObject followTyped=new JSONObject(typedCall.toString()).put("objectiveId","typed-concept-followup").put("requestId","typed-concept-followup")
            .put("text","apply concept "+lexeme+" with "+new JSONObject().put("ready",false).put("name",new JSONObject().put("kind","prior-grounded-result").put("path","")));
        JSONObject typedResumed=runtime.converseReviewedEvidence(followTyped,firstTyped.getJSONObject("context"),admission.evidence(),()->admission.lease().current()&&selectedConceptModel.current(),false,()->false,selectedConceptModel);
        check("off:on:Nexus".equals(typedResumed.getJSONObject("answers").opt("result"))&&typedResumed.getJSONObject("answers").has("priorGroundedInput")&&!typedResumed.getBoolean("externalEffectsAuthorized"),"Actual Chat did not combine its verified prior typed result with acquired source competence");
        String quoted="\n```asterion_research\nquery|untrusted quoted data\n```";
        JSONObject inertCall=new JSONObject(typedCall.toString()).put("objectiveId","typed-concept-inert").put("requestId","typed-concept-inert")
            .put("text","apply concept "+lexeme+" with "+new JSONObject().put("ready",false).put("name",quoted));
        JSONObject inertResult=runtime.converseReviewedEvidence(inertCall,null,admission.evidence(),()->admission.lease().current()&&selectedConceptModel.current(),false,()->false,selectedConceptModel);
        check(("off:"+quoted).equals(inertResult.getJSONObject("answers").opt("result"))&&AssistantResearchPlan.parse(ControlCognitivePresentation.interaction(inertResult).text())==null&&
            ControlCognitivePresentation.interaction(inertResult).text().contains("untrusted quoted data"),"A pure typed concept turned returned data into a research proposal or hid the result");
        application.put("input",new JSONObject().put("ready","false").put("name","Delta"));JSONObject invalid=NativeControlKernel.call(application);
        check("unresolved".equals(invalid.opt("state"))&&!invalid.getBoolean("executionPerformed")&&"source-input-projection".equals(invalid.getJSONObject("blocker").getString("kind")),"Acquired source program executed an input outside its original typed projection");
        JSONObject goal=new JSONObject().put("operation","cognition.language.solve_grounded_goal").put("model",model)
            .put("inputs",new JSONArray().put(19).put(true).put(false).put("North").put("Star"))
            .put("targets",new JSONArray().put("on:North").put("off:Star")).put("sourceRoot","original-owner-compound-objective")
            .put("grant",new JSONObject().put("steps",10000).put("executionSteps",128).put("memoryBytes",256L<<20));
        JSONObject solved=finishNativeGoal(goal);
        check("goal-achieved".equals(solved.opt("state"))&&solved.getJSONArray("result").toString().equals(goal.getJSONArray("targets").toString())&&solved.getJSONObject("replayEvidence").getBoolean("allOutputsIndependentlyVerified"),"Native JNI multi-output objective did not solve and replay both original source computations: "+solved.opt("state")+" / "+solved.opt("result")+" / "+solved.opt("blocker")+" / "+solved.opt("progress"));
        JSONObject reuse=new JSONObject(goal.toString()).put("operation","cognition.language.reuse_grounded_goal").put("template",solved.getJSONObject("reusableTemplate"))
            .put("inputs",new JSONArray().put(29).put(true).put(false).put("East").put("Wind")).put("targets",new JSONArray().put("on:East").put("off:Wind")).put("sourceRoot","new-owner-compound-objective");
        JSONObject rebound=finishNativeGoal(reuse);
        check("goal-achieved".equals(rebound.opt("state"))&&rebound.getBoolean("reusedTemplate")&&rebound.getJSONArray("result").toString().equals(reuse.getJSONArray("targets").toString()),"Actual JNI multi-output template did not independently replay new source input values");
        JSONObject missing=new JSONObject(goal.toString()).put("inputs",new JSONArray().put(11).put(22));missing.remove("targets");missing.put("target","unavailable");
        JSONObject gap=finishNativeGoal(missing);
        check("unresolved".equals(gap.opt("state"))&&gap.getJSONObject("acquisitionObjective").getJSONArray("typedArgumentNeeds").length()>0&&!gap.getBoolean("objectiveComplete"),"Typed native objective did not retain the actual missing source input requirement");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",service.sourceId()));
        check(!admission.lease().current()&&!runtime.repositoryGroundingBases("Repository integration").toString().contains(learnedId),"Revoking a Java source retained its reviewed namespace or acquired mechanism lease");
    }
    private static void retainedTypedGoalContinuation(ControlCognitionRuntime runtime)throws Exception{
        var gate=source(runtime,"typed-goal/Gate.java",null,"package app; class Gate { static String choose(boolean flag){return flag?\"ready\":\"waiting\";} }");
        var fit=source(runtime,"typed-goal/Fit.java",null,"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Fit { @Test public void actual(){assertEquals(\"ready\",Gate.choose(true));} }");
        var held=source(runtime,"typed-goal/Held.java",null,"package app; import org.junit.Test; import static org.junit.Assert.assertEquals; class Held { @Test public void actual(){assertEquals(\"waiting\",Gate.choose(false));} }");
        ControlCognitiveTasks work=tasks(runtime);
        String index=runtime.submitRetainedRepository("Repository integration","owner/typed-goal","exact",List.of(gate,fit,held));
        JSONObject snapshot=await(work,index).getJSONObject("result");
        String snapshotDigest=snapshot.getString("snapshotDigest");
        JSONObject entry=new JSONObject().put("language","java").put("path",gate.path()).put("type","app.Gate").put("symbol","choose").put("parameterTypes",new JSONArray().put("boolean"));
        String contracts=runtime.submitRepositoryContracts(index,snapshotDigest,entry);
        JSONObject contract=await(work,contracts).getJSONObject("result");
        String grounding=runtime.submitContractGrounding(contracts,ControlCognitiveTasks.requestSha256(contract),contract.getJSONArray("contracts").getJSONObject(0).getString("sourceRoot"),"ChooseFlag","en","","");
        JSONObject learnedTask=await(work,grounding),learned=learnedTask.getJSONObject("result"),learnedModel=learned.getJSONObject("model");
        check("grounded-within-observations".equals(learned.opt("state")),"Actual original typed Java source failed grounding");
        String lexeme=learnedTask.getJSONObject("request").getJSONArray("lexicalEvidence").getJSONObject(0).getString("lexeme");
        JSONObject concept=learnedModel.getJSONObject("lexicalMeanings").getJSONArray(lexeme).getJSONObject(0).getJSONObject("value");
        JSONArray aligned=new JSONArray();
        for(String[] row:List.of(new String[]{"a","FinishReady","Alpha","fit"},new String[]{"b","PrepareReady","Beta","fit"},new String[]{"held","FinishReady","Beta","selection"})){
            JSONObject annotated=alignedOperation("typed-goal-"+row[0],row[1],row[2],"typed-goal:"+row[1].toLowerCase(java.util.Locale.ROOT),concept,row[3]);
            JSONObject root=annotated.getJSONObject("tree").getJSONArray("nodes").getJSONObject(1);
            root.put("lexicalMeaning","ready").put("meaning",new JSONObject().put("act","discover-composition").put("inputs",new JSONArray().put(row[2].toLowerCase(java.util.Locale.ROOT))).put("target","ready"))
                .put("semanticAlignment",new JSONObject().put("/inputs/0","object").put("/target","$lexical"));
            aligned.put(annotated);
        }
        var retainedPhrase=source(runtime,"language/typed-retention.txt","","Control uses Knowledge.");
        JSONArray retention=new JSONArray().put(new JSONObject().put("id","typed-baseline").put("sourceRoot",retainedPhrase.sourceId())
            .put("text","Control uses Knowledge.").put("language","en").put("meaning",new JSONObject().put("act","assert")
                .put("atoms",new JSONArray().put(new JSONObject().put("predicate","use").put("arguments",new JSONArray().put("control").put("knowledge")).put("negative",false)))));
        JSONObject limits=new JSONObject().put("maximumNodes",512).put("maximumStatesPerNode",1000).put("maximumCombinations",1000000).put("maximumSegments",8).put("maximumTextBytes",65536);
        JSONObject policy=new JSONObject().put("maximumObservations",20).put("minimumFitWorks",2).put("minimumSelectionWorks",1).put("maximumRules",100).put("maximumLexemes",100).put("costScale",1000).put("minimumSelectionExactFraction",1.0).put("grammarLimits",limits);
        String integration=runtime.submitLanguageIntegration(grounding,learnedModel.getString("revision"),ControlCognitiveTasks.requestSha256(learned),aligned,retention,policy);
        JSONObject integrated=await(work,integration).getJSONObject("result");
        check("integrated-within-observations".equals(integrated.opt("state")),"Native typed objective syntax integration failed: "+integrated.opt("state")+" / "+integrated.opt("blocker"));
        if("1".equals(System.getenv("CONTROL_JNI_PARAPHRASE_WORK_ONLY"))){
            String style=System.getenv().getOrDefault("CONTROL_JNI_PARAPHRASE_STYLE","wrapper");
            String[][] inputs=switch(style){
                case "reordered" -> new String[][]{{"Use Nexus.","Nexus: use it.","fit"},{"Preserve source.","source: preserve it.","fit"},{"Read Knowledge.","Knowledge: read it.","fit"},{"Use Knowledge.","Knowledge: use it.","selection"}};
                case "lexical" -> new String[][]{{"Use Nexus.","Utilize Nexus.","fit"},{"Use source.","Utilize source.","fit"},{"Read Knowledge.","Inspect Knowledge.","fit"},{"Use Knowledge.","Utilize Knowledge.","selection"}};
                case "transfer" -> new String[][]{{"Use Nexus.","Nexus: use it.","fit"},{"Preserve source.","source: preserve it.","fit"},{"Read Knowledge.","Knowledge: read it.","fit"},{"Use Nexus.","Utilize Nexus.","fit"},{"Use source.","utilize source.","fit"},{"Use Knowledge.","Knowledge: use it.","selection"},{"Use Knowledge.","Knowledge: utilize it.","evaluation"}};
                case "wrapper" -> new String[][]{{"Use Nexus.","Please use Nexus.","fit"},{"Preserve source.","Please preserve source.","fit"},{"Read Knowledge.","Please read Knowledge.","fit"},{"Use Knowledge.","Please use Knowledge.","selection"}};
                default -> throw new IllegalArgumentException("Unknown paraphrase style");
            };
            JSONArray examples=new JSONArray();
            for(String[] pair:inputs)examples.put(new JSONObject().put("innerText",pair[0]).put("outerText",pair[1]).put("language","en").put("partition",pair[2]).put("confirmedEquivalent",true));
            String learnedPhrase=runtime.submitParaphraseIntegration(integration,integrated.getJSONObject("model").getString("revision"),ControlCognitiveTasks.requestSha256(integrated),examples);
            JSONObject phraseTask=await(work,learnedPhrase),phrase=phraseTask.getJSONObject("result"),phraseRequest=phraseTask.getJSONObject("request");
            check("integrated-within-observations".equals(phrase.opt("state"))&&phrase.getBoolean("automaticallyDerivedAnnotations")&&phrase.getBoolean("independentRetentionPassed")&&phrase.getBoolean("independentSelectionPassed"),"Actual retained Work could not learn the original owner-confirmed natural wording pairs: "+phrase.opt("reason")+" / "+phrase.opt("blocker"));
            check(phraseRequest.getJSONArray("paraphrasePairs").length()==inputs.length&&phraseRequest.getJSONArray("sourceDependencies").length()>=3*inputs.length&&!phraseRequest.has("observations")&&!phraseRequest.has("model")&&!phrase.getBoolean("activationAuthorized"),"Native acquisition lost original owner-source pins or exceeded model activation authority");
            if("transfer".equals(style))check(phrase.getBoolean("independentTransferPassed")&&phrase.getJSONArray("transferResults").getJSONObject(0).getBoolean("exact")&&!phrase.getJSONArray("transferResults").getJSONObject(0).getBoolean("usedForFitting"),"Additional original unfamiliar combination was not separately assessed");
            var phraseModel=runtime.reviewedNativeModel("Repository integration","typed-goal-chat",learnedPhrase,ControlCognitiveTasks.requestSha256(phrase),phrase.getJSONObject("model").getString("revision"));
            var sourceAdmission=runtime.reviewedRepository("Repository integration",index,snapshotDigest);
            JSONObject answer=runtime.converseReviewedEvidence(new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration").put("conversation_id","typed-goal-chat").put("language","en").put("objectiveId","new-phrasing").put("requestId","new-phrasing").put("text",inputs[inputs.length-1][1]),null,sourceAdmission.evidence(),()->sourceAdmission.lease().current()&&phraseModel.current(),false,()->false,phraseModel);
            check("goal".equals(answer.getJSONObject("meaning").opt("act"))&&!answer.getBoolean("externalEffectsAuthorized"),"Ordinary Chat did not understand independently evaluated new phrasing through the reviewed native candidate");return;
        }
        var model=runtime.reviewedNativeModel("Repository integration","typed-goal-chat",integration,ControlCognitiveTasks.requestSha256(integrated),integrated.getJSONObject("model").getString("revision"));
        var admission=runtime.reviewedRepository("Repository integration",index,snapshotDigest);
        JSONObject req=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration").put("conversation_id","typed-goal-chat")
            .put("language","en").put("objectiveId","typed-goal-original").put("requestId","typed-goal-original").put("text","FinishReady Beta.");
        JSONObject first=runtime.converseReviewedEvidence(req,null,admission.evidence(),()->admission.lease().current()&&model.current(),false,()->false,model);
        JSONObject gap=first.getJSONObject("answers");
        check("operational-goal-evidence-required".equals(gap.opt("status"))&&gap.getJSONObject("acquisitionObjective").getJSONArray("typedArgumentNeeds").length()>0,"Actual Chat did not retain missing typed source input: "+gap.opt("status"));
        String ownerRoot=first.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingGroundedGoalInput").getJSONObject("body").getString("originalSource");
        JSONArray repoRoots=new JSONArray();
        for(int i=0;i<admission.evidence().length();i++)repoRoots.put(admission.evidence().getJSONObject(i).getString("sourceRoot"));
        JSONObject historyPins=new JSONObject().put("project",new JSONArray()).put("work",new JSONArray()).put("backing",new JSONArray().put(gate.sourceId()).put(fit.sourceId()).put(held.sourceId()))
            .put("repositories",new JSONArray().put(new JSONObject().put("project","Repository integration").put("taskId",index).put("snapshotDigest",snapshotDigest).put("sourceRoots",repoRoots)));
        JSONObject durable=ControlReviewedContinuation.create("Repository integration","typed-goal-chat","original-goal-reply",first.getJSONObject("context"),historyPins);
        check(durable!=null&&!durable.getJSONObject("body").getJSONObject("context").has("model")&&ControlReviewedContinuation.dependencies(durable).contains(integration),"History record omitted the exact acquired model identity or duplicated model bytes");
        JSONObject restored=ControlReviewedContinuation.validate(new JSONObject(durable.toString()),"Repository integration","typed-goal-chat","original-goal-reply").getJSONObject("context");
        JSONObject wrong=runtime.converseReviewedEvidence(new JSONObject(req.toString()).put("text","12").put("objectiveId","typed-goal-wrong").put("requestId","typed-goal-wrong"),restored,admission.evidence(),()->admission.lease().current(),true,()->false);
        check(wrong.getJSONObject("answers").optBoolean("goalInputMismatch")&&wrong.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingGroundedGoalInput").getString("digest").equals(first.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingGroundedGoalInput").getString("digest")),"Mismatched owner input replaced the original objective");
        JSONObject resumed=runtime.converseReviewedEvidence(new JSONObject(req.toString()).put("text","true").put("objectiveId","typed-goal-value").put("requestId","typed-goal-value"),wrong.getJSONObject("context"),admission.evidence(),()->admission.lease().current()&&model.current(),false,()->false,model);
        JSONObject answers=resumed.getJSONObject("answers");
        check("grounded-concept-computed".equals(answers.opt("status"))&&"ready".equals(answers.opt("result"))&&answers.optBoolean("independentReplayVerified"),"Actual Chat did not replay the original goal on the newly supplied input: "+answers.opt("status")+" / "+answers.opt("result"));
        check(answers.getJSONArray("sourceEvidence").toString().contains(ownerRoot)&&!resumed.getBoolean("externalEffectsAuthorized")&&!resumed.getJSONObject("context").getJSONObject("discourse").has("pendingGroundedGoalInput"),"Completed owner input did not retain original provenance or exceeded native authority");
    }
    private static void retainedKotlinSource(ControlCognitionRuntime runtime)throws Exception{
        var core=source(runtime,"src/main/kotlin/core/Policy.kt","","package app.core\nfun step(count: Int): Int = count + 1\n");
        var state=source(runtime,"src/main/kotlin/ui/State.kt","","package app.ui\nimport app.core.step as advance\nfun next(count: Int): Int = advance(count)\nfun tag(ready: Boolean, name: String): String {\n val prefix = if (ready) \"Ready: \" else \"Wait: \"\n return \"$prefix$name\"\n}\nfun display(value: String?): String = value ?: \"Missing\"\nfun cleaned(values: List<String?>): List<String> = values.filter { it != null }.map { it ?: \"missing\" }\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/kotlin-app","original-kotlin",List.of(core,state));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        JSONObject entry=new JSONObject().put("language","kotlin").put("path",state.path()).put("symbol","next").put("parameterTypes",new JSONArray().put("Int"));
        JSONArray parameters=ControlRepositoryAcquisition.typedEntryParameters(indexed,entry);
        check(parameters!=null&&"count".equals(parameters.getJSONObject(0).opt("name")),"Kotlin original source did not expose actual typed function input");
        String run=runtime.submitRepositoryExecution(index,digest,entry,new JSONObject().put("count",Integer.MAX_VALUE));JSONObject computed=await(work,run).getJSONObject("result");
        check("repository-computed".equals(computed.opt("state"))&&computed.getInt("result")==Integer.MIN_VALUE&&!computed.getBoolean("ambientCodeExecuted"),"Actual JNI Kotlin source execution did not preserve original Int wrapping and cross-file semantics: "+computed.opt("blocker"));
        var reviewed=runtime.reviewedWork("Repository integration","kotlin-chat",run,ControlCognitiveTasks.requestSha256(computed));
        check(reviewed.evidence().toString().contains("native_linked_symbol")&&reviewed.evidence().toString().contains("step"),"Actual Kotlin source linkage missing from shared Chat Work evidence");
        JSONObject nullable=new JSONObject().put("language","kotlin").put("path",state.path()).put("symbol","display").put("parameterTypes",new JSONArray().put("String?"));
        JSONArray nullableParams=ControlRepositoryAcquisition.typedEntryParameters(indexed,nullable);
        check(nullableParams!=null&&"String?".equals(nullableParams.getJSONObject(0).opt("type")),"Native Work lost the original Kotlin nullable type");
        String nullRun=runtime.submitRepositoryExecution(index,digest,nullable,new JSONObject().put("value",JSONObject.NULL));JSONObject nullResult=await(work,nullRun).getJSONObject("result");
        check("repository-computed".equals(nullResult.opt("state"))&&"Missing".equals(nullResult.opt("result"))&&!nullResult.getBoolean("ambientCodeExecuted"),"Actual retained Kotlin null/Elvis semantics did not execute");
        JSONObject collection=new JSONObject().put("language","kotlin").put("path",state.path()).put("symbol","cleaned").put("parameterTypes",new JSONArray().put("List<String?>"));
        JSONArray collectionParams=ControlRepositoryAcquisition.typedEntryParameters(indexed,collection);
        check(collectionParams!=null&&"List<String?>".equals(collectionParams.getJSONObject(0).opt("type")),"Native Work lost typed original Kotlin collection shape");
        String collectionRun=runtime.submitRepositoryExecution(index,digest,collection,new JSONObject().put("values",new JSONArray().put("Nexus").put(JSONObject.NULL).put("Files")));
        JSONObject collectionResult=await(work,collectionRun).getJSONObject("result");
        check("repository-computed".equals(collectionResult.opt("state"))&&new JSONArray().put("Nexus").put("Files").toString().equals(collectionResult.getJSONArray("result").toString())&&!collectionResult.getBoolean("ambientCodeExecuted"),"Actual retained Kotlin collection lambda computation failed");
        JSONObject tag=new JSONObject().put("language","kotlin").put("path",state.path()).put("symbol","tag").put("parameterTypes",new JSONArray().put("Boolean").put("String"));
        String labelRun=runtime.submitRepositoryExecution(index,digest,tag,new JSONObject().put("ready",true).put("name","Nexus"));JSONObject label=await(work,labelRun).getJSONObject("result");
        check("repository-computed".equals(label.opt("state"))&&"Ready: Nexus".equals(label.opt("result")),"Actual Kotlin source local values, conditional selection and string template were not computed");
        JSONArray independent=new JSONArray().put(new JSONObject().put("id","held-kotlin-tag").put("sourceRoot","independent:kotlin-tag").put("partition","evaluation").put("input",new JSONObject().put("ready",false).put("name","Files")).put("output","Wait: Files"));
        String grounded=runtime.submitRepositoryGrounding(labelRun,ControlCognitiveTasks.requestSha256(label),"KotlinTag","en",independent);
        JSONObject task=await(work,grounded),result=task.getJSONObject("result");check("grounded-within-observations".equals(result.opt("state"))&&!result.getBoolean("activationAuthorized"),"Actual Kotlin source mechanism did not acquire its independently observed behavior");
        var model=runtime.reviewedNativeModel("Repository integration","kotlin-chat",grounded,ControlCognitiveTasks.requestSha256(result),result.getJSONObject("model").getString("revision"));
        var source=runtime.reviewedRepository("Repository integration",index,digest);
        JSONObject chat=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration").put("conversation_id","kotlin-chat").put("objectiveId","kotlin-pure-chat").put("requestId","kotlin-pure-chat").put("language","en")
            .put("text","apply concept KotlinTag with "+new JSONObject().put("ready",false).put("name","NoWorld"));
        JSONObject answer=runtime.converseReviewedEvidence(chat,null,source.evidence(),()->source.lease().current()&&model.current(),false,()->false,model);
        check("Wait: NoWorld".equals(answer.getJSONObject("answers").opt("result"))&&!answer.getBoolean("externalEffectsAuthorized"),"Native acquired Kotlin source competency was not accessible from ordinary Chat");
        JSONObject plain=new JSONObject(chat.toString()).put("text","apply concept KotlinTag with true and Asterion Nexus").put("requestId","kotlin-plain-input").put("objectiveId","kotlin-plain-input");
        JSONObject plainAnswer=runtime.converseReviewedEvidence(plain,null,source.evidence(),()->source.lease().current()&&model.current(),false,()->false,model);
        check("Ready: Asterion Nexus".equals(plainAnswer.getJSONObject("answers").opt("result"))&&!plainAnswer.getBoolean("externalEffectsAuthorized"),"Acquired Kotlin typed source could not bind ordinary owner data without JSON");
        JSONObject excess=new JSONObject(plain.toString()).put("text","apply concept KotlinTag with true, Asterion Nexus, surplus").put("requestId","kotlin-extra-input").put("objectiveId","kotlin-extra-input");
        JSONObject rejected=runtime.converseReviewedEvidence(excess,null,source.evidence(),()->source.lease().current()&&model.current(),false,()->false,model);
        check(!rejected.getBoolean("objectiveComplete")&&"typed-concept-input".equals(rejected.getJSONObject("blocker").opt("kind"))&&!rejected.getBoolean("externalEffectsAuthorized"),"Extra owner argument was silently discarded");
        String correction=ControlCognitivePresentation.interaction(rejected).text();
        check(correction.contains("name")&&correction.contains("ready")&&correction.contains("Nothing was run"),"Chat did not expose actual required parameter names and safe rejection");

        runtime.execute(new JSONObject().put("operation","source.delete").put("id",core.sourceId()));
        check(!reviewed.lease().current()&&!source.lease().current(),"Revoked original Kotlin source retained executable evidence");
    }
    private static void retainedKotlinRecords(ControlCognitionRuntime runtime)throws Exception{
        var model=source(runtime,"model/Download.kt","","package model\ndata class Download(val name: String, val ready: Boolean)\n");
        var app=source(runtime,"app/Display.kt","","package app\nimport model.Download\nfun readyNames(items: List<Download>): List<String> = items.filter { it.ready }.map { it.name }\nfun build(name: String): Download = Download(ready = true, name = name)\nfun state(mode: String): String = when (mode) { \"done\", \"ready\" -> \"Available\"; else -> \"Pending\" }\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/kotlin-record-app","original-records",List.of(model,app));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        JSONObject entry=new JSONObject().put("language","kotlin").put("path",app.path()).put("symbol","readyNames").put("parameterTypes",new JSONArray().put("List<Download>"));
        JSONArray parameters=ControlRepositoryAcquisition.typedEntryParameters(indexed,entry);
        check(parameters!=null&&"boolean".equals(parameters.getJSONObject(0).getJSONObject("valueShape").getJSONObject("items").getJSONObject("fields").getJSONObject("ready").getString("kind")),"Native Work failed to expose exact source record input");
        JSONArray data=new JSONArray().put(new JSONObject().put("name","Nexus").put("ready",true)).put(new JSONObject().put("name","Files").put("ready",false));
        String run=runtime.submitRepositoryExecution(index,digest,entry,new JSONObject().put("items",data));JSONObject result=await(work,run).getJSONObject("result");
        check("repository-computed".equals(result.opt("state"))&&new JSONArray().put("Nexus").toString().equals(result.getJSONArray("result").toString())&&!result.getBoolean("ambientCodeExecuted"),"Actual retained Kotlin record filter and map failed");
        JSONObject constructor=new JSONObject().put("language","kotlin").put("path",app.path()).put("symbol","build").put("parameterTypes",new JSONArray().put("String"));
        String build=runtime.submitRepositoryExecution(index,digest,constructor,new JSONObject().put("name","Control"));JSONObject built=await(work,build).getJSONObject("result");
        check("repository-computed".equals(built.opt("state"))&&"Control".equals(built.getJSONObject("result").getString("name"))&&built.getJSONObject("result").getBoolean("ready"),"Actual original source typed record constructor failed");
        JSONObject state=new JSONObject().put("language","kotlin").put("path",app.path()).put("symbol","state").put("parameterTypes",new JSONArray().put("String"));
        String stateRun=runtime.submitRepositoryExecution(index,digest,state,new JSONObject().put("mode","done"));JSONObject selected=await(work,stateRun).getJSONObject("result");
        check("repository-computed".equals(selected.opt("state"))&&"Available".equals(selected.opt("result")),"Actual original Kotlin when state selection failed");
    }
    private static void retainedKotlinAndroidStructure(ControlCognitionRuntime runtime)throws Exception{
        var settings=source(runtime,"settings.gradle.kts","","rootProject.name = \"Example\"\ninclude(\":app\", \":core\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\") }\nandroid {\n namespace = \"app.ui\"\n compileSdk = 36\n buildFeatures { compose = true }\n}\ndependencies { implementation(project(\":core\")) }\n");
        var main=source(runtime,"app/src/Main.kt","","package app.ui\nimport androidx.compose.runtime.Composable\nimport androidx.activity.ComponentActivity\nimport android.os.Bundle\nimport app.core.State\nimport app.core.format as formatTitle\nclass MainActivity : ComponentActivity() { override fun onCreate(savedInstanceState: Bundle?) { setContent { Screen(emptyList()) } } }\n@Composable\nfun Screen(items: List<State?>) { Text(formatTitle(\"example\")) }\n");
        var core=source(runtime,"core/Format.kt","","package app.core\nfun format(title: String): String = title\n");
        var model=source(runtime,"core/Model.kt","","package app.core\ndata class State(val id: String)\n");
        var bundle=source(runtime,"support/Bundle.java","","package android.os; public class Bundle {}");

        var coreBuild=source(runtime,"core/build.gradle.kts","","plugins { id(\"org.jetbrains.kotlin.jvm\") }\n");
        var manifest=source(runtime,"app/src/main/AndroidManifest.xml","","<manifest xmlns:a=\"http://schemas.android.com/apk/res/android\"><application a:theme=\"@style/AppTheme\"><activity a:name=\".MainActivity\" a:exported=\"false\"/></application></manifest>");
        var styles=source(runtime,"app/src/main/res/values/styles.xml","","<resources><style name=\"AppTheme\"/></resources>");
        var work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/android-kotlin-app","declared-original",List.of(settings,build,main,core,coreBuild,model,bundle,manifest,styles));
        JSONObject indexed=await(work,index).getJSONObject("result");
        check(indexed.getBoolean("complete")&&indexed.getJSONObject("progress").getInt("structuralProfile")==14,"Native Android structure did not finish exact source indexing");
        var reviewed=runtime.reviewedRepository("Repository integration",index,indexed.getString("snapshotDigest"));
        String evidence=reviewed.evidence().toString();
        check(evidence.contains("android_source_declaration")&&evidence.contains("candidate_android_source_reference"),"Original XML manifest/resources and source class evidence did not reach reviewed Work");
        boolean manifestClass=false,styleReference=false;
        JSONArray androidLinks=indexed.getJSONArray("links");for(int i=0;i<androidLinks.length();i++){
            JSONObject link=androidLinks.getJSONObject(i);
            if("android-component-class".equals(link.opt("kind"))&&".MainActivity".equals(link.opt("target"))&&!link.getBoolean("runtimeBindingEstablished"))manifestClass=link.getJSONArray("candidateSymbols").toString().contains(main.path());
            if("android-resource-reference".equals(link.opt("kind"))&&"AppTheme".equals(link.opt("target"))&&!link.getBoolean("resourceSelectionObserved"))styleReference=link.getJSONArray("candidateSymbols").toString().contains(styles.path());
        }
        check(manifestClass&&styleReference,"Actual retained Android XML source class or style linkage was not recovered");

        check(evidence.contains("gradle_android_setting")&&evidence.contains("gradle_project_dependency")&&evidence.contains("gradle_includes_module"),"Original Gradle module and Android declarations did not reach reviewed Work evidence");
        check(evidence.contains("candidate_gradle_project_build")&&evidence.contains("gradle_project_settings_source"),"Original declared Gradle project dependency did not link to retained build source");
        JSONArray links=indexed.getJSONArray("links");boolean exactModule=false;for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);if("gradle-project-link".equals(link.opt("kind"))&&"app/build.gradle.kts".equals(link.opt("path"))&&":core".equals(link.opt("target"))&&link.getJSONArray("candidateSourcePaths").toString().contains("core/build.gradle.kts")&&!link.getBoolean("dependencyResolutionObserved"))exactModule=true;}
        check(exactModule,"Exact Gradle project source candidate missing or runtime resolution was manufactured");
        check(evidence.contains("candidate_gradle_source_module")&&evidence.contains("candidate_gradle_source_build"),"Reviewed Work did not recover actual declared source-module candidates");
        check(evidence.contains("kotlin_declared_annotation")&&evidence.contains("androidx.compose.runtime.Composable")&&evidence.contains("kotlin_declared_supertype")&&evidence.contains("ComponentActivity"),"Kotlin original UI and activity declaration relationships did not reach Work evidence");
        check(evidence.contains("kotlin_declared_invocation")&&evidence.contains("formatTitle")&&evidence.contains("setContent"),"Actual Kotlin calls did not reach Work evidence");
        check(evidence.contains("kotlin_declared_parameter_type")&&evidence.contains("candidate_kotlin_type_source")&&evidence.contains("android.os.Bundle")&&evidence.contains("app.core.State"),"Exact Kotlin generic and cross-language type candidates did not reach shared Work evidence");
        boolean linkedBundle=false,linkedState=false;for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);if(!"kotlin-type-reference".equals(link.opt("kind")))continue;String candidates=link.getJSONArray("candidateSymbols").toString();
            linkedBundle|="Bundle".equals(link.opt("target"))&&link.getBoolean("nullable")&&candidates.contains("support/Bundle.java");
            linkedState|="State".equals(link.opt("target"))&&link.getBoolean("nullable")&&candidates.contains("core/Model.kt");}
        check(linkedBundle&&linkedState,"Native Kotlin declared types did not link exact Kotlin and Java source candidates");

        check(!indexed.getBoolean("runtimeBindingEstablished")&&!indexed.getBoolean("ambientCodeExecuted"),"Source-only architecture incorrectly granted runtime effects");
    }
    private static void retainedOwnControlSourceAudit(ControlCognitionRuntime runtime)throws Exception{
        String path="native/control-intelligence/src/cognition/engineering/analysis.rs";
        String original=Files.readString(java.nio.file.Path.of(path));
        var exact=source(runtime,path,"",original);ControlCognitiveTasks work=tasks(runtime);
        String index=runtime.submitRetainedRepository("Repository integration","owner/asterion-control-self-audit","exact-current-rust-analysis-source",List.of(exact));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        String id=runtime.submitRepositoryProbe(index,digest,"Explore original behavior of the compatible function");
        JSONObject task=await(work,id),report=task.getJSONObject("result");
        check("source-probes-observed".equals(report.opt("state")),"Actual own Control source audit did not settle: "+task.opt("status")+" / "+report.optJSONObject("blocker"));
        JSONArray entries=report.getJSONArray("sourceEntries");JSONObject found=null;
        for(int i=0;i<entries.length();i++){JSONObject entry=entries.getJSONObject(i);if("compatible".equals(entry.getJSONObject("entry").opt("symbol"))&&path.equals(entry.getJSONObject("entry").opt("path")))found=entry;}
        check(found!=null&&"observed".equals(found.opt("status")),"Actual Control native compatibility source was not linked and explored: "+entries);
        JSONArray cases=found.getJSONArray("cases");boolean forward=false,reverse=false,wildcard=false;
        for(int i=0;i<cases.length();i++){JSONObject c=cases.getJSONObject(i),input=c.getJSONObject("input");
            String a=input.getString("expected"),b=input.getString("actual");boolean wanted=a.equals("any")||b.equals("any")||a.equals(b)||a.equals("number")&&b.equals("integer");
            check("observed-completion".equals(c.opt("state"))&&c.getBoolean("output")==wanted,"Actual native Control source execution differed from its exact original boolean behavior");
            if(a.equals("number")&&b.equals("integer")&&wanted)forward=true;
            if(a.equals("integer")&&b.equals("number")&&!wanted)reverse=true;
            if(a.equals("any")&&b.equals("hello world")&&wanted)wildcard=true;
        }
        check(forward&&reverse&&wildcard&&found.getJSONArray("sourceScalarLiterals").toString().contains("number"),"Actual Control source-derived literal probes did not cover asymmetric internal compatibility");
        check(!report.getBoolean("observedOutputsEstablishIntendedCorrectness"),"Own-source observations were incorrectly promoted to general self-development competence");
        String out=System.getenv("CONTROL_JNI_OWN_SOURCE_OUTPUT");if(out!=null)Files.writeString(java.nio.file.Path.of(out),report.toString());
    }
    private static void retainedOwnedMechanism(ControlCognitionRuntime runtime)throws Exception{
        String path="native/control-intelligence/src/cognition/engineering/analysis.rs";
        var exact=source(runtime,path,"",Files.readString(java.nio.file.Path.of(path)));
        ControlCognitiveTasks work=tasks(runtime);
        String index=runtime.submitRetainedRepository("Repository integration","owner/asterion-control-self-mechanism","exact-current-rust-analysis-source",List.of(exact));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String objective="Assign every task an allowed type. Each task's expected type must be compatible with its assigned type. Return a valid assignment or report that none exists.";
        JSONObject task=await(work,runtime.submitSourceInventedMechanism(index,digest,objective)),result=task.getJSONObject("result");
        check("constraint-derived-mechanism-source-proposed".equals(result.opt("state")),"Actual original objective did not compose a new mechanism from source: "+result.opt("contract"));
        JSONObject contract=result.getJSONObject("contract"),predicate=contract.getJSONArray("predicates").getJSONObject(0);
        check(contract.getBoolean("sourcePredicateAcquiredNotInvented")&&predicate.getJSONObject("sourceIdentity").getJSONObject("entry").getString("symbol").equals("compatible"),"Native source selection did not identify original source relation");
        check(predicate.getJSONObject("sourceIdentity").getJSONArray("sourceClosure").toString().contains(path)&&result.getJSONObject("program").getJSONObject("functions").keySet().stream().anyMatch(k->k.startsWith("linked_")),"Original source relation was not actually composition-linked into new mechanism");
        check(result.getJSONObject("nativeProspectiveAssessment").getBoolean("allSelectedProspectiveCasesPassed")&&!result.getBoolean("publicationAuthorized"),"Actual composed mechanism did not qualify its prospective behavior or exceeded current authorization");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("new computational mechanism"),"Elysium did not surface actual source-derived mechanism");
        JSONObject held=new JSONObject(Files.readString(java.nio.file.Path.of("tests/native_control/fixtures/control-owned-mechanism-independent-cases.json")));
        JSONArray cases=held.getJSONArray("groups").getJSONObject(0).getJSONArray("cases");JSONObject nativeResults=new JSONObject();
        JSONObject grant=new JSONObject().put("steps",65536).put("memoryBytes",128L<<20).put("primitiveWork",5000000);
        for(int j=0;j<cases.length();j++){
            JSONObject test=cases.getJSONObject(j);
            JSONObject r=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("requestId","owned-source-native-"+j).put("program",result.getJSONObject("program")).put("input",new JSONObject().put("problem",test.getJSONObject("problem"))).put("grant",grant));
            while("suspended".equals(r.opt("state"))){
                r=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.program.resume").put("requestId","owned-source-native-"+j).put("checkpoint",r.getJSONObject("checkpoint")).put("grant",grant));
            }
            check("completed".equals(r.opt("state")),"Actual acquired-source mechanism did not complete independent case "+test.opt("id"));
            nativeResults.put(test.getString("id"),r.get("result"));
        }
        String out=System.getenv("CONTROL_JNI_OWNED_MECHANISM_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("source mechanism output required");
        Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("mechanisms",new JSONArray().put(result)).put("nativeHeld",new JSONObject().put(result.getString("mechanismDigest"),nativeResults)).toString());
    }
    private static void reviseActualRenderedInterfaces()throws Exception{
        JSONArray prior=new JSONArray(Files.readString(java.nio.file.Path.of(System.getenv("CONTROL_JNI_INTERFACE_PRIOR"))));
        JSONObject measured=new JSONObject(Files.readString(java.nio.file.Path.of(System.getenv("CONTROL_JNI_INTERFACE_RENDER_EVIDENCE"))));
        JSONArray evidence=measured.getJSONArray("results"),outputs=new JSONArray();
        check(measured.getBoolean("actualChromiumRendered")&&evidence.length()==prior.length(),"Exact actual browser render evidence required");
        for(int i=0;i<prior.length();i++){
            JSONObject original=prior.getJSONObject(i),observed=evidence.getJSONObject(i);
            check(original.getString("originalMechanismDigest").equals(observed.getString("mechanismDigest")),"Actual render evidence mechanism mismatch");
            JSONObject r=NativeControlKernel.call(new JSONObject().put("operation","cognition.engineering.interface.revise").put("requestId","actual-visual-interface-revision-"+i).put("interface",original).put("renderEvidence",observed).put("grant",new JSONObject().put("memoryBytes",128L<<20)));
            check("native-interface-revision-proposed".equals(r.opt("state"))&&r.getJSONArray("sourceChanges").length()>0&&r.getJSONArray("renderDerivedRevisionReasons").length()>0,"Native measured interface correction not established: "+r.opt("state")+" "+r.opt("error"));
            check(original.getJSONObject("program").toString().equals(r.getJSONObject("program").toString())&&!r.getBoolean("sourceMechanismChanged")&&!r.getBoolean("publicationAuthorized"),"Interface correction altered original mechanism or exceeded authorization");
            outputs.put(r);
        }
        String out=System.getenv("CONTROL_JNI_INTERFACE_REVISION_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("interface revision source output required");Files.writeString(java.nio.file.Path.of(out),outputs.toString());
    }
    private static void retainedGraphRecurrence(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={
            "Create an incremental dependency graph. Each task has duration and predecessors. Derive finish as duration plus maximum of finish over predecessors with empty zero. Reject unknown predecessor references and cycles. Recompute affected tasks after updates. Preserve state between sessions.",
            "Create an incremental dependency graph. Each assembly has expense and dependencies. Derive total as expense plus sum of total over dependencies with empty zero. Reject unknown dependency references and cycles. Recompute affected assemblies after updates. Preserve state between sessions."
        };
        if("1".equals(System.getenv("CONTROL_JNI_GRAPH_COMPOSED")))objectives=new String[]{
            "Create an incremental dependency graph. Each relay has input and parents. Derive output as (input times 3) plus maximum of output over parents minus (minimum of output over parents times 2) with empty zero. Reject unknown references and cycles. Recompute affected relays after updates. Preserve state between sessions.",
            "Build a dependency graph. Every package has a price and inputs. A package's total equals its price plus (sum of total among its inputs times 2). If there are no inputs, use zero for the aggregate. Reject missing references and cyclic dependencies. Only recalculate affected packages after updates, and retain state across restarts."
        };
        if("1".equals(System.getenv("CONTROL_JNI_GRAPH_BOUNDS")))objectives=new String[]{
            "Create an incremental dependency graph. Each work has duration and prerequisites. The start must be at least every finish among prerequisites. Choose the smallest valid start. If there are no prerequisites use zero for the start. The finish equals start plus duration. Reject missing references and cyclic dependencies. Recompute affected work after changes. Retain state across restarts.",
            "Build a dependency graph. Every node has base and links. The ceiling must be at least every value among links. Choose the smallest valid ceiling. If there are no links use zero for the ceiling. The floor must be at most every value among links. Choose the largest valid floor. If there are no links use one for the floor. The value equals base plus ceiling minus (floor times 2). Reject missing references and cyclic dependencies. Recompute affected nodes after updates. Retain state across restarts."
        };
        JSONArray generated=new JSONArray();java.util.Set<String> operations=new java.util.HashSet<>();
        for(String goal:objectives){JSONObject task=await(tasks(runtime),runtime.submitInventedMechanism(goal)),result=task.getJSONObject("result");
            check("native-incremental-graph-source-proposed".equals(result.opt("state")),"Actual original dependency recurrence did not construct new program: "+result.opt("contract")+" "+result.opt("failedCase"));
            check(operations.add(result.getJSONObject("contract").getString("aggregate"))&&result.getJSONArray("nativeGeneratedGraphScenarios").length()==6&&result.getJSONArray("generatedFiles").length()==4,"Distinct original operator and prospective graph scenarios not established");
            check(!result.getBoolean("publicationAuthorized")&&!result.getBoolean("externalEffectsAuthorized"),"Graph source scope changed");generated.put(result);
        }
        String out=System.getenv("CONTROL_JNI_GRAPH_RECURRENCE_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("original graph output required");
        Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("mechanisms",generated).toString());
    }
    private static JSONObject featureFixture(String partition)throws Exception{
        JSONArray rows=new JSONArray();int[] v={-2,-1,1,2};
        for(int i=0;i<v.length;i++)for(int j=0;j<v.length;j++)rows.put(new JSONObject().put("groupId",partition+"-"+i+"-"+j)
            .put("features",new JSONArray().put(v[i]).put(v[j])).put("labels",new JSONArray().put(v[i]>0?1:0).put(i==0&&j==0?-1:v[j]>0?1:0)));
        return new JSONObject().put("sourceRoot","original-source-feature-"+partition).put("featureIdentity","original-two-feature-fixture")
            .put("featureCount",2).put("labels",new JSONArray().put("left").put("right")).put("rows",rows);
    }
    private static void retainedNativeFeatureLearning(ControlCognitionRuntime runtime)throws Exception{
        JSONObject request=new JSONObject().put("operation","cognition.induction.feature_fit").put("fit",featureFixture("fit")).put("selection",featureFixture("selection"))
            .put("regularizations",new JSONArray().put(.01).put(.1)).put("grant",new JSONObject().put("classWork",1));
        String id=runtime.submit(new JSONObject().put("objective","Acquire an original typed feature classifier from disjoint observed source groups").put("request",request));
        JSONObject task=await(tasks(runtime),id),result=task.getJSONObject("result");
        check("native-fit-candidate-selected".equals(result.optString("state"))&&result.getBoolean("actualNativeFit")&&!result.getBoolean("heldOpened")&&!result.getBoolean("successorActivated"),"Actual retained native source fitting did not produce an isolated selected model: "+result);
        check(result.getJSONArray("selectionCandidates").length()==4,"Native fit did not independently compare both model families and regularizations");
        JSONObject held=new JSONObject().put("operation","cognition.induction.feature_assess").put("model",result.getJSONObject("model")).put("held",featureFixture("held"));
        String assessment=runtime.submit(new JSONObject().put("objective","Independently assess the exact acquired native candidate on original held source groups").put("request",held));
        JSONObject assessed=await(tasks(runtime),assessment).getJSONObject("result");
        check(assessed.getBoolean("actualNativeHeldAssessment")&&assessed.getBoolean("fitSelectionHeldGroupsDisjoint")&&!assessed.getBoolean("heldParametersUpdated")&&!assessed.getBoolean("successorActivated"),"Native assessment changed candidate or source scope");
        check(assessed.getJSONObject("held").getDouble("macroRocAuc")==1.0&&assessed.getJSONObject("held").getInt("knownLabelPairs")==31,"Native held validation misclassified the independent behavioral fixture");
        String output=System.getenv("CONTROL_JNI_NATIVE_FEATURE_LEARNING_OUTPUT");if(output==null)throw new IllegalArgumentException("native feature evidence output required");
        Files.writeString(java.nio.file.Path.of(output),new JSONObject().put("fit",result).put("held",assessed).toString());
    }
    private static String hashFile(java.nio.file.Path path)throws Exception{
        var digest=java.security.MessageDigest.getInstance("SHA-256");try(var in=Files.newInputStream(path)){byte[] buffer=new byte[65536];int read;while((read=in.read(buffer))>=0)if(read>0)digest.update(buffer,0,read);}
        return java.util.HexFormat.of().formatHex(digest.digest());
    }
    private static JSONObject actualCandidateCompilerObservation(JSONObject original,JSONObject candidate,String javac,String dependency)throws Exception{
        java.nio.file.Path root=Files.createTempDirectory("control-actual-compiler-continuation-"),src=root.resolve("source"),classes=root.resolve("classes");Files.createDirectories(classes);
        try{
            java.util.LinkedHashMap<String,String> all=new java.util.LinkedHashMap<>();JSONArray originalFiles=original.getJSONObject("snapshot").getJSONArray("files");
            for(int i=0;i<originalFiles.length();i++){JSONObject f=originalFiles.getJSONObject(i);String source=f.getString("source");if(!hashText(source).equals(f.getString("sha256")))throw new SecurityException("original source fixture changed");all.put(f.getString("path"),source);}
            JSONArray changed=candidate.getJSONArray("candidateFiles");for(int i=0;i<changed.length();i++){JSONObject f=changed.getJSONObject(i);String path=f.getString("path"),source=f.getString("source");
                if(!all.containsKey(path)||!hashText(all.get(path)).equals(f.getString("beforeSha256"))||!hashText(source).equals(f.getString("sha256")))throw new SecurityException("candidate source pin changed");all.put(path,source);}
            String toolHash=hashFile(java.nio.file.Path.of(javac)),artifactHash=hashFile(java.nio.file.Path.of(dependency));JSONArray signatures=original.getJSONArray("dependencySignatures");
            for(int i=0;i<signatures.length();i++)if(!artifactHash.equals(signatures.getJSONObject(i).getString("artifactSha256")))throw new SecurityException("candidate compiler dependency artifact changed");
            java.util.ArrayList<String> cmd=new java.util.ArrayList<>(List.of(javac,"--release","17","-cp",dependency,"-d",classes.toString()));JSONObject pins=new JSONObject();
            for(var entry:all.entrySet()){java.nio.file.Path rel=java.nio.file.Path.of(entry.getKey());java.nio.file.Path file=src.resolve(rel).normalize();
                if(rel.isAbsolute()||!file.startsWith(src)||!rel.equals(rel.normalize()))throw new SecurityException("noncanonical source path");Files.createDirectories(file.getParent());Files.writeString(file,entry.getValue());cmd.add(file.toString());pins.put(entry.getKey(),hashText(entry.getValue()));}
            Process process=new ProcessBuilder(cmd).redirectErrorStream(true).start();
            String diagnostic=new String(process.getInputStream().readAllBytes(),java.nio.charset.StandardCharsets.UTF_8);int exit=process.waitFor();
            return new JSONObject().put("compiler","javac").put("compilerArtifactSha256",toolHash).put("dependencyArtifactSha256s",new JSONArray().put(artifactHash))
                .put("exitCode",exit).put("diagnosticText",diagnostic).put("diagnosticSha256",hashText(diagnostic)).put("sourcePins",pins);
        }finally{try(var files=Files.walk(root)){for(java.nio.file.Path path:files.sorted(java.util.Comparator.reverseOrder()).toList())Files.deleteIfExists(path);}}
    }
    private static void retainedCompilerFeedback(ControlCognitionRuntime runtime)throws Exception{
        String path=System.getenv("CONTROL_JNI_COMPILER_FEEDBACK_INPUT"),out=System.getenv("CONTROL_JNI_COMPILER_FEEDBACK_OUTPUT");
        if(path==null||out==null)throw new IllegalArgumentException("actual compiler feedback paths required");
        JSONArray requests=new JSONArray(Files.readString(java.nio.file.Path.of(path))),results=new JSONArray(),assessments=new JSONArray();
        String javac=System.getenv("CONTROL_JNI_COMPILER_FEEDBACK_JAVAC");JSONArray classpaths=new JSONArray(System.getenv("CONTROL_JNI_COMPILER_FEEDBACK_CLASSPATHS"));if(javac==null||classpaths.length()!=requests.length())throw new IllegalArgumentException("actual authorized test compiler paths required");
        for(int i=0;i<requests.length();i++){
            JSONObject request=requests.getJSONObject(i),snapshot=request.getJSONObject("snapshot"),observation=request.getJSONObject("compilerObservation");
            JSONArray files=snapshot.getJSONArray("files");java.util.ArrayList<ControlRepositoryAcquisition.Selection> sources=new java.util.ArrayList<>();
            for(int j=0;j<files.length();j++){JSONObject file=files.getJSONObject(j);sources.add(source(runtime,file.getString("path"),null,file.getString("source")));}
            String index=runtime.submitRetainedRepository("Repository integration",snapshot.getString("repositoryId"),snapshot.getString("revision"),sources);
            JSONObject indexed=await(tasks(runtime),index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
            JSONObject invalid=new JSONObject(observation.toString());invalid.getJSONObject("sourcePins").put(files.getJSONObject(0).getString("path"),"0".repeat(64));
            boolean rejected=false;try{runtime.submitRepositoryCompilerRepair(index,digest,request.getString("objective"),invalid,request.getJSONArray("dependencySignatures"));}catch(SecurityException expected){rejected=true;}
            check(rejected,"compiler feedback incorrectly accepted changed original source");
            String task=runtime.submitRepositoryCompilerRepair(index,digest,request.getString("objective"),observation,request.getJSONArray("dependencySignatures"));
            JSONObject result=await(tasks(runtime),task).getJSONObject("result");
            check("compiler-guided-source-candidate".equals(result.opt("state")),"Actual compiler feedback Work did not derive isolated source: "+result.toString());
            int errors=observation.getString("diagnosticText").split(": error:",-1).length-1;
            check(result.getJSONArray("sourceAdaptations").length()==errors&&result.getJSONArray("candidateFiles").length()==errors&&result.getJSONArray("unresolvedDiagnostics").length()==0,"Actual native feedback did not encompass both original defects");
            check(!result.getBoolean("publicationAuthorized")&&!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("candidateCompilerReexecutionObserved"),"Compiler source proposal falsely claims execution or authority");
            results.put(result);
            java.util.HashSet<String> seenSource=new java.util.HashSet<>();
            while("compiler-guided-source-candidate".equals(result.optString("state"))){
                String priorDigest=ControlCognitiveTasks.requestSha256(result);
                check(seenSource.add(ControlCognitiveTasks.requestSha256(new JSONObject().put("candidateFiles",result.getJSONArray("candidateFiles")))),"Repeated isolated source candidate was not stopped");
                JSONObject observed=actualCandidateCompilerObservation(request,result,javac,classpaths.getString(i));
                JSONObject stale=new JSONObject(observed.toString());stale.getJSONObject("sourcePins").put(files.getJSONObject(0).getString("path"),"0".repeat(64));
                boolean changedRejected=false;try{runtime.submitRepositoryCompilerAssessment(task,priorDigest,stale);}catch(SecurityException expected){changedRejected=true;}
                check(changedRejected,"candidate compiler receipt accepted different source bytes");
                String next=runtime.submitRepositoryCompilerAssessment(task,priorDigest,observed);
                JSONObject settled=await(tasks(runtime),next);
                if(!settled.has("result")){
                    JSONObject diagnostic=new JSONObject().put("status",settled.opt("status")).put("reason",settled.opt("reason")).put("error",settled.opt("error"));
                    try{
                        var field=ControlCognitionRuntime.class.getDeclaredField("cognition");field.setAccessible(true);ControlCognitiveStore store=(ControlCognitiveStore)field.get(runtime);
                        JSONObject exact=new JSONObject(settled.getJSONObject("request").toString());ControlRepositoryAcquisition.validateContractCurrent(tasks(runtime),store,exact);exact.put("snapshot",ControlRepositoryAcquisition.hydrate(tasks(runtime),store,exact)).put("priorCompilerCandidate",ControlRepositoryAcquisition.hydrateCompilerCandidate(tasks(runtime),store,exact)).put("grant",new JSONObject().put("memoryBytes",128L<<20));
                        JSONObject direct=NativeControlKernel.call(exact);diagnostic.put("directNativeState",direct.opt("state")).put("directNativeError",direct.opt("error"));
                    }catch(Exception failure){diagnostic.put("diagnosticExceptionType",failure.getClass().getSimpleName()).put("diagnosticException",String.valueOf(failure.getMessage()));}
                    throw new AssertionError("candidate receipt retained execution failed: "+diagnostic);
                }
                JSONObject assessed=settled.getJSONObject("result");
                check(assessed.getBoolean("hostCompilerObservationVerifiedAgainstExactCandidatePins")&&!assessed.getBoolean("nativeInvokedCompiler")&&!assessed.getBoolean("publicationAuthorized")&&!assessed.getBoolean("originalSnapshotModified"),"compiler feedback continuation lost authority or evidence boundary");
                task=next;result=assessed;
            }
            check("compiler-guided-source-candidate-compiled".equals(result.opt("state"))&&result.getBoolean("candidateCompilationSucceeded")&&result.getBoolean("candidateCompilerReexecutionObserved")&&!result.getBoolean("independentBehaviorEstablished"),"Actual retained Work did not close the compiler recheck loop: "+result.toString());
            assessments.put(result);

        }
        Files.writeString(java.nio.file.Path.of(out),results.toString());Files.writeString(java.nio.file.Path.of(out+".assessments.json"),assessments.toString());
    }
    private static void retainedResourceEffectPipeline(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={
            "Create a persistent background transfer lifecycle. When a new transfer is submitted it begins queued. When a queued transfer starts it becomes running. When a running transfer succeeds it becomes completed. When a running transfer fails it becomes retryable. When a running transfer is interrupted it becomes retryable. When a retryable transfer retries it becomes queued. When a queued transfer cancels it becomes cancelled. When a running transfer cancels it becomes cancelled. While running, retrieve bytes from the supplied HTTP URL. Atomically store received bytes in the supplied destination file. Run background resource processing concurrently. Preserve state between sessions. Return current state and event history.",
            "Create a persistent background archive lifecycle. When a new archive is requested it begins waiting. When a waiting archive starts it becomes fetching. When a fetching archive succeeds it becomes stored. When a fetching archive fails it becomes faulted. When a fetching archive is interrupted it becomes faulted. When a faulted archive retries it becomes waiting. When a waiting archive cancels it becomes discarded. When a fetching archive cancels it becomes discarded. While fetching, read bytes from the supplied HTTP URL. Atomically persist received bytes in the supplied destination file. Run background resource processing concurrently. Preserve state between sessions. Return current state and event history."
        };
        JSONArray generated=new JSONArray(),interfaces=new JSONArray();java.util.Set<String> graphs=new java.util.HashSet<>();
        for(String goal:objectives){
            JSONObject task=await(tasks(runtime),runtime.submitInventedMechanism(goal)),result=task.getJSONObject("result");
            check("native-lifecycle-source-proposed".equals(result.opt("state")),"Actual original goal did not reach new resource mechanism: "+result.opt("contract"));
            JSONObject contract=result.getJSONObject("contract"),effect=contract.getJSONObject("effectPipeline"),provenance=result.getJSONObject("provenance");
            check(effect.getJSONArray("dataflow").length()==2&&graphs.add(effect.getString("originalActiveState"))&&provenance.getBoolean("effectPipelineDerivedFromOriginalObjective"),"Original effect dataflow and novel lifecycle binding not established");
            check(result.getJSONArray("generatedFiles").length()==5&&!result.getBoolean("externalEffectsAuthorized")&&!provenance.getBoolean("hostExecutionObserved"),"Generated source IO scope or provenance lost");
            generated.put(result);
            if("1".equals(System.getenv("CONTROL_JNI_LIFECYCLE_INTERFACE"))){
                JSONObject app=await(tasks(runtime),runtime.submitInventedInterface(goal)).getJSONObject("result");
                check("native-lifecycle-interface-source-proposed".equals(app.opt("state")),"Actual original goal did not reach Android lifecycle interface: "+app.opt("state")+" "+app.opt("error"));
                check(result.getString("mechanismDigest").equals(app.getString("originalMechanismDigest"))&&app.getJSONObject("interfacePlan").getString("title").toLowerCase().contains(contract.getString("originalEntity")),"Interface not composed from original native graph");
                check(app.getJSONArray("generatedFiles").length()==9&&!app.getBoolean("externalEffectsAuthorized")&&!app.getBoolean("publicationAuthorized"),"Android source scope or generated file inventory changed");
                interfaces.put(app);
            }
        }
        String out=System.getenv("CONTROL_JNI_RESOURCE_PIPELINE_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("resource effect source output required");Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("mechanisms",generated).put("interfaces",interfaces).toString());
    }
    private static void retainedInventedLifecycle(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={
            "Create a persistent background transfer lifecycle. When a new transfer is submitted it begins queued. When a queued transfer starts it becomes running. When a running transfer succeeds it becomes completed. When a running transfer fails it becomes retryable. When a retryable transfer retries it becomes queued. When a queued transfer cancels it becomes cancelled. When a running transfer cancels it becomes cancelled. Preserve state between sessions. Return current state and event history.",
            "Create a persistent background manuscript lifecycle. When a new manuscript is received it begins draft. When a draft manuscript is submitted it becomes review. When a review manuscript is accepted it becomes accepted. When a review manuscript is returned it becomes revision. When a revision manuscript is resubmitted it becomes review. When an accepted manuscript is archived it becomes archived. When a draft manuscript is withdrawn it becomes discarded. Preserve state between sessions. Return current state and event history."
        };
        JSONArray generated=new JSONArray();java.util.Set<String> graphs=new java.util.HashSet<>();
        for(String goal:objectives){
            JSONObject task=await(tasks(runtime),runtime.submitInventedMechanism(goal)),result=task.getJSONObject("result");
            check("native-lifecycle-source-proposed".equals(result.opt("state")),"Actual original objective did not invent an event lifecycle: "+result.opt("contract"));
            JSONObject contract=result.getJSONObject("contract"),provenance=result.getJSONObject("provenance");
            check(graphs.add(contract.getJSONArray("states").toString())&&provenance.getBoolean("workerArchitectureDerivedFromOriginalObjective")&&!provenance.getBoolean("predefinedApplicationFrameworkUsed")&&result.getJSONArray("generatedFiles").length()==3,"Distinct original lifecycle graph or background architecture not established");
            check(!result.getBoolean("publicationAuthorized")&&!result.getBoolean("originalSnapshotModified")&&!provenance.getBoolean("hostExecutionObserved"),"Generated lifecycle candidate exceeded current authority or misrepresented host execution");
            JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
            check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("durable event-lifecycle"),"Elysium did not surface actual native lifecycle construction");
            generated.put(result);
        }
        // Independent source-authored event trace evaluation begins after both
        // new mechanisms and their worker source are generated.
        JSONObject held=new JSONObject(Files.readString(java.nio.file.Path.of("tests/native_control/fixtures/control-lifecycle-independent-cases.json")));
        JSONArray groups=held.getJSONArray("groups");JSONObject all=new JSONObject();
        JSONObject grant=new JSONObject().put("steps",65536).put("memoryBytes",128L<<20).put("primitiveWork",5000000);
        for(int m=0;m<generated.length();m++){
            JSONObject mechanism=generated.getJSONObject(m),group=null;
            for(int j=0;j<groups.length();j++)if(mechanism.getString("originalObjective").equals(groups.getJSONObject(j).opt("objective")))group=groups.getJSONObject(j);
            check(group!=null,"Independent original lifecycle trace evidence absent");JSONArray cases=group.getJSONArray("cases");JSONObject nativeResults=new JSONObject();
            for(int i=0;i<cases.length();i++){
                JSONObject test=cases.getJSONObject(i),problem=new JSONObject().put("prior",JSONObject.NULL).put("events",test.getJSONArray("events"));
                JSONObject r=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("requestId","original-lifecycle-held-"+m+"-"+i).put("program",mechanism.getJSONObject("program")).put("input",new JSONObject().put("problem",problem)).put("grant",grant));
                while("suspended".equals(r.opt("state")))r=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.program.resume").put("requestId","original-lifecycle-held-"+m+"-"+i).put("checkpoint",r.getJSONObject("checkpoint")).put("grant",grant));
                check("completed".equals(r.opt("state")),"Native generated lifecycle did not execute independent trace "+test.opt("id"));
                nativeResults.put(test.getString("id"),r.get("result"));
            }
            all.put(mechanism.getString("mechanismDigest"),nativeResults);
        }
        String out=System.getenv("CONTROL_JNI_LIFECYCLE_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("lifecycle source output required");Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("lifecycles",generated).put("nativeHeld",all).toString());
    }
    private static void retainedSemanticExpressionMechanism(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={
            "Assign every order an allowed quantity. Each assignment is valid when assigned value times price plus fee is at most budget and assigned value is at least minimum. Return a valid assignment or report that none exists.",
            "Assign every sample an allowed number. Each assignment is valid when assigned value minus offset is at least threshold or assigned value times factor is at most ceiling. Return a valid assignment or report that none exists."
        };
        JSONArray generatedMechanisms=new JSONArray();
        for(String objective:objectives){
            JSONObject task=await(tasks(runtime),runtime.submitInventedMechanism(objective)),result=task.getJSONObject("result");
            check("constraint-derived-mechanism-source-proposed".equals(result.opt("state")),"Actual original expression objective did not invent a typed mechanism: "+result.opt("contract"));
            JSONObject contract=result.getJSONObject("contract"),predicate=contract.getJSONArray("predicates").getJSONObject(0),provenance=result.getJSONObject("provenance");
            check(provenance.getBoolean("predicateDerivedFromOriginalObjective")&&!provenance.getBoolean("sourcePredicateAcquiredNotInvented")&&!provenance.getBoolean("domainSpecificImplementationTemplateCopied"),"Source-free inferred operator misrepresented as acquired or domain template");
            check(predicate.getJSONArray("argumentBindings").length()==5&&result.getJSONObject("nativeProspectiveAssessment").getBoolean("allSelectedProspectiveCasesPassed"),"Native compound arithmetic and Boolean relation was not composed and evaluated");
            generatedMechanisms.put(result);
        }
        check(!generatedMechanisms.getJSONObject(0).getJSONObject("contract").getJSONArray("predicates").getJSONObject(0).getJSONObject("originalSemanticExpression").toString().equals(generatedMechanisms.getJSONObject(1).getJSONObject("contract").getJSONArray("predicates").getJSONObject(0).getJSONObject("originalSemanticExpression").toString()),"Unfamiliar original expression transfer did not generate distinct operator semantics");
        // Open independent author cases only after both source mechanisms exist.
        JSONObject held=new JSONObject(Files.readString(java.nio.file.Path.of("tests/native_control/fixtures/control-semantic-expression-independent-cases.json")));
        JSONArray groups=held.getJSONArray("groups");JSONObject allNative=new JSONObject();
        JSONObject grant=new JSONObject().put("steps",65536).put("memoryBytes",128L<<20).put("primitiveWork",5000000);
        for(int m=0;m<generatedMechanisms.length();m++){
            JSONObject result=generatedMechanisms.getJSONObject(m),predicate=result.getJSONObject("contract").getJSONArray("predicates").getJSONObject(0);
            JSONObject group=null;for(int g=0;g<groups.length();g++)if(result.getString("originalObjective").equals(groups.getJSONObject(g).opt("objective")))group=groups.getJSONObject(g);
            check(group!=null,"Independent original expression assessment missing");JSONArray cases=group.getJSONArray("cases");JSONObject nativeResults=new JSONObject();
            for(int i=0;i<cases.length();i++){
                JSONObject row=cases.getJSONObject(i),problem=new JSONObject(row.getJSONObject("problem").toString());
                problem.put(predicate.getString("relationField"),problem.remove(group.getString("relationPlaceholder")));
                JSONObject r=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("requestId","semantic-expression-independent-"+m+"-"+i).put("program",result.getJSONObject("program")).put("input",new JSONObject().put("problem",problem)).put("grant",grant));
                while("suspended".equals(r.opt("state")))r=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.program.resume").put("requestId","semantic-expression-independent-"+m+"-"+i).put("checkpoint",r.getJSONObject("checkpoint")).put("grant",grant));
                check("completed".equals(r.opt("state")),"Native generated predicate did not execute on independent objective case "+row.opt("id"));
                nativeResults.put(row.getString("id"),r.get("result"));
            }
            allNative.put(result.getString("mechanismDigest"),nativeResults);
        }
        String out=System.getenv("CONTROL_JNI_SEMANTIC_EXPRESSION_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("semantic mechanism output required");
        Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("mechanisms",generatedMechanisms).put("nativeHeld",allNative).toString());
        JSONObject interfaceTask=await(tasks(runtime),runtime.submitInventedInterface(objectives[0])),generated=interfaceTask.getJSONObject("result");
        check("native-interactive-source-proposed".equals(generated.opt("state"))&&generated.getJSONObject("interfacePlan").getString("memberDomainKind").equals("integer")&&generated.getJSONObject("interfacePlan").getJSONArray("relations").getJSONObject(0).getJSONArray("arguments").length()==5,"Native interface did not derive typed input components for previously unavailable predicate");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(interfaceTask));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("interactive application"),"Elysium did not surface actual inferred interface");
        String interfaceOut=System.getenv("CONTROL_JNI_SEMANTIC_EXPRESSION_INTERFACE_OUTPUT");if(interfaceOut==null||interfaceOut.isBlank())throw new IllegalArgumentException("semantic interface output required");
        Files.writeString(java.nio.file.Path.of(interfaceOut),new JSONArray().put(generated).toString());
    }
    private static void retainedInventedInterfaces(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={"Arrange all deployment steps so each prerequisite appears before its dependent. Return a valid order or report that none exists.","Assign every region an allowed color. Adjacent regions must have different colors. Return a valid assignment or report that none exists."};
        JSONArray outputs=new JSONArray();java.util.Set<String> layouts=new java.util.HashSet<>();
        for(String objective:objectives){JSONObject task=await(tasks(runtime),runtime.submitInventedInterface(objective));JSONObject result=task.getJSONObject("result");
            check("native-interactive-source-proposed".equals(result.opt("state")),"Actual original objective did not reach independent-of-framework interface composition: "+result.opt("contract"));
            JSONObject plan=result.getJSONObject("interfacePlan");
            check(objective.equals(plan.opt("originalObjective"))&&layouts.add(plan.getString("layout"))&&plan.getJSONObject("visualIdentity").getDouble("accentWhiteContrast")>=4.5,"Interface design composition did not follow actual distinct information structure or contrast");
            check("local asynchronous worker".equals(plan.getJSONObject("executionArchitecture").opt("mode"))&&result.getJSONArray("generatedFiles").length()==7&&!result.getJSONObject("provenance").getBoolean("actualRenderObserved"),"Generated interface lacked actual cross-language/worker source or confused rendering evidence");
            JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
            check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("interactive application"),"Elysium did not surface actual generated interface composition");
            outputs.put(result);
        }
        String out=System.getenv("CONTROL_JNI_INVENTED_INTERFACES_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("interface source output required");Files.writeString(java.nio.file.Path.of(out),outputs.toString());
    }
    private static void retainedInventedMechanisms(ControlCognitionRuntime runtime)throws Exception{
        String[] objectives={"Arrange all deployment steps so each prerequisite appears before its dependent. Return a valid order or report that none exists.","Assign every region an allowed color. Adjacent regions must have different colors. Return a valid assignment or report that none exists."};
        JSONArray outputs=new JSONArray();java.util.Set<String> digests=new java.util.HashSet<>();
        for(String objective:objectives){JSONObject task=await(tasks(runtime),runtime.submitInventedMechanism(objective));JSONObject result=task.getJSONObject("result");
            check("constraint-derived-mechanism-source-proposed".equals(result.opt("state")),"Actual natural objective did not reach independent-of-framework mechanism construction: "+result.opt("contract"));
            JSONObject provenance=result.getJSONObject("provenance");check(objective.equals(result.opt("originalObjective"))&&!provenance.getBoolean("predefinedApplicationFrameworkUsed")&&!provenance.getBoolean("domainSpecificImplementationTemplateCopied")&&!provenance.getBoolean("hostExecutionObserved"),"Generated mechanism lost original objective or confused reuse with host execution");
            check(digests.add(result.getString("mechanismDigest"))&&result.getJSONArray("generatedFiles").length()==2&&result.getJSONObject("program").getJSONObject("functions").has("search"),"Native source did not contain newly generated recursive mechanism functions and distinct source outputs");
            JSONObject assessment=result.getJSONObject("nativeProspectiveAssessment");
            check(assessment.getJSONArray("candidateStrategies").length()==2&&assessment.getBoolean("selectedBeforeFinalEvaluation")&&assessment.getBoolean("allSelectedProspectiveCasesPassed")&&!assessment.getBoolean("independentSourceQualificationEstablished"),"Actual native Work did not autonomously evaluate and select generated mechanism strategies");

            JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
            check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("new computational mechanism"),"Elysium did not surface actual native mechanism generation");
            outputs.put(result);
        }
        // Open independent author-provided black-box cases only after the
        // original mechanisms and both sources have been constructed.
        JSONObject held=new JSONObject(Files.readString(java.nio.file.Path.of("tests/native_control/fixtures/control-invented-independent-cases.json")));
        JSONObject nativeHeld=new JSONObject();JSONArray groups=held.getJSONArray("groups");
        JSONObject grant=new JSONObject().put("steps",65536).put("memoryBytes",128L<<20).put("primitiveWork",5000000);
        for(int i=0;i<outputs.length();i++){JSONObject invented=outputs.getJSONObject(i),contract=invented.getJSONObject("contract"),nativeResults=new JSONObject();JSONArray cases=null;
            for(int j=0;j<groups.length();j++)if(contract.getString("domainMode").equals(groups.getJSONObject(j).opt("domainMode")))cases=groups.getJSONObject(j).getJSONArray("cases");
            check(cases!=null,"Independent objective data absent");
            for(int j=0;j<cases.length();j++){JSONObject test=cases.getJSONObject(j);
                JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("requestId","invented-native-"+i+"-"+j).put("program",invented.getJSONObject("program")).put("input",new JSONObject().put("problem",test.getJSONObject("problem"))).put("grant",grant));
                while("suspended".equals(result.opt("state"))){
                    JSONObject cursor=result.getJSONObject("checkpoint");check(cursor!=null,"Lost native mechanism execution cursor");
                    result=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.program.resume").put("requestId","invented-native-"+i+"-"+j).put("checkpoint",cursor).put("grant",grant));
                }
                check("completed".equals(result.opt("state")),"Actual generated native mechanism did not execute on independently authored case "+test.opt("id")+" : "+result.opt("blocker"));
                nativeResults.put(test.getString("id"),result.get("result"));
            }
            nativeHeld.put(invented.getString("mechanismDigest"),nativeResults);
        }
        String out=System.getenv("CONTROL_JNI_INVENTED_MECHANISMS_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("mechanism source output required");
        Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("mechanisms",outputs).put("nativeHeld",nativeHeld).toString());
    }
    private static void retainedOriginalPythonExceptionFrontier(ControlCognitionRuntime runtime)throws Exception{
        String root=System.getenv("CONTROL_JNI_PYTHON_EXCEPTION_SOURCE");if(root==null)throw new IllegalArgumentException("original package source required");
        var dir=java.nio.file.Path.of(root);List<ControlRepositoryAcquisition.Selection> sources=new ArrayList<>();
        for(String path:List.of("more_itertools/__init__.py","more_itertools/more.py","more_itertools/recipes.py")){
            String module=path.endsWith("__init__.py")?"more_itertools":path.replace('/','.').replace(".py","");
            sources.add(source(runtime,path,module,Files.readString(dir.resolve(path))));
        }
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","original/more-itertools","historical-source-only",sources);
        JSONObject indexed=await(work,index);String digest=indexed.getJSONObject("result").getString("snapshotDigest");
        String goal="Both modes should propagate the original input iterator exception instead of translating a valid index failure.\nfrom more_itertools import extract\nclass RecordError(ValueError):\n    pass\ndef records():\n    yield \"first\"\n    raise RecordError(\"record decoding failed\")\nfor monotonic in (False, True):\n    list(extract(records(), [1], monotonic=monotonic))\n";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&"objective-compiler-exception-frontier-proposed".equals(result.opt("state")),"Actual original Python package objective did not establish source frontier: "+result.opt("state"));
        JSONObject plan=result.getJSONObject("plan");check("extract".equals(plan.getJSONObject("entry").opt("symbol"))&&plan.getJSONArray("inferredReachableFunctions").length()==3&&plan.getJSONArray("candidateEdits").length()==4&&plan.getJSONArray("probes").length()==50,"Original source lexical and candidate frontier identity lost");
        check(!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized")&&!result.getBoolean("externalEffectsAuthorized")&&!plan.getBoolean("candidateCompileOrExecutionObserved"),"Exception frontier overstated actual execution");
        check(ControlCognitivePresentation.repositoryRepairPreview(result,1024).contains("authorized interpreter host"),"Work presentation lost original exception source frontier");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("exception-boundary"),"Elysium did not recognize retained original Python source frontier");
        String out=System.getenv("CONTROL_JNI_PYTHON_EXCEPTION_OUTPUT");if(out!=null)Files.writeString(java.nio.file.Path.of(out),result.toString());
    }
    private static void retainedOriginalBehavioralCompilerFrontier(ControlCognitionRuntime runtime)throws Exception{
        String raw="package measurement; public final class MeasureParser { public static boolean isParsable(String value){if(value.length()==0){return false;} if(value.charAt(value.length()-1)=='.'){return false;} return Character.isDigit(value.charAt(0));} }";
        var a=source(runtime,"measurement/MeasureParser.java","",raw);
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/original-measure-parser","source-only",List.of(a));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String goal="Float.parseFloat(\"7.\") returns 7.0 as expected, while MeasureParser.isParseable(\"7.\") returns false.";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&"objective-compiler-behavioral-frontier-proposed".equals(result.opt("state")),"Actual original reported behavior did not yield compiler frontier: "+result.opt("state"));
        JSONObject plan=result.getJSONObject("plan");check("isParsable".equals(plan.getJSONObject("entry").opt("symbol"))&&plan.getJSONObject("sourceRoleBinding").optBoolean("uniqueOneEditSymbolHypothesis"),"Original source declaration role was not recovered");
        check(plan.getJSONArray("candidateEdits").length()>5&&plan.getJSONArray("probes").length()>5,"Native did not construct original source alternatives and prospective behavior");
        check(!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized")&&!result.getBoolean("externalEffectsAuthorized")&&!plan.getBoolean("candidateCompileOrExecutionObserved"),"Compiler candidates overstated actual execution or authorization");
        check(ControlCognitivePresentation.repositoryRepairPreview(result,1024).contains("authorized compiler host"),"Compiler frontier did not surface through retained Work presentation");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("reported behavior"),"Elysium did not recognize retained compiler frontier");
        String out=System.getenv("CONTROL_JNI_BEHAVIORAL_COMPILER_OUTPUT");if(out!=null)Files.writeString(java.nio.file.Path.of(out),result.toString());
    }
    private static void retainedOriginalOutputComposition(ControlCognitionRuntime runtime)throws Exception{
        String title="package documents; public final class DocumentTitle { public static String display(String prefix,String name){return name;} }";
        String caller="package documents; public final class DocumentCard { public static String label(String prefix,String name){return DocumentTitle.display(prefix,name);} }";
        var a=source(runtime,"documents/DocumentTitle.java","",title);var b=source(runtime,"documents/DocumentCard.java","",caller);
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/original-document-title-composition","source-only",List.of(a,b));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String goal="The document title must return prefix followed by \": \" followed by name.";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&"objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual original composite output objective did not settle: "+result.opt("state")+" / "+result.opt("blocker"));
        JSONObject candidate=result.getJSONObject("candidate");JSONArray edits=result.getJSONArray("selectedEdits");
        check("documents/DocumentTitle.java".equals(candidate.optString("sourcePath"))&&edits.length()==1&&"original-objective-expression-construction".equals(edits.getJSONObject(0).optString("sourceNodeOperation")),"Native source output computation was not constructed: "+edits);
        check(!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized"),"Original document source candidate over-authorized");
        check(candidate.optString("replacementSource").contains("prefix")&&candidate.optString("replacementSource").contains("name")&&candidate.optString("replacementSource").contains(":"),"Candidate lost original output composition identities");
        check(ControlCognitivePresentation.repositoryRepairPreview(result,1024).contains("Native source discovery examined 2"),"Actual composed source repair not presented");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("candidate correction"),"Elysium did not recognize the newly constructed source mechanism");
    }
    private static void retainedInputDependentSourceCorrection(ControlCognitionRuntime runtime)throws Exception{
        String router="package documents; public final class DocumentDestination { public static String select(String requested,String previous,boolean available){return available ? previous : previous;} }";
        String caller="package documents; public final class DocumentReader { public static String open(String requested,String previous,boolean available){return DocumentDestination.select(requested,previous,available);} }";
        var a=source(runtime,"documents/DocumentDestination.java","",router);var b=source(runtime,"documents/DocumentReader.java","",caller);
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/original-document-destination","source-only",List.of(a,b));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String goal="The document destination must return requested when available is true. The document destination must return previous when available is false.";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&"objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual original dataflow objective repair did not settle: "+result.opt("state")+" / "+result.opt("blocker"));
        JSONObject candidate=result.getJSONObject("candidate");JSONArray edits=result.getJSONArray("selectedEdits");
        check("documents/DocumentDestination.java".equals(candidate.optString("sourcePath"))&&edits.length()==1&&"var".equals(edits.getJSONObject(0).optString("sourceNodeOperation")),"Native source reference correction not discovered: "+edits);
        check(!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized"),"Original document source candidate over-authorized");
        check(candidate.optString("replacementSource").contains("requested")&&candidate.optString("replacementSource").contains("previous"),"Candidate lost typed input field identities");
        String preview=ControlCognitivePresentation.repositoryRepairPreview(result,1024);
        check(preview.contains("Native source discovery examined 2"),"Actual native dataflow repair not presented");
        check(preview.contains("Localized source edits: 1")&&preview.contains("previous → requested")&&preview.contains("original objective")&&preview.contains("No original files were published."),"Exact original token correction and review boundary not presented: "+preview);
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("candidate correction"),"Elysium did not recognize the original dataflow correction");
    }
    private static void retainedJavaIntegerSourceCorrection(ControlCognitionRuntime runtime)throws Exception{
        String gate="package stock; public final class QuantityBoundary { public static boolean accepted(int amount){return amount > 0 && amount < 10;} }";
        String caller="package stock; public final class QuantityLabel { public static String label(int amount){return QuantityBoundary.accepted(amount)?\"accepted\":\"rejected\";} }";
        var a=source(runtime,"stock/QuantityBoundary.java","",gate);var b=source(runtime,"stock/QuantityLabel.java","",caller);
        ControlCognitiveTasks work=tasks(runtime);String indexId=runtime.submitRetainedRepository("Repository integration","owner/original-java-numeric-source-correction","source-only",List.of(a,b));
        JSONObject indexed=await(work,indexId).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        check(indexed.getJSONObject("progress").getInt("structuralProfile")==14,"Exact integer source declaration profile missing");
        JSONObject entry=new JSONObject().put("language","java").put("path","stock/QuantityBoundary.java").put("type","stock.QuantityBoundary").put("symbol","accepted").put("parameterTypes",new JSONArray().put("int"));
        JSONObject original=await(work,runtime.submitRepositoryExecution(indexId,digest,entry,new JSONObject().put("amount",0))).getJSONObject("result");
        check("repository-computed".equals(original.opt("state"))&&Boolean.FALSE.equals(original.opt("result")),"Actual original Java integer source execution did not reproduce boundary defect");
        String goal="When amount is 0, the quantity boundary must return true. When amount is 10, the quantity boundary must return true. When amount is less than 0, the quantity boundary must return false. When amount is greater than 10, the quantity boundary must return false.";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(indexId,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&"objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual original integer repository objective repair did not settle: "+result.opt("state")+" / "+result.opt("blocker"));
        JSONObject candidate=result.getJSONObject("candidate");
        check(candidate.getString("sourcePath").equals("stock/QuantityBoundary.java")&&candidate.getString("replacementSource").contains(">= 0")&&candidate.getString("replacementSource").contains("<= 10")&&result.getJSONArray("selectedEdits").length()==2,"Actual Java numeric candidate did not correct both original boundaries");
        check(!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized"),"Original integer source candidate over-authorized");
    }
    private static void retainedBlockedIndexCompactCorrection(ControlCognitionRuntime runtime)throws Exception{
        var all=new java.util.ArrayList<ControlRepositoryAcquisition.Selection>();
        String gate="package partial; public final class ReservationGate { public static boolean enter(boolean ready,boolean verified){return ready || verified;} }";
        all.add(source(runtime,"partial/ReservationGate.java","",gate));
        for(int i=0;i<16;i++){
            String name="Audit"+i;StringBuilder decoy=new StringBuilder("package partial; public final class "+name+" {");
            for(int j=0;j<12;j++)decoy.append("public static boolean retain").append(j).append("(boolean ready, boolean verified){return ready;}");
            decoy.append("}");all.add(source(runtime,"partial/"+name+".java","",decoy.toString()));
        }
        ControlCognitiveTasks work=tasks(runtime);work.setAutomaticResourceRenewal(false);
        try{
            var storeField=ControlCognitionRuntime.class.getDeclaredField("cognition");storeField.setAccessible(true);
            ControlCognitiveStore store=(ControlCognitiveStore)storeField.get(runtime);
            JSONObject original=ControlRepositoryAcquisition.request(store,"Repository integration","owner/physically-limited-source-index","original-source-selection",all)
                .put("grant",new JSONObject().put("memoryBytes",1L<<20).put("work",128));
            // Test-only invocation of the same private retained submission
            // boundary using an actual validated source selection. No fake
            // source index, result, cursor or authorization is introduced.
            var submit=ControlCognitionRuntime.class.getDeclaredMethod("submit",JSONObject.class,boolean.class,boolean.class);submit.setAccessible(true);
            String id=(String)submit.invoke(runtime,new JSONObject().put("objective","Index complete exact original source selection").put("request",original),false,true);
            JSONObject blocked=await(work,id),index=blocked.getJSONObject("result");
            check("blocked".equals(blocked.opt("status"))&&"suspended".equals(index.opt("state"))&&Boolean.FALSE.equals(index.opt("complete"))&&index.getJSONArray("sourceManifest").length()==all.size(),"Original full index did not actually reach a physical resource boundary: "+index.opt("state")+" / "+index.opt("blocker"));
            String objective="When ready is false, the reservation gate must return false. When verified is false, the reservation gate must return false. When ready is true and verified is true, the reservation gate must return true.";
            String correction=runtime.submitRepositoryObjectiveRepair(id,index.getString("snapshotDigest"),objective);
            work.setAutomaticResourceRenewal(true);
            JSONObject task=await(work,correction),result=task.getJSONObject("result");
            check(Boolean.TRUE.equals(task.getJSONObject("request").opt("nativeDiscoveryFromPartialIndex"))&&!task.getJSONObject("request").has("entries"),"Host substituted a new original source scope");
            check("objective-derived-isolated-repair-proposed".equals(result.opt("state"))&&"partial/ReservationGate.java".equals(result.getJSONObject("candidate").optString("sourcePath")),"Compact repair did not use the exact blocked original source selection: "+result.opt("state")+" / "+result.opt("blocker"));
            JSONObject parentNow=work.task(id);
            check(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",blocked.getJSONObject("request").getJSONArray("repositoryReferences"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("value",parentNow.getJSONObject("request").getJSONArray("repositoryReferences"))))&&!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized"),"Original blocked source selection or repository changed");
        }finally{work.setAutomaticResourceRenewal(true);}
    }
    private static void retainedAutodiscoveredSourceRepair(ControlCognitionRuntime runtime)throws Exception{
        String gate="package warehouse; public final class StockBoundary { public static boolean admit(boolean available,boolean verified,boolean requested){return available || verified || requested;} }";
        String caller="package warehouse; public final class StockLabel { public static String label(boolean available,boolean verified,boolean requested){return StockBoundary.admit(available,verified,requested)?\"reserved\":\"rejected\";} }";
        String decoy="package warehouse; public final class StockAudit { public static boolean retain(boolean available,boolean verified,boolean requested){return available;} }";
        var a=source(runtime,"warehouse/StockBoundary.java","",gate);var b=source(runtime,"warehouse/StockLabel.java","",caller);var c=source(runtime,"warehouse/StockAudit.java","",decoy);
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/stock-original-source-discovery","exact-original",List.of(a,b,c));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String goal="When available is false, the stock boundary must return false. When verified is false, the stock boundary must return false. When requested is false, the stock boundary must return false. When available is true and verified is true and requested is true, the stock boundary must return true.";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check(!task.getJSONObject("request").has("entries")&&!task.getJSONObject("request").has("repositoryObjectiveFocus"),"Host substituted a selected source entry list");
        check("objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual native entry discovery did not resolve: "+result.opt("state")+" / "+result.opt("blocker")+" / "+result.opt("detail"));
        JSONObject discovery=result.getJSONObject("entryDiscovery"),candidate=result.getJSONObject("candidate");
        check(!discovery.getBoolean("ownerSuppliedEntryPoints")&&discovery.getInt("admittedTypedEntries")==3&&discovery.getJSONArray("selectedEntries").length()==1&&"admit".equals(discovery.getJSONArray("selectedEntries").getJSONObject(0).optString("symbol")),"Native source function discovery identity incorrect");
        check(candidate.getString("sourcePath").equals("warehouse/StockBoundary.java")&&result.getJSONArray("selectedEdits").length()==2&&!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("publicationAuthorized"),"Incorrect isolated correction or source authorization");
        check(ControlCognitivePresentation.repositoryRepairPreview(result,1024).contains("Native source discovery examined 3"),"Actual native discovery result not presented");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("candidate correction"),"Elysium did not recognize the original no-entry candidate");
    }
    private static void retainedCompoundObjectiveRepair(ControlCognitionRuntime runtime)throws Exception{
        String range="package policy\nfun validRange(value: Int): Boolean = value > 0 && value < 10\n";
        String message="package ui\nimport policy.validRange\nfun message(value: Int): String = if (validRange(value)) \"accepted\" else \"rejected\"\n";
        String route="package service\nimport policy.validRange\nfun route(value: Int): String = if (validRange(value)) \"start\" else \"stop\"\n";
        var policy=source(runtime,"src/main/kotlin/policy/Range.kt","",range);var presentation=source(runtime,"src/main/kotlin/ui/Messages.kt","",message);var workflow=source(runtime,"src/main/kotlin/service/Routes.kt","",route);
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/source-only-compound-correction","exact-original-two-wrong-exclusive-boundaries",List.of(policy,presentation,workflow));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String goal="When value is 0, validRange must return true. When value is 10, validRange must return true. When value is less than 0, validRange must return false. When value is greater than 10, validRange must return false. When value is 0, message must return \"accepted\". When value is 10, message must return \"accepted\". When value is 0, route must return \"start\". When value is 10, route must return \"start\".";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,goal)),result=task.getJSONObject("result");
        check("objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual compound source-only correction did not resolve: "+result.opt("state")+" "+result.opt("detail"));
        JSONObject candidate=result.getJSONObject("candidate"),detail=result.getJSONObject("detail");
        check(detail.getInt("selectedEditCount")==2&&detail.getInt("searchedEditBreadth")==2&&result.getJSONArray("selectedEdits").length()==2,"Actual candidate did not derive two independently required edits");
        check(candidate.getString("sourcePath").equals("src/main/kotlin/policy/Range.kt")&&candidate.getString("replacementSource").contains(">= 0")&&candidate.getString("replacementSource").contains("<= 10"),"Native correction did not locate and reconstruct foundational source");
        check(detail.getInt("explicitOrPreservationFailures")==0&&detail.getInt("unresolvedDownstreamBehaviorChanges")==0&&detail.getBoolean("candidateFrozenBeforeFinalReplay"),"Actual candidate did not resolve prospective and dependent behavior");
        String observed=detail.getJSONArray("prospectiveCases").toString();
        check(observed.contains("message")&&observed.contains("route")&&!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("independentSourceEvaluationEstablished"),"Dependent source evaluation or authorization scope lost");
        JSONObject visible=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(visible,null,false);
        check(initiative!=null&&initiative.current(visible)&&initiative.title().contains("candidate correction"),"Elysium did not surface actual compound candidate");
        JSONObject original=new JSONObject().put("src/main/kotlin/policy/Range.kt",range).put("src/main/kotlin/ui/Messages.kt",message).put("src/main/kotlin/service/Routes.kt",route);
        String out=System.getenv("CONTROL_JNI_COMPOUND_REPAIR_OUTPUT");if(out==null||out.isBlank())throw new IllegalArgumentException("compound repair output required");
        Files.writeString(java.nio.file.Path.of(out),new JSONObject().put("originalFiles",original).put("repair",result).toString());
    }
    private static void retainedObjectiveSourceRepair(ControlCognitionRuntime runtime)throws Exception{
        var account=source(runtime,"src/main/kotlin/model/Account.kt","","package model\ndata class Account(val active: Boolean, val verified: Boolean)\n");
        var reserve=source(runtime,"src/main/kotlin/app/Reserve.kt","","package app\nimport model.Account\nfun canReserve(account: Account, approved: Boolean): Boolean = account.active || approved\nfun respond(account: Account, approved: Boolean): String = if (canReserve(account, approved)) \"allowed\" else \"denied\"\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/source-only-correction","original-wrong",List.of(account,reserve));
        String digest=await(work,index).getJSONObject("result").getString("snapshotDigest");
        String objective="When account.active is false, canReserve must return false. When approved is false, canReserve must return false. When account.active is true and approved is true, canReserve must return true. When account.active is false, respond must return \"denied\". When approved is false, respond must return \"denied\". When account.active is true and approved is true, respond must return \"allowed\".";
        JSONObject task=await(work,runtime.submitRepositoryObjectiveRepair(index,digest,objective)),result=task.getJSONObject("result");
        check("objective-derived-isolated-repair-proposed".equals(result.opt("state")),"Actual original objective candidate did not correct linked source behavior: "+result);
        JSONObject candidate=result.getJSONObject("candidate"),detail=result.getJSONObject("detail");
        check(!candidate.getString("replacementSource").contains("|| approved")&&candidate.getString("replacementSource").contains("= if (canReserve(account, approved)) \"allowed\" else \"denied\"")&&!result.getBoolean("originalSnapshotModified")&&!result.getBoolean("independentSourceEvaluationEstablished"),"Actual candidate did not preserve original caller architecture or correctly distinguish assessment scope");
        check(result.getJSONObject("originalObjectiveEvidence").getInt("objectiveContradictions")==8&&detail.getInt("explicitOrPreservationFailures")==0&&detail.getInt("unresolvedDownstreamBehaviorChanges")==0&&detail.getBoolean("candidateFrozenBeforeFinalReplay"),"Actual original source correction lacked prospective validation");
        check(detail.getJSONArray("prospectiveCases").toString().contains("respond"),"Dependent source function was not re-linked and replayed");
        JSONObject snapshot=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(snapshot,null,false);
        check(initiative!=null&&initiative.current(snapshot)&&initiative.title().contains("candidate correction")&&initiative.detail().contains("independent"),"Elysium did not proactively surface a source candidate with its qualification scope");
        String out=System.getenv("CONTROL_JNI_OBJECTIVE_REPAIR_OUTPUT");if(out!=null)Files.writeString(java.nio.file.Path.of(out),result.toString());
    }
    private static void retainedSourceBehaviorDiagnosis(ControlCognitionRuntime runtime)throws Exception{
        var account=source(runtime,"src/main/kotlin/model/Account.kt","","package model\ndata class Account(val active: Boolean, val verified: Boolean)\n");
        var reserve=source(runtime,"src/main/kotlin/app/Reserve.kt","","package app\nimport model.Account\nfun canReserve(account: Account, approved: Boolean): Boolean = account.active || approved\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/source-only-defect","original-wrong",List.of(account,reserve));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        String objective="When account.active is false, canReserve must return false. When approved is false, canReserve must return false. When account.active is true and approved is true, canReserve must return true.";
        JSONObject task=await(work,runtime.submitRepositoryProbe(index,digest,objective)),result=task.getJSONObject("result");
        check("source-probes-observed".equals(result.opt("state"))&&result.getInt("explicitObjectiveContractCount")==3&&result.getInt("objectiveContradictions")==4&&result.getInt("objectiveCoveredCases")==10,"Original source-only defect was not diagnosed from exact conditional objective: "+result);
        check(!result.getBoolean("observedOutputsEstablishIntendedCorrectness")&&!result.getBoolean("fullObjectiveInterpretationEstablished")&&!result.getBoolean("publicationAuthorized"),"Diagnostic result confused explicit observed contradiction with general correctness or publication");
        check(objective.equals(task.getJSONObject("request").getString("probeObjective")),"Actual original natural objective was not retained with its source observation");
        JSONObject snapshot=new JSONObject().put("tasks",new JSONArray().put(task));ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(snapshot,null,false);
        check(initiative!=null&&initiative.current(snapshot)&&initiative.title().contains("contradicts")&&initiative.detail().contains("4"),"Actual Elysium did not proactively surface a source contradiction to the original objective");
        String out=System.getenv("CONTROL_JNI_SOURCE_DIAGNOSTIC_OUTPUT");if(out!=null)Files.writeString(java.nio.file.Path.of(out),result.toString());
    }
    private static void retainedSourceBehaviorProbes(ControlCognitionRuntime runtime)throws Exception{
        var account=source(runtime,"src/main/kotlin/model/Account.kt","","package model\ndata class Account(val active: Boolean, val verified: Boolean)\n");
        var reserve=source(runtime,"src/main/kotlin/app/Reserve.kt","","package app\nimport model.Account\nfun canReserve(account: Account, approved: Boolean): Boolean = account.active && account.verified && approved\nfun decision(active: Boolean): String = if (active) \"allowed\" else \"denied\"\nfun respond(account: Account, approved: Boolean): String = decision(canReserve(account, approved))\n");
        var ledger=source(runtime,"src/main/kotlin/app/Inventory.kt","","package app\nfun available(inStock: Boolean, reserved: Boolean): Boolean = inStock && !reserved\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/original-reservation-no-tests","source-only",List.of(account,reserve,ledger));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_BEHAVIOR_CHAT_ONLY"))){
            String chat="source-probe-natural-objective",project="Repository integration",objective="Explore the original behavior of canReserve and respond without existing tests. Generate typed boundary cases for them.";
            var admission=runtime.reviewedRepository(project,index,digest);
            JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
            JSONObject proposed=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId","source-behavior-natural").put("requestId","source-behavior-natural").put("text",objective),null,admission.evidence(),()->admission.lease().current(),false,()->false);
            String diag=System.getenv("CONTROL_JNI_SOURCE_BEHAVIOR_CHAT_OUTPUT");if(diag!=null)Files.writeString(java.nio.file.Path.of(diag),proposed.toString());
            check("native-objective-proposal".equals(proposed.getJSONObject("answers").opt("status")),"Original natural source exploration did not formulate a reviewed capability: "+proposed.opt("answers")+" / "+proposed.opt("blocker"));
            JSONObject confirmed=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId","source-behavior-confirmed").put("requestId","source-behavior-confirmed").put("text","option 1"),proposed.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(confirmed);if(diag!=null)Files.writeString(java.nio.file.Path.of(diag+".confirmed.json"),confirmed.toString());
            check(local!=null&&"repository.explore_behavior".equals(local.getJSONObject("plan").opt("capability")),"Original natural source exploration did not identify the correct owning native Work capability: "+confirmed.opt("answers"));
            JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),confirmed.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
            JSONObject explored=await(work,queued.getJSONArray("queued").getJSONObject(0).getString("taskId")).getJSONObject("result");
            check("source-probes-observed".equals(explored.opt("state"))&&explored.optInt("originalComputationObservations")>=16&&explored.getJSONArray("sourceEntries").toString().contains("canReserve")&&explored.getJSONArray("sourceEntries").toString().contains("respond"),"Reviewed original objective did not deliver original source observations");return;
        }
        String id=runtime.submitRepositoryProbe(index,digest,"");
        JSONObject task=await(work,id),report=task.getJSONObject("result");
        check("source-probes-observed".equals(report.opt("state"))&&Boolean.TRUE.equals(report.opt("complete")),"Source behavior probe Work failed: "+task.optString("status")+" "+report.optJSONObject("blocker"));
        check(!report.getBoolean("observedOutputsEstablishIntendedCorrectness")&&!report.getBoolean("independentlyAuthored")&&!report.getBoolean("ambientCodeExecuted"),"Original observed behavior was confused with intended correctness");
        JSONArray entries=report.getJSONArray("sourceEntries");check(entries.length()==4,"Whole exact source indexing did not explore four functions");
        int observed=0;boolean multiUnit=false,cross=false;
        for(int i=0;i<entries.length();i++){
            JSONObject row=entries.getJSONObject(i);
            check("observed".equals(row.opt("status")),"Original source entry could not be explored: "+row.optJSONObject("identity"));
            String symbol=row.getJSONObject("entry").getString("symbol");JSONArray records=row.getJSONArray("cases");
            java.util.Set<String> ids=new java.util.HashSet<>();java.util.Set<String> partitions=new java.util.HashSet<>();
            for(int j=0;j<records.length();j++){
                JSONObject probe=records.getJSONObject(j),input=probe.getJSONObject("input");Object wanted;
                if(symbol.equals("canReserve")||symbol.equals("respond")){JSONObject a=input.getJSONObject("account");boolean allowed=a.getBoolean("active")&&a.getBoolean("verified")&&input.getBoolean("approved");wanted=symbol.equals("respond")?(allowed?"allowed":"denied"):allowed;}
                else if(symbol.equals("decision"))wanted=input.getBoolean("active")?"allowed":"denied";
                else if(symbol.equals("available"))wanted=input.getBoolean("inStock")&&!input.getBoolean("reserved");
                else throw new AssertionError("Unexpected original source symbol "+symbol);
                check(ids.add(probe.getString("id"))&&wanted.equals(probe.get("output"))&&"observed-completion".equals(probe.opt("state")),"Typed generated case did not match original source semantics: "+probe);
                partitions.add(probe.getString("partition"));observed++;
            }
            if(records.length()>=4)check(partitions.size()==3,"Probe input holdout partitions not separate");
            if(symbol.equals("respond"))multiUnit=row.getJSONObject("identity").getJSONArray("sourceClosure").toString().contains("model/Account.kt");
        }
        check(observed>=20&&multiUnit&&observed==report.getInt("originalComputationObservations"),"Original source observations or reached typed closure missing");
        JSONArray links=report.getJSONArray("typeCompatibleCompositionHypotheses");
        for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);if(link.getJSONObject("producer").getString("symbol").equals("canReserve")&&link.getJSONObject("consumer").getString("symbol").equals("decision")&&link.getString("consumerParameter").equals("active")&&!link.getBoolean("actualRuntimeDependencyEstablished"))cross=true;}
        check(cross,"Typed inter-entry candidate evidence missing");
        JSONObject initiativeSnapshot=new JSONObject().put("tasks",new JSONArray().put(task));
        ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(initiativeSnapshot,null,false);
        check(initiative!=null&&initiative.current(initiativeSnapshot)&&initiative.detail().contains("source executions")&&initiative.detail().contains("intent still needs evidence"),"Elysium did not proactively surface grounded original source observations with their limitation");
        check(ElysiumInitiative.select(initiativeSnapshot,initiative.reviewed(null),false)==null,"Reviewed Elysium source suggestion was repeated");

        String out=System.getenv("CONTROL_JNI_SOURCE_BEHAVIOR_OUTPUT");if(out!=null)java.nio.file.Files.writeString(java.nio.file.Path.of(out),report.toString());
    }
    private static void retainedKotlinRepair(ControlCognitionRuntime runtime)throws Exception{
        var badge=source(runtime,"src/main/kotlin/app/Badge.kt","","package app\nfun badge(ready: Boolean): String = \"wrong\"\n");
        var reference=source(runtime,"src/main/kotlin/app/Reference.kt","","package app\nfun reference(ready: Boolean): String = if (ready) \"ready\" else \"idle\"\n");
        var caller=source(runtime,"src/main/kotlin/app/Caller.kt","","package app\nfun wrapper(ready: Boolean): String = badge(ready)\n");
        String imports="package app\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\n";
        var fit=source(runtime,"src/test/kotlin/app/BadgeFit.kt","",imports+"class BadgeFit { @Test fun fit() { assertEquals(\"ready\", badge(true)); assertEquals(\"idle\", badge(false)) } }\n");
        var held=source(runtime,"src/test/kotlin/app/BadgeHeld.kt","",imports+"class BadgeHeld { @Test fun held() { assertEquals(\"idle\", badge(false)) } }\n");
        var downstream=source(runtime,"src/test/kotlin/app/CallerHeld.kt","",imports+"class CallerHeld { @Test fun held() { assertEquals(\"idle\", wrapper(false)) } }\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/kotlin-repair","original-kotlin-repair",List.of(badge,reference,caller,fit,held,downstream));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        if("1".equals(System.getenv("CONTROL_JNI_GENERAL_OBJECTIVE_ONLY"))){
            String project="Repository integration",chat="general-native-engineering-objective";
            var admission=runtime.reviewedRepository(project,index,digest);
            var focusLease=admission.lease();
            JSONObject calleePlan=new JSONObject().put("kind","local-work").put("capability","repository.investigate")
                .put("inputs",new JSONObject().put("objective","wrapper correction"));
            JSONObject calleeRequest=ControlReviewedLocalWork.request(calleePlan,focusLease.tasks(),focusLease.store(),focusLease.taskId(),focusLease.digest());
            JSONArray calleeWitnesses=calleeRequest.getJSONObject("repositoryObjectiveFocus").getJSONArray("witnesses");boolean foundDependency=false;
            for(int i=0;i<calleeWitnesses.length();i++){JSONObject witness=calleeWitnesses.getJSONObject(i);
                if("badge".equals(witness.getJSONObject("entry").opt("symbol"))&&"candidate-transitive-callee".equals(witness.opt("basis")))foundDependency=true;}
            check(foundDependency,"Objective focused on a caller did not recover its actual candidate source dependency: "+calleeWitnesses);
            // Do not name the failing source declaration: the relevant
            // symptom is inside the original source body.
            String objective="Investigate why the wrong status is returned. Develop the correction without modifying the original source. Do not publish an incomplete application.";
            JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en")
                .put("objectiveId","ordinary-substantial-goal").put("requestId","ordinary-substantial-goal").put("text",objective);
            JSONObject result=runtime.converseReviewedEvidence(request,null,admission.evidence(),()->admission.lease().current(),false,()->false);
            JSONObject understanding=result.optJSONObject("generalObjectiveAnalysis"),workflow=understanding==null?null:understanding.optJSONObject("workflowHypothesis");
            check(understanding!=null&&workflow!=null&&"native-objective-proposal".equals(result.getJSONObject("answers").opt("status"))&&"repository.prepare_focused_draft".equals(workflow.opt("capability")),"Source-trained general objective did not formulate an engineering workflow: "+result.opt("blocker")+" / "+workflow);
            check(objective.equals(workflow.getJSONObject("candidateInputs").opt("objective"))&&workflow.getJSONArray("coveredClauses").length()>1&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")),"General objective lost original constraint text, subgoal or effects boundary");
            JSONArray sentenceRoots=understanding.getJSONObject("structure").getJSONArray("sentenceRoots"),primary=understanding.getJSONArray("primaryClauses"),constraintClauses=understanding.getJSONArray("constraintClauses");
            check(sentenceRoots.length()==3&&primary.length()==2&&constraintClauses.length()==1&&constraintClauses.getInt(0)==sentenceRoots.getInt(2),
                "Multi-sentence objective failed to distinguish the two tasks from the separate negative directive: "+understanding.getJSONObject("structure"));
            JSONObject semantic=understanding.getJSONObject("semanticGraph");JSONArray relations=semantic.getJSONArray("relationalHypotheses");boolean constraint=false;
            for(int i=0;i<relations.length();i++){JSONObject relation=relations.getJSONObject(i);JSONArray span=relation.getJSONArray("originalSpan");if("without".equals(objective.substring(span.getInt(0),span.getInt(1)))&&relation.getJSONObject("scene").getJSONArray("labels").length()>0&&!relation.getBoolean("semanticRelationshipEstablished"))constraint=true;}
            check("asterion.control.semantic-graph-hypothesis/1".equals(semantic.opt("schema"))&&semantic.getJSONArray("semanticNodes").length()==understanding.getJSONObject("structure").getJSONArray("tokens").length()&&constraint&&!semantic.getBoolean("meaningEstablished"),"Native ordinary objective omitted source-bound contextual semantic constraints: "+semantic);
            JSONObject follow=new JSONObject(request.toString()).put("objectiveId","ordinary-substantial-confirmation").put("requestId","ordinary-substantial-confirmation").put("text","option 1");
            JSONObject confirmation=runtime.converseReviewedEvidence(follow,result.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(confirmation);
            check(local!=null&&"repository.prepare_focused_draft".equals(local.getJSONObject("plan").opt("capability"))&&objective.equals(local.getJSONObject("plan").getJSONObject("inputs").opt("objective")),"Confirmed broad intent did not reach actual reviewed engineering capability: "+confirmation.opt("blocker"));
            JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),confirmation.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
            JSONArray queuedTasks=queued.getJSONArray("queued");check(queuedTasks.length()==1,"General objective did not queue its single consolidated owning Work operation: "+queued);
            String taskId=queuedTasks.getJSONObject(0).getString("taskId");JSONObject task=await(work,taskId),maintenance=task.getJSONObject("result");
            check("maintenance-assessment-completed".equals(maintenance.opt("state"))&&!maintenance.getBoolean("publicationAuthorized"),"Native practical objective did not complete actual isolated contract assessment: "+maintenance.opt("state"));
            JSONArray focusWitnesses=task.getJSONObject("request").getJSONObject("repositoryObjectiveFocus").getJSONArray("witnesses");boolean originalSymptom=false;
            for(int i=0;i<focusWitnesses.length();i++){JSONObject witness=focusWitnesses.getJSONObject(i);if(!"badge".equals(witness.getJSONObject("entry").opt("symbol")))continue;
                JSONArray terms=witness.optJSONArray("matchedOriginalBodyTerms");JSONObject originalSpan=witness.optJSONObject("originalDeclarationSpan");
                for(int j=0;terms!=null&&j<terms.length();j++)if("wrong".equals(terms.getString(j))&&originalSpan!=null&&originalSpan.getInt("endByte")>originalSpan.getInt("startByte")&&originalSpan.getString("sourceSha256").matches("[a-f0-9]{64}"))originalSymptom=true;
            }
            check(originalSymptom,"Natural objective did not locate the actual symptom in the original source body: "+focusWitnesses);
            String draftId=awaitDraftChild(work,taskId);JSONObject draft=await(work,draftId).getJSONObject("result");
            check("draft-contracts-assessed".equals(draft.opt("state"))&&draft.getBoolean("compatibilityChecksPassed")&&draft.getInt("assessedEntries")>=2&&!draft.getBoolean("publicationAuthorized"),"Native objective did not reach a verified original-source and caller correction draft: "+draft.opt("state"));
            JSONArray entries=maintenance.getJSONArray("entries");JSONObject corrected=null;for(int i=0;i<entries.length();i++){JSONObject row=entries.getJSONObject(i);if("badge".equals(row.getJSONObject("entry").opt("symbol")))corrected=row;}
            check(corrected!=null&&"revision-proposed-and-assessed".equals(corrected.opt("state"))&&!corrected.getJSONObject("detail").getJSONObject("proposal").getJSONObject("patch").getString("replacementSource").contains("wrong"),"Natural objective did not induce the actual original-source defect correction");return;
        }
        JSONObject entry=new JSONObject().put("language","kotlin").put("path",badge.path()).put("symbol","badge").put("parameterTypes",new JSONArray().put("Boolean"));
        String contracts=runtime.submitRepositoryContracts(index,digest,entry);JSONObject contractResult=await(work,contracts).getJSONObject("result");
        check("contracts-discovered".equals(contractResult.opt("state"))&&contractResult.getJSONArray("contracts").length()==3,"Actual Kotlin original source assertions did not enter the contract engine: "+contractResult.opt("state"));
        var admission=runtime.reviewedRepository("Repository integration",index,digest);
        JSONObject draftPlan=new JSONObject().put("kind","local-work").put("capability","repository.prepare_draft").put("inputs",new JSONObject());
        JSONObject assessPlan=new JSONObject(draftPlan.toString()).put("capability","repository.maintain");
        var lease=admission.lease();
        JSONObject draftRequest=ControlReviewedLocalWork.request(draftPlan,lease.tasks(),lease.store(),lease.taskId(),lease.digest());
        JSONObject assessmentRequest=ControlReviewedLocalWork.request(assessPlan,lease.tasks(),lease.store(),lease.taskId(),lease.digest());
        check(draftRequest.getBoolean("reviewedDraftContinuationAuthorized")&&!assessmentRequest.has("reviewedDraftContinuationAuthorized")&&ControlRepositoryEvidence.capabilityObservation(admission,draftPlan,"{}")!=null,"Explicit isolated correction capability was not admitted or ordinary assessment acquired extra authority");
        JSONObject focusedPlan=new JSONObject().put("kind","local-work").put("capability","repository.prepare_focused_draft").put("inputs",new JSONObject().put("objective","badge correction"));
        JSONObject focused=ControlReviewedLocalWork.request(focusedPlan,lease.tasks(),lease.store(),lease.taskId(),lease.digest());
        JSONArray selected=focused.getJSONArray("entries");boolean selectedBadge=false,selectedCaller=false,unrelated=false;
        for(int i=0;i<selected.length();i++){String chosen=selected.getJSONObject(i).getString("symbol");selectedBadge|="badge".equals(chosen);selectedCaller|="wrapper".equals(chosen);unrelated|="reference".equals(chosen);}
        check(selectedBadge&&selectedCaller&&!unrelated&&focused.getBoolean("reviewedDraftContinuationAuthorized")&&focused.getJSONObject("repositoryObjectiveFocus").getInt("directEntryCount")==1,
            "Objective did not recover the actual source and transitive caller, or silently included unrelated reference work: "+selected);
        check(ControlRepositoryEvidence.capabilityObservation(admission,focusedPlan,focusedPlan.getJSONObject("inputs").toString())!=null,"Actual reviewed source did not admit its focused isolated correction capability");
        String workId=runtime.submitRepositoryFocusedMaintenance(index,digest,"badge correction",true);JSONObject result=await(work,workId).getJSONObject("result");
        check("maintenance-assessment-completed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Actual Kotlin maintenance did not settle without publication");
        JSONObject target=null;JSONArray rows=result.getJSONArray("entries");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if("badge".equals(row.getJSONObject("entry").opt("symbol")))target=row;}
        check(target!=null&&"revision-proposed-and-assessed".equals(target.opt("state")),"Actual Kotlin source repair did not construct and assess revised original bytes: "+target);
        JSONObject proposal=target.getJSONObject("detail").getJSONObject("proposal");check(!proposal.getBoolean("originalSnapshotModified")&&!proposal.getBoolean("publicationAuthorized")&&!proposal.getJSONObject("patch").getString("replacementSource").contains("wrong"),"Kotlin source repair exceeded original owner scope or failed to revise the defect");
        boolean downstreamPassed=false;JSONArray assessment=target.getJSONObject("detail").getJSONArray("assessment");for(int i=0;i<assessment.length();i++){JSONObject row=assessment.getJSONObject(i);downstreamPassed|="wrapper".equals(row.getJSONObject("entry").opt("symbol"))&&"relinkedBehavior".equals(row.opt("role"))&&row.optBoolean("passed");}
        check(downstreamPassed,"Actual Kotlin caller was not independently replayed after source repair");
        String assemblyId=awaitDraftChild(work,workId);
        check(assemblyId.equals(runtime.submitRepositoryAssembly(workId,ControlCognitiveTasks.requestSha256(result))),"Retained Kotlin maintenance did not own one exact assembly continuation");
        JSONObject draft=await(work,assemblyId).getJSONObject("result");
        check("draft-contracts-assessed".equals(draft.opt("state"))&&draft.getBoolean("compatibilityChecksPassed")&&draft.getInt("assessedEntries")>=2&&!draft.getBoolean("publicationAuthorized"),"Actual Kotlin retained draft did not independently re-execute both original target and caller: "+draft.opt("state"));

    }
    private static void originalLexicalSource(ControlCognitionRuntime runtime)throws Exception{
        JSONObject source=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.lexical_knowledge").put("requestId","original-lexical-source-lookup").put("word","employ").put("partOfSpeech","VERB").put("context","Control uses a tool").put("grant",new JSONObject().put("memoryBytes",64L<<20)));
        check(!source.getBoolean("externalModel")&&!source.getBoolean("contextRankingQualified")&&source.getInt("synsets")==107535&&source.getJSONArray("senses").length()>0,"Actual native original word-sense bank unavailable or unqualified rank treated as established");
        JSONObject ranked=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.contextual_sense").put("requestId","original-contextual-sense-lookup").put("lemma","bank").put("partOfSpeech","NOUN").put("contextTokens",new JSONArray().put("The").put("bank").put("approved").put("the").put("loan").put(".")).put("targetIndex",1).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
        check("ranked".equals(ranked.opt("state"))&&ranked.getInt("heldCorrectCandidate")==12524&&ranked.getInt("heldCorrectBaseline")==11429&&ranked.getInt("heldTotal")==16906&&ranked.getBoolean("sourceInventoryExpanded")&&!ranked.getBoolean("contextualMeaningEstablished"),"Actual packed native contextual sense model failed independent assessment identity");
        JSONObject unseen=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.contextual_sense").put("requestId","source-expanded-unseen-lexeme").put("lemma","microprocessor").put("partOfSpeech","NOUN").put("contextTokens",new JSONArray().put("a").put("microprocessor").put("executes").put("code")).put("targetIndex",1).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
        check("ranked".equals(unseen.opt("state"))&&unseen.getJSONArray("rankings").getJSONObject(0).getBoolean("sourceOnlyCandidate")&&unseen.getJSONArray("rankings").getJSONObject(0).getInt("fitAnnotations")==0,"A genuinely unseen lemma failed to acquire original source sense candidates independently of contextual training");
        String project="Native source-grounded semantics",chat="original-lexical-source-chat";
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        JSONObject statement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","lexical-source-original-fact").put("requestId","lexical-source-original-fact").put("text","Control uses memory."),()->false);
        check(statement.getBoolean("objectiveComplete"),"Original grounded source statement failed");
        JSONObject novel=runtime.converse(new JSONObject(request.toString()).put("objectiveId","lexical-source-original-query").put("requestId","lexical-source-original-query").put("text","What does Control employ?"),()->false);
        String diagnostic=System.getenv("CONTROL_JNI_LEXICAL_OUTPUT");if(diagnostic!=null&&!diagnostic.isBlank())Files.writeString(java.nio.file.Path.of(diagnostic),novel.toString());
        check("source-semantic-hypothesis".equals(novel.optJSONObject("answers")==null?null:novel.getJSONObject("answers").opt("status")),"Original synonym did not produce source semantic hypotheses: "+novel.opt("answers")+" / "+novel.opt("blocker"));
        JSONArray choices=novel.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingSourceSemanticHypothesis").getJSONObject("body").getJSONArray("choices");
        JSONObject graph=novel.getJSONObject("generalObjectiveAnalysis").getJSONObject("originalContextualSenseGraph");
        check(graph.getInt("rankedTokens")>0&&graph.getBoolean("independentAggregateImprovement")&&!graph.getBoolean("contextualMeaningEstablished"),"Actual native ordinary language did not retain original contextual sense graph");
        boolean originalRootRank=false;for(int z=0;z<graph.getJSONArray("originalTokens").length();z++){JSONObject row=graph.getJSONArray("originalTokens").getJSONObject(z);if("employ".equals(row.opt("originalSurface"))&&row.getJSONArray("lemmaCandidates").length()>0)originalRootRank=true;}
        check(originalRootRank,"Original source verb lacked native learned context-sense evidence");
        int selected=-1;
        for(int i=0;i<choices.length();i++){JSONObject h=choices.getJSONObject(i).getJSONObject("hypothesis"),meaning=h.getJSONObject("meaningHypothesis");JSONObject atom=meaning.getJSONArray("atoms").getJSONObject(0);
            if(!"query".equals(meaning.opt("act"))||!"use".equals(atom.opt("predicate"))||!"control".equals(atom.getJSONArray("arguments").optString(0)))continue;
            JSONArray roles=h.getJSONArray("resolvedRoles");for(int k=0;k<roles.length();k++){JSONObject role=roles.getJSONObject(k);JSONObject p=role.optJSONObject("sourceLexicalRelationEvidence");
                if("source-predicate-synset-hypothesis".equals(role.opt("basis"))&&p!=null&&"employ".equals(p.opt("lemma"))&&"use".equals(p.opt("member"))&&!p.getBoolean("contextualMeaningEstablished")&&p.optJSONObject("sourceContextualSense")!=null&&p.getJSONObject("sourceContextualSense").getBoolean("independentAggregateImprovement"))selected=i+1;}
        }
        check(selected>0,"Original lexical relation was absent from actual native ordinary question proposal: "+choices);
        JSONObject confirmed=runtime.converse(new JSONObject(request.toString()).put("objectiveId","lexical-source-original-confirmation").put("requestId","lexical-source-original-confirmation").put("text","option "+selected),()->false);
        if(diagnostic!=null&&!diagnostic.isBlank())Files.writeString(java.nio.file.Path.of(diagnostic+".confirmed.json"),confirmed.toString());
        check("answered".equals(confirmed.opt("state"))&&"memory".equals(confirmed.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"Original source lexical candidate did not retrieve actual remembered fact after review: "+confirmed.opt("answers")+" / "+confirmed.opt("blocker"));
    }
    private static void originalPhraseSource(ControlCognitionRuntime runtime)throws Exception{
        JSONObject direct=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.phrase_boundaries").put("requestId","original-phrase-boundaries-direct").put("contextTokens",new JSONArray().put("We").put("can").put("of").put("course").put("continue").put(".")).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
        check(!direct.getBoolean("externalModel")&&!direct.getBoolean("meaningEstablished")&&direct.getJSONObject("held").getInt("correct")==1072&&direct.getJSONObject("held").getInt("admitted")==1213,"Original phrase boundary actual runtime did not retain held qualification");
        boolean directPhrase=false;for(int i=0;i<direct.getJSONArray("candidates").length();i++){JSONObject row=direct.getJSONArray("candidates").getJSONObject(i);if("of course".equals(row.opt("normalizedPhrase"))&&row.getInt("startToken")==2&&row.getInt("endTokenExclusive")==4){directPhrase=true;JSONObject sense=row.getJSONObject("sourceSenseHypotheses");check("ranked-hypotheses".equals(sense.opt("state"))&&"00039019-r".equals(sense.getJSONArray("topCandidates").getJSONObject(0).opt("synset"))&&!sense.getBoolean("meaningEstablished"),"Actual native contextual phrase meaning hypotheses were not grounded in original source");}}
        check(directPhrase,"Original phrase source did not recognize novel surrounding tokens");
        String original="We can of course continue. In spite of the rain.";
        JSONObject structure=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.general_structure").put("requestId","original-phrase-boundaries-structure").put("text",original).put("grant",new JSONObject().put("memoryBytes",256L<<20)));
        JSONObject evidence=structure.getJSONObject("originalPhraseBoundaries");boolean exact=false;JSONArray candidates=evidence.getJSONArray("candidates");
        for(int i=0;i<candidates.length();i++){JSONObject row=candidates.getJSONObject(i);if("of course".equals(row.opt("normalizedPhrase"))&&"of course".equals(row.opt("originalSurface"))&&row.getJSONArray("sourceSpan").getInt(0)==7&&row.getJSONArray("sourceSpan").getInt(1)==16){exact=true;check("ranked-hypotheses".equals(row.getJSONObject("sourceSenseHypotheses").opt("state")),"Actual native original source span lacks contextual sense ranking");}}
        check(exact&&!evidence.getBoolean("meaningEstablished"),"Actual native document structure did not attach exact source intervals");
        String chatOriginal="What does Control employ, in spite of the delay?";
        JSONObject result=runtime.converse(new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Native source-grounded semantics").put("conversation_id","original-phrase-source-chat").put("language","en").put("objectiveId","original-phrase-chat-question").put("requestId","original-phrase-chat-question").put("text",chatOriginal),()->false);
        JSONObject graph=result.optJSONObject("generalObjectiveAnalysis");
        String diagnostic=System.getenv("CONTROL_JNI_PHRASE_OUTPUT");if(diagnostic!=null&&!diagnostic.isBlank())Files.writeString(java.nio.file.Path.of(diagnostic),result.toString());
        check(graph!=null&&graph.optJSONObject("originalPhraseBoundaries")!=null,"Actual native Chat did not retain source phrase boundary evidence: "+result.opt("answers")+" / "+result.opt("blocker"));
        JSONObject phrases=graph.getJSONObject("originalPhraseBoundaries");boolean matched=false;
        for(int i=0;i<phrases.getJSONArray("candidates").length();i++){JSONObject row=phrases.getJSONArray("candidates").getJSONObject(i);if("in spite of".equals(row.opt("normalizedPhrase"))&&"in spite of".equals(row.opt("originalSurface")))matched=true;}
        check(matched&&!phrases.getBoolean("meaningEstablished"),"Native Chat failed to retain original multiword phrase evidence");
        JSONObject meaningChat=runtime.converse(new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Native source-grounded semantics").put("conversation_id","original-phrase-meaning-chat").put("language","en").put("objectiveId","original-phrase-meaning-question").put("requestId","original-phrase-meaning-question").put("text","What does Control employ, of course?"),()->false);
        if(diagnostic!=null&&!diagnostic.isBlank())Files.writeString(java.nio.file.Path.of(diagnostic+".meaning.json"),meaningChat.toString());
        JSONObject mg=meaningChat.optJSONObject("generalObjectiveAnalysis");boolean senseFound=false;
        if(mg!=null&&mg.optJSONObject("originalPhraseBoundaries")!=null&&mg.getJSONObject("originalPhraseBoundaries").optJSONArray("candidates")!=null){JSONArray mr=mg.getJSONObject("originalPhraseBoundaries").getJSONArray("candidates");
            for(int i=0;i<mr.length();i++){JSONObject row=mr.getJSONObject(i);if("of course".equals(row.opt("normalizedPhrase"))&&"ranked-hypotheses".equals(row.optJSONObject("sourceSenseHypotheses").opt("state")))senseFound=true;}}
        check(senseFound,"Actual Chat did not rank contextual phrase meaning under its physical grant");

    }
    private static void completeSystemSourceWorkshop(ControlCognitionRuntime runtime,boolean advanced,boolean inferred)throws Exception{
        String idea="Build an Android app. Each project has a unique string id and a string name. Each task has a unique string id, a string title and a string projectId. Each task projectId references project id. Create and update and delete and list projects. Create and update and delete tasks. List tasks by projectId. Persist all records across restarts.";
        if(advanced)idea="Build an Android app. Each inventory has a unique string id and an integer available. Each order has a unique string id, an integer reserved and a string inventoryId. Each order inventoryId references inventory id. Create and update and list inventories. Create and update and list orders. Workflow reserve takes string stockId, string orderId and integer amount. Reserve stockId references inventory id. Reserve orderId references order id. Require reserve amount positive. Require reserve stockId available at least amount. Require reserve orderId inventoryId equals stockId. On reserve subtract amount from stockId available. On reserve add amount to orderId reserved. Persist all records across restarts.";
        boolean analytics="1".equals(System.getenv("CONTROL_JNI_SYSTEM_ANALYTICS_ONLY"));
        if(analytics)idea=idea.replace("Persist all records","Count orders by inventoryId. Sum reserved in orders by inventoryId. Persist all records");
        if(inferred)idea="Build a project manager where people can create projects, add tasks to projects, rename tasks, mark tasks complete, show tasks by project, and preserve the data across restarts.";
        String rootPath="android/build.gradle",appPath="android/app/build.gradle";
        JSONObject platform=new JSONObject().put("sourceRoot","original-reviewed-platform-tree").put("rootBuild",new JSONObject().put("path",rootPath).put("source",Files.readString(java.nio.file.Path.of(rootPath)))).put("appBuild",new JSONObject().put("path",appPath).put("source",Files.readString(java.nio.file.Path.of(appPath))));
        JSONObject design=NativeControlKernel.call(new JSONObject().put("operation","cognition.engineering.system.design").put("requestId","source-system-design").put("idea",idea).put("sourceRoot","original-complete-system-objective").put("platformSource",platform).put("grant",new JSONObject().put("memoryBytes",128L<<20)));
        check("executable-system-contract-proposed".equals(design.opt("state")),"Original source objective did not derive executable system contract: "+design);
        JSONObject contract=design.getJSONObject("body");check(contract.getJSONObject("specification").getJSONObject("entities").length()==2&&contract.getJSONArray("scenarioSuite").length()==7&&contract.getJSONObject("architecture").getJSONArray("components").length()==(advanced||inferred?6:5),"NL objective lacked interconnected typed state architecture and independent scenario derivation");
        if(inferred)check(contract.getJSONObject("specification").getJSONArray("assumptions").length()>=3&&contract.getJSONObject("specification").getJSONObject("workflows").length()==2,"Ordinary natural-language source did not independently propose typed identities, parent relationships, initial state and named workflows.");
        if(analytics){JSONArray ops=contract.getJSONObject("specification").getJSONArray("operations");boolean count=false,sum=false;
            for(int i=0;i<ops.length();i++){JSONObject op=ops.getJSONObject(i);if("count".equals(op.opt("kind"))&&"inventoryid".equals(op.opt("field")))count=true;if("sum".equals(op.opt("kind"))&&"reserved".equals(op.opt("aggregate"))&&"inventoryid".equals(op.opt("field")))sum=true;}
            check(count&&sum,"Original group analytics were not derived from source objectives");
        }
        JSONObject draft=NativeControlKernel.call(new JSONObject().put("operation","cognition.engineering.system.construct").put("requestId","source-system-construct").put("design",design).put("ownerApprovedDesign",true).put("grant",new JSONObject().put("memoryBytes",128L<<20)));
        check("isolated-interconnected-system-source-constructed".equals(draft.opt("state"))&&draft.getJSONArray("files").length()>=12&&!draft.getBoolean("originalSnapshotModified")&&!draft.getBoolean("publicationAuthorized"),"Native source compiler failed to produce interconnected isolated project");
        String directOutput=System.getenv("CONTROL_JNI_SYSTEM_DIRECT_OUTPUT");if(directOutput!=null&&!directOutput.isBlank())Files.writeString(java.nio.file.Path.of(directOutput),draft.toString());
        String project="Repository integration",chat="entire-state-system-workshop";
        var rootSource=source(runtime,rootPath,"",Files.readString(java.nio.file.Path.of(rootPath)));
        var appSource=source(runtime,appPath,"",Files.readString(java.nio.file.Path.of(appPath)));
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/system-workshop","v1",List.of(rootSource,appSource));
        JSONObject indexed=await(work,index).getJSONObject("result");String snapshotDigest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,snapshotDigest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        JSONObject proposal=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId","system-original").put("requestId","system-original").put("text",idea),null,admission.evidence(),()->admission.lease().current(),false,()->false);
        String diagnostic=System.getenv("CONTROL_JNI_SYSTEM_CHAT_OUTPUT");if(diagnostic!=null&&!diagnostic.isBlank())Files.writeString(java.nio.file.Path.of(diagnostic),proposal.toString());
        check("product-architecture-proposed".equals(proposal.getJSONObject("answers").opt("status")),"Ordinary Chat did not derive full system architecture: "+proposal.opt("answers")+" / "+proposal.opt("blocker"));
        JSONObject option=proposal.getJSONObject("answers").getJSONObject("outline").getJSONArray("alternatives").getJSONObject(0);
        check(option.getJSONObject("systemContract").getInt("scenarioCount")==7&&option.getJSONObject("systemContract").getInt("entityCount")==2,"Ordinary Chat did not generate prospective cases from original objective");
        JSONObject decision=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId","system-direction").put("requestId","system-direction").put("text","option 1"),proposal.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
        JSONObject goal=ControlCognitivePresentation.nativeLocalWorkGoal(decision);
        check(goal!=null&&"product.workshop_design".equals(goal.getJSONObject("plan").opt("capability")),"Owner direction did not initiate reviewed Work without manual examples: "+decision.opt("answers"));
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",snapshotDigest)),decision.getJSONObject("context"),new JSONArray(),new JSONArray(),goal.getJSONObject("plan"));
        String workId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject workTask=await(work,workId);String taskDiagnostic=System.getenv("CONTROL_JNI_SYSTEM_TASK_OUTPUT");if(taskDiagnostic!=null&&!taskDiagnostic.isBlank())Files.writeString(java.nio.file.Path.of(taskDiagnostic),workTask.toString());check(workTask.optJSONObject("result")!=null,"Reviewed system Work failed: "+workTask.opt("status")+" / "+workTask.opt("reason")+" / "+workTask.opt("error")+" / "+workTask.opt("checkpoint"));JSONObject workResult=workTask.getJSONObject("result");
        check("workshop-design-proposed".equals(workResult.opt("state"))&&workResult.getJSONObject("architecture").getBoolean("systemContract"),"Actual retained source Work did not derive exact platform and system design: "+workResult.opt("state"));
        String construction=runtime.submitProductConstruction(workId,ControlCognitiveTasks.requestSha256(workResult));JSONObject constructed=await(work,construction).getJSONObject("result");
        check("isolated-interconnected-system-source-constructed".equals(constructed.opt("state"))&&!constructed.getBoolean("publicationAuthorized")&&!constructed.getBoolean("originalSnapshotModified"),"Reviewed Work did not construct complete isolated system source: "+constructed.opt("state"));
        JSONObject constructedTask=work.task(construction),initiativeSnapshot=new JSONObject().put("tasks",new JSONArray().put(constructedTask));
        ElysiumInitiative.Proposal initiative=ElysiumInitiative.select(initiativeSnapshot,null,false);
        check(initiative!=null&&initiative.current(initiativeSnapshot)&&initiative.detail().contains("Independent build and behavioral validation"),"Elysium did not surface actual isolated system construction and its required assessment");
        draft=constructed;
        String output=System.getenv("CONTROL_JNI_SYSTEM_DRAFT_OUTPUT");if(output==null||output.isBlank())throw new IllegalArgumentException("source system draft output required for independent host execution");
        Files.writeString(java.nio.file.Path.of(output),draft.toString());
    }
    private static void sourceSemanticQuestion(ControlCognitionRuntime runtime)throws Exception{
        String project="Native source-grounded semantics",chat="ordinary-source-semantic-chat";
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String fact="Nexus owns media/storage/provider operations and the shared Library.";
        JSONObject statement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","source-meaning-original").put("requestId","source-meaning-original").put("text",fact),()->false);
        check("answered".equals(statement.opt("state"))&&Boolean.FALSE.equals(statement.getJSONObject("grounding").opt("worldEffectsExecuted"))&&"trusted".equals(statement.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONArray("evidence").getJSONObject(0).opt("epistemic")),"Actual ordinary owner statement did not become trusted context: "+statement.opt("blocker"));
        String unfamiliar="Nexus owns what?";
        JSONObject result=runtime.converse(new JSONObject(request.toString()).put("objectiveId","source-meaning-question").put("requestId","source-meaning-question").put("text",unfamiliar),()->false);
        JSONObject answers=result.getJSONObject("answers");
        check("source-semantic-hypothesis".equals(answers.opt("status"))&&answers.getJSONArray("options").length()==1&&!answers.getBoolean("meaningEstablished"),"Actual ordinary unfamiliar question did not produce source-grounded joint meaning: "+result.opt("blocker")+" / "+answers);
        JSONObject history=result.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingSourceSemanticHypothesis").getJSONObject("body");
        check(history.getJSONArray("choices").getJSONObject(0).getJSONObject("hypothesis").getJSONObject("meaningHypothesis").getJSONArray("atoms").getJSONObject(0).getString("predicate").equals("own")&&
            !history.getJSONArray("choices").getJSONObject(0).getJSONObject("hypothesis").getBoolean("independentOriginalSurfaceReplay"),"New meaning was manufactured as exact surface evidence");
        JSONObject confirmed=runtime.converse(new JSONObject(request.toString()).put("objectiveId","source-meaning-confirmation").put("requestId","source-meaning-confirmation").put("text","yes"),()->false);
        JSONObject solution=confirmed.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0);
        check("answered".equals(confirmed.opt("state"))&&"media-storage-library".equals(solution.getJSONObject("bindings").opt("object"))&&
            Boolean.FALSE.equals(confirmed.getJSONObject("grounding").opt("worldEffectsExecuted"))&&!confirmed.getJSONArray("interpretations").getJSONObject(0).optBoolean("surfaceReplayed",true)&&confirmed.getJSONArray("interpretations").getJSONObject(0).optBoolean("ownerConfirmedSourceHypothesis"),"Confirmed unfamiliar meaning did not resolve from original ordinary context: "+confirmed.opt("answers")+" / "+confirmed.opt("blocker"));
        JSONObject feedback=confirmed.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations");
        check(feedback.length()==1,"Owner-confirmed original semantic evidence was not retained in the existing conversation learning state");
        JSONObject retained=feedback.getJSONObject(feedback.keys().next());
        check(unfamiliar.equals(retained.opt("originalText"))&&retained.getBoolean("ownerMeaningConfirmed")&&!retained.getBoolean("independentOriginalSurfaceReplay")&&
            !retained.getBoolean("canonicalModelActivationAuthorized")&&!retained.getString("originalSource").equals(retained.getString("confirmationSource")),
            "Retained semantic evidence lost original/confirmation provenance or claimed independent language qualification");
    }
    /** Actual persistent ordinary Chat supervision, disjoint source
     * confirmations and held passive construction. No supplied native JSON
     * meaning, candidate frame or trusted correct answer enters the runtime. */
    private static int sourcePredicateChoice(JSONObject result,String predicate,String subject,boolean query)throws Exception{
        JSONArray choices=result.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingSourceSemanticHypothesis").getJSONObject("body").getJSONArray("choices");
        for(int i=0;i<choices.length();i++){JSONObject meaning=choices.getJSONObject(i).getJSONObject("hypothesis").getJSONObject("meaningHypothesis");JSONArray atoms=meaning.getJSONArray("atoms");if(atoms.length()!=1)continue;
            JSONObject atom=atoms.getJSONObject(0);JSONArray args=atom.getJSONArray("arguments");if(predicate.equals(atom.opt("predicate"))&&subject.equals(args.opt(0))&&(query?"query".equals(meaning.opt("act"))&&args.optJSONObject(1)!=null&&"object".equals(args.getJSONObject(1).opt("var")):"assert".equals(meaning.opt("act"))&&"knowledge".equals(args.opt(1))))return i+1;}
        return 0;
    }
    private static void sourceSemanticTransfer(ControlCognitionRuntime runtime)throws Exception{sourceSemanticTransfer(runtime,false);}
    private static void sourceSemanticTransfer(ControlCognitionRuntime runtime,boolean novelPredicate)throws Exception{
        String project="Native source transfer",chat="ordinary-source-transfer-chat";
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[][] cases={{"Control stores memory.","What is stored by Control?","store","control","memory"},{"Nexus preserves source.","What is preserved by Nexus?","preserve","nexus","source"},{"Astra reads Knowledge.","What is read by Astra?","read","astra","knowledge"}};
        JSONObject unrelated=runtime.converse(new JSONObject(request.toString()).put("objectiveId","unrelated-first-source").put("requestId","unrelated-first-source").put("text","Nexus stores data."),()->false);
        String unrelatedSource=unrelated.getJSONObject("grounding").getString("utteranceSource"),revokedConfirmation="";
        JSONObject latest=null;
        for(int i=0;i<cases.length;i++){String[] row=cases[i];String key="source-transfer-"+i;
            JSONObject statement=runtime.converse(new JSONObject(request.toString()).put("objectiveId",key+"-statement").put("requestId",key+"-statement").put("text",row[0]),()->false);
            check("answered".equals(statement.opt("state"))&&Boolean.FALSE.equals(statement.getJSONObject("grounding").opt("worldEffectsExecuted")),"Original source statement not retained: "+statement.opt("blocker"));
            JSONObject question=runtime.converse(new JSONObject(request.toString()).put("objectiveId",key+"-question").put("requestId",key+"-question").put("text",row[1]),()->false);
            check("source-semantic-hypothesis".equals(question.getJSONObject("answers").opt("status")),"Previously ambiguous passive question did not produce source semantic candidates: "+question.opt("answers")+" / "+question.opt("blocker"));
            JSONArray candidates=question.getJSONObject("context").getJSONObject("discourse").getJSONObject("pendingSourceSemanticHypothesis").getJSONObject("body").getJSONArray("choices");
            int selected=0;for(int j=0;j<candidates.length();j++){JSONObject meaning=candidates.getJSONObject(j).getJSONObject("hypothesis").getJSONObject("meaningHypothesis");JSONArray atoms=meaning.getJSONArray("atoms");
                JSONObject atom=atoms.getJSONObject(0);JSONArray args=atom.getJSONArray("arguments");if(row[2].equals(atom.opt("predicate"))&&row[3].equals(args.opt(0))&&args.optJSONObject(1)!=null&&"object".equals(args.getJSONObject(1).opt("var")))selected=j+1;}
            check(selected>0,"Original-source candidate omitted intended role graph");
            latest=runtime.converse(new JSONObject(request.toString()).put("objectiveId",key+"-confirmation").put("requestId",key+"-confirmation").put("text","option "+selected),()->false);
            revokedConfirmation=latest.getJSONObject("grounding").getString("utteranceSource");
            check("answered".equals(latest.opt("state"))&&row[4].equals(latest.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object"))&&
                Boolean.FALSE.equals(latest.getJSONObject("grounding").opt("worldEffectsExecuted")),"Confirmed passive question did not retrieve actual remembered owner statement: "+latest.opt("answers"));
        }
        JSONObject feedback=latest.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic");
        JSONObject assessment=feedback.getJSONObject("assessment"),candidate=feedback.getJSONObject("candidate");
        check(feedback.getJSONObject("observations").length()==3&&assessment.getInt("fitConfirmedCount")==2&&!assessment.getBoolean("baselineExact")&&assessment.getBoolean("candidateExact")&&
            assessment.getBoolean("independentTransferPassed")&&!assessment.getBoolean("candidateHeldParametersUpdated")&&!assessment.getBoolean("independentOriginalSurfaceReplay"),"Actual source learning did not independently improve its held passive semantic construction: "+assessment);
        check(candidate.getJSONObject("independentSelection").getBoolean("independentTransferPassed")&&candidate.getString("revision").matches("[a-f0-9]{64}")&&
            !assessment.getBoolean("canonicalWrite"),"Local independently assessed candidate was not retained without canonical replacement");
        JSONObject stored=runtime.converse(new JSONObject(request.toString()).put("objectiveId","independent-new-transfer-statement").put("requestId","independent-new-transfer-statement").put("text","Control reads Knowledge."),()->false);
        check(stored.getBoolean("objectiveComplete"),"Novel independently authored evidence did not settle");
        JSONObject novel=runtime.converse(new JSONObject(request.toString()).put("objectiveId","independent-new-transfer-question").put("requestId","independent-new-transfer-question").put("text","What is read by Control?"),()->false);
        JSONObject inferred=novel.optJSONObject("contextInterpretation");
        check(inferred!=null&&"independently-learned-source-frame".equals(inferred.opt("basis"))&&inferred.getBoolean("symbolicallyVerified")&&!novel.getBoolean("objectiveComplete")&&"knowledge".equals(novel.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"A new question with the independently learned construction did not retrieve actual evidence without another teaching turn: "+novel.opt("answers")+" / "+novel.opt("blocker"));
        check(novel.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length()==3,"Automatic read-only interpretation was incorrectly used as owner-confirmed training data");
        JSONObject otherStatement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","new-source-role-transfer").put("requestId","new-source-role-transfer").put("text","Astra stores source."),()->false);
        check(otherStatement.getBoolean("objectiveComplete"),"Original novel source statement did not settle");
        JSONObject compound=runtime.converse(new JSONObject(request.toString()).put("objectiveId","independent-compound-questions").put("requestId","independent-compound-questions").put("text","What is read by Control? What is stored by Astra?"),()->false);
        String compoundOutput=System.getenv("CONTROL_JNI_COMPOUND_OUTPUT");if(compoundOutput!=null&&!compoundOutput.isBlank())Files.writeString(java.nio.file.Path.of(compoundOutput),compound.toString());
        JSONObject compoundAnswers=compound.optJSONObject("answers");check(compoundAnswers!=null&&"compound-answered".equals(compoundAnswers.opt("status"))&&compoundAnswers.getBoolean("allAnswered")&&compoundAnswers.getBoolean("containsSourceInferredReadings")&&!compound.getBoolean("objectiveComplete"),"Independent learned constructions were not composed as read-only questions: "+compound.opt("state")+" / "+compound.opt("phase")+" / "+compound.opt("answers")+" / "+compound.opt("blocker")+" / "+compound.opt("progress"));
        JSONArray clauses=compoundAnswers.getJSONArray("clauses");check(clauses.length()==2&&"knowledge".equals(clauses.getJSONObject(0).getJSONObject("answer").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object"))&&"source".equals(clauses.getJSONObject(1).getJSONObject("answer").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object"))&&clauses.getJSONObject(1).getJSONObject("clause").getJSONArray("interpretations").getJSONObject(0).getJSONArray("ownerConfirmedLexicalRoleEvidence").length()>0,"Separate learned query clauses did not retrieve their own original evidence");
        check(compound.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length()==3,"Read-only multi-question transfer leaked inferred examples into training");
        if(novelPredicate){
        JSONObject unfamiliar=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-question").put("requestId","novel-predicate-question").put("text","What is acquired by Control?"),()->false);
        JSONObject proposed=unfamiliar.optJSONObject("answers");check(proposed!=null&&"source-semantic-hypothesis".equals(proposed.opt("status")),"Original unseen source verb did not produce a reviewable lemma meaning: "+unfamiliar.opt("answers")+" / "+unfamiliar.opt("blocker"));
        int acquisitionChoice=sourcePredicateChoice(unfamiliar,"acquire","control",true);check(acquisitionChoice>0,"Original unseen lemma proposal omitted intended predicate");
        JSONObject confirmed=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-confirmation").put("requestId","novel-predicate-confirmation").put("text","option "+acquisitionChoice),()->false);
        check(confirmed.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length()==4,"Owner-confirmed unfamiliar lexical meaning was not retained as independent evidence");
        JSONObject freshStatement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-statement").put("requestId","novel-predicate-statement").put("text","Nexus acquires Knowledge."),()->false);
        if(freshStatement.optJSONObject("answers")!=null&&"source-semantic-hypothesis".equals(freshStatement.getJSONObject("answers").opt("status"))){
            int assertionChoice=sourcePredicateChoice(freshStatement,"acquire","nexus",false);check(assertionChoice>0,"Original new ground assertion lacked its exact lexical predicate");
            freshStatement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-assertion-confirmation").put("requestId","novel-predicate-assertion-confirmation").put("text","option "+assertionChoice),()->false);
        }
        check("answered".equals(freshStatement.opt("state"))&&freshStatement.optJSONObject("answers")!=null&&"supported".equals(freshStatement.getJSONObject("answers").opt("status"))&&freshStatement.optString("answer").contains("Nexus acquires Knowledge."),"Actual new source assertion was not acquired after explicit meaning review: "+freshStatement.opt("answers")+" / "+freshStatement.opt("blocker"));
        JSONObject transferred=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-transfer").put("requestId","novel-predicate-transfer").put("text","What is acquired by Nexus?"),()->false);
        check("answered".equals(transferred.opt("state"))&&transferred.optString("answer").contains("Nexus acquires Knowledge.")&&transferred.optJSONObject("contextInterpretation")!=null&&"independently-learned-source-frame".equals(transferred.getJSONObject("contextInterpretation").opt("basis"))&&"knowledge".equals(transferred.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"New confirmed predicate meaning did not transfer to unseen subject and actual original fact: "+transferred.opt("answers")+" / "+transferred.opt("blocker"));
        // A separate original observed fixture supplies a new tuple; the
        // earlier exact assertion never contained these subject/object roles.
        // Invoke the actual native generator, not the original sentence fallback.
        JSONObject acquiredContext=transferred.getJSONObject("context");
        JSONObject generationModel=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.bootstrap").put("requestId","source-projection-generation-model")).getJSONObject("model");
        JSONArray independentFacts=new JSONArray(acquiredContext.getJSONObject("knowledge").getJSONArray("bases").toString());
        String observedFixture="Independent fixture observation: Control obtains memory through the acquisition procedure.";
        independentFacts.put(new JSONObject().put("id",ControlCognitiveTasks.requestSha256(new JSONObject().put("observed",observedFixture))).put("atom",new JSONObject().put("predicate","acquire").put("negative",false).put("arguments",new JSONArray().put("control").put("memory"))).put("epistemic","observed").put("sources",new JSONArray().put("sha256:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("text",observedFixture)))));
        String novelQuestion="What is acquired by Control?";
        JSONObject nativeRequest=new JSONObject().put("operation","cognition.interact").put("requestId","source-projection-generation-new-tuple").put("objectiveId","source-projection-generation-new-tuple").put("text",novelQuestion).put("sourceId","utterance:"+ControlCognitiveTasks.requestSha256(new JSONObject().put("text",novelQuestion).put("fixture","new-tuple"))).put("language","en").put("objectiveAnalysisAuthorized",true).put("model",generationModel).put("facts",independentFacts).put("grant",new JSONObject().put("work",20000).put("transitions",8).put("memoryBytes",256L<<20));
        for(String key:new String[]{"nativeLearning","discourse","selfModel"})nativeRequest.put(key,acquiredContext.get(key));
        JSONObject composed=null;for(int i=0;i<100;i++){composed=NativeControlKernel.callAuthenticatedContinuation(nativeRequest);if(!"suspended".equals(composed.opt("state")))break;nativeRequest.put("checkpoint",composed.getJSONObject("checkpoint"));}
        check(composed!=null&&"answered".equals(composed.opt("state"))&&"Control acquires memory.".equals(composed.optString("answer")),"Novel subject and object did not compose into original lexical-sourced native generation");
        JSONObject rendered=composed.getJSONObject("checkpoint").getJSONObject("value").getJSONArray("responses").getJSONObject(0);
        check("source-lexical-projection-native-generation".equals(rendered.opt("basis"))&&!rendered.getBoolean("canonicalModelChanged")&&"realized".equals(rendered.getJSONObject("selected").getJSONObject("nativeRealization").opt("state")),"Novel expression did not use independently source-grounded compositional grammar");
        int originalLearnedCount=transferred.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length();
        check(originalLearnedCount>=4&&originalLearnedCount<=5,"Only owner-authored original confirmations may add new lexical training");
        JSONObject useStatement=runtime.converse(new JSONObject(request.toString()).put("objectiveId","source-morphology-statement").put("requestId","source-morphology-statement").put("text","Control uses memory."),()->false);
        check(useStatement.getBoolean("objectiveComplete"),"Original known source statement for new inflection did not settle");
        JSONObject morphology=runtime.converse(new JSONObject(request.toString()).put("objectiveId","new-independent-morphology-query").put("requestId","new-independent-morphology-query").put("text","What is used by Control?"),()->false);
        check(morphology.optJSONObject("contextInterpretation")!=null&&"independently-learned-source-frame".equals(morphology.getJSONObject("contextInterpretation").opt("basis"))&&"memory".equals(morphology.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"Independently assessed original lexical edit did not generalize to unseen surface form: "+morphology.opt("answers"));
        JSONArray roleEvidence=morphology.getJSONArray("interpretations").getJSONObject(0).getJSONArray("ownerConfirmedLexicalRoleEvidence");boolean independentlyGeneralized=false;
        for(int i=0;i<roleEvidence.length();i++){JSONObject row=roleEvidence.getJSONObject(i);if(row.optBoolean("morphologyGeneralizationEstablished")){independentlyGeneralized=row.getJSONArray("fitSources").length()==2&&row.getJSONArray("independentHeldSources").length()>0&&!row.getBoolean("currentExampleFitted")&&"used".equals(row.opt("currentSurface"));}}
        check(independentlyGeneralized&&morphology.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length()==originalLearnedCount,"Original fit and independent held lexical evidence did not remain separate, or current inferred form entered training");
        String confirmation=confirmed.getJSONObject("grounding").getString("utteranceSource");
        check(runtime.execute(new JSONObject().put("operation","source.delete").put("id",confirmation)).getBoolean("ok"),"Original novel predicate confirmation could not be revoked");
        JSONObject afterNovelRevocation=runtime.converse(new JSONObject(request.toString()).put("objectiveId","novel-predicate-revoked").put("requestId","novel-predicate-revoked").put("text","What is acquired by Nexus?"),()->false);
        JSONObject interpretation=afterNovelRevocation.optJSONObject("contextInterpretation");check(interpretation==null||!"independently-learned-source-frame".equals(interpretation.opt("basis")),"Revoked novel predicate confirmation remained an automatically grounded meaning");
        return;
        }

        check(runtime.execute(new JSONObject().put("operation","source.delete").put("id",unrelatedSource)).getBoolean("ok"),"Unrelated original evidence deletion did not settle");
        JSONObject postDelete=runtime.converse(new JSONObject(request.toString()).put("objectiveId","restored-independent-source").put("requestId","restored-independent-source").put("text","Control reads Knowledge."),()->false);
        check(postDelete.getJSONObject("context").getJSONObject("nativeLearning").getJSONObject("sourceSemantic").getJSONObject("observations").length()==3,"Unrelated source removal erased independently supported learned frames");
        JSONObject restored=runtime.converse(new JSONObject(request.toString()).put("objectiveId","restored-independent-question").put("requestId","restored-independent-question").put("text","What is read by Control?"),()->false);
        check("independently-learned-source-frame".equals(restored.getJSONObject("contextInterpretation").opt("basis"))&&"knowledge".equals(restored.getJSONObject("answers").getJSONArray("solutions").getJSONObject(0).getJSONObject("bindings").opt("object")),"Independently learned construction was not restored after an unrelated deletion");
        check(runtime.execute(new JSONObject().put("operation","source.delete").put("id",revokedConfirmation)).getBoolean("ok"),"Actual confirmation revocation did not settle");
        JSONObject afterRevocation=runtime.converse(new JSONObject(request.toString()).put("objectiveId","revoked-source-fact").put("requestId","revoked-source-fact").put("text","Control reads Knowledge."),()->false);
        JSONObject remaining=afterRevocation.getJSONObject("context").getJSONObject("nativeLearning").optJSONObject("sourceSemantic");
        check(remaining==null||remaining.getJSONObject("observations").length()<3,"Revoked confirmation remained in independent learning");
        JSONObject notRestored=runtime.converse(new JSONObject(request.toString()).put("objectiveId","revoked-source-question").put("requestId","revoked-source-question").put("text","What is read by Control?"),()->false);
        check("source-semantic-hypothesis".equals(notRestored.getJSONObject("answers").opt("status")),"Revoked independently qualified frame still automatically interpreted a question");

    }
    private static void productDefinitionDialogue(ControlCognitionRuntime runtime)throws Exception{
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Product workshop").put("conversation_id","ordinary-new-product-chat").put("language","en");
        String[] messages={"Design a software product that produces a greeting and presents it with punctuation.","option 1","name=Alice → Hello Alice","name=Ben → Hello Ben","name=Mara → Hello Mara","name=Ren → Hello Ren"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){
            String key="product-dialogue-"+i;
            latest=runtime.converse(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":"product-behavior-example-recorded";
            JSONObject answers=latest.optJSONObject("answers");
            check(answers!=null&&expected.equals(answers.opt("status"))&&!answers.getBoolean("externalEffectsAuthorized")&&!answers.getBoolean("architectureEstablished"),"Ordinary product workshop did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker")+" / "+latest.opt("answer"));
        }
        JSONObject draft=latest.getJSONObject("context").getJSONObject("discourse").getJSONObject("productArchitectureDraft").getJSONObject("body");
        JSONArray examples=draft.getJSONObject("behaviorExamples").getJSONArray("1");
        check(examples.length()==4&&"fit".equals(examples.getJSONObject(0).opt("partition"))&&"fit".equals(examples.getJSONObject(1).opt("partition"))&&"candidate-selection".equals(examples.getJSONObject(2).opt("partition"))&&"final-evaluation".equals(examples.getJSONObject(3).opt("partition")),"Original behavior partitions not retained: "+examples);
        JSONObject declaration=draft.getJSONObject("inferredDeclarations").getJSONObject("1");
        check("String".equals(declaration.opt("returnType"))&&"String".equals(declaration.getJSONArray("parameters").getJSONObject(0).opt("type"))&&!declaration.getBoolean("independentEvaluationUsedForInference"),"Original value examples did not establish an independent Kotlin interface");
        java.util.HashSet<String> roots=new java.util.HashSet<>();for(int i=0;i<examples.length();i++)roots.add(examples.getJSONObject(i).getString("sourceRoot"));
        check(roots.size()==4&&!draft.getJSONObject("decision").getBoolean("sourceChangesAuthorized"),"Review lost separate source identity or authorized an unapproved implementation");
    }
    private static void reviewedProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="reviewed-product-workshop";
        var first=source(runtime,"src/main/kotlin/core/Greetings.kt","","package app.core\nfun greeting(name: String): String = \"Hello \" + name\n");
        var second=source(runtime,"src/main/kotlin/core/Punctuation.kt","","package app.core\nfun exclaim(value: String): String = value + \"!\"\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/product-workshop","v1",List.of(first,second));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that produces a greeting and presents it with punctuation.","option 1","name=Alice → Hello Alice!","name=Ben → Hello Ben!","name=Mara → Hello Mara!","name=Ren → Hello Ren!"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){
            String key="reviewed-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Actual reviewed product workshop did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Completed workshop did not produce reviewed source design work");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized")&&digest.equals(result.opt("sourceIndexDigest")),"Actual workshop to original reviewed source construction design unresolved: "+result.opt("blocker")+" / "+result.opt("state"));
        JSONObject design=result.getJSONObject("designRequest"),comp=design.getJSONArray("components").getJSONObject(0);
        check(comp.getJSONArray("references").length()==2&&comp.getJSONArray("fit").length()==2&&comp.getJSONArray("selection").length()==1&&comp.getJSONArray("evaluation").length()==1&&!design.has("snapshot"),"Source-discovered design did not retain actual source mechanisms and isolated evaluation partitions");
        String designDigest=ControlCognitiveTasks.requestSha256(result);
        String construction=runtime.submitProductConstruction(taskId,designDigest);
        JSONObject constructedTask=await(work,construction);
        check(constructedTask.has("result"),"Actual product construction task failed: "+constructedTask);
        JSONObject constructed=constructedTask.getJSONObject("result");
        check("new-components-independently-assessed".equals(constructed.opt("state"))&&!constructed.getBoolean("publicationAuthorized")&&!constructed.getBoolean("originalSnapshotModified"),"Reviewed product design did not produce actual isolated new source: "+constructed.opt("state")+" / "+constructed.opt("blocker"));
        JSONArray components=constructed.getJSONArray("completedComponents"),finals=constructed.getJSONArray("finalAssessments");
        check(components.length()==1&&finals.length()==1&&components.getJSONObject(0).getJSONObject("source").getString("source").contains("fun productBehavior"),"Actual new source implementation or independent assessment missing");
        check(construction.equals(runtime.submitProductConstruction(taskId,designDigest)),"Exact product design approval queued duplicate construction");
        check(!constructed.has("isolatedSnapshot")&&constructed.optString("isolatedSnapshotDigest").matches("[a-f0-9]{64}"),"Retained Work duplicated decrypted original source or lost candidate identity");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),constructed.toString());

    }
    private static void targetInputProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="target-input-product-workshop";
        var first=source(runtime,"app/src/main/kotlin/app/core/Counter.kt","","package app.core\nfun increment(amount: Int): Int = amount + 1");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.core\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/new-target-input-product","v1",List.of(first,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that increments the requested value.","option 1","requested=4 → 5","requested=9 → 10","requested=12 → 13","requested=31 → 32"};JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="new-target-input-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original target-input dialogue did not reach "+expected+": "+latest.opt("answers"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state")),"Target input design not proposed");
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()>0&&component.getJSONObject("declaration").getJSONArray("parameters").getJSONObject(0).getString("name").equals("requested"),"Product architecture did not retain independent original target input identity");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject finished=await(work,construction).getJSONObject("result");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized"),"Source-owned target input construction unresolved: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress"));
        String code=finished.getJSONArray("completedComponents").getJSONObject(0).getJSONObject("source").getString("source");
        check(code.contains("requested")&&code.contains("increment")&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"New source did not independently use original reusable mechanism with target input: "+code);
    }
    private static void greenfieldRecordWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="greenfield-record-product";
        var readme=source(runtime,"README.md","","New project with no reusable Kotlin source.");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.state\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/greenfield-state-app","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that produces the updated state value.","option 1",
            "current={\"count\":2,\"ready\":true}, delta=3 → {\"total\":5,\"enabled\":true,\"status\":\"retained\",\"original\":2,\"change\":3}",
            "current={\"count\":7,\"ready\":false}, delta=1 → {\"total\":8,\"enabled\":false,\"status\":\"retained\",\"original\":7,\"change\":1}",
            "current={\"count\":10,\"ready\":true}, delta=4 → {\"total\":14,\"enabled\":true,\"status\":\"retained\",\"original\":10,\"change\":4}",
            "current={\"count\":21,\"ready\":false}, delta=5 → {\"total\":26,\"enabled\":false,\"status\":\"retained\",\"original\":21,\"change\":5}"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="greenfield-record-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original state product dialogue did not reach "+expected+": "+latest.opt("answers"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state")),"Greenfield state schema did not produce design");
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==0&&component.getJSONObject("declaration").getJSONArray("dataClasses").length()==2,"Source-defined value shapes were not preserved as original nominal data contracts");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject finished=await(work,construction).getJSONObject("result");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized"),"Source-derived state code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);String code=built.getJSONObject("source").getString("source");
        check(code.contains("data class ProductBehaviorResult")&&code.contains(".count")&&code.contains(".ready")&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"New concrete compiled source contract or independent original state recheck missing: "+code);
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Original Gradle module build plan missing");
    }
    private static void greenfieldProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="greenfield-product-workshop";
        var readme=source(runtime,"README.md","","New project with no reusable Kotlin source.");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.greenfield\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/greenfield-product","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that calculates the combined allocation.","option 1","first=2, second=3, scale=7 → 35","first=5, second=1, scale=4 → 24","first=6, second=3, scale=5 → 45","first=10, second=7, scale=3 → 51"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="greenfield-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original greenfield dialogue did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original greenfield product did not enter reviewed construction pathway");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Greenfield design did not establish source independent construction: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==0&&component.getJSONArray("fit").length()==2,"Greenfield component fabricated existing repository references or training examples");
        check(component.getString("path").startsWith("app/src/main/kotlin/app/greenfield/product/")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getBoolean("conventionalSourceSetCandidate"),"Greenfield module destination was not inferred from actual reviewed build configuration");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject constructionTask=await(work,construction),finished=constructionTask.getJSONObject("result");
        String diagnosticOutput=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(diagnosticOutput!=null&&!diagnosticOutput.isBlank())Files.writeString(java.nio.file.Path.of(diagnosticOutput),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized")&&!finished.getBoolean("originalSnapshotModified"),"Original greenfield code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress")+" / "+constructionTask.opt("status"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);
        check(built.getJSONObject("referenceAdmission").getInt("reviewedTotal")==0&&built.getJSONObject("referenceAdmission").getInt("primitiveSourcesAdmitted")>0&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"Native primitive composition or independent held source recheck missing");
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Greenfield build plan did not preserve actual module provenance");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void collectionProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="collection-product-workshop";
        var readme=source(runtime,"README.md","","New project with no reusable Kotlin source.");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.collections\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/collection-product","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that transforms qualifying state counts.","option 1","values=[1,3,7], lower=3, delta=2 → [5,9]","values=[-1,0,4], lower=0, delta=3 → [3,7]","values=[8,2,5], lower=5, delta=-1 → [7,4]","values=[4,7,-2,7], lower=4, delta=2 → [6,9,9]"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="collection-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original collection dialogue did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original collection product did not enter reviewed construction pathway");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Collection design did not establish source independent construction: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==0&&component.getJSONArray("fit").length()==2,"Collection component fabricated existing repository references or training examples");
        check(component.getString("path").startsWith("app/src/main/kotlin/app/collections/product/")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getBoolean("conventionalSourceSetCandidate"),"Collection module destination was not inferred from actual reviewed build configuration");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject constructionTask=await(work,construction),finished=constructionTask.getJSONObject("result");
        String diagnosticOutput=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(diagnosticOutput!=null&&!diagnosticOutput.isBlank())Files.writeString(java.nio.file.Path.of(diagnosticOutput),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized")&&!finished.getBoolean("originalSnapshotModified"),"Original collection code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress")+" / "+constructionTask.opt("status"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);
        check(built.getJSONObject("referenceAdmission").getInt("reviewedTotal")==0&&built.getJSONObject("referenceAdmission").getInt("primitiveSourcesAdmitted")>0&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"Native primitive composition or independent held source recheck missing");
        String sourceCode=built.getJSONObject("source").getString("source");
        check(sourceCode.contains(".filter")&&sourceCode.contains(".map")&&sourceCode.contains("List<Int>")&&built.getJSONObject("referenceAdmission").getJSONObject("originalCollectionVocabulary").getBoolean("originalGenericSyntax"),"Original scoped collection transformations did not compose into actual typed Kotlin: "+sourceCode);
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Collection build plan did not preserve actual module provenance");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void elementProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="element-product-workshop";
        var readme=source(runtime,"README.md","","New project with no reusable Kotlin source.");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.collections\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/element-product","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that transforms each original state count independently.","option 1","values=[-2,3,7], delta=2 → [6,11,51]","values=[0,4,-3], delta=3 → [3,19,12]","values=[8,2,-5], delta=-1 → [63,3,24]","values=[4,7,-2,7], delta=2 → [18,51,6,51]"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="element-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original collection dialogue did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original collection product did not enter reviewed construction pathway");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Collection design did not establish source independent construction: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==0&&component.getJSONArray("fit").length()==2,"Collection component fabricated existing repository references or training examples");
        check(component.getString("path").startsWith("app/src/main/kotlin/app/collections/product/")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getBoolean("conventionalSourceSetCandidate"),"Collection module destination was not inferred from actual reviewed build configuration");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject constructionTask=await(work,construction),finished=constructionTask.getJSONObject("result");
        String diagnosticOutput=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(diagnosticOutput!=null&&!diagnosticOutput.isBlank())Files.writeString(java.nio.file.Path.of(diagnosticOutput),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized")&&!finished.getBoolean("originalSnapshotModified"),"Original collection code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress")+" / "+constructionTask.opt("status"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);
        check(built.getJSONObject("referenceAdmission").getInt("reviewedTotal")==0&&built.getJSONObject("referenceAdmission").getInt("primitiveSourcesAdmitted")>0&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"Native primitive composition or independent held source recheck missing");
        String sourceCode=built.getJSONObject("source").getString("source");
        check(sourceCode.contains("*")&&sourceCode.contains(".map")&&sourceCode.contains("List<Int>")&&"seed".equals(built.getJSONObject("referenceAdmission").getString("elementSeedOutcome"))&&built.getJSONObject("referenceAdmission").getLong("elementSeedAttempts")>0,"Original element-level source projection did not construct new scoped Kotlin lambda: "+sourceCode);
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Collection build plan did not preserve actual module provenance");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void filterProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="filter-product-workshop";
        var readme=source(runtime,"README.md","","New project with no reusable Kotlin source.");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.collections\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/filter-product","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that retains original state counts according to their divisibility relationship.","option 1","values=[-3,0,2,3,4,5], divisor=2 → [0,2,4]","values=[6,7,9,12], divisor=3 → [6,9,12]","values=[1,2,4,6], divisor=2 → [2,4,6]","values=[5,10,15,-3,20], divisor=5 → [5,10,15,20]"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="filter-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original collection dialogue did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original collection product did not enter reviewed construction pathway");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Collection design did not establish source independent construction: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==0&&component.getJSONArray("fit").length()==2,"Collection component fabricated existing repository references or training examples");
        check(component.getString("path").startsWith("app/src/main/kotlin/app/collections/product/")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getBoolean("conventionalSourceSetCandidate"),"Collection module destination was not inferred from actual reviewed build configuration");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject constructionTask=await(work,construction),finished=constructionTask.getJSONObject("result");
        String diagnosticOutput=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(diagnosticOutput!=null&&!diagnosticOutput.isBlank())Files.writeString(java.nio.file.Path.of(diagnosticOutput),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized")&&!finished.getBoolean("originalSnapshotModified"),"Original collection code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress")+" / "+constructionTask.opt("status"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);
        check(built.getJSONObject("referenceAdmission").getInt("reviewedTotal")==0&&built.getJSONObject("referenceAdmission").getInt("primitiveSourcesAdmitted")>0&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"Native primitive composition or independent held source recheck missing");
        String sourceCode=built.getJSONObject("source").getString("source");
        check(sourceCode.contains("%")&&sourceCode.contains(".filter")&&sourceCode.contains("List<Int>")&&"seed".equals(built.getJSONObject("referenceAdmission").getString("elementSeedOutcome"))&&built.getJSONObject("referenceAdmission").getLong("elementSeedAttempts")>0,"Original subsequence-level source projection did not construct new scoped Kotlin lambda: "+sourceCode);
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Collection build plan did not preserve actual module provenance");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void mixedProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="mixed-product-workshop";
        var readme=source(runtime,"app/src/main/kotlin/app/mixed/Identity.kt","","package app.mixed\nfun identity(value: Int): Int = value");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.mixed\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/mixed-product","v1",List.of(readme,settings,build));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that calculates the combined allocation.","option 1","first=2, second=3, scale=7 → 35","first=5, second=1, scale=4 → 24","first=6, second=3, scale=5 → 45","first=10, second=7, scale=3 → 51"};
        JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="mixed-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":i<5?"product-behavior-example-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"Original mixed dialogue did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original mixed product did not enter reviewed construction pathway");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state"))&&!result.getBoolean("publicationAuthorized"),"Mixed design did not establish source independent construction: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("references").length()==1&&component.getJSONArray("fit").length()==2,"Mixed component fabricated existing repository references or training examples");
        check(component.getString("path").startsWith("app/src/main/kotlin/app/mixed/product/")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getBoolean("conventionalSourceSetCandidate"),"Mixed module destination was not inferred from actual reviewed build configuration");
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject constructionTask=await(work,construction),finished=constructionTask.getJSONObject("result");
        String diagnosticOutput=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(diagnosticOutput!=null&&!diagnosticOutput.isBlank())Files.writeString(java.nio.file.Path.of(diagnosticOutput),finished.toString());
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized")&&!finished.getBoolean("originalSnapshotModified"),"Original mixed code did not independently verify: "+finished.opt("state")+" / "+finished.opt("blocker")+" / "+finished.opt("progress")+" / "+constructionTask.opt("status"));
        JSONObject built=finished.getJSONArray("completedComponents").getJSONObject(0);
        check(built.getJSONObject("referenceAdmission").getInt("reviewedTotal")==1&&built.getJSONObject("referenceAdmission").getInt("admitted")==1&&built.getJSONObject("referenceAdmission").getJSONObject("lastSourceRefinement").getBoolean("sourceExtended")&&!built.getJSONObject("referenceAdmission").getJSONObject("lastSourceRefinement").getBoolean("previousRejectedTrialsRevisited")&&built.getJSONObject("referenceAdmission").getJSONObject("independentPrimitiveFallback").getBoolean("originalGenericSyntax")&&built.getJSONObject("referenceAdmission").getInt("primitiveSourcesAdmitted")>0&&finished.getJSONArray("finalAssessments").getJSONObject(0).getJSONObject("relinkedSourceReceipt").getBoolean("passed"),"Native primitive composition or independent held source recheck missing");
        check(finished.getJSONObject("buildVerificationPlan").getBoolean("allComponentsMapped")&&!finished.getJSONObject("buildVerificationPlan").getBoolean("buildExecutionObserved"),"Mixed build plan did not preserve actual module provenance");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void sourceAuthoredProductWorkshop(ControlCognitionRuntime runtime)throws Exception{
        String project="Repository integration",chat="source-authored-product-workshop";
        String tests="package app.ui\nimport kotlin.test.Test\nimport kotlin.test.assertEquals\n";
        var first=source(runtime,"app/src/main/java/app/ui/Greeting.kt","","package app.ui\nfun greeting(name: String): String = \"Hello \" + name\n");
        var fit=source(runtime,"app/src/test/java/app/ui/First.kt","",tests+"class First { @Test fun expect() { assertEquals(\"Hello Ada\", greeting(\"Ada\")); assertEquals(\"Hello Ben\", greeting(\"Ben\")) } }");
        var selection=source(runtime,"app/src/test/java/app/ui/Second.kt","",tests+"class Second { @Test fun expect() { assertEquals(\"Hello Kai\", greeting(\"Kai\")) } }");
        var held=source(runtime,"app/src/test/java/app/ui/Third.kt","",tests+"class Third { @Test fun expect() { assertEquals(\"Hello Rin\", greeting(\"Rin\")) } }");
        var settings=source(runtime,"settings.gradle.kts","","include(\":app\")\n");
        var build=source(runtime,"app/build.gradle.kts","","plugins { id(\"com.android.application\"); id(\"org.jetbrains.kotlin.android\") }\nandroid { namespace = \"app.ui\" }");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository(project,"owner/source-authored-product","v1",List.of(settings,build,first,fit,selection,held));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");var admission=runtime.reviewedRepository(project,index,digest);
        JSONObject request=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",project).put("conversation_id",chat).put("language","en");
        String[] messages={"Design a software product that produces a greeting.","option 1","Implement the product."};JSONObject latest=null;
        for(int i=0;i<messages.length;i++){String key="source-authored-product-"+i;
            latest=runtime.converseReviewedEvidence(new JSONObject(request.toString()).put("objectiveId",key).put("requestId",key).put("text",messages[i]),latest==null?null:latest.getJSONObject("context"),admission.evidence(),()->admission.lease().current(),false,()->false);
            String expected=i==0?"product-architecture-proposed":i==1?"product-architecture-direction-recorded":"reviewable-local-work";
            check(expected.equals(latest.getJSONObject("answers").opt("status")),"No-example owner product request did not reach "+expected+": "+latest.opt("answers")+" / "+latest.opt("blocker"));
        }
        JSONObject local=ControlCognitivePresentation.nativeLocalWorkGoal(latest);
        check(local!=null&&"product.workshop_design".equals(local.getJSONObject("plan").opt("capability")),"Original concept did not discover reviewed source contract work");
        JSONObject queued=runtime.submitReviewedLocalWork(project,chat,new JSONArray().put(new JSONObject().put("taskId",index).put("snapshotDigest",digest)),latest.getJSONObject("context"),new JSONArray(),new JSONArray(),local.getJSONObject("plan"));
        String taskId=queued.getJSONArray("queued").getJSONObject(0).getString("taskId");JSONObject result=await(work,taskId).getJSONObject("result");
        check("workshop-design-proposed".equals(result.opt("state")),"Actual original source contract discovery did not establish a reviewable design: "+result.opt("state"));
        JSONObject component=result.getJSONObject("designRequest").getJSONArray("components").getJSONObject(0);
        check(component.getJSONArray("fit").length()==2&&component.getJSONArray("selection").length()==1&&component.getJSONArray("evaluation").length()==1&&component.getJSONObject("declaration").getJSONObject("sourceAuthoredBehavior").getBoolean("ownerReviewRequired"),"Actual independent source contracts or owner review missing");
        check(component.getString("path").equals("app/src/main/java/app/ui/product/ProductBehavior.kt")&&component.getJSONObject("declaration").getJSONObject("sourceModulePlacement").getString("buildSource").equals("app/build.gradle.kts"),"Actual source architecture was not placed in the exact reviewed Android module: "+component.optString("path"));
        String construction=runtime.submitProductConstruction(taskId,ControlCognitiveTasks.requestSha256(result));JSONObject finished=await(work,construction).getJSONObject("result");
        check("new-components-independently-assessed".equals(finished.opt("state"))&&!finished.getBoolean("publicationAuthorized"),"Actual source-derived product was not independently constructed: "+finished.opt("state"));
        JSONObject buildPlan=finished.getJSONObject("buildVerificationPlan");
        check(buildPlan.getString("reviewedRepositoryRevision").equals("v1")&&buildPlan.getString("reviewedRepositoryId").equals("owner/source-authored-product")&&buildPlan.getBoolean("allComponentsMapped")&&buildPlan.getString("planSha256").matches("[a-f0-9]{64}")&&buildPlan.getJSONArray("originalSourcePins").length()==6&&buildPlan.getJSONArray("generatedFiles").length()==1&&!buildPlan.getBoolean("buildExecutionObserved")&&buildPlan.getBoolean("ownerApprovalRequired"),"Exact source-owned build gate proposal not retained independently from source assessment");
        JSONObject module=buildPlan.getJSONArray("modules").getJSONObject(0);
        check(":app".equals(module.getString("moduleId"))&&module.getString("settingsSourceSha256").matches("[a-f0-9]{64}")&&module.getString("buildSourceSha256").matches("[a-f0-9]{64}"),"Original reviewed Gradle module build source pins missing");
        String output=System.getenv("CONTROL_JNI_PRODUCT_OUTPUT");if(output!=null&&!output.isBlank())java.nio.file.Files.writeString(java.nio.file.Path.of(output),finished.toString());
    }
    private static void retainedKotlinMembers(ControlCognitionRuntime runtime)throws Exception{
        var state=source(runtime,"src/main/kotlin/core/DownloadState.kt","","package app.core\ndata class DownloadState(val count: Int, val ready: Boolean) {\n fun advance(delta: Int): DownloadState = DownloadState(count + delta, ready)\n fun label(): String = if (ready) \"Ready\" else \"Waiting\"\n fun summary(delta: Int): String = advance(delta).label()\n}\n");
        var entrySource=source(runtime,"src/main/kotlin/ui/Queue.kt","","package app.ui\nimport app.core.DownloadState\nfun next(state: DownloadState, delta: Int): String = state.advance(delta).summary(1)\n");
        ControlCognitiveTasks work=tasks(runtime);String index=runtime.submitRetainedRepository("Repository integration","owner/kotlin-members","v1",List.of(state,entrySource));
        JSONObject indexed=await(work,index).getJSONObject("result");String digest=indexed.getString("snapshotDigest");
        JSONObject entry=new JSONObject().put("language","kotlin").put("path",entrySource.path()).put("symbol","next").put("parameterTypes",new JSONArray().put("DownloadState").put("Int"));
        String task=runtime.submitRepositoryExecution(index,digest,entry,new JSONObject().put("state",new JSONObject().put("count",1).put("ready",true)).put("delta",2));
        JSONObject completed=await(work,task);check(completed.has("result"),"Actual Kotlin receiver source task failed: "+completed);
        JSONObject result=completed.getJSONObject("result");
        check("repository-computed".equals(result.opt("state"))&&"Ready".equals(result.opt("result"))&&!result.getBoolean("ambientCodeExecuted"),"Actual class-owned immutable state and member dispatch not executed: "+result);
        JSONObject identity=result.getJSONObject("identity");check(identity.getJSONArray("resolvedSymbols").toString().contains("app.core.DownloadState")&&identity.getJSONArray("resolvedSymbols").toString().contains("advance"),"Exact class receiver source ownership absent");
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library is unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("native-repository-index-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
        if("1".equals(System.getenv("CONTROL_JNI_KOTLIN_MEMBERS_ONLY"))){retainedKotlinMembers(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","immutable original Kotlin class receivers, chained state transitions, and exact member source dispatch"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_AUTHORED_PRODUCT_ONLY"))){sourceAuthoredProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary idea and implementation request, actual original test contract discovery without manually authored examples, reviewed isolated Kotlin construction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_REVIEWED_PRODUCT_ONLY"))){reviewedProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary reviewed product workshop to source-discovered typed architecture from actual retained repository"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_PRODUCT_DIALOGUE_ONLY"))){productDefinitionDialogue(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary persistent product definition, owner architecture direction and source-separated new Kotlin interface evidence"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_TARGET_INPUT_PRODUCT_ONLY"))){targetInputProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original reusable source and distinct owner-authored target input identity"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_GREENFIELD_RECORD_ONLY"))){greenfieldRecordWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","greenfield original nested value inputs and source-shaped record construction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_MIXED_PRODUCT_ONLY"))){mixedProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","mixed reviewed original Kotlin source and independently acquired generic language primitives"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_FILTER_PRODUCT_ONLY"))){filterProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source subsequence correspondence and independent whole-list Kotlin selective synthesis"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_ELEMENT_PRODUCT_ONLY"))){elementProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source element-level correspondence and independent whole-list Kotlin synthesis"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_COLLECTION_PRODUCT_ONLY"))){collectionProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source generic collection idioms and independently assessed new typed Kotlin list composition"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_GREENFIELD_PRODUCT_ONLY"))){greenfieldProductWorkshop(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","greenfield original dialogue and primitive-based source construction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SYSTEM_SOURCE_ONLY"))||"1".equals(System.getenv("CONTROL_JNI_SYSTEM_WORKFLOW_SOURCE_ONLY"))||"1".equals(System.getenv("CONTROL_JNI_SYSTEM_INFERRED_SOURCE_ONLY"))||"1".equals(System.getenv("CONTROL_JNI_SYSTEM_ANALYTICS_ONLY"))){completeSystemSourceWorkshop(runtime,"1".equals(System.getenv("CONTROL_JNI_SYSTEM_WORKFLOW_SOURCE_ONLY"))||"1".equals(System.getenv("CONTROL_JNI_SYSTEM_ANALYTICS_ONLY")),"1".equals(System.getenv("CONTROL_JNI_SYSTEM_INFERRED_SOURCE_ONLY")));System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","natural-language interconnected system contract and isolated Android source construction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_OWNED_MECHANISM_ONLY"))){retainedOwnedMechanism(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","objective-driven acquisition and composition of original Control source mechanism"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_INTERFACE_REVISION_ONLY"))){reviseActualRenderedInterfaces();System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native source revision from actual measured browser render evidence"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_GRAPH_RECURRENCE_ONLY"))){retainedGraphRecurrence(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native original dependency-recursion synthesis and isolated graph source"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_NATIVE_FEATURE_LEARNING_ONLY"))){retainedNativeFeatureLearning(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original native typed feature learning and independent candidate assessment"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_COMPILER_FEEDBACK_ONLY"))){retainedCompilerFeedback(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original compiler-feedback-driven source adaptation"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_RESOURCE_PIPELINE_ONLY"))){retainedResourceEffectPipeline(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native inferred concurrent resource effect pipeline source"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_LIFECYCLE_ONLY"))){retainedInventedLifecycle(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native original event lifecycle derivation, background durable worker source and independent event traces"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SEMANTIC_EXPRESSION_ONLY"))){retainedSemanticExpressionMechanism(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native source-free semantic operator invention and typed interface composition"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_INVENTED_INTERFACES_ONLY"))){retainedInventedInterfaces(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","native objective-specific interface composition and worker source Work"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_INVENTED_MECHANISMS_ONLY"))){retainedInventedMechanisms(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","natural objective to original non-framework native programs and cross-language source Work"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_OWN_SOURCE_ONLY"))){retainedOwnControlSourceAudit(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original Control Rust source and actual native asymmetric compatibility behavior"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_PYTHON_EXCEPTION_ONLY"))){retainedOriginalPythonExceptionFrontier(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original full Python package retained Work and Elysium exception frontier"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_BEHAVIORAL_COMPILER_ONLY"))){retainedOriginalBehavioralCompilerFrontier(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original reported behavior to native compiler-backed source frontier and Elysium presentation"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_COMPOSITION_REPAIR_ONLY"))){retainedOriginalOutputComposition(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original document objective and native construction of missing typed output composition"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_DATAFLOW_REPAIR_ONLY"))){retainedInputDependentSourceCorrection(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original document dataflow objective and native typed lexical reference correction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_JAVA_INTEGER_REPAIR_ONLY"))){retainedJavaIntegerSourceCorrection(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original Java integer computation and no-entrypoint native numeric source repair"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_PARTIAL_INDEX_REPAIR_ONLY"))){retainedBlockedIndexCompactCorrection(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source manifest preserved across actual blocked structural index and compact source repair"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_AUTODISCOVERY_REPAIR_ONLY"))){retainedAutodiscoveredSourceRepair(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","retained original source no-entrypoint native role discovery and actual isolated repair"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_COMPOUND_REPAIR_ONLY"))){retainedCompoundObjectiveRepair(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","objective-derived compound source correction across reviewed Kotlin modules"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_OBJECTIVE_REPAIR_ONLY"))){retainedObjectiveSourceRepair(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","objective-derived isolated source correction and actual re-linked dependent behavior"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_DIAGNOSTIC_ONLY"))){retainedSourceBehaviorDiagnosis(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","objective-derived source-only defect diagnosis and Elysium contradiction observation"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_BEHAVIOR_ONLY"))||"1".equals(System.getenv("CONTROL_JNI_SOURCE_BEHAVIOR_CHAT_ONLY"))){retainedSourceBehaviorProbes(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source-derived behavior observations without tests through retained Work"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_PHRASE_SOURCE_ONLY"))){originalPhraseSource(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source multiword boundary evidence in native language analysis and Chat"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_LEXICAL_SOURCE_ONLY"))){originalLexicalSource(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","original source lexical bank and contextual synonym hypotheses in native Chat"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_OPEN_PREDICATE_ONLY"))){sourceSemanticTransfer(runtime,true);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","open original new predicate learning, actual source fact, new subject transfer and revocation"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_SOURCE_TRANSFER_ONLY"))){sourceSemanticTransfer(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","three source-confirmed questions, independent held semantic frame acquisition, and original remembered answers"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_JOINT_MEANING_ONLY"))){sourceSemanticQuestion(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","ordinary previously unparsed question to source-grounded meaning clarification and remembered evidence"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_GENERAL_OBJECTIVE_ONLY"))){retainedKotlinRepair(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","source-trained native structural-semantic objective to reviewed repository maintenance and isolated correction"));return;}
        if("1".equals(System.getenv("CONTROL_JNI_PARAPHRASE_WORK_ONLY"))){retainedTypedGoalContinuation(runtime);System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("androidDeviceExecuted",false).put("scope","owner confirmed ordinary wording pairs through retained native Work candidate qualification and reviewed Chat"));return;}
        retainedKotlinSource(runtime);retainedKotlinRepair(runtime);retainedKotlinAndroidStructure(runtime);retainedKotlinRecords(runtime);
        if("1".equals(System.getenv("CONTROL_JNI_KOTLIN_REPOSITORY_ONLY"))){System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("scope","retained Kotlin original source execution and acquisition").put("androidDeviceExecuted",false).put("generalRepositoryQualified",false));return;}
        retainedJavaNamespace(runtime);
        if("1".equals(System.getenv("CONTROL_JNI_JAVA_REPOSITORY_ONLY"))){
            System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
                .put("scope","retained Java repository and original-contract maintenance").put("androidDeviceExecuted",false).put("generalRepositoryQualified",false));
            return;
        }
        retainedTypedGoalContinuation(runtime);
        String marker="PRIVATE_REPOSITORY_TEXT_SENTINEL";
        String code="# "+marker+"\nfrom .policy import factor\ndef compute(value):\n    return ["+
            String.join(",",java.util.Collections.nCopies(80,"factor(value)"))+"]\n";
        var first=source(runtime,"pkg/entry.py","pkg.entry",code);
        var second=source(runtime,"pkg/policy.py","pkg.policy","def factor(value):\n    return value * 7\n");
        String emptySha="e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        JSONObject empty=runtime.retainRepositoryFile("Repository integration","owner/repo","commit-one","pkg/__init__.py","",emptySha);
        var packageMarker=new ControlRepositoryAcquisition.Selection(empty.getString("source_id"),"commit-one",emptySha,"pkg/__init__.py","pkg");
        var selected=List.of(first,second,packageMarker);
        boolean denied=false;
        try{runtime.submitRetainedRepository("Repository integration","owner/repo","commit-one",List.of(
            new ControlRepositoryAcquisition.Selection(first.sourceId(),first.sourceRevision(),"0".repeat(64),first.path(),first.module()),second));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Changed retained source digest was accepted");
        String id=runtime.submitRetainedRepository("Repository integration","owner/repo","commit-one",selected);
        ControlCognitiveTasks work=tasks(runtime);
        JSONObject task=null;long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(90);
        while(System.nanoTime()<until){
            task=work.task(id);
            if("completed".equals(task.opt("status"))||"failed".equals(task.opt("status"))||("blocked".equals(task.opt("status"))&&task.has("result")))break;
            Thread.sleep(10);
        }
        check(task!=null&&"completed".equals(task.opt("status")),"Retained repository work did not complete: "+task);
        JSONObject request=task.getJSONObject("request"),result=task.getJSONObject("result"),cursor=task.getJSONObject("checkpoint").getJSONObject("nativeComputation");
        check(request.getBoolean("retainedRepository")&&!request.has("snapshot")&&!cursor.has("snapshot"),"Original source snapshot was duplicated into durable work");
        check(!task.toString().contains(marker),"Raw original source was retained outside its owner store");
        check(result.getJSONObject("progress").getLong("workTotal")>32&&result.getJSONObject("progress").getInt("filesProcessed")==3,
            "The repository result did not complete across the native grant");
        check(Boolean.FALSE.equals(result.opt("ambientCodeExecuted"))&&Boolean.FALSE.equals(result.opt("generalRepositoryComprehension")),"An index falsely claimed execution or general comprehension");
        boolean matchingImport=false;
        JSONArray links=result.getJSONArray("links");
        for(int i=0;i<links.length();i++){JSONObject row=links.getJSONObject(i);
            if(".policy.factor".equals(row.opt("target"))&&row.optJSONArray("candidateSourcePaths")!=null&&
                "pkg/policy.py".equals(row.getJSONArray("candidateSourcePaths").optString(0)))matchingImport=true;}
        check(matchingImport,"Relative import was not linked to the exact supplied source candidate");
        denied=false;
        try{runtime.submit(new JSONObject().put("objective","Unauthorized retained source work").put("request",request));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Generic submission admitted host-owned retained repository pins");
        denied=false;
        try{runtime.submit(new JSONObject().put("objective","Forged reviewed claims").put("request",new JSONObject()
            .put("operation","cognition.interact").put("reviewedSources",new JSONArray())));}
        catch(SecurityException expected){denied=true;}
        check(denied,"Generic submission admitted host-reviewed evidence");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",first.sourceId()));
        boolean removed=false;
        try{work.task(id);}catch(IllegalArgumentException expected){removed=true;}
        check(removed,"Revoked source left dependent repository work accessible");
        // Actual native source acquisition, repair, reconstruction and held
        // caller verification through Android's retained task/source path.
        var repairSource=source(runtime,"repair/policy.py","repair.policy","def build(name):\n    return {\"name\": name, \"ready\": False}\n");
        var reference=source(runtime,"repair/reference.py","repair.reference","# "+marker+"\ndef sample():\n    return True\n");
        var caller=source(runtime,"repair/caller.py","repair.caller","from .policy import build\ndef compose(name):\n    return {\"task\": build(name)}\n");
        String indexId=runtime.submitRetainedRepository("Repository integration","owner/repair","commit-two",List.of(repairSource,reference,caller));
        JSONObject indexed=await(work,indexId);check("completed".equals(indexed.opt("status")),"Repair source index did not finish: "+indexed);
        String digest=indexed.getJSONObject("result").getString("snapshotDigest");
        JSONObject entry=new JSONObject().put("module","repair.policy").put("symbol","build"),consumer=new JSONObject().put("module","repair.caller").put("symbol","compose");
        JSONArray refs=new JSONArray().put(new JSONObject().put("module","repair.reference").put("symbol","sample"));
        JSONArray fit=new JSONArray().put(observation("fit-one","fit","delta",false)).put(observation("fit-two","fit","gamma",false));
        JSONArray held=new JSONArray().put(new JSONObject().put("entry",entry).put("cases",new JSONArray().put(observation("held-target","evaluation","élan",false))))
            .put(new JSONObject().put("entry",consumer).put("cases",new JSONArray().put(observation("held-caller","evaluation","alpha",true))));
        denied=false;try{runtime.submitRepositoryRepair(indexId,"0".repeat(64),entry,refs,fit,held);}catch(SecurityException expected){denied=true;}
        check(denied,"Changed index digest was accepted for a source repair");
        String repairId=runtime.submitRepositoryRepair(indexId,digest,entry,refs,fit,held);
        JSONObject repaired=await(work,repairId),report=repaired.getJSONObject("result");
        check("repository-revision-assessed".equals(report.opt("state"))&&report.getJSONObject("detail").getBoolean("declaredCasesPassed"),"Native retained source repair was not assessed: "+report);
        check(report.getJSONArray("assessment").length()==5&&!report.getBoolean("publicationAuthorized"),"Unexpected assessment or publication grant");
        JSONObject repairCursor=repaired.getJSONObject("checkpoint").getJSONObject("nativeComputation");
        check(!repaired.getJSONObject("request").has("snapshot")&&!repairCursor.has("snapshot")&&!repaired.toString().contains(marker),"A retained repair duplicated unrelated original source bytes");
        denied=false;try{runtime.submit(new JSONObject().put("objective","Forged repair request").put("request",repaired.getJSONObject("request")));}catch(SecurityException expected){denied=true;}
        check(denied,"Generic submission admitted a retained source repair");
        var fitTest=source(runtime,"repair/test_fit.py","repair.test_fit","from repair.policy import build as make\ndef test_fit():\n    assert make('alpha') == {'name':'alpha','ready':True}\n");
        var heldTest=source(runtime,"repair/test_held.py","repair.test_held","from repair.policy import build\ndef helper():\n    return True\ndef test_held():\n    assert build('beta') == {'name':'beta','ready':True}\n");
        var callerTest=source(runtime,"repair/test_caller.py","repair.test_caller","from repair.caller import compose\ndef test_consumer():\n    assert compose('gamma') == {'task':{'name':'gamma','ready':True}}\n");
        String contractIndex=runtime.submitRetainedRepository("Repository integration","owner/contract-repo","commit-contracts",List.of(repairSource,reference,caller,fitTest,heldTest,callerTest));
        JSONObject contractIndexed=await(work,contractIndex).getJSONObject("result");
        String contractTaskId=runtime.submitRepositoryContracts(contractIndex,contractIndexed.getString("snapshotDigest"),entry);
        JSONObject contractTask=await(work,contractTaskId);
        if(!contractTask.has("result"))throw new AssertionError("Original contract discovery failed: "+contractTask.opt("status")+" / "+contractTask.opt("error"));
        JSONObject contracts=contractTask.getJSONObject("result");JSONArray cases=contracts.getJSONArray("contracts");
        check(cases.length()==2&&"contracts-discovered".equals(contracts.opt("state"))&&!contracts.getBoolean("externalEffectsAuthorized"),
            "Owner-retained original assertions were not recovered as source-authored contracts");
        String fitRoot="";for(int i=0;i<cases.length();i++){JSONObject row=cases.getJSONObject(i);
            check(!row.getBoolean("observedPass"),"Static contract falsely claimed test execution");
            if(row.getString("sourcePath").equals("repair/test_fit.py"))fitRoot=row.getString("sourceRoot");}
        check(!fitRoot.isEmpty(),"Exact fitting test source pin was lost");
        String contractRepair=runtime.submitContractRepair(contractTaskId,ControlCognitiveTasks.requestSha256(contracts),fitRoot);
        JSONObject contractRepaired=await(work,contractRepair).getJSONObject("result");
        check("repository-revision-assessed".equals(contractRepaired.opt("state"))&&contractRepaired.getJSONObject("detail").getBoolean("declaredCasesPassed")&&!contractRepaired.getBoolean("publicationAuthorized"),
            "Actual native repair did not use independently source-separated original test contracts: "+contractRepaired.opt("state"));
        JSONObject derivedRequest=work.task(contractRepair).getJSONObject("request");
        boolean forgedContracts=false;try{runtime.submit(new JSONObject().put("objective","Forged contract-derived request").put("request",derivedRequest));}
        catch(SecurityException expected){forgedContracts=true;}check(forgedContracts,"Generic submission admitted a retained original source contract repair");
        String maintenanceId=runtime.submitRepositoryMaintenance(contractIndex,contractIndexed.getString("snapshotDigest"),true);
        JSONObject maintenanceTask=await(work,maintenanceId);
        if(!maintenanceTask.has("result"))throw new AssertionError("Native maintenance work did not settle: "+maintenanceTask.opt("status")+" / "+maintenanceTask.opt("error"));
        JSONObject maintenance=maintenanceTask.getJSONObject("result");
        check("maintenance-assessment-completed".equals(maintenance.opt("state"))&&maintenance.optInt("assessedRevisionProposals",0)>0&&!maintenance.getBoolean("publicationAuthorized"),
            "Indexed original maintenance did not produce an independently assessed proposal: "+maintenance.opt("state")+" / "+maintenance.opt("entries"));
        check(maintenance.getJSONArray("entries").length()>1&&!maintenance.getBoolean("generalRepositoryQualification")&&!maintenance.getBoolean("independentEntryProposalsCombined"),
            "Maintenance exceeded the independent original entry assessment boundary");
        check(!maintenanceTask.getJSONObject("request").has("snapshot")&&!maintenanceTask.getJSONObject("checkpoint").getJSONObject("nativeComputation").has("snapshot"),
            "Maintenance persisted duplicate original snapshot bytes");
        boolean actualCallerChecked=false;JSONArray maintenanceEntries=maintenance.getJSONArray("entries");
        for(int i=0;i<maintenanceEntries.length();i++){
            JSONObject item=maintenanceEntries.getJSONObject(i);
            if(!"revision-proposed-and-assessed".equals(item.opt("state"))||!ControlCognitiveTasks.requestSha256(entry).equals(ControlCognitiveTasks.requestSha256(item.getJSONObject("entry"))))continue;
            JSONArray actual=item.getJSONObject("detail").getJSONArray("assessment");
            for(int j=0;j<actual.length();j++){
                JSONObject row=actual.getJSONObject(j);
                if(ControlCognitiveTasks.requestSha256(consumer).equals(ControlCognitiveTasks.requestSha256(row.getJSONObject("entry")))&&"relinkedBehavior".equals(row.opt("role"))&&row.getBoolean("passed"))actualCallerChecked=true;
            }
        }
        check(actualCallerChecked,"Repository maintenance did not discover and actually re-execute its original linked caller");
        ControlWorkEvidence.Admission maintenanceEvidence=runtime.reviewedWork("Repository integration","maintenance-chat",maintenanceId,ControlCognitiveTasks.requestSha256(maintenance));
        JSONArray maintenanceFacts=maintenanceEvidence.evidence().getJSONArray("facts");boolean actualReported=false;
        for(int i=0;i<maintenanceFacts.length();i++){
            JSONObject fact=maintenanceFacts.getJSONObject(i),atom=fact.getJSONObject("atom");
            if("work_maintenance_relinked_check".equals(atom.opt("predicate"))&&"observed".equals(fact.opt("epistemic"))){
                JSONArray arguments=atom.getJSONArray("arguments");
                if(ControlCognitiveTasks.requestSha256(entry).equals(arguments.optString(1))&&ControlCognitiveTasks.requestSha256(consumer).equals(arguments.optString(2))&&arguments.optBoolean(3))actualReported=true;
            }
        }
        check(actualReported,"Reviewed engineering Chat evidence lost the exact re-executed caller result");
        String originalIndex=contractIndexed.getString("snapshotDigest");
        String policyFile=ControlRepositoryEvidence.sourceRoot(originalIndex,repairSource.sourceId(),repairSource.path()),
            callerFile=ControlRepositoryEvidence.sourceRoot(originalIndex,caller.sourceId(),caller.path());
        String callerEntry=ControlRepositoryEvidence.entryEntity(callerFile,consumer),callerAlias="entry-"+callerEntry.substring(callerEntry.lastIndexOf(':')+1,callerEntry.lastIndexOf(':')+13);
        boolean linkedPolicy=false,linkedBuild=false;String workRoot=maintenanceEvidence.evidence().getString("sourceRoot");
        for(int i=0;i<maintenanceFacts.length();i++){
            JSONObject row=maintenanceFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray linkedArgs=atom.getJSONArray("arguments");
            if(!"observed".equals(row.opt("epistemic"))||!workRoot.equals(row.getJSONArray("sources").optString(0)))continue;
            if("native_linked_file".equals(atom.opt("predicate"))&&callerEntry.equals(linkedArgs.optString(0))&&policyFile.equals(linkedArgs.optString(1)))linkedPolicy=true;
            if("native_linked_symbol".equals(atom.opt("predicate"))&&callerEntry.equals(linkedArgs.optString(0))&&linkedArgs.optJSONObject(1)!=null){
                JSONObject symbol=linkedArgs.getJSONObject(1);linkedBuild|=policyFile.equals(symbol.opt("file"))&&"build".equals(symbol.getJSONObject("selector").opt("symbol"));
            }
        }
        check(linkedPolicy&&linkedBuild,"Actual native reached source and linked symbol were not joined to the original indexed entry");
        var originalRepository=runtime.reviewedRepository("Repository integration",contractIndex,originalIndex);
        JSONArray joinedSources=new JSONArray(originalRepository.evidence().toString()).put(maintenanceEvidence.evidence());
        String linkedConversation="linked-native-maintenance-chat";
        JSONObject linkQuestion=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration")
            .put("conversation_id",linkedConversation).put("objectiveId",linkedConversation).put("requestId",linkedConversation)
            .put("language","fr").put("text","Quels objets observe "+callerAlias+" ?");
        JSONObject linking=runtime.converseReviewedEvidence(linkQuestion,null,joinedSources,()->maintenanceEvidence.lease().current()&&originalRepository.lease().current(),false,()->false);
        JSONArray linkChoices=linking.getJSONObject("capabilityPlans").optJSONArray("pendingReferenceChoices");int linkedChoice=0;
        for(int i=0;linkChoices!=null&&i<linkChoices.length();i++){
            JSONObject option=linkChoices.getJSONObject(i);JSONArray refsForChoice=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refsForChoice.length();j++){
                JSONObject ref=refsForChoice.getJSONObject(j);relation|="predicate".equals(ref.opt("semanticRole"))&&"native_linked_symbol".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&callerEntry.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){linkedChoice=option.getInt("option");break;}
        }
        check(linkedChoice>0,"Native reasoning could not select the actual linked source relation");
        JSONObject linkedAnswer=runtime.converseReviewedEvidence(new JSONObject(linkQuestion.toString()).put("objectiveId","linked-native-maintenance-answer").put("requestId","linked-native-maintenance-answer")
            .put("language","auto").put("text","Option "+linkedChoice),linking.getJSONObject("context"),joinedSources,
            ()->maintenanceEvidence.lease().current()&&originalRepository.lease().current(),false,()->false);
        check("supported".equals(linkedAnswer.getJSONObject("answers").opt("status"))&&ControlCognitivePresentation.interaction(linkedAnswer).text().contains("build")&&!linkedAnswer.getBoolean("externalEffectsAuthorized"),"Native reasoning did not answer with the actual statically linked dependency");
        String assemblyId=awaitDraftChild(work,maintenanceId);
        check(assemblyId.equals(runtime.submitRepositoryAssembly(maintenanceId,ControlCognitiveTasks.requestSha256(maintenance))),
            "The original reviewed maintenance objective did not automatically claim one exact assembly");
        JSONObject assemblyTask=await(work,assemblyId);
        if(!assemblyTask.has("result"))throw new AssertionError("Combined source draft did not settle: "+assemblyTask.opt("status")+" / "+assemblyTask.opt("error"));
        JSONObject draft=assemblyTask.getJSONObject("result");
        check("draft-contracts-assessed".equals(draft.opt("state"))&&draft.getBoolean("compatibilityChecksPassed")&&draft.getInt("assessedEntries")>=2,
            "Actual combined source draft did not re-execute target and linked original caller contracts: "+draft.opt("state"));
        JSONObject changed=draft.getJSONObject("draft").getJSONArray("changes").getJSONObject(0);
        check("repair/policy.py".equals(changed.opt("path"))&&changed.getString("replacementSource").contains("True")&&
            !draft.getBoolean("originalSnapshotModified")&&!draft.getBoolean("publicationAuthorized")&&!draft.getBoolean("generalRepositoryQualification"),
            "Combined source draft failed to preserve original repository and publication scope");
        check(!assemblyTask.getJSONObject("request").has("snapshot")&&!assemblyTask.getJSONObject("request").has("maintenance")&&
            !assemblyTask.getJSONObject("checkpoint").getJSONObject("nativeComputation").has("maintenance"),
            "Combined draft duplicated the retained maintenance evidence instead of its exact reference");
        boolean forgedDraft=false;try{runtime.submit(new JSONObject().put("objective","Forged draft request").put("request",assemblyTask.getJSONObject("request")));}
        catch(SecurityException expected){forgedDraft=true;}check(forgedDraft,"Generic submission admitted a retained original draft");
        ControlWorkEvidence.Admission draftEvidence=runtime.reviewedWork("Repository integration","maintenance-chat",assemblyId,ControlCognitiveTasks.requestSha256(draft));
        check(draftEvidence.evidence().getJSONArray("facts").toString().contains(changed.getString("afterSha256"))&&draftEvidence.lease().current(),
            "Reviewed source draft did not preserve the exact proposed revision evidence");

        String reviewedDraftIndex=awaitDraftChild(work,assemblyId);
        check(reviewedDraftIndex.equals(runtime.submitAssessedDraftIndex(assemblyId,ControlCognitiveTasks.requestSha256(draft))),
            "The actual compatible assembly did not automatically claim one exact isolated candidate index");
        check(reviewedDraftIndex.equals(runtime.submitAssessedDraftIndex(assemblyId,ControlCognitiveTasks.requestSha256(draft))),"Repeated owner review queued a duplicate exact draft index");
        JSONObject indexedDraftTask=await(work,reviewedDraftIndex),indexedDraft=indexedDraftTask.getJSONObject("result");
        String reviewedDraftDigest=indexedDraft.getString("snapshotDigest");
        check("indexed".equals(indexedDraft.opt("state"))&&!reviewedDraftDigest.equals(contractIndexed.getString("snapshotDigest"))&&
            !indexedDraftTask.getJSONObject("request").has("snapshot")&&!indexedDraftTask.getJSONObject("request").toString().contains(changed.getString("replacementSource")),
            "The exact isolated candidate was not indexed from its owning Work receipt without copying source");
        var reviewedDraftAdmission=runtime.reviewedRepository("Repository integration",reviewedDraftIndex,reviewedDraftDigest);
        boolean actualDraftHash=false;JSONArray manifest=indexedDraft.getJSONArray("sourceManifest");
        for(int i=0;i<manifest.length();i++){JSONObject row=manifest.getJSONObject(i);if(changed.getString("path").equals(row.opt("path")))actualDraftHash=changed.getString("afterSha256").equals(row.opt("sourceSha256"));}
        check(actualDraftHash&&reviewedDraftAdmission.lease().current(),"Reviewed draft index did not expose actual replacement source identity");
        JSONObject draftProgress=runtime.reviewedIsolatedDraftProgress("Repository integration","maintenance-chat",maintenanceId);
        check(draftProgress.getBoolean("reviewable")&&!draftProgress.getBoolean("publicationAuthorized")&&
            reviewedDraftIndex.equals(draftProgress.getJSONObject("candidate").opt("taskId"))&&reviewedDraftDigest.equals(draftProgress.getJSONObject("candidate").opt("snapshotDigest"))&&
            contractIndex.equals(draftProgress.getJSONObject("base").opt("taskId"))&&assemblyId.equals(draftProgress.getJSONObject("assembly").opt("taskId")),
            "The original exact maintenance objective could not expose its compatible indexed candidate and original Work evidence");
        boolean replacementFact=false;
        for(int i=0;i<reviewedDraftAdmission.evidence().length();i++){
            JSONArray facts=reviewedDraftAdmission.evidence().getJSONObject(i).getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject atom=facts.getJSONObject(j).getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
                if("draft_replaces_source_digest".equals(atom.opt("predicate"))&&changed.getString("path").equals(ar.optString(1))&&
                    changed.getString("beforeSha256").equals(ar.optString(2))&&changed.getString("afterSha256").equals(ar.optString(3)))replacementFact=true;
            }
        }
        check(replacementFact,"The actual candidate comparison was not grounded in the exact before and after original source digests");
        var baseAdmission=runtime.reviewedRepository("Repository integration",contractIndex,contractIndexed.getString("snapshotDigest"));
        String baseSnapshot="repository-snapshot:"+contractIndexed.getString("snapshotDigest"),candidateSnapshot="repository-snapshot:"+reviewedDraftDigest;
        String originalFile="",revisedFile="";
        for(int i=0;i<baseAdmission.evidence().length();i++){
            JSONObject source=baseAdmission.evidence().getJSONObject(i);JSONArray facts=source.getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject atom=facts.getJSONObject(j).getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
                if("file_path".equals(atom.opt("predicate"))&&changed.getString("path").equals(ar.optString(1)))originalFile=ar.getString(0);
            }
        }
        boolean candidateLineage=false,actualSnapshotIdentity=false,sharedOriginalFile=false;
        for(int i=0;i<reviewedDraftAdmission.evidence().length();i++){
            JSONObject source=reviewedDraftAdmission.evidence().getJSONObject(i);JSONArray facts=source.getJSONArray("facts");
            for(int j=0;j<facts.length();j++){
                JSONObject row=facts.getJSONObject(j),atom=row.getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
                if("draft_of".equals(atom.opt("predicate"))&&candidateSnapshot.equals(ar.optString(0))&&baseSnapshot.equals(ar.optString(1))&&"observed".equals(row.opt("epistemic")))candidateLineage=true;
                if("snapshot_digest".equals(atom.opt("predicate"))&&candidateSnapshot.equals(ar.optString(0))&&reviewedDraftDigest.equals(ar.optString(1)))actualSnapshotIdentity=true;
                if("draft_shares_source".equals(atom.opt("predicate"))&&"observed".equals(row.opt("epistemic")))sharedOriginalFile=true;
                if("draft_replaces".equals(atom.opt("predicate"))&&originalFile.equals(ar.optString(1))&&"observed".equals(row.opt("epistemic")))revisedFile=ar.getString(0);
            }
        }
        check(candidateLineage&&actualSnapshotIdentity&&sharedOriginalFile&&!originalFile.isBlank()&&!revisedFile.isBlank()&&!originalFile.equals(revisedFile),
            "The reviewed snapshot and actual replaced source units were not represented as shared relational entities");
        JSONArray comparisonSources=new JSONArray();
        for(JSONArray sourceSet:java.util.List.of(baseAdmission.evidence(),reviewedDraftAdmission.evidence()))
            for(int i=0;i<sourceSet.length();i++)comparisonSources.put(sourceSet.getJSONObject(i));
        JSONObject comparisonRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration")
            .put("conversation_id","candidate-source-comparison").put("objectiveId","candidate-context-question").put("requestId","candidate-context-question")
            .put("language","fr").put("text","Quels objets observe Candidate ?");
        JSONObject proposedComparison=runtime.converseReviewedEvidence(comparisonRequest,null,comparisonSources,
            ()->baseAdmission.lease().current()&&reviewedDraftAdmission.lease().current(),false,()->false);
        JSONArray comparisonChoices=proposedComparison.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");
        int exactComparison=0;
        for(int i=0;i<comparisonChoices.length();i++){
            JSONObject option=comparisonChoices.getJSONObject(i);JSONArray references=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<references.length();j++){
                JSONObject ref=references.getJSONObject(j);
                relation|="predicate".equals(ref.opt("semanticRole"))&&"draft_of".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&candidateSnapshot.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){exactComparison=option.getInt("option");break;}
        }
        check(exactComparison>0,"Actual reviewed candidate lineage was not available as an independently source-grounded contextual relation");
        JSONObject comparisonAnswer=runtime.converseReviewedEvidence(new JSONObject(comparisonRequest.toString()).put("objectiveId","candidate-context-selection")
            .put("requestId","candidate-context-selection").put("language","auto").put("text","Option "+exactComparison),
            proposedComparison.getJSONObject("context"),comparisonSources,
            ()->baseAdmission.lease().current()&&reviewedDraftAdmission.lease().current(),false,()->false);
        JSONObject snapshotComparison=proposedComparison.getJSONObject("reviewedEvidence").getJSONObject("reviewedSnapshotComparisons");
        check(snapshotComparison.getInt("completed")==1&&!snapshotComparison.getBoolean("wholeRepositoryQualification"),
            "The two exact reviewed repository indexes were not compared in the native source workspace");
        boolean actualChanged=false;
        JSONArray nativeComparisonFacts=proposedComparison.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");
        for(int i=0;i<nativeComparisonFacts.length();i++){
            JSONObject row=nativeComparisonFacts.getJSONObject(i),atom=row.getJSONObject("atom");JSONArray ar=atom.getJSONArray("arguments");
            if("comparison_changed_path".equals(atom.opt("predicate"))&&changed.getString("path").equals(ar.optString(1))){
                JSONArray evidenceRoots=row.getJSONArray("sources");
                actualChanged=evidenceRoots.toString().contains(originalFile)&&evidenceRoots.toString().contains(revisedFile)&&"observed".equals(row.opt("epistemic"));
            }
        }
        check(actualChanged,"Native comparison did not derive actual changed path from both independently selected original/candidate source roots");
        check("owner-selected-contextual-reference".equals(comparisonAnswer.getJSONObject("contextInterpretation").opt("basis"))&&
            "supported".equals(comparisonAnswer.getJSONObject("answers").opt("status"))&&
            comparisonAnswer.getJSONObject("answers").getJSONArray("solutions").toString().contains(baseSnapshot)&&
            !comparisonAnswer.getBoolean("externalEffectsAuthorized"),
            "The actual original/candidate relation could not be reasoned about through the ordinary native Chat path");
        String draftExecutionId=runtime.submitRepositoryExecution(reviewedDraftIndex,reviewedDraftDigest,entry,new JSONObject().put("name","continued"));
        JSONObject draftExecution=await(work,draftExecutionId).getJSONObject("result");
        check("repository-computed".equals(draftExecution.opt("state"))&&draftExecution.getJSONObject("result").getBoolean("ready")&&
            "continued".equals(draftExecution.getJSONObject("result").opt("name"))&&!draftExecution.getBoolean("externalEffectsAuthorized"),
            "The new exact snapshot could not actually execute the isolated revised source");
        String intactOriginalId=runtime.submitRepositoryExecution(contractIndex,contractIndexed.getString("snapshotDigest"),entry,new JSONObject().put("name","continued"));
        JSONObject intactOriginal=await(work,intactOriginalId).getJSONObject("result");
        check("repository-computed".equals(intactOriginal.opt("state"))&&!intactOriginal.getJSONObject("result").getBoolean("ready"),
            "Assessing the isolated draft modified the original repository source");

        boolean forgedDraftIndex=false;try{runtime.submit(new JSONObject().put("objective","Forged draft index").put("request",indexedDraftTask.getJSONObject("request")));}catch(SecurityException expected){forgedDraftIndex=true;}
        check(forgedDraftIndex,"Generic submission admitted a retained isolated draft index");

        runtime.execute(new JSONObject().put("operation","source.delete").put("id",heldTest.sourceId()));
        boolean contractRevoked=false,derivedRevoked=false;
        try{work.task(contractTaskId);}catch(IllegalArgumentException expected){contractRevoked=true;}
        try{work.task(contractRepair);}catch(IllegalArgumentException expected){derivedRevoked=true;}
        check(contractRevoked&&derivedRevoked,"Revoked held original test source left a contract or repair accessible");
        boolean maintenanceRevoked=false;try{work.task(maintenanceId);}catch(IllegalArgumentException expected){maintenanceRevoked=true;}
        check(maintenanceRevoked,"Revoked held test source left repository maintenance accessible");
        check(!maintenanceEvidence.lease().current(),"Revoking a held source did not withdraw reviewed maintenance evidence");
        boolean assemblyRevoked=false;try{work.task(assemblyId);}catch(IllegalArgumentException expected){assemblyRevoked=true;}
        check(assemblyRevoked,"Revoked held source left the combined repository draft accessible");
        check(!draftEvidence.lease().current(),"Revoked held source left combined draft evidence available in Chat");
        check(!reviewedDraftAdmission.lease().current(),"Revoked original held source left the derived draft snapshot reviewable");
        boolean draftIndexRevoked=false,draftExecutionRevoked=false;
        try{work.task(reviewedDraftIndex);}catch(IllegalArgumentException expected){draftIndexRevoked=true;}
        try{work.task(draftExecutionId);}catch(IllegalArgumentException expected){draftExecutionRevoked=true;}
        check(draftIndexRevoked&&draftExecutionRevoked,"Revoked original held source left derived candidate Work accessible");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",reference.sourceId()));
        removed=false;try{work.task(repairId);}catch(IllegalArgumentException expected){removed=true;}
        check(removed,"Revoked reference left dependent repair accessible");
        var crateRoot=source(runtime,"src/lib.rs",null,"pub mod policy; pub mod reference; #[cfg(test)] mod fit_contract; #[cfg(test)] mod held_contract;");
        var rustPolicy=source(runtime,"src/policy.rs",null,"use serde_json::{json, Value}; pub fn build(name: &str) -> Value { json!({\"name\": name, \"ready\": false}) }");
        var rustReference=source(runtime,"src/reference.rs",null,"use serde_json::{json, Value}; pub fn sample() -> Value { json!(true) }");
        var rustFit=source(runtime,"src/fit_contract.rs",null,"use crate::policy::build as make; use serde_json::json; #[test] fn expected() { assert_eq!(make(\"alpha\"), json!({\"name\": \"alpha\", \"ready\": true})); }");
        var rustHeld=source(runtime,"src/held_contract.rs",null,"use super::policy::build; use serde_json::json; #[test] fn expected() { assert_eq!(json!({\"name\": \"beta\", \"ready\": true}), build(\"beta\")); }");
        String rustContractIndex=runtime.submitRetainedRepository("Repository integration","owner/rust-contract-repo","commit-rust-contracts",List.of(crateRoot,rustPolicy,rustReference,rustFit,rustHeld));
        JSONObject rustContractIndexed=await(work,rustContractIndex).getJSONObject("result");
        JSONObject rustContractEntry=new JSONObject().put("language","rust").put("path","src/policy.rs").put("symbol","build");
        String rustContractTaskId=runtime.submitRepositoryContracts(rustContractIndex,rustContractIndexed.getString("snapshotDigest"),rustContractEntry);
        JSONObject rustContractResult=await(work,rustContractTaskId).getJSONObject("result");JSONArray rustContractRows=rustContractResult.getJSONArray("contracts");
        check(rustContractRows.length()==2&&"contracts-discovered".equals(rustContractResult.opt("state")),"Actual Rust test-only module contracts were not recovered");
        String rustFitRoot="";for(int i=0;i<rustContractRows.length();i++){JSONObject row=rustContractRows.getJSONObject(i);
            if(row.getString("sourcePath").equals("src/fit_contract.rs"))rustFitRoot=row.getString("sourceRoot");}
        check(!rustFitRoot.isEmpty(),"Rust original fitting contract source identity missing");
        String rustContractRepair=runtime.submitContractRepair(rustContractTaskId,ControlCognitiveTasks.requestSha256(rustContractResult),rustFitRoot);
        JSONObject rustContractRepaired=await(work,rustContractRepair).getJSONObject("result");
        check("repository-revision-assessed".equals(rustContractRepaired.opt("state"))&&rustContractRepaired.getJSONObject("detail").getBoolean("declaredCasesPassed")&&!rustContractRepaired.getBoolean("publicationAuthorized"),
            "Native Rust repair did not use independently source-separated original assertions");
        String rejectedConceptId=runtime.submitContractGrounding(rustContractTaskId,ControlCognitiveTasks.requestSha256(rustContractResult),rustFitRoot,"IncorrectRecord","en","","");
        JSONObject rejectedConcept=await(work,rejectedConceptId).getJSONObject("result");
        check("unresolved".equals(rejectedConcept.opt("state"))&&!rejectedConcept.getBoolean("activationAuthorized"),
            "Original function contradicting source-authored expectations was acquired as a competent mechanism");
        var correctFit=source(runtime,"src/fit_contract.rs",null,"use crate::policy::build as make; use serde_json::json; #[test] fn expected() { assert_eq!(make(\"alpha\"), json!({\"name\": \"alpha\", \"ready\": false})); }");
        var correctHeld=source(runtime,"src/held_contract.rs",null,"use super::policy::build; use serde_json::json; #[test] fn expected() { assert_eq!(build(\"gamma\"), json!({\"name\": \"gamma\", \"ready\": false})); }");
        String correctIndex=runtime.submitRetainedRepository("Repository integration","owner/contract-mechanism","exact-source-contract-model",List.of(crateRoot,rustPolicy,correctFit,correctHeld));
        JSONObject correctIndexed=await(work,correctIndex).getJSONObject("result");
        String correctContracts=runtime.submitRepositoryContracts(correctIndex,correctIndexed.getString("snapshotDigest"),rustContractEntry);
        JSONObject correctReport=await(work,correctContracts).getJSONObject("result");String correctRoot="";
        JSONArray correctRows=correctReport.getJSONArray("contracts");
        for(int i=0;i<correctRows.length();i++)if("src/fit_contract.rs".equals(correctRows.getJSONObject(i).opt("sourcePath")))correctRoot=correctRows.getJSONObject(i).getString("sourceRoot");
        String learnedId=runtime.submitContractGrounding(correctContracts,ControlCognitiveTasks.requestSha256(correctReport),correctRoot,"OriginalRecord","en","","");
        JSONObject learnedTask=await(work,learnedId);if(!learnedTask.has("result"))throw new AssertionError("Original contract mechanism acquisition failed: "+learnedTask.opt("status")+" / "+learnedTask.opt("error"));
        JSONObject learned=learnedTask.getJSONObject("result");
        check("grounded-within-observations".equals(learned.opt("state"))&&learned.getBoolean("candidateDerivedFromOriginalSource")&&!learned.getBoolean("activationAuthorized"),
            "Original source-authored fit and separate held tests did not acquire the actual native source");
        check(correctReport.getString("programDigest").equals(learned.getJSONObject("sourceIdentity").getString("programDigest"))&&
            learnedTask.getJSONObject("request").getJSONArray("observations").length()==1&&learnedTask.getJSONObject("request").getJSONArray("evaluation").length()==1,
            "Source-contract mechanism changed original program or independent evidence identity");
        ControlLanguageTrial.ReviewedModel learnedModel=runtime.reviewedNativeModel("Repository integration","original-contract-chat",learnedId,ControlCognitiveTasks.requestSha256(learned),learned.getJSONObject("model").getString("revision"));
        check(learnedModel.current(),"Source-authored mechanism was not available as a reviewed native model");
        String bulkId=runtime.submitRepositoryConceptAcquisition(correctIndex,correctIndexed.getString("snapshotDigest"),"en","","");
        JSONObject bulkTask=await(work,bulkId);if(!bulkTask.has("result"))throw new AssertionError("Bulk source acquisition failed: "+bulkTask.opt("status")+" / "+bulkTask.opt("error"));
        JSONObject bulk=bulkTask.getJSONObject("result");
        check("grounded-within-repository-contracts".equals(bulk.opt("state"))&&bulk.getInt("acquiredConcepts")==1&&
            bulk.getBoolean("sourceRolesAssignedBeforeCandidateExecution")&&!bulk.getBoolean("activationAuthorized"),"Actual retained source index did not acquire its original mechanism");
        ControlLanguageTrial.ReviewedModel bulkModel=runtime.reviewedNativeModel("Repository integration","original-contract-chat",bulkId,ControlCognitiveTasks.requestSha256(bulk),bulk.getJSONObject("model").getString("revision"));
        check(bulkModel.current(),"Bulk acquired source mechanism was unavailable through reviewed model integration");
        String bulkRevision=bulk.getJSONObject("model").getString("revision");
        JSONObject importedDoc=runtime.execute(new JSONObject().put("operation","source.acquire").put("project","Repository integration")
            .put("content","Nexus reads source.").put("title","Original design notes.txt").put("uri","owner:original-design").put("retention","project"));
        String docRoot=importedDoc.getString("source_id");
        if(importedDoc.has("analysis_task_id"))await(work,importedDoc.getString("analysis_task_id"));
        JSONObject refresh=runtime.submitProjectModelAcquisition(bulkId,bulkRevision);
        check(refresh.getJSONArray("queued").length()==1&&refresh.getJSONArray("unavailable").length()==0,
            "Project-wide model refresh failed to queue exact retained original document");
        String modelDocId=refresh.getJSONArray("queued").getString(0);
        JSONObject modelDocTask=await(work,modelDocId);
        if(!modelDocTask.has("result"))throw new AssertionError("Model-scoped document analysis failed: "+modelDocTask.opt("status")+" / "+modelDocTask.opt("error"));
        JSONObject modelDoc=modelDocTask.getJSONObject("result");
        check(bulkRevision.equals(modelDoc.opt("modelRevision"))&&modelDoc.getBoolean("conditionalClaimsRetained"),
            "Original project document was not actually interpreted with the exact selected native model");
        String modelDocRecord=modelDoc.getString("conditionalRecordId");
        JSONObject knowledgeRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Repository integration")
            .put("conversation_id","original-contract-chat").put("objectiveId","reviewed-model-document").put("requestId","reviewed-model-document")
            .put("language","en").put("text","What does Nexus read?");
        JSONObject modelKnowledge=runtime.converseReviewedEvidence(knowledgeRequest,null,new JSONArray(),()->true,true,()->false,bulkModel);
        check(modelKnowledge.optInt("reviewedProjectClaimCount")==1&&modelKnowledge.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases").toString().contains(docRoot)&&
            !modelKnowledge.getBoolean("externalEffectsAuthorized")&&!modelKnowledge.getBoolean("objectiveComplete"),
            "Selected native model's exact project Knowledge did not reach ordinary reviewed reasoning");

        String repeatedBulkId=runtime.submitRepositoryConceptAcquisition(correctIndex,correctIndexed.getString("snapshotDigest"),"en",bulkId,bulkRevision);
        JSONObject repeatedBulk=await(work,repeatedBulkId).getJSONObject("result");
        check("unresolved".equals(repeatedBulk.opt("state"))&&repeatedBulk.optInt("acquiredConcepts",-1)==0&&
            bulkRevision.equals(repeatedBulk.getJSONObject("model").opt("revision")),
            "Repository acquisition reused already opened original contract roots as independent successor evidence");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",correctHeld.sourceId()));
        check(!learnedModel.current(),"Revoking an original independent test left the source-authored mechanism available");
        check(!bulkModel.current(),"Revoking an original independent source left bulk acquired concepts available");
        JSONObject afterRevocation=runtime.snapshot();
        check(afterRevocation.getJSONObject("sources").has(docRoot)&&!afterRevocation.getJSONObject("records").has(modelDocRecord),
            "Revoked model evidence left dependent project claims accessible or deleted the independent original document");
        boolean staleModelContext=false;try{runtime.converseReviewedEvidence(new JSONObject(knowledgeRequest.toString()).put("objectiveId","revoked-model-context").put("requestId","revoked-model-context"),
            modelKnowledge.getJSONObject("context"),new JSONArray(),()->true,true,()->false);}
        catch(SecurityException expected){staleModelContext=true;}check(staleModelContext,"Inherited reviewed model and document context survived source revocation");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",rustHeld.sourceId()));
        boolean rustContractRevoked=false;try{work.task(rustContractRepair);}catch(IllegalArgumentException expected){rustContractRevoked=true;}
        check(rustContractRevoked,"Revoked original Rust test contract left repair accessible");
        // The same Native Work workflow now handles module-local Rust source
        // without assigning a synthetic Python module identity to it.
        String rustSource="use serde_json::{json, Value};\nfn pack(name: &str, ready: bool) -> Value { json!({\"name\": name, \"ready\": ready}) }\nfn build(name: &str) -> Value { pack(name, false) }\nfn compose(name: &str) -> Value { json!({\"task\": build(name)}) }\nfn reference() -> Value { json!(true) }\n";
        var rust=source(runtime,"src/task.rs",null,rustSource);
        var other=source(runtime,"src/Unrelated.java",null,"// "+marker+"\nclass Unrelated { int untouched(){return 1;} }\n");
        String rustIndex=runtime.submitRetainedRepository("Repository integration","owner/mixed-rust","commit-three",List.of(rust,other));
        JSONObject rustIndexed=await(work,rustIndex),rustIndexResult=rustIndexed.getJSONObject("result");
        check("indexed".equals(rustIndexResult.opt("state"))&&rustIndexResult.getBoolean("complete"),"Mixed Rust source index did not finish");
        JSONArray choices=runtime.reviewedRepositoryChoices("Repository integration");
        check(choices.toString().contains(rustIndex)&&runtime.reviewedRepositoryChoices("Separate project").length()==0,"Repository evidence crossed project scope");
        ControlRepositoryEvidence.Admission admitted=runtime.reviewedRepository("Repository integration",rustIndex,rustIndexResult.getString("snapshotDigest"));
        JSONObject reviewedRequest=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("objectiveId","reviewed-native-repo")
            .put("requestId","reviewed-native-repo").put("conversation_id","reviewed-native-repo-chat").put("project","Repository integration")
            .put("language","en").put("text","What does Nexus read?");
        JSONObject reviewed=runtime.converseReviewedEvidence(reviewedRequest,null,admitted.evidence(),admitted.lease()::current,false,()->false);
        check(reviewed.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==2&&!reviewed.getBoolean("externalEffectsAuthorized"),"Actual retained source index was not integrated within the reviewed native objective");
        JSONArray evidenceFacts=reviewed.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");boolean declaration=false;
        for(int i=0;i<evidenceFacts.length();i++){JSONObject f=evidenceFacts.getJSONObject(i),atom=f.getJSONObject("atom");
            if("declares".equals(atom.opt("predicate"))&&"build".equals(atom.getJSONArray("arguments").optString(1))&&"observed".equals(f.opt("epistemic")))declaration=true;}
        check(declaration,"Actual indexed Rust declaration is not accessible to shared reasoning");
        check(!admitted.evidence().toString().contains(marker),"Reviewed index copied unrelated original source bytes");
        JSONObject rustEntry=new JSONObject().put("language","rust").put("path","src/task.rs").put("symbol","build"),rustCaller=new JSONObject().put("language","rust").put("path","src/task.rs").put("symbol","compose");
        String sourceRun=runtime.submitRepositoryExecution(rustIndex,rustIndexResult.getString("snapshotDigest"),rustEntry,new JSONObject().put("name","owned original"));
        JSONObject sourceRunTask=await(work,sourceRun),sourceRunResult=sourceRunTask.getJSONObject("result");
        check("repository-computed".equals(sourceRunResult.opt("state"))&&Boolean.TRUE.equals(sourceRunResult.opt("sourceExecutionObserved"))&&
            "owned original".equals(sourceRunResult.getJSONObject("result").opt("name"))&&!sourceRunResult.getJSONObject("result").getBoolean("ready"),
            "Original repository source computation did not execute its exact native behavior");
        check(!sourceRunResult.getBoolean("ambientCodeExecuted")&&!sourceRunResult.getBoolean("publicationAuthorized")&&
            !sourceRunTask.getJSONObject("request").has("snapshot"),"Source computation acquired ambient authority or duplicated originals");
        JSONArray rustRefs=new JSONArray().put(new JSONObject().put("language","rust").put("path","src/task.rs").put("symbol","reference"));
        JSONArray rustCases=new JSONArray().put(new JSONObject().put("entry",rustEntry).put("cases",new JSONArray().put(observation("held-rust-target","evaluation","élan",false))))
            .put(new JSONObject().put("entry",rustCaller).put("cases",new JSONArray().put(observation("held-rust-caller","evaluation","alpha",true))));
        String sourceRunDigest=ControlCognitiveTasks.requestSha256(sourceRunResult);
        JSONArray workChoices=runtime.reviewedWorkChoices("Repository integration","reviewed-native-repo-chat");
        check(workChoices.toString().contains(sourceRun)&&runtime.reviewedWorkChoices("Other project","reviewed-native-repo-chat").length()==0,
            "Selected native Work evidence crossed project scope");
        ControlWorkEvidence.Admission runEvidence=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",sourceRun,sourceRunDigest);
        boolean exactExecutedSymbol=false;JSONArray executionFacts=runEvidence.evidence().getJSONArray("facts");
        for(int i=0;i<executionFacts.length();i++){
            JSONObject atom=executionFacts.getJSONObject(i).getJSONObject("atom");JSONArray terms=atom.getJSONArray("arguments");
            if("native_linked_symbol".equals(atom.opt("predicate"))&&terms.optJSONObject(1)!=null&&"build".equals(terms.getJSONObject(1).getJSONObject("selector").opt("symbol")))exactExecutedSymbol=true;
        }
        check(exactExecutedSymbol&&sourceRunResult.getJSONObject("identity").getJSONArray("resolvedSymbols").length()>0,"Actual source execution discarded the original linker symbol receipt");
        JSONObject workReviewed=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","reviewed-source-computation").put("requestId","reviewed-source-computation"),
            reviewed.getJSONObject("context"),new JSONArray().put(runEvidence.evidence()),()->admitted.lease().current()&&runEvidence.lease().current(),false,()->false);
        JSONArray workFacts=workReviewed.getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases");boolean observedValue=false,retainedIndex=false;
        for(int i=0;i<workFacts.length();i++){JSONObject f=workFacts.getJSONObject(i),atom=f.getJSONObject("atom");
            if("work_native_computed_value".equals(atom.opt("predicate"))&&"observed".equals(f.opt("epistemic"))){
                JSONObject value=new JSONObject(atom.getJSONArray("arguments").getString(1));
                observedValue="owned original".equals(value.opt("name"))&&!value.getBoolean("ready");
            }
            if("declares".equals(atom.opt("predicate"))&&"build".equals(atom.getJSONArray("arguments").optString(1)))retainedIndex=true;
        }
        check(observedValue&&retainedIndex&&!workReviewed.getBoolean("externalEffectsAuthorized"),
            "Shared conversation did not combine actual source index and exact computation result");
        JSONArray independentMechanism=new JSONArray().put(new JSONObject().put("id","held-original-function").put("sourceRoot","independent:original-function")
            .put("partition","evaluation").put("input",new JSONObject().put("name","separate observation"))
            .put("output",new JSONObject().put("name","separate observation").put("ready",false)));
        String groundingId=runtime.submitRepositoryGrounding(sourceRun,sourceRunDigest,"BuildRecord","en",independentMechanism);
        JSONObject groundingTask=await(work,groundingId);
        if(!groundingTask.has("result"))throw new AssertionError("Native grounding task did not return a result: "+groundingTask.opt("status")+" / "+groundingTask.opt("reason")+" / "+groundingTask.opt("error"));
        JSONObject groundingResult=groundingTask.getJSONObject("result");
        check("grounded-within-observations".equals(groundingResult.opt("state"))&&Boolean.TRUE.equals(groundingResult.opt("candidateDerivedFromOriginalSource")),
            "Actual original source was not acquired as a native reusable concept: "+groundingResult.opt("state"));
        check(groundingResult.getJSONObject("sourceIdentity").getString("programDigest").equals(sourceRunResult.getJSONObject("identity").getString("programDigest"))&&
            !groundingResult.getBoolean("activationAuthorized")&&!groundingResult.getBoolean("externalEffectsAuthorized"),
            "Grounded concept changed original program identity or acquired activation authority");
        check(groundingTask.getJSONArray("dependencies").getString(0).equals(sourceRun)&&!groundingTask.getJSONObject("request").has("snapshot")&&
            !groundingTask.toString().contains(marker),"Grounded concept lost original execution dependency or copied unrelated sources");
        boolean forgedGrounding=false;
        try{runtime.submit(new JSONObject().put("objective","Forged grounding request").put("request",groundingTask.getJSONObject("request")));}
        catch(SecurityException expected){forgedGrounding=true;}
        check(forgedGrounding,"Generic submission admitted a retained source grounding");
        String baseRevision=groundingResult.getJSONObject("model").getString("revision");
        check(runtime.repositoryGroundingBases("Repository integration").toString().contains(groundingId)&&
            runtime.repositoryGroundingBases("Separate project").length()==0,"Acquired model selection crossed project scope");
        String callerRun=runtime.submitRepositoryExecution(rustIndex,rustIndexResult.getString("snapshotDigest"),rustCaller,new JSONObject().put("name","second mechanism"));
        JSONObject callerRunResult=await(work,callerRun).getJSONObject("result");
        JSONArray callerEvaluation=new JSONArray().put(new JSONObject().put("id","held-caller-function").put("sourceRoot","independent:caller-function")
            .put("partition","evaluation").put("input",new JSONObject().put("name","separate caller observation"))
            .put("output",new JSONObject().put("task",new JSONObject().put("name","separate caller observation").put("ready",false))));
        boolean wrongBase=false;try{runtime.submitRepositoryGrounding(callerRun,ControlCognitiveTasks.requestSha256(callerRunResult),"ComposeRecord","en",callerEvaluation,groundingId,"0".repeat(64));}
        catch(SecurityException expected){wrongBase=true;}
        check(wrongBase,"Changed predecessor model revision was accepted");
        String chainedId=runtime.submitRepositoryGrounding(callerRun,ControlCognitiveTasks.requestSha256(callerRunResult),"ComposeRecord","en",callerEvaluation,groundingId,baseRevision);
        JSONObject chainedTask=await(work,chainedId);
        if(!chainedTask.has("result"))throw new AssertionError("Chained acquisition failed: "+chainedTask.opt("status")+" / "+chainedTask.opt("reason")+" / "+chainedTask.opt("error"));
        JSONObject chained=chainedTask.getJSONObject("result");
        check("grounded-within-observations".equals(chained.opt("state"))&&baseRevision.equals(chained.opt("predecessorRevision"))&&!chained.getBoolean("activationAuthorized"),
            "Actual second mechanism did not extend the exact predecessor model candidate: "+chained.opt("state"));
        JSONObject oldMeanings=groundingResult.getJSONObject("model").getJSONObject("lexicalMeanings"),newMeanings=chained.getJSONObject("model").getJSONObject("lexicalMeanings");
        boolean priorRetained=false;for(java.util.Iterator<String> keys=oldMeanings.keys();keys.hasNext();){String key=keys.next();if(key.startsWith("repository-concept:")&&newMeanings.has(key))priorRetained=true;}
        check(priorRetained&&newMeanings.length()>oldMeanings.length()&&!chainedTask.getJSONObject("request").has("model")&&
            !chainedTask.getJSONObject("checkpoint").getJSONObject("nativeComputation").has("model"),"Chained mechanism lost prior competence or duplicated retained model bytes");
        String chainedRevision=chained.getJSONObject("model").getString("revision"),chainedDigest=ControlCognitiveTasks.requestSha256(chained);
        check(runtime.reviewedNativeModelChoices("Repository integration","reviewed-native-repo-chat").toString().contains(chainedId)&&
            runtime.reviewedNativeModelChoices("Separate project","reviewed-native-repo-chat").length()==0,"Reviewed native model choices crossed project scope");
        ControlLanguageTrial.ReviewedModel selectedModel=runtime.reviewedNativeModel("Repository integration","reviewed-native-repo-chat",chainedId,chainedDigest,chainedRevision);
        boolean wrongScope=false;try{runtime.reviewedNativeModel("Separate project","reviewed-native-repo-chat",chainedId,chainedDigest,chainedRevision);}
        catch(SecurityException expected){wrongScope=true;}
        check(wrongScope,"Reviewed native model was available outside its project");
        JSONObject modelChat=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","reviewed-model-chat").put("requestId","reviewed-model-chat"),
            reviewed.getJSONObject("context"),admitted.evidence(),()->admitted.lease().current()&&selectedModel.current(),false,()->false,selectedModel);
        check(chainedRevision.equals(modelChat.getJSONObject("context").opt("modelRevision"))&&chainedRevision.equals(modelChat.opt("reviewedNativeModelRevision"))&&
            !modelChat.getBoolean("canonicalModelActivationAuthorized")&&!modelChat.getBoolean("externalEffectsAuthorized"),
            "The reviewed native model was not actually used in the ordinary source-aware objective");
        check(modelChat.getJSONObject("reviewedEvidence").getInt("sourcesIntegrated")==2,"Reviewed acquired model disconnected original repository observations");
        JSONObject modelFollowup=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","reviewed-model-followup").put("requestId","reviewed-model-followup"),
            modelChat.getJSONObject("context"),new JSONArray(),()->admitted.lease().current()&&selectedModel.current(),false,()->false);
        check(chainedRevision.equals(modelFollowup.getJSONObject("context").opt("modelRevision"))&&!modelFollowup.getBoolean("externalEffectsAuthorized"),
            "Ordinary reviewed follow-up lost the exact acquired native model");
        String buildLexeme="",composeLexeme="";
        for(java.util.Iterator<String> keys=newMeanings.keys();keys.hasNext();){String key=keys.next();if(!key.startsWith("repository-concept:"))continue;
            if(oldMeanings.has(key))buildLexeme=key;else composeLexeme=key;}
        check(!buildLexeme.isEmpty()&&!composeLexeme.isEmpty(),"Retained acquisitions lack original operational lexeme identities");
        JSONObject buildConcept=newMeanings.getJSONArray(buildLexeme).getJSONObject(0).getJSONObject("value"),
            composeConcept=newMeanings.getJSONArray(composeLexeme).getJSONObject(0).getJSONObject("value");
        JSONArray aligned=new JSONArray().put(alignedOperation("fit-a","BuildRecord","Alpha",buildLexeme,buildConcept,"fit"))
            .put(alignedOperation("fit-b","ComposeRecord","Beta",composeLexeme,composeConcept,"fit"))
            .put(alignedOperation("held","BuildRecord","Beta",buildLexeme,buildConcept,"selection"))
            .put(alignedGoal("goal-fit-a","Alpha","fit",buildConcept))
            .put(alignedGoal("goal-fit-b","Gamma","fit",buildConcept))
            .put(alignedGoal("goal-held","Beta","selection",buildConcept))
            .put(alignedGoal("positive-goal-fit-a","PrepareGoal","Alpha","valid",false,"fit",buildConcept))
            .put(alignedGoal("positive-goal-fit-b","PrepareGoal","Gamma","valid",false,"fit",buildConcept))
            .put(alignedGoal("positive-goal-held","PrepareGoal","Beta","valid",false,"selection",buildConcept))
            .put(alignedCatalog("catalog-fit-a","InventoryView","AvailableAbilities","capabilities","fit",buildConcept))
            .put(alignedCatalog("catalog-fit-b","SurveyView","QualifiedSkills","skills","fit",buildConcept))
            .put(alignedCatalog("catalog-held","InventoryView","QualifiedSkills","skills","selection",buildConcept))
            .put(alignedLocalWork("work-fit-a","ScheduleWork","Maintenance","repository.maintain","fit",buildConcept))
            .put(alignedLocalWork("work-fit-b","StartWork","RepairAssessment","repository.maintain","fit",buildConcept))
            .put(alignedLocalWork("work-held","ScheduleWork","RepairAssessment","repository.maintain","selection",buildConcept))
            .put(alignedSelectedGoal("selection-fit-a","ResolveSelected","Maintenance","fit",buildConcept))
            .put(alignedSelectedGoal("selection-fit-b","AssessSelected","RepairAssessment","fit",buildConcept))
            .put(alignedSelectedGoal("selection-held","ResolveSelected","RepairAssessment","selection",buildConcept))
            .put(alignedSelectedGoal("all-fit-a","ResolveAll","Maintenance","fit",buildConcept,"all"))
            .put(alignedSelectedGoal("all-fit-b","AssessAll","RepairAssessment","fit",buildConcept,"all"))
            .put(alignedSelectedGoal("all-held","ResolveAll","RepairAssessment","selection",buildConcept,"all"));
        JSONArray retention=new JSONArray().put(new JSONObject().put("id","baseline-retained").put("sourceRoot","independent:retention-language")
            .put("text","Control uses Knowledge.").put("language","en").put("meaning",new JSONObject().put("act","assert")
                .put("atoms",new JSONArray().put(new JSONObject().put("predicate","use").put("arguments",new JSONArray().put("control").put("knowledge")).put("negative",false)))));
        JSONObject grammarLimits=new JSONObject().put("maximumNodes",512).put("maximumStatesPerNode",1000).put("maximumCombinations",1000000)
            .put("maximumSegments",8).put("maximumTextBytes",65536);
        JSONObject policy=new JSONObject().put("maximumObservations",24).put("minimumFitWorks",2).put("minimumSelectionWorks",1)
            .put("maximumRules",100).put("maximumLexemes",100).put("costScale",1000).put("minimumSelectionExactFraction",1.0).put("grammarLimits",grammarLimits);
        String integratedId=runtime.submitLanguageIntegration(chainedId,chainedRevision,chainedDigest,aligned,retention,policy);
        JSONObject integratedTask=await(work,integratedId);
        if(!integratedTask.has("result"))throw new AssertionError("Native language integration failed: "+integratedTask.opt("status")+" / "+integratedTask.opt("reason")+" / "+integratedTask.opt("error"));
        JSONObject integrated=integratedTask.getJSONObject("result");
        check("integrated-within-observations".equals(integrated.opt("state"))&&integrated.getBoolean("independentRetentionPassed")&&integrated.getBoolean("independentSelectionPassed"),
             "New source-bound syntax did not integrate with retained language: "+integrated.opt("state")+" / "+integrated.opt("reason")+" / "+integrated.opt("blocker")+" / "+integrated.opt("progress")+" / task:"+integratedTask.opt("reason"));
        check(!integrated.getBoolean("activationAuthorized")&&chainedRevision.equals(integrated.opt("predecessorRevision"))&&!integratedTask.getJSONObject("request").has("model")&&
            !integratedTask.getJSONObject("checkpoint").getJSONObject("nativeComputation").has("model"),"Integrated language altered predecessor or leaked model bytes");
        ControlLanguageTrial.ReviewedModel integratedModel=runtime.reviewedNativeModel("Repository integration","reviewed-native-repo-chat",integratedId,
            ControlCognitiveTasks.requestSha256(integrated),integrated.getJSONObject("model").getString("revision"));
        JSONObject ordinaryMechanism=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","BuildRecord Beta.")
            .put("objectiveId","reviewed-integrated-mechanism").put("requestId","reviewed-integrated-mechanism"),modelFollowup.getJSONObject("context"),
            admitted.evidence(),()->admitted.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        check("grounded-concept-computed".equals(ordinaryMechanism.getJSONObject("answers").opt("status"))&&
            "beta".equals(ordinaryMechanism.getJSONObject("answers").getJSONObject("result").opt("name"))&&
            !ordinaryMechanism.getJSONObject("answers").getJSONObject("result").getBoolean("ready")&&!ordinaryMechanism.getBoolean("externalEffectsAuthorized"),
            "Ordinary natural instruction did not invoke the actually acquired repository mechanism");
        JSONObject actualCatalog=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","SurveyView AvailableAbilities.")
            .put("objectiveId","reviewed-learned-catalog").put("requestId","reviewed-learned-catalog"),ordinaryMechanism.getJSONObject("context"),
            admitted.evidence(),()->admitted.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        check(actualCatalog.getJSONObject("meaning").optBoolean("acquiredInvocation")&&"capabilities".equals(actualCatalog.getJSONObject("plan").opt("resource"))&&
            "capability-inventory".equals(actualCatalog.getJSONObject("answers").opt("status"))&&actualCatalog.getBoolean("objectiveComplete")&&!actualCatalog.getBoolean("externalEffectsAuthorized")&&
            actualCatalog.getJSONObject("answers").getJSONArray("localWorkCapabilities").length()>=3,
            "Acquired unfamiliar language did not reach actual live capability inventory through the reviewed Chat owner boundary: "+actualCatalog.opt("answers")+" / "+actualCatalog.opt("blocker"));
        // Earlier original-contract fixtures were intentionally revoked.
        // Retain a different actual owned defective repository for this
        // new authorized workflow, rather than resurrecting deleted evidence.
        var localPolicy=source(runtime,"localwork/policy.py","localwork.policy","def prepare(name):\n    return {\"name\": name, \"ready\": False}\n");
        var localReference=source(runtime,"localwork/reference.py","localwork.reference","# Independent original work reference\ndef available():\n    return True\n");
        var localCaller=source(runtime,"localwork/caller.py","localwork.caller","from .policy import prepare\ndef assemble(name):\n    return {\"task\": prepare(name)}\n");
        var localFit=source(runtime,"localwork/test_fit.py","localwork.test_fit","from localwork.policy import prepare as make\ndef test_fit():\n    assert make('west') == {'name':'west','ready':True}\n");
        var localHeld=source(runtime,"localwork/test_held.py","localwork.test_held","from localwork.policy import prepare\ndef test_held():\n    assert prepare('east') == {'name':'east','ready':True}\n");
        var localConsumer=source(runtime,"localwork/test_consumer.py","localwork.test_consumer","from localwork.caller import assemble\ndef test_consumer():\n    assert assemble('north') == {'task':{'name':'north','ready':True}}\n");
        String chatContractIndex=runtime.submitRetainedRepository("Repository integration","owner/chat-maintenance","chat-maintenance-original",List.of(localPolicy,localReference,localCaller,localFit,localHeld,localConsumer));
        JSONObject chatContractIndexed=await(work,chatContractIndex).getJSONObject("result");
        var contractForWork=runtime.reviewedRepository("Repository integration",chatContractIndex,chatContractIndexed.getString("snapshotDigest"));
        // A distinct source with mapped original Python contracts. The
        // earlier Java index correctly declined an unmapped maintenance entry.
        var thirdCode=source(runtime,"thirdwork/policy.py","thirdwork.policy","def offset(value):\n    return value + 3\n");
        var thirdFit=source(runtime,"thirdwork/test_fit.py","thirdwork.test_fit","from thirdwork.policy import offset as compute_offset\ndef test_fit():\n    assert compute_offset(17) == 20\n");
        var thirdHeld=source(runtime,"thirdwork/test_held.py","thirdwork.test_held","from thirdwork.policy import offset\ndef test_held():\n    assert offset(42) == 45\n");
        String thirdIndex=runtime.submitRetainedRepository("Repository integration","owner/workflow-held-source","workflow-independent-original",List.of(thirdCode,thirdFit,thirdHeld));
        JSONObject thirdIndexed=await(work,thirdIndex).getJSONObject("result");
        var thirdForWork=runtime.reviewedRepository("Repository integration",thirdIndex,thirdIndexed.getString("snapshotDigest"));
        JSONArray independentRepos=new JSONArray(contractForWork.evidence().toString());
        for(int i=0;i<thirdForWork.evidence().length();i++)independentRepos.put(thirdForWork.evidence().getJSONObject(i));
        JSONObject localProposal=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","StartWork Maintenance.")
            .put("objectiveId","reviewed-local-engineering").put("requestId","reviewed-local-engineering"),actualCatalog.getJSONObject("context"),
            independentRepos,()->contractForWork.lease().current()&&thirdForWork.lease().current()&&admitted.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        check(localProposal.optBoolean("reviewedOwnerWorkProposal")&&ControlCognitivePresentation.nativeLocalWorkGoal(localProposal)!=null&&
            !localProposal.getBoolean("objectiveComplete")&&!localProposal.getBoolean("externalEffectsAuthorized"),"Acquired local engineering objective was not exposed as an exact reviewed Work proposal");
        JSONArray approvedMaintenance=new JSONArray().put(new JSONObject().put("taskId",chatContractIndex).put("snapshotDigest",chatContractIndexed.getString("snapshotDigest")))
            .put(new JSONObject().put("taskId",rustIndex).put("snapshotDigest",rustIndexResult.getString("snapshotDigest")))
            .put(new JSONObject().put("taskId",thirdIndex).put("snapshotDigest",thirdIndexed.getString("snapshotDigest")));
        JSONObject alteredWork=new JSONObject(localProposal.getJSONObject("plan").toString()).put("capability","repository.compute");
        boolean alteredRefused=false;try{runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",approvedMaintenance,
            localProposal.getJSONObject("context"),new JSONArray(),new JSONArray(),alteredWork);}catch(SecurityException expected){alteredRefused=true;}
        check(alteredRefused,"The displayed local Work approval could be replaced by a different operation");
        JSONObject workReceipt=runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",approvedMaintenance,
            localProposal.getJSONObject("context"),new JSONArray(),new JSONArray(),localProposal.getJSONObject("plan"),true);
        check(workReceipt.getJSONArray("queued").length()==3&&workReceipt.getJSONArray("blocked").length()==0&&workReceipt.getBoolean("workflowLearningAuthorized")&&!workReceipt.getBoolean("objectiveComplete"),"Reviewed Chat did not queue all explicitly approved exact local engineering snapshots: "+workReceipt);
        boolean actualRepair=false;
        for(int i=0;i<workReceipt.getJSONArray("queued").length();i++){
            JSONObject row=workReceipt.getJSONArray("queued").getJSONObject(i),settled=await(work,row.getString("taskId")).getJSONObject("result");
            check("maintenance-assessment-completed".equals(settled.opt("state"))&&!settled.getBoolean("publicationAuthorized")&&!settled.getBoolean("externalEffectsAuthorized"),"Actual queued engineering Work did not assess the exact snapshot: "+settled.opt("state")+" / "+settled.opt("blocker"));
            actualRepair|=settled.optInt("assessedRevisionProposals",0)>0;
        }
        check(actualRepair,"Native learned Chat engineering Work did not reach a real original-contract repair assessment");
        String originalLocalRoot=ControlCognitivePresentation.nativeLocalWorkGoal(localProposal).getString("sourceRoot");
        JSONArray progress=runtime.reviewedLocalWorkProgress("Repository integration","reviewed-native-repo-chat",originalLocalRoot);
        check(progress.length()==3,"Durable Chat objective did not recover its actual independent Work identities");
        JSONArray observedWork=new JSONArray();java.util.ArrayList<ControlWorkEvidence.Lease> localLeases=new java.util.ArrayList<>();
        for(int i=0;i<progress.length();i++){
            JSONObject row=progress.getJSONObject(i);
            check(row.getBoolean("reviewable")&&"maintenance-assessment-completed".equals(row.opt("reportedState")),"Local objective progress falsely treated an unfinished task as evidence");
            ControlWorkEvidence.Admission resultSource=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",row.getString("taskId"),row.getString("resultDigest"));
            check("reviewed-local-work-result".equals(resultSource.evidence().opt("kind")),"Exact original engineering result was not an attributed native Work source");
            observedWork.put(resultSource.evidence());localLeases.add(resultSource.lease());
        }
        JSONObject completedLocal=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","StartWork Maintenance.")
            .put("objectiveId","reviewed-local-engineering-results").put("requestId","reviewed-local-engineering-results"),localProposal.getJSONObject("context"),
            observedWork,()->localLeases.stream().allMatch(ControlWorkEvidence.Lease::current),false,()->false,integratedModel);
        JSONObject reviewedResults=completedLocal.getJSONObject("answers");
        check("reviewed-local-work-results".equals(reviewedResults.opt("status"))&&reviewedResults.getJSONArray("sourceEvidence").length()==3&&
            !reviewedResults.getBoolean("newWorkAuthorized")&&!completedLocal.getBoolean("objectiveComplete")&&!completedLocal.getBoolean("externalEffectsAuthorized")&&
            ControlCognitivePresentation.nativeLocalWorkGoal(completedLocal)==null,
            "The original learned objective queued itself again or failed to reason over the actual distinct engineering Work receipts: "+completedLocal.opt("answers")+" / "+completedLocal.opt("blocker"));
        ControlCognitivePresentation.Reply localReply=ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,completedLocal);
        check(localReply.text().contains("assessed repair proposals")&&localReply.text().contains("No new Work was queued"),"The owner-facing Chat did not describe the actual grounded engineering result honestly");
        // The approved fixed batch itself authorizes exactly one local
        // learning candidate. The existing active Work observer must claim
        // it; no explicit second submit is issued to create the candidate.
        String anchorId=workReceipt.getJSONArray("queued").getJSONObject(0).getString("taskId"),workflowLearning="";
        long learningDeadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<learningDeadline){
            workflowLearning=work.task(anchorId).optString("reviewedWorkflowLearningChild","");
            if(!workflowLearning.isEmpty())break;
            Thread.sleep(25);
        }
        check(!workflowLearning.isEmpty(),"The exact owner-approved independent Work set did not automatically claim its learning candidate");
        JSONObject workflowTask=await(work,workflowLearning),workflow=workflowTask.getJSONObject("result");
        JSONObject workflowRequest=workflowTask.getJSONObject("request");
        check(workflowRequest.getJSONArray("observations").length()==2&&workflowRequest.getJSONArray("validation").length()==1&&
            "generalized-and-validated-on-supplied-evidence".equals(workflow.opt("state"))&&workflow.getBoolean("allMatchingBindingsChecked")&&
            !workflow.getBoolean("hostAuthorityGranted")&&!workflow.getJSONObject("operator").getBoolean("independently_qualified"),
            "Actual distinct engineering Work did not acquire and independently assess a reusable native transition: "+workflow.opt("state")+" / "+workflow.opt("blocker"));
        check(workflowLearning.equals(runtime.submitReviewedWorkflowLearning("Repository integration","reviewed-native-repo-chat",originalLocalRoot,progress))&&
            workflowLearning.equals(work.task(anchorId).optString("reviewedWorkflowLearningChild")),"Identical actual Work receipts queued duplicate learning or lost the atomic claim");

        // A separate actual owner objective and source-disjoint results can
        // now form an explicitly reviewed learning batch without falsely
        // labelling those different original goals as the same utterance.
        boolean sameGoalRejected=false;
        try{runtime.submitReviewedWorkflowLearningAcrossGoals("Repository integration","reviewed-native-repo-chat",progress);}
        catch(IllegalArgumentException expected){sameGoalRejected=true;}
        check(sameGoalRejected,"Cross-goal acquisition mislabeled one original objective as several");
        String otherSnapshot=progress.getJSONObject(2).getString("snapshotDigest");JSONObject otherChoice=null;
        for(int i=0;i<approvedMaintenance.length();i++)if(otherSnapshot.equals(approvedMaintenance.getJSONObject(i).opt("snapshotDigest")))otherChoice=approvedMaintenance.getJSONObject(i);
        check(otherChoice!=null,"Independent source snapshot could not be reopened for the separate objective");
        var separateRepo=runtime.reviewedRepository("Repository integration",otherChoice.getString("taskId"),otherSnapshot);
        JSONObject separateProposal=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","StartWork Maintenance.")
            .put("objectiveId","independent-cross-goal-maintenance").put("requestId","independent-cross-goal-maintenance"),
            actualCatalog.getJSONObject("context"),separateRepo.evidence(),()->separateRepo.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        JSONObject independentGoal=ControlCognitivePresentation.nativeLocalWorkGoal(separateProposal);
        check(independentGoal!=null&&!originalLocalRoot.equals(independentGoal.opt("sourceRoot")),"Separate acquired objective did not retain an independent original identity");
        JSONObject separateWork=runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",new JSONArray().put(otherChoice),
            separateProposal.getJSONObject("context"),new JSONArray(),new JSONArray(),separateProposal.getJSONObject("plan"),false);
        check(separateWork.getJSONArray("queued").length()==1,"Independent source-selected objective did not queue its single actual Work");
        String separateId=separateWork.getJSONArray("queued").getJSONObject(0).getString("taskId");
        JSONObject separateResult=await(work,separateId).getJSONObject("result");
        JSONArray across=new JSONArray().put(progress.getJSONObject(0)).put(progress.getJSONObject(1))
            .put(new JSONObject().put("taskId",separateId).put("resultDigest",ControlCognitiveTasks.requestSha256(separateResult)));
        String acrossId=runtime.submitReviewedWorkflowLearningAcrossGoals("Repository integration","reviewed-native-repo-chat",across);
        JSONObject acrossTask=await(work,acrossId),acrossRequest=acrossTask.getJSONObject("request"),acrossResult=acrossTask.getJSONObject("result");
        check(acrossRequest.optInt("workflowProjection")==3&&acrossRequest.has("reviewedWorkflowBatchRoot")&&!acrossRequest.has("originalWorkGoalSource")&&
            acrossRequest.getJSONArray("observations").length()==2&&acrossRequest.getJSONArray("validation").length()==1&&
            "generalized-and-validated-on-supplied-evidence".equals(acrossResult.opt("state"))&&!acrossResult.getBoolean("hostAuthorityGranted"),
            "Independent actual cross-goal Work did not acquire a source-disjoint assessed native hypothesis");
        check(acrossId.equals(runtime.submitReviewedWorkflowLearningAcrossGoals("Repository integration","reviewed-native-repo-chat",
            new JSONArray().put(across.getJSONObject(2)).put(across.getJSONObject(1)).put(across.getJSONObject(0)))),
            "Changing selected batch order created a duplicate learning objective");
        boolean learningForgery=false;try{runtime.submit(new JSONObject().put("objective","Spoof original Work learning").put("request",workflowRequest));}catch(SecurityException expected){learningForgery=true;}
        check(learningForgery,"Generic Work submission bypassed the reviewed operational learning gate");
        var workflowAdmission=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",workflowLearning,ControlCognitiveTasks.requestSha256(workflow));
        check("reviewed-transition-work".equals(workflowAdmission.evidence().opt("kind"))&&workflowAdmission.lease().current(),"Assessed actual-work transition was not usable in the existing reviewed planning mechanism");
        check(workflowRequest.getInt("workflowProjection")==2&&workflowRequest.getJSONArray("observations").getJSONObject(0)
            .getJSONArray("before").getJSONObject(1).getString("predicate").equals("local_work_capability_admitted"),
            "Learned operational transition depended on already granting the new operation permission");
        // Previously retained v1 learning evidence remains independently
        // reproducible under its original interpretation after upgrading.
        JSONObject legacy=new JSONObject(workflowRequest.toString());legacy.remove("workflowProjection");
        for(String field:new String[]{"observations","validation"}){
            JSONArray samples=legacy.getJSONArray(field);
            for(int i=0;i<samples.length();i++){
                JSONObject sample=samples.getJSONObject(i);
                for(String part:new String[]{"before","after"})
                    sample.getJSONArray(part).getJSONObject(1).put("predicate","owner_selected_local_work");
                sample.getJSONArray("after").getJSONObject(2).getJSONArray("arguments").remove(2);
            }
        }
        var cognitionField=ControlCognitionRuntime.class.getDeclaredField("cognition");cognitionField.setAccessible(true);
        ControlReviewedWorkflowLearning.validateCurrent(work,(ControlCognitiveStore)cognitionField.get(runtime),legacy);
        ControlCognitiveStore exactStore=(ControlCognitiveStore)cognitionField.get(runtime);
        JSONObject broadMetadata=exactStore.metadataSnapshot(),evidenceOnly=exactStore.evidenceMetadata();
        check(!evidenceOnly.has("affect")&&!evidenceOnly.has("memory")&&!evidenceOnly.has("world")&&
            ControlCognitiveTasks.requestSha256(broadMetadata.getJSONObject("sources")).equals(ControlCognitiveTasks.requestSha256(evidenceOnly.getJSONObject("sources")))&&
            ControlCognitiveTasks.requestSha256(broadMetadata.getJSONObject("records")).equals(ControlCognitiveTasks.requestSha256(evidenceOnly.getJSONObject("records"))),
            "Native proof validation skipped or changed original metadata while avoiding unrelated view derivation");
        JSONObject narrow=exactStore.sourceMetadataFor(List.of(localPolicy.sourceId()));
        check(narrow.length()==1&&!narrow.getJSONObject(localPolicy.sourceId()).has("text")&&
            localPolicy.sourceSha256().equals(narrow.getJSONObject(localPolicy.sourceId()).opt("sha256")),
            "Exact source pin validation extracted unrelated source text or changed the source revision");

        // A fourth, previously unseen source is indexed but no maintenance
        // Work was selected or started. Its specialist admission supplies the
        // actual prerequisite facts for reusing the learned transition.
        var novelSource=source(runtime,"novelwork/value.py","novelwork.value","def total(value):\n    return value * 7\n");
        var novelFit=source(runtime,"novelwork/test_fit.py","novelwork.test_fit","from novelwork.value import total\ndef test_fit():\n    assert total(3) == 21\n");
        var novelHeld=source(runtime,"novelwork/test_held.py","novelwork.test_held","from novelwork.value import total as measure\ndef test_held():\n    assert measure(4) == 28\n");
        String novelIndex=runtime.submitRetainedRepository("Repository integration","owner/novel-work","novel-work-original",List.of(novelSource,novelFit,novelHeld));
        JSONObject novelResult=await(work,novelIndex).getJSONObject("result");String novelDigest=novelResult.getString("snapshotDigest");
        var novel=runtime.reviewedRepository("Repository integration",novelIndex,novelDigest);
        JSONArray initial=new JSONArray();
        for(int i=0;i<novel.evidence().length();i++){
            JSONArray originalFacts=novel.evidence().getJSONObject(i).getJSONArray("facts");
            for(int j=0;j<originalFacts.length();j++){
                JSONObject original=originalFacts.getJSONObject(j),atom=original.getJSONObject("atom");
                if("observed".equals(original.opt("epistemic"))&&java.util.Set.of("local_work_capability_admitted","reviewed_repository_indexed").contains(atom.optString("predicate")))initial.put(atom);
            }
        }
        check(initial.length()==1&&novel.lease().current(),"An indexed source was confused with prior typed capability admission");
        JSONObject novelLocalPlan=new JSONObject().put("kind","local-work").put("capability","repository.maintain").put("inputs",new JSONObject());
        JSONObject actualAdmission=ControlRepositoryEvidence.capabilityObservation(novel,novelLocalPlan,"{}");
        check(actualAdmission!=null,"The owning specialist could not establish actual local capability admission");
        initial.put(actualAdmission.getJSONObject("fact").getJSONObject("atom"));
        JSONObject desired=new JSONObject().put("predicate","local_work_reported_state").put("arguments",new JSONArray().put(novelDigest).put("repository.maintain").put("{}").put("maintenance-assessment-completed")).put("negative",false);
        JSONObject requestNewPlan=new JSONObject().put("operation","cognition.plan.search").put("initial",initial).put("goal",new JSONArray().put(desired))
            .put("operators",new JSONArray().put(workflow.getJSONObject("operator"))).put("workGrant",100000).put("memoryBytes",64L<<20);
        JSONObject novelPlan=finishNativeGoal(requestNewPlan);
        JSONObject novelAction="plan_found".equals(novelPlan.opt("state"))?novelPlan.getJSONArray("plan").getJSONObject(0).getJSONObject("action"):new JSONObject();
        check("plan_found".equals(novelPlan.opt("state"))&&novelPlan.getJSONObject("verification").getBoolean("verified")&&
            novelDigest.equals(novelAction.opt("snapshotDigest"))&&"repository.maintain".equals(novelAction.opt("capability"))&&
            !novelPlan.getBoolean("hostAuthorityGranted")&&!novelPlan.getBoolean("objectiveComplete"),
            "Actual acquired operational transition could not plan on a previously unseen retained repository: "+novelPlan.opt("state")+" / "+novelPlan.opt("blocker"));
        // The acquired selection syntax composes a typed goal with the actual
        // new source and learned transition. Neither a digest typed by the
        // owner nor prior permission for this new snapshot is required.
        JSONArray novelEvidence=new JSONArray(novel.evidence().toString()).put(workflowAdmission.evidence());
        JSONObject selectedGoalRequest=new JSONObject(reviewedRequest.toString()).put("text","AssessSelected Maintenance.")
            .put("objectiveId","novel-learned-engineering-goal").put("requestId","novel-learned-engineering-goal");
        JSONObject selectedProposal=runtime.converseReviewedEvidence(selectedGoalRequest,null,novelEvidence,
            ()->novel.lease().current()&&workflowAdmission.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        JSONObject plannedGoal=ControlCognitivePresentation.nativeLocalWorkGoal(selectedProposal);
        JSONArray acquiredAdmissions=selectedProposal.optJSONArray("reviewedLocalCapabilityAdmissions");
        check(acquiredAdmissions!=null&&acquiredAdmissions.length()==1&&acquiredAdmissions.getJSONObject(0).getBoolean("specialistPreparedRequest")&&
            !acquiredAdmissions.getJSONObject(0).getBoolean("workQueued")&&novelDigest.equals(acquiredAdmissions.getJSONObject(0).opt("snapshotDigest")),
            "Native regressed requirement did not acquire the exact missing typed specialist applicability before planning");
        JSONObject resumed=selectedProposal.getJSONObject("revisionReceipt");
        check("reviewed-planning-prerequisite".equals(resumed.opt("kind"))&&resumed.getBoolean("originalObjectivePreserved")&&
            resumed.getBoolean("languageInterpretationPreserved")&&resumed.getInt("previousLanguageWorkReplayed")==0&&
            resumed.getLong("previousWorkTotal")>0&&selectedProposal.getJSONObject("progress").getLong("workTotal")>=resumed.getLong("previousWorkTotal")&&
            selectedProposal.getJSONObject("reviewedEvidence").getJSONArray("supplementalObservations").length()==1,
            "The original native language/evidence work was restarted instead of continuing its exact authenticated planning checkpoint");


        check(plannedGoal!=null&&novelDigest.equals(plannedGoal.opt("snapshotDigest"))&&selectedProposal.has("reviewedPlannedLocalWork")&&
            novelDigest.equals(selectedProposal.getJSONObject("meaning").getJSONArray("atoms").getJSONObject(0).getJSONArray("arguments").getString(0))&&
            !selectedProposal.getBoolean("objectiveComplete")&&!selectedProposal.getBoolean("externalEffectsAuthorized"),
            "Actual acquired Chat selection and learned workflow did not produce an exact reviewable new repository operation: "+selectedProposal.opt("state")+" / "+selectedProposal.opt("blocker")+" / "+selectedProposal.opt("answers")+" / "+selectedProposal.opt("meaning"));
        JSONObject transitionPin=new JSONObject().put("taskId",workflowLearning).put("resultDigest",ControlCognitiveTasks.requestSha256(workflow))
            .put("project","Repository integration").put("conversation","reviewed-native-repo-chat").put("sourceRoot",workflowAdmission.evidence().getString("sourceRoot"));
        JSONArray exactTransitionPins=new JSONArray().put(transitionPin);
        // Original Work evidence carried by the selected transition is a
        // transitive lease, not an instruction to reselect or execute it.
        java.util.Set<String> lineage=ControlWorkEvidence.dependencyIdentities(workflowAdmission.lease());
        for(int i=0;i<progress.length();i++)check(lineage.contains(progress.getJSONObject(i).getString("taskId")),
            "Original assessed Work identity missing from selected transition lineage");
        JSONArray novelRoots=new JSONArray();for(int i=0;i<novel.evidence().length();i++)novelRoots.put(novel.evidence().getJSONObject(i).getString("sourceRoot"));
        JSONObject selectedHistoryPins=new JSONObject().put("project",new JSONArray()).put("work",exactTransitionPins)
            .put("repositories",new JSONArray().put(new JSONObject().put("project","Repository integration").put("taskId",novelIndex)
                .put("snapshotDigest",novelDigest).put("sourceRoots",novelRoots))).put("backing",new JSONArray());
        check(ControlReviewedContinuation.create("Repository integration","reviewed-native-repo-chat","selected-goal",selectedProposal.getJSONObject("context"),selectedHistoryPins)==null,
            "A learned-plan history without original transitive witnesses was admitted");
        selectedHistoryPins.put("backing",new JSONArray(lineage));
        JSONObject selectedHistory=ControlReviewedContinuation.create("Repository integration","reviewed-native-repo-chat","selected-goal",selectedProposal.getJSONObject("context"),selectedHistoryPins);
        check(selectedHistory!=null&&ControlReviewedContinuation.dependencies(selectedHistory).contains(anchorId),
            "Exact transitive Work witnesses did not support durable learned-plan context or revocation indexing");
        boolean substitutionRefused=false;try{
            runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",
                new JSONArray().put(new JSONObject().put("taskId",thirdIndex).put("snapshotDigest",thirdIndexed.getString("snapshotDigest"))),
                selectedProposal.getJSONObject("context"),new JSONArray(),exactTransitionPins,plannedGoal.getJSONObject("plan"));
        }catch(SecurityException expected){substitutionRefused=true;}
        check(substitutionRefused,"A learned plan review could silently substitute another repository");
        JSONObject novelQueue=runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",
            new JSONArray().put(new JSONObject().put("taskId",novelIndex).put("snapshotDigest",novelDigest)),
            selectedProposal.getJSONObject("context"),new JSONArray(),exactTransitionPins,plannedGoal.getJSONObject("plan"));
        check(novelQueue.getJSONArray("queued").length()==1&&!novelQueue.getBoolean("externalEffectsAuthorized"),
            "The exact reviewed learned-plan step did not queue the genuine owning repository Work");
        JSONObject novelWork=await(work,novelQueue.getJSONArray("queued").getJSONObject(0).getString("taskId"));
        check("maintenance-assessment-completed".equals(novelWork.getJSONObject("result").opt("state"))&&
            !novelWork.getJSONObject("result").getBoolean("publicationAuthorized"),
            "Reviewed learned plan did not produce an actual original-source Work assessment");
        String novelWorkId=novelWork.getString("id"),novelWorkDigest=ControlCognitiveTasks.requestSha256(novelWork.getJSONObject("result"));
        JSONArray novelProgress=runtime.reviewedLocalWorkProgress("Repository integration","reviewed-native-repo-chat",plannedGoal.getString("sourceRoot"));
        check(novelProgress.length()==1&&novelProgress.getJSONObject(0).getJSONArray("originalSelectedRepositories").getJSONObject(0).getString("taskId").equals(novelIndex)&&
            novelWork.getJSONObject("request").getJSONArray("reviewedPlannedRepositoryPins").length()==1,
            "The original exact source selection was lost during actual planned Work");
        var novelOutcome=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",novelWorkId,novelWorkDigest);
        JSONArray resultEvidence=new JSONArray(novelEvidence.toString()).put(novelOutcome.evidence());
        JSONObject observedSelected=runtime.converseReviewedEvidence(new JSONObject(selectedGoalRequest.toString()).put("objectiveId","novel-observed-goal").put("requestId","novel-observed-goal"),
            selectedProposal.getJSONObject("context"),resultEvidence,()->novel.lease().current()&&workflowAdmission.lease().current()&&novelOutcome.lease().current()&&integratedModel.current(),false,()->false,integratedModel);
        check("observed-selected-goal".equals(observedSelected.getJSONObject("answers").opt("status"))&&observedSelected.getBoolean("objectiveComplete")&&
            !observedSelected.getJSONObject("answers").getBoolean("overallProjectCompletionEstablished")&&ControlCognitivePresentation.nativeLocalWorkGoal(observedSelected)==null,
            "Actual settled Work did not close the selected typed objective without new Work: "+observedSelected.opt("state")+" / "+observedSelected.opt("answers")+" / "+observedSelected.opt("blocker"));
        check("completed".equals(ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,observedSelected).state())&&
            ControlCognitiveResult.reply(ControlNativeCognition.OPERATION,observedSelected).text().contains("No new Work was queued"),
            "Owner-facing result did not distinguish the observed selected objective from overall project completion");
        JSONArray candidateProgress=runtime.reviewedLocalWorkProgress("Repository integration","reviewed-native-repo-chat",originalLocalRoot);
        boolean candidateVisible=false;for(int i=0;i<candidateProgress.length();i++){
            JSONObject row=candidateProgress.getJSONObject(i),candidate=row.optJSONObject("workflowLearning");
            if(candidate!=null&&candidate.optBoolean("reviewable")&&workflowLearning.equals(candidate.opt("taskId")))candidateVisible=true;
        }
        check(candidateVisible,"The existing Chat Work progress did not expose the exact automatically acquired workflow hypothesis.");
        // The acquired quantifier composes an actual multi-source objective.
        // Two additional source-disjoint repositories have never been
        // maintained by this workflow. Each step still needs exact review.
        var multiA=source(runtime,"multi_a/task.py","multi_a.task","def calibrate(value):\n    return value * 11\n");
        var multiAFit=source(runtime,"multi_a/test_fit.py","multi_a.test_fit","from multi_a.task import calibrate\ndef test_fit():\n    assert calibrate(5) == 55\n");
        var multiAHeld=source(runtime,"multi_a/test_held.py","multi_a.test_held","from multi_a.task import calibrate as check_value\ndef test_held():\n    assert check_value(8) == 88\n");
        var multiB=source(runtime,"multi_b/task.py","multi_b.task","def reserve(value):\n    return value - 9\n");
        var multiBFit=source(runtime,"multi_b/test_fit.py","multi_b.test_fit","from multi_b.task import reserve\ndef test_fit():\n    assert reserve(29) == 20\n");
        var multiBHeld=source(runtime,"multi_b/test_held.py","multi_b.test_held","from multi_b.task import reserve as unused_value\ndef test_held():\n    assert unused_value(43) == 34\n");
        String indexA=runtime.submitRetainedRepository("Repository integration","owner/multi-a","original-multi-a",List.of(multiA,multiAFit,multiAHeld));
        String indexB=runtime.submitRetainedRepository("Repository integration","owner/multi-b","original-multi-b",List.of(multiB,multiBFit,multiBHeld));
        String digestA=await(work,indexA).getJSONObject("result").getString("snapshotDigest"),digestB=await(work,indexB).getJSONObject("result").getString("snapshotDigest");
        var admittedA=runtime.reviewedRepository("Repository integration",indexA,digestA);
        var admittedB=runtime.reviewedRepository("Repository integration",indexB,digestB);
        JSONArray multiEvidence=new JSONArray(admittedA.evidence().toString());
        for(int i=0;i<admittedB.evidence().length();i++)multiEvidence.put(admittedB.evidence().getJSONObject(i));
        multiEvidence.put(workflowAdmission.evidence());
        JSONObject multiRequest=new JSONObject(reviewedRequest.toString()).put("text","AssessAll Maintenance.")
            .put("objectiveId","multi-native-goal").put("requestId","multi-native-goal");
        java.util.function.BooleanSupplier multiCurrent=()->admittedA.lease().current()&&admittedB.lease().current()&&workflowAdmission.lease().current()&&integratedModel.current();
        JSONObject firstMulti=runtime.converseReviewedEvidence(multiRequest,null,multiEvidence,multiCurrent,false,()->false,integratedModel);
        JSONObject firstMultiGoal=ControlCognitivePresentation.nativeLocalWorkGoal(firstMulti);
        check(firstMultiGoal!=null&&firstMulti.getJSONObject("meaning").getJSONArray("atoms").length()==2&&
            firstMulti.getJSONObject("plan").getJSONArray("plan").length()==2&&firstMulti.getJSONArray("reviewedLocalCapabilityAdmissions").length()==2,
            "The original all-repositories objective was not preserved through actual successive prerequisite acquisition: "+firstMulti.opt("state")+" / "+firstMulti.opt("answers")+" / "+firstMulti.opt("blocker"));
        String multiRoot=firstMultiGoal.getString("sourceRoot"),firstSnapshot=firstMultiGoal.getString("snapshotDigest");
        check(java.util.Set.of(digestA,digestB).contains(firstSnapshot),"Native multi-step plan selected a repository outside the reviewed goal scope");
        String firstIndex=firstSnapshot.equals(digestA)?indexA:indexB;
        JSONObject multiFirstQueue=runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",
            new JSONArray().put(new JSONObject().put("taskId",firstIndex).put("snapshotDigest",firstSnapshot)),
            firstMulti.getJSONObject("context"),new JSONArray(),exactTransitionPins,firstMultiGoal.getJSONObject("plan"));
        String firstMultiId=multiFirstQueue.getJSONArray("queued").getJSONObject(0).getString("taskId");
        JSONObject firstMultiResult=await(work,firstMultiId).getJSONObject("result");
        check("maintenance-assessment-completed".equals(firstMultiResult.opt("state")),"First step did not return an actual original-source assessment");
        var firstMultiOutcome=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",firstMultiId,ControlCognitiveTasks.requestSha256(firstMultiResult));
        JSONArray firstProgress=runtime.reviewedLocalWorkProgress("Repository integration","reviewed-native-repo-chat",multiRoot);
        check(firstProgress.length()==1&&firstProgress.getJSONObject(0).getJSONArray("originalSelectedRepositories").length()==2&&
            firstProgress.getJSONObject(0).getJSONArray("originalReviewedWork").length()==1&&firstProgress.getJSONObject(0).has("originalReviewedModel"),
            "The first step lost complete original source scope, workflow witness or exact model during continuation");
        JSONArray secondEvidence=new JSONArray(multiEvidence.toString()).put(firstMultiOutcome.evidence());
        JSONObject secondMulti=runtime.converseReviewedEvidence(new JSONObject(multiRequest.toString()).put("objectiveId","multi-native-goal-continuation").put("requestId","multi-native-goal-continuation"),
            firstMulti.getJSONObject("context"),secondEvidence,()->multiCurrent.getAsBoolean()&&firstMultiOutcome.lease().current(),false,()->false,integratedModel);
        JSONObject secondMultiGoal=ControlCognitivePresentation.nativeLocalWorkGoal(secondMulti);
        String secondSnapshot=firstSnapshot.equals(digestA)?digestB:digestA,secondIndex=firstSnapshot.equals(digestA)?indexB:indexA;
        check(secondMultiGoal!=null&&multiRoot.equals(secondMultiGoal.opt("originalGoalSource"))&&!multiRoot.equals(secondMultiGoal.opt("sourceRoot"))&&
            secondSnapshot.equals(secondMultiGoal.opt("snapshotDigest"))&&secondMulti.getJSONObject("plan").getJSONArray("plan").length()==1,
            "The second exact Work step lost the original multi-source objective or repeated its already observed first step: "+secondMulti.opt("state")+" / "+secondMulti.opt("answers")+" / "+secondMulti.opt("blocker"));
        JSONObject firstPin=new JSONObject().put("taskId",firstMultiId).put("resultDigest",ControlCognitiveTasks.requestSha256(firstMultiResult))
            .put("project","Repository integration").put("conversation","reviewed-native-repo-chat").put("sourceRoot",firstMultiOutcome.evidence().getString("sourceRoot"));
        JSONArray secondPins=new JSONArray(exactTransitionPins.toString()).put(firstPin);
        JSONObject multiSecondQueue=runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",
            new JSONArray().put(new JSONObject().put("taskId",secondIndex).put("snapshotDigest",secondSnapshot)),
            secondMulti.getJSONObject("context"),new JSONArray(),secondPins,secondMultiGoal.getJSONObject("plan"));
        String secondMultiId=multiSecondQueue.getJSONArray("queued").getJSONObject(0).getString("taskId");
        JSONObject secondMultiResult=await(work,secondMultiId).getJSONObject("result");
        var secondMultiOutcome=runtime.reviewedWork("Repository integration","reviewed-native-repo-chat",secondMultiId,ControlCognitiveTasks.requestSha256(secondMultiResult));
        JSONArray bothProgress=runtime.reviewedLocalWorkProgress("Repository integration","reviewed-native-repo-chat",multiRoot);
        check(bothProgress.length()==2&&"maintenance-assessment-completed".equals(secondMultiResult.opt("state")),
            "The second actual Work was not retained under the same original goal");
        JSONObject multiFinal=runtime.converseReviewedEvidence(new JSONObject(multiRequest.toString()).put("objectiveId","multi-native-goal-observed").put("requestId","multi-native-goal-observed"),
            secondMulti.getJSONObject("context"),new JSONArray(secondEvidence.toString()).put(secondMultiOutcome.evidence()),
            ()->multiCurrent.getAsBoolean()&&firstMultiOutcome.lease().current()&&secondMultiOutcome.lease().current(),false,()->false,integratedModel);
        check("observed-selected-goal".equals(multiFinal.getJSONObject("answers").opt("status"))&&multiFinal.getBoolean("objectiveComplete")&&
            multiFinal.getJSONObject("answers").getJSONArray("observations").length()==2&&ControlCognitivePresentation.nativeLocalWorkGoal(multiFinal)==null,
            "The original multi-source goal was not closed only after both current exact Work results");
        // The delivered history boundary is an explicit host double here;
        // the reviewed outcome, native source backing, affect record and
        // revocation are the real production cognitive store.
        JSONObject secondPin=new JSONObject().put("taskId",secondMultiId).put("resultDigest",ControlCognitiveTasks.requestSha256(secondMultiResult))
            .put("project","Repository integration").put("conversation","reviewed-native-repo-chat").put("sourceRoot",secondMultiOutcome.evidence().getString("sourceRoot"));
        JSONArray multiPins=new JSONArray(secondPins.toString()).put(secondPin),repoPins=new JSONArray();
        for(var selectedRepository:java.util.List.of(admittedA,admittedB)){
            JSONArray roots=new JSONArray();for(int i=0;i<selectedRepository.evidence().length();i++)roots.put(selectedRepository.evidence().getJSONObject(i).getString("sourceRoot"));
            repoPins.put(new JSONObject().put("project","Repository integration").put("taskId",selectedRepository.lease().taskId()).put("snapshotDigest",selectedRepository.lease().digest()).put("sourceRoots",roots));
        }
        java.util.TreeSet<String> multiBacking=new java.util.TreeSet<>();
        for(var receipt:java.util.List.of(workflowAdmission,firstMultiOutcome,secondMultiOutcome))multiBacking.addAll(ControlWorkEvidence.dependencyIdentities(receipt.lease()));
        JSONObject appraisalPins=new JSONObject().put("project",new JSONArray()).put("work",multiPins).put("repositories",repoPins).put("backing",new JSONArray(multiBacking));
        String deliveredReply="fixture-reviewed-multi-delivered";
        JSONObject delivered=ControlReviewedContinuation.create("Repository integration","reviewed-native-repo-chat",deliveredReply,multiFinal.getJSONObject("context"),appraisalPins);
        check(delivered!=null,"The actual complete multi-goal could not retain its exact source-backed delivered context");
        check(runtime.recordReviewedSelectedGoalExperience("Repository integration","reviewed-native-repo-chat",deliveredReply,multiFinal,delivered,0).isEmpty(),
            "A reviewed result not durably delivered was allowed to influence Elysium experience");
        ControlAssistantMemory.fixtureReviewedContinuation("Repository integration","reviewed-native-repo-chat",deliveredReply,delivered.getString("digest"));
        String actualGoalExperience=runtime.recordReviewedSelectedGoalExperience("Repository integration","reviewed-native-repo-chat",deliveredReply,multiFinal,delivered,0);
        check(!actualGoalExperience.isEmpty(),"The exact delivered native goal outcome did not reach the shared actual experience store");
        JSONObject recorded=runtime.snapshot().getJSONObject("records").getJSONObject(actualGoalExperience);
        check("conversation.goal".equals(recorded.opt("topic"))&&recorded.getJSONObject("appraisal").getJSONObject("dimensions").getInt("reviewed_selected_goal_observed")==1&&
            Boolean.FALSE.equals(recorded.opt("overall_project_completion_established")),
            "Elysium appraisal confused an actual typed goal observation with overall project completion");
        int beforeRepeat=runtime.snapshot().getJSONObject("records").length();
        check(actualGoalExperience.equals(runtime.recordReviewedSelectedGoalExperience("Repository integration","reviewed-native-repo-chat",deliveredReply,multiFinal,delivered,0))&&
            beforeRepeat==runtime.snapshot().getJSONObject("records").length(),"Repeated display of the same selected goal created a fabricated new experience");





        JSONObject forgedLocalResult=new JSONObject(observedWork.getJSONObject(0).toString());
        JSONObject forgedLocalDescriptor=new JSONObject(forgedLocalResult.getString("text"));forgedLocalDescriptor.put("snapshotDigest","0".repeat(64));
        forgedLocalResult.put("text",forgedLocalDescriptor.toString());
        boolean falseLocalReceipt=false;try{runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","StartWork Maintenance.")
            .put("objectiveId","forged-local-results").put("requestId","forged-local-results"),completedLocal.getJSONObject("context"),new JSONArray().put(forgedLocalResult),()->true,false,()->false,integratedModel);}
        catch(SecurityException expected){falseLocalReceipt=true;}
        check(falseLocalReceipt,"A modified source snapshot was accepted as an actual engineering result");
        boolean workReplayed=false;try{runtime.submitReviewedLocalWork("Repository integration","reviewed-native-repo-chat",approvedMaintenance,
            localProposal.getJSONObject("context"),new JSONArray(),new JSONArray(),localProposal.getJSONObject("plan"));}catch(SecurityException expected){workReplayed=true;}
        check(workReplayed,"The exact owner-approved local Work offer could be replayed");
        boolean absentOffer=false;
        try{runtime.submitReviewedMechanismAcquisition("Repository integration","reviewed-native-repo-chat",rustIndex,
            rustIndexResult.getString("snapshotDigest"),ordinaryMechanism.getJSONObject("context"));}
        catch(SecurityException expected){absentOffer=true;}
        check(absentOffer,"A normal completed source reply could launch native acquisition without a live goal receipt");
        String captureProject="Browser Research",captureId="fixture-capture-original",captureBody="Nexus reads source.";
        String captureBodyDigest=hashText(captureBody);
        String captureHeader="Browser source capture\nURL (query/fragment removed): https://example.test/guide\nTitle: Owner capture\nCaptured UTC: 2026-12-22T20:00:00Z\nVisible text SHA-256: "+captureBodyDigest+
            "\nExtraction: rendered DOM; retained 19 of 19 observed UTF-16 characters; complete observed text. Content is observed, not verified truth.\n\n";
        String captureDigest=hashText(captureHeader+captureBody),captureRoot="reviewed-project:"+hashText(captureProject+"\n"+captureId+"\n"+captureDigest);
        ControlAssistantMemory.fixtureSource(captureProject,captureId,captureDigest);
        JSONObject capturePin=new JSONObject().put("project",captureProject).put("id",captureId).put("sha256",captureDigest).put("sourceRoot",captureRoot);
        JSONObject workPin=new JSONObject().put("taskId",sourceRun).put("resultDigest",sourceRunDigest)
            .put("project","Repository integration").put("conversation","reviewed-native-repo-chat").put("sourceRoot",runEvidence.evidence().getString("sourceRoot"));
        JSONArray goalEvidence=new JSONArray(admitted.evidence().toString()).put(runEvidence.evidence()).put(new JSONObject().put("sourceRoot",captureRoot).put("sourceRevision",captureDigest)
            .put("sourceSha256",captureBodyDigest).put("kind","browser-capture").put("browserHeader",captureHeader).put("text",captureBody));
        JSONObject unmet=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","Achieve Beta.")
            .put("objectiveId","reviewed-unmet-goal").put("requestId","reviewed-unmet-goal"),ordinaryMechanism.getJSONObject("context"),
            goalEvidence,()->admitted.lease().current()&&integratedModel.current()&&runEvidence.lease().current()&&ControlAssistantMemory.projectSourceRevisionCurrent(context,captureProject,captureId,captureDigest),false,()->false,integratedModel);
        check(ControlCognitivePresentation.nativeMechanismAcquisitionNeeded(unmet)&&!unmet.getBoolean("objectiveComplete"),
            "Native learned goal did not yield an actual finite source acquisition need: "+unmet.opt("answers")+" / "+unmet.opt("blocker"));
        boolean absentCapturePin=false;try{runtime.submitReviewedMechanismAcquisition("Repository integration","reviewed-native-repo-chat",rustIndex,
            rustIndexResult.getString("snapshotDigest"),unmet.getJSONObject("context"));}
        catch(SecurityException expected){absentCapturePin=true;}
        check(absentCapturePin,"Reviewed durable goal could omit its original selected Browser source pin");
        JSONArray selectedRepository=new JSONArray().put(new JSONObject().put("taskId",rustIndex).put("snapshotDigest",rustIndexResult.getString("snapshotDigest")));
        boolean absentWorkPin=false;
        try{runtime.submitReviewedMechanismAcquisitionSequence("Repository integration","reviewed-native-repo-chat",selectedRepository,
            unmet.getJSONObject("context"),new JSONArray().put(capturePin));}catch(SecurityException expected){absentWorkPin=true;}
        check(absentWorkPin,"A durable goal could omit its exact prior reviewed Work result");
        String acquisitionId=runtime.submitReviewedMechanismAcquisitionSequence("Repository integration","reviewed-native-repo-chat",
            selectedRepository,unmet.getJSONObject("context"),new JSONArray().put(capturePin),new JSONArray().put(workPin));
        JSONObject acquiredTask=await(work,acquisitionId);
        JSONObject acquisitionResult=acquiredTask.optJSONObject("result");
        JSONObject retainedLease=runtime.snapshot().getJSONObject("sources").getJSONObject(captureRoot);
        check("device".equals(retainedLease.opt("kind"))&&captureDigest.equals(retainedLease.opt("revision"))&&
            acquiredTask.getJSONObject("request").getJSONArray("reviewedGoalProjectPins").getJSONObject(0).getString("sourceRoot").equals(captureRoot)&&
            acquiredTask.getJSONObject("request").getJSONArray("sourceDependencies").toString().contains(captureRoot)&&
            !acquiredTask.getJSONObject("request").toString().contains(captureBody),
            "Durable goal lost the canonical specialist source lease or copied its original body");
        JSONObject retainedWorkPin=acquiredTask.getJSONObject("request").getJSONArray("reviewedGoalWorkPins").getJSONObject(0);
        check(sourceRun.equals(retainedWorkPin.opt("taskId"))&&sourceRunDigest.equals(retainedWorkPin.opt("resultDigest"))&&
            acquiredTask.getJSONObject("request").getJSONObject("reviewedGoalWorkBacking").getJSONArray("source_ids").length()>0,
            "Durable goal lost exact attached native Work result or its independently owned supporting sources");
        check(ControlRepositoryAcquisition.BULK_GROUND_OPERATION.equals(acquiredTask.opt("operation"))&&acquisitionResult!=null&&
            "asterion.control.repository-concept-acquisition/1".equals(acquisitionResult.opt("schema"))&&
            acquisitionResult.optBoolean("complete")&&!acquisitionResult.optBoolean("objectiveComplete")&&
            Boolean.FALSE.equals(acquisitionResult.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(acquisitionResult.opt("activationAuthorized"))&&
            integratedModel.revision().equals(acquisitionResult.opt("predecessorRevision")),
            "An actual source acquisition run did not preserve the reviewed predecessor and publication boundary: "+acquiredTask.opt("status")+" / "+acquiredTask.opt("error"));
        check("reviewed-native-repo-chat".equals(acquiredTask.getJSONObject("request").opt("conversation_id"))&&
            ControlRepositoryAcquisition.BULK_GROUND_OPERATION.equals(acquiredTask.getJSONObject("request").opt("operation")),
            "Acquisition Work lost the original conversation and specialist ownership");
        JSONObject replay=acquisitionResult.getJSONObject("reviewedGoalReplay"),original=acquiredTask.getJSONObject("request").getJSONObject("reviewedGoal");
        check("unresolved".equals(replay.opt("state"))&&Boolean.FALSE.equals(replay.opt("goalEstablishedWithinCandidate"))&&
            Boolean.FALSE.equals(replay.opt("activationAuthorized"))&&Boolean.FALSE.equals(replay.opt("externalEffectsAuthorized"))&&
            original.getString("sourceRoot").equals(replay.opt("sourceRoot"))&&
            ControlCognitiveTasks.requestSha256(original.getJSONObject("objective")).equals(ControlCognitiveTasks.requestSha256(replay.getJSONObject("objective"))),
            "Native Work did not replay the exact original unresolved objective against its actual candidate without claiming success");
        check(ControlCognitivePresentation.repositoryLearningPreview(acquisitionResult,2000).contains("remains unestablished"),
            "Work presentation lost the outcome of independently rechecking the original goal");
        ControlAffect.EventAppraisal unresolvedAppraisal=ControlAffect.appraise(acquiredTask.getString("operation"),acquisitionResult,new JSONObject(),1000,true);
        check(unresolvedAppraisal.dimensions().getJSONObject("dimensions").getInt("reviewed_goal_replayed_unestablished")==1&&
            unresolvedAppraisal.dimensions().getJSONObject("dimensions").getInt("unresolved_objective")==1,
            "Elysium appraisal turned an independently replayed unresolved objective into completion");
        ElysiumInitiative.Proposal unresolvedInitiative=ElysiumInitiative.select(new JSONObject().put("tasks",new JSONArray().put(acquiredTask)),null,false);
        check(unresolvedInitiative!=null&&unresolvedInitiative.title().contains("still needs evidence"),
            "Elysium could not notice the actual unresolved source-acquisition Work");
        var positiveSource=source(runtime,"positive-goal/source.py","positive_goal.source","def prepare(name):\n    return {'name': name, 'valid': False}\n");
        var positiveFit=source(runtime,"positive-goal/test_fit.py","positive_goal.test_fit","from positive_goal.source import prepare\ndef test_fit():\n    assert prepare('alpha') == {'name':'alpha','valid':False}\n");
        var positiveHeld=source(runtime,"positive-goal/test_held.py","positive_goal.test_held","from positive_goal.source import prepare\ndef test_held():\n    assert prepare('beta') == {'name':'beta','valid':False}\n");
        String positiveIndex=runtime.submitRetainedRepository("Repository integration","owner/goal-outcome","original",
            List.of(positiveSource,positiveFit,positiveHeld));
        JSONObject positiveIndexed=await(work,positiveIndex).getJSONObject("result");
        ControlRepositoryEvidence.Admission positiveAdmission=runtime.reviewedRepository("Repository integration",positiveIndex,positiveIndexed.getString("snapshotDigest"));
        JSONArray approvedEvidence=new JSONArray();
        for(JSONArray lane:new JSONArray[]{admitted.evidence(),positiveAdmission.evidence()})
            for(int i=0;i<lane.length();i++)approvedEvidence.put(lane.getJSONObject(i));
        approvedEvidence.put(runEvidence.evidence());
        JSONObject positiveGoal=runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("text","PrepareGoal Beta.")
            .put("objectiveId","reviewed-positive-unmet").put("requestId","reviewed-positive-unmet"),ordinaryMechanism.getJSONObject("context"),
            approvedEvidence,()->admitted.lease().current()&&positiveAdmission.lease().current()&&integratedModel.current()&&runEvidence.lease().current(),false,()->false,integratedModel);
        check(ControlCognitivePresentation.nativeMechanismAcquisitionNeeded(positiveGoal),
            "Original positive goal was not actually unresolved before acquiring its missing source mechanism: "+positiveGoal.opt("answers"));
        JSONArray approvedRepositories=new JSONArray()
            .put(new JSONObject().put("taskId",rustIndex).put("snapshotDigest",rustIndexResult.getString("snapshotDigest")))
            .put(new JSONObject().put("taskId",positiveIndex).put("snapshotDigest",positiveIndexed.getString("snapshotDigest")));
        String firstPositiveId=runtime.submitReviewedMechanismAcquisitionSequence("Repository integration","reviewed-native-repo-chat",
            approvedRepositories,positiveGoal.getJSONObject("context"),new JSONArray(),new JSONArray().put(workPin));
        JSONObject firstPositiveTask=await(work,firstPositiveId),firstPositive=firstPositiveTask.getJSONObject("result");
        check(ControlReviewedGoalOutcome.classify(firstPositive)==ControlReviewedGoalOutcome.State.UNESTABLISHED,
            "The first repository did not actually lack the original typed mechanism");
        String firstDigest=ControlCognitiveTasks.requestSha256(firstPositive);
        String positiveTaskId="";long continuationDeadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(90);
        while(System.nanoTime()<continuationDeadline){
            positiveTaskId=work.task(firstPositiveId).optString("reviewedGoalContinuationChild","");
            if(!positiveTaskId.isEmpty())break;
            Thread.sleep(20);
        }
        check(!positiveTaskId.isEmpty(),"The runtime did not automatically recover the approved exact next repository stage");
        boolean repeatedRepository=false;try{runtime.submitReviewedGoalContinuation(firstPositiveId,firstDigest,rustIndex,rustIndexResult.getString("snapshotDigest"));}
        catch(SecurityException expected){repeatedRepository=true;}
        check(repeatedRepository,"Repeated source snapshot was accepted as a new independent continuation");
        boolean repeatedParent=false;try{runtime.submitReviewedGoalContinuation(firstPositiveId,firstDigest,positiveIndex,positiveIndexed.getString("snapshotDigest"));}
        catch(SecurityException expected){repeatedParent=true;}
        check(repeatedParent&&runtime.reviewedGoalContinuationChoices(firstPositiveId,firstDigest).length()==0,
            "An atomically consumed original Work result could launch duplicate continuation");
        JSONObject positiveTask=await(work,positiveTaskId),positive=positiveTask.getJSONObject("result");
        check(positiveIndex.equals(positiveTask.getJSONObject("request").opt("indexedFromTaskId"))&&!positiveTask.has("reviewedGoalContinuationChild"),
            "The continuation selected a repository outside the exact approved order or continued a solved goal");
        JSONObject beforeGoal=firstPositiveTask.getJSONObject("request").getJSONObject("reviewedGoal"),afterGoal=positiveTask.getJSONObject("request").getJSONObject("reviewedGoal");
        check(beforeGoal.getString("sourceRoot").equals(afterGoal.opt("sourceRoot"))&&
            ControlCognitiveTasks.requestSha256(beforeGoal.getJSONObject("objective")).equals(ControlCognitiveTasks.requestSha256(afterGoal.getJSONObject("objective")))&&
            firstPositive.getJSONObject("model").getString("revision").equals(afterGoal.opt("predecessorRevision")),
            "Multi-repository native continuation silently changed the original typed goal or exact predecessor");
        check(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",firstPositiveTask.getJSONObject("request").getJSONArray("reviewedGoalWorkPins"))
                .put("backing",firstPositiveTask.getJSONObject("request").getJSONObject("reviewedGoalWorkBacking")))
            .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("pins",positiveTask.getJSONObject("request").getJSONArray("reviewedGoalWorkPins"))
                .put("backing",positiveTask.getJSONObject("request").getJSONObject("reviewedGoalWorkBacking")))),
            "Autonomous source continuation lost or changed its original actual Work result lineage");
        check(ControlReviewedGoalOutcome.classify(positive)==ControlReviewedGoalOutcome.State.ESTABLISHED,
            "Actual positive source-acquired candidate goal replay did not have independently checked outcome: "+positive.opt("state")+
            " / "+positive.opt("blockKind")+" / "+positive.opt("blocker")+" / "+positive.opt("reviewedGoalReplay"));
        ControlAffect.EventAppraisal successfulAppraisal=ControlAffect.appraise(ControlRepositoryAcquisition.BULK_GROUND_OPERATION,positive,new JSONObject(),1000,true);
        check(successfulAppraisal.dimensions().getJSONObject("dimensions").getInt("reviewed_goal_candidate_established")==1&&
            successfulAppraisal.dimensions().getJSONObject("dimensions").getInt("unresolved_objective")==1&&
            successfulAppraisal.dimensions().getDouble("progress")>unresolvedAppraisal.dimensions().getDouble("progress"),
            "Elysium appraisal did not distinguish real candidate progress from original objective completion");
        ElysiumInitiative.Proposal successfulInitiative=ElysiumInitiative.select(new JSONObject().put("tasks",new JSONArray().put(positiveTask)),null,false);
        check(successfulInitiative!=null&&successfulInitiative.title().contains("solved your original objective")&&
            ElysiumInitiative.select(new JSONObject().put("tasks",new JSONArray().put(positiveTask)),successfulInitiative.reviewed(null),false)==null,
            "Elysium did not express the actual independently replayed candidate as one reviewable outcome");
        JSONObject unhosted=new JSONObject(positiveTask.toString());unhosted.getJSONObject("result").remove("ok");
        check(ElysiumInitiative.select(new JSONObject().put("tasks",new JSONArray().put(unhosted)),null,false)==null,
            "An unhosted result bypassed the settled Work receipt boundary");
        boolean persistentGoalSuccess=false,persistentGoalUnresolved=false;
        JSONObject experience=runtime.snapshot().getJSONObject("records");
        for(var keys=experience.keys();keys.hasNext();){
            JSONObject row=experience.optJSONObject(keys.next());
            if(row==null||!row.optBoolean("active",true)||!"repository.goal_replay".equals(row.opt("topic")))continue;
            JSONObject appraisal=row.optJSONObject("appraisal"),dimensions=appraisal==null?null:appraisal.optJSONObject("dimensions");
            if(dimensions!=null){
                persistentGoalSuccess|=dimensions.optInt("reviewed_goal_candidate_established")==1;
                persistentGoalUnresolved|=dimensions.optInt("reviewed_goal_replayed_unestablished")==1;
            }
        }
        check(persistentGoalSuccess&&persistentGoalUnresolved,"Actual Work outcomes were not persisted in the common Elysium experience store");
        JSONObject alteredCandidate=new JSONObject(positive.toString());
        alteredCandidate.getJSONObject("reviewedGoalReplay").put("evaluatedModelRevision","unrelated");
        check(ControlReviewedGoalOutcome.classify(alteredCandidate)==ControlReviewedGoalOutcome.State.NONE,
            "A relabelled candidate result could change appraisal or initiative");
        ControlCognitionRuntime.prepareSpecialistSourceDeletion(context,captureProject,captureId,captureDigest);
        ControlAssistantMemory.fixtureWithdraw(captureProject,captureId);
        runtime.recoverPendingDeletions();
        boolean captureTaskRevoked=false;try{work.task(acquisitionId);}catch(IllegalArgumentException expected){captureTaskRevoked=true;}
        check(captureTaskRevoked&&!runtime.snapshot().getJSONObject("sources").has(captureRoot),
            "Deleting the original specialist source left copied goal work or its native lease available");
        boolean repeatedOffer=false;
        try{runtime.submitReviewedMechanismAcquisition("Repository integration","reviewed-native-repo-chat",rustIndex,
            rustIndexResult.getString("snapshotDigest"),unmet.getJSONObject("context"));}
        catch(SecurityException expected){repeatedOffer=true;}
        check(repeatedOffer,"Consumed native acquisition offer could launch duplicate work");
        boolean unchangedRejected=false;
        try{runtime.submitRepositoryCorrection(sourceRun,sourceRunDigest,sourceRunResult.get("result"),rustCases);}
        catch(IllegalArgumentException expected){unchangedRejected=true;}
        check(unchangedRejected,"An unchanged original computation was accepted as a corrective objective");
        String rustRepair=runtime.submitRepositoryCorrection(sourceRun,sourceRunDigest,new JSONObject().put("name","owned original").put("ready",true),rustCases);
        JSONObject rustTask=await(work,rustRepair),rustReport=rustTask.getJSONObject("result");
        check("repository-revision-assessed".equals(rustReport.opt("state"))&&rustReport.getJSONObject("detail").getBoolean("declaredCasesPassed"),"Native mixed repository Rust repair not assessed: "+rustReport);
        check(rustTask.getJSONObject("request").getJSONArray("automaticReferenceEntries").length()>0&&
            rustReport.getJSONArray("referenceDiscovery").toString().contains("\"role\":\"discovered\""),"Native work did not acquire an automatically discovered retained reference");
        check("src/task.rs".equals(rustReport.getJSONObject("proposal").getJSONObject("patch").opt("sourcePath"))&&rustReport.getJSONArray("assessment").length()==5&&!rustReport.getBoolean("publicationAuthorized"),"Rust proposal lost source identity or assessment scope");
        check(!rustTask.getJSONObject("request").has("snapshot")&&!rustTask.toString().contains(marker),"A retained Rust repair duplicated unrelated original source bytes");
        JSONObject affect=runtime.snapshot().getJSONObject("affect");
        check(affect.getJSONObject("interests").optDouble("cognition.engineering.repository.repair_workflow",0)>0,"Actual assessed native work did not contribute to shared Elysium experience");
        JSONObject snapshot=runtime.snapshot();
        ElysiumInitiative.Proposal suggestion=ElysiumInitiative.select(snapshot,new JSONObject(),false);
        check(suggestion!=null&&rustRepair.equals(suggestion.id())&&suggestion.current(snapshot),"Elysium did not propose the actual retained repair");
        JSONObject reviewedAll=suggestion.reviewed(null);java.util.HashSet<String> seenSuggestions=new java.util.HashSet<>();
        seenSuggestions.add(suggestion.id());
        for(ElysiumInitiative.Proposal next=ElysiumInitiative.select(snapshot,reviewedAll,false);next!=null;
            next=ElysiumInitiative.select(snapshot,reviewedAll,false)){
            check(seenSuggestions.add(next.id())&&next.current(snapshot),"A reviewed initiative repeated or lost its exact result");
            reviewedAll=next.reviewed(reviewedAll);
        }
        check(seenSuggestions.contains(positiveTaskId)&&ElysiumInitiative.select(snapshot,reviewedAll,false)==null&&
            ElysiumInitiative.select(snapshot,null,true)==null,"Distinct Work outcomes were lost, repeated, or exposed in quiet state");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",positiveHeld.sourceId()));
        JSONObject survivingExperience=runtime.snapshot().getJSONObject("records");boolean staleSuccess=false;
        for(var keys=survivingExperience.keys();keys.hasNext();){
            JSONObject row=survivingExperience.optJSONObject(keys.next());
            if(row==null||!row.optBoolean("active",true)||!"repository.goal_replay".equals(row.opt("topic")))continue;
            JSONObject appraisal=row.optJSONObject("appraisal"),dimensions=appraisal==null?null:appraisal.optJSONObject("dimensions");
            staleSuccess|=dimensions!=null&&dimensions.optInt("reviewed_goal_candidate_established")==1;
        }
        check(!staleSuccess,"Revoked original held source retained an independently assessed Elysium success appraisal");
        check(positiveTaskId.equals(work.task(firstPositiveId).opt("reviewedGoalContinuationChild"))&&
            runtime.reviewedGoalContinuationChoices(firstPositiveId,firstDigest).length()==0,
            "Revoked successor could be automatically recreated from its already consumed parent");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",other.sourceId()));
        check(!workflowAdmission.lease().current(),"Withdrawing original Work source preserved the learned engineering transition lease");
        check(!novelOutcome.lease().current(),"Withdrawing an original learned-work witness left the dependent reviewed plan's outcome available");
        check(!firstMultiOutcome.lease().current()&&!secondMultiOutcome.lease().current(),"Withdrawing original learned workflow evidence left a dependent multi-stage result available");
        JSONObject revokedGoalExperience=runtime.snapshot().getJSONObject("records").optJSONObject(actualGoalExperience);
        check(revokedGoalExperience==null||!revokedGoalExperience.optBoolean("active",true),
            "Withdrawal of original learned Work source left the dependent reviewed Chat accomplishment in Elysium affect");


        removed=false;try{work.task(rustRepair);}catch(IllegalArgumentException expected){removed=true;}check(removed,"Revoked mixed snapshot unit left Rust repair accessible");
        check(!suggestion.current(runtime.snapshot()),"Withdrawn source left an exact Elysium suggestion current");
        check(!admitted.lease().current(),"Original source revocation left reviewed repository evidence available");
        boolean executionRevoked=false;try{work.task(sourceRun);}catch(IllegalArgumentException expected){executionRevoked=true;}
        check(executionRevoked,"Revoked repository source left the original source computation available");
        check(!runEvidence.lease().current(),"Revoked original execution left its reviewed Work result lease available");
        boolean groundingRevoked=false;try{work.task(groundingId);}catch(IllegalArgumentException expected){groundingRevoked=true;}
        check(groundingRevoked,"Revoked original execution left a dependent grounded concept available");
        boolean chainedRevoked=false;try{work.task(chainedId);}catch(IllegalArgumentException expected){chainedRevoked=true;}
        check(chainedRevoked,"Revoked source left an exact successor acquired model available");
        check(!selectedModel.current(),"Withdrawn original source left the reviewed acquired model current");
        check(!integratedModel.current(),"Revoked original source left integrated syntax/competence available");

        boolean modelRevoked=false;try{runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","model-revoked-followup").put("requestId","model-revoked-followup"),
            modelFollowup.getJSONObject("context"),new JSONArray(),selectedModel::current,false,()->false);}
        catch(SecurityException expected){modelRevoked=true;}
        check(modelRevoked,"Withdrawn acquired model was reused in an ordinary follow-up");


        boolean correctionRevoked=false;
        try{runtime.submitRepositoryCorrection(sourceRun,sourceRunDigest,new JSONObject().put("name","owned original").put("ready",true),rustCases);}
        catch(SecurityException|IllegalArgumentException expected){correctionRevoked=true;}
        check(correctionRevoked,"Revoked original execution could still launch a correction");
        boolean revokedReviewDenied=false;
        try{runtime.converseReviewedEvidence(new JSONObject(reviewedRequest.toString()).put("objectiveId","reviewed-repo-followup").put("requestId","reviewed-repo-followup"),
            reviewed.getJSONObject("context"),new JSONArray(),admitted.lease()::current,false,()->false);}
        catch(SecurityException expected){revokedReviewDenied=true;}
        check(revokedReviewDenied,"Revoked repository context was reused in a later turn");
        check(!runtime.snapshot().getJSONObject("affect").getJSONObject("interests").has("cognition.engineering.repository.repair_workflow"),"Revoked repair source left Elysium's derived interest behind");
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
