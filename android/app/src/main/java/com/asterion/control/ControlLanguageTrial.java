package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.UUID;
import org.json.JSONArray;
import org.json.JSONObject;

/** Explicit isolated objective on an exact retained native model candidate.
 * The candidate model remains owned by its acquisition task. Trials neither
 * install it as Chat's default nor promote their results into canonical
 * conversation memory or execute external actions. */
final class ControlLanguageTrial {
    private ControlLanguageTrial(){}
    static boolean retained(JSONObject request){return "cognition.interact".equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedLanguageTrial"));}
    static JSONObject candidate(ControlCognitiveTasks tasks,String taskId,String revision)throws Exception{
        JSONObject task=tasks.task(taskId),result=task.optJSONObject("result");
        String status=task.optString("status"),operation=task.optString("operation");
        if(!operation.startsWith("cognition.language.")||!("completed".equals(status)||"blocked".equals(status))||
            task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty()||
            result==null||"suspended".equals(result.opt("state"))||"cancelled".equals(result.opt("state")))
            throw new SecurityException("Retained native model candidate unavailable");
        JSONObject model=result.optJSONObject("model");
        if(model==null||!"asterion.control.language/1".equals(model.opt("schema"))||
            !revision.matches("[0-9a-f]{64}")||!revision.equals(model.opt("revision")))
            throw new SecurityException("Retained language model revision changed");
        return task;
    }
    static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String revision,String objective,String language)throws Exception{
        if(taskId==null||taskId.isBlank()||revision==null||objective==null||objective.isBlank()||language==null||!language.matches("auto|[a-z]{2,3}"))
            throw new IllegalArgumentException("Select an exact retained model and enter a new objective");
        JSONObject task=candidate(tasks,taskId,revision),model=task.getJSONObject("result").getJSONObject("model");
        JSONObject parent=task.getJSONObject("request");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,parent);
        String project=parent.optString("project","General"),digest=ControlCognitiveTasks.requestSha256(model);
        JSONObject provenance=ControlNativeCognition.evidenceDependencies(store.evidenceMetadata(),parent,model);
        String id="language-trial:"+UUID.randomUUID();
        return new JSONObject().put("operation","cognition.interact").put("retainedLanguageTrial",true).put("ownerLanguageTrialPermission",true)
            .put("candidateTaskId",taskId).put("candidateRevision",revision).put("candidateDigest",digest)
            .put("candidateBytes",model.toString().getBytes(StandardCharsets.UTF_8).length)
            .put("project",project).put("objectiveId",id).put("sourceId",id).put("text",objective).put("language",language)
            .put("sourceDependencies",provenance.getJSONArray("source_ids"))
            .put("record_ids",provenance.getJSONArray("record_ids"));
    }
    static JSONObject hydrate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        return current(tasks,store,request);
    }
    static void validateCurrent(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        current(tasks,store,request);
    }
    private static JSONObject current(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerLanguageTrialPermission")))
            throw new SecurityException("Owner-admitted native model trial required");
        JSONObject task=candidate(tasks,request.getString("candidateTaskId"),request.getString("candidateRevision"));
        JSONObject model=task.getJSONObject("result").getJSONObject("model");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,task.getJSONObject("request"));
        if(!request.getString("project").equals(task.getJSONObject("request").optString("project","General"))||
            !request.getString("candidateDigest").equals(ControlCognitiveTasks.requestSha256(model))||
            request.getLong("candidateBytes")!=model.toString().getBytes(StandardCharsets.UTF_8).length)
            throw new SecurityException("Pinned language candidate changed");
        JSONObject metadata=store.evidenceMetadata();
        for(String field:new String[]{"sourceDependencies","record_ids"}){
            JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("sourceDependencies")?"sources":"records");
            for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Original model evidence revoked");
        }
        return model;
    }
    static boolean supportedModelResult(JSONObject result){
        if(result==null)return false;
        if("grounded-within-observations".equals(result.opt("state")))return Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"));
        if("asterion.control.repository-concept-acquisition/1".equals(result.opt("schema"))&&"grounded-within-repository-contracts".equals(result.opt("state")))
            return result.optInt("acquiredConcepts")>0&&Boolean.TRUE.equals(result.opt("sourceRolesAssignedBeforeCandidateExecution"))&&
                Boolean.TRUE.equals(result.opt("candidateDerivedFromOriginalSource"))&&Boolean.FALSE.equals(result.opt("activationAuthorized"))&&
                Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(result.opt("generalLanguageQualified"));
        return "asterion.control.language-integration/1".equals(result.opt("schema"))&&"integrated-within-observations".equals(result.opt("state"))&&
            Boolean.TRUE.equals(result.opt("independentRetentionPassed"))&&Boolean.TRUE.equals(result.opt("independentSelectionPassed"))&&
            (!result.has("independentTransferPassed")||Boolean.TRUE.equals(result.opt("independentTransferPassed")))&&
            Boolean.FALSE.equals(result.opt("activationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"));
    }
    static void validateModelLineage(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
        java.util.HashSet<String> visited=new java.util.HashSet<>();
        while(true){
            if(ControlRepositoryAcquisition.groundingOperation(request)){
                String base=request.optString("baseModelTaskId","");
                if(!base.isEmpty()&&!visited.add(base))throw new SecurityException("cyclic_native_model_dependency");
                JSONObject prior=ControlRepositoryAcquisition.predecessorGroundingStep(tasks,store,request);
                if(prior==null)return;request=prior;
            }else if(Integration.retained(request)){
                String base=request.getString("candidateTaskId");
                if(!visited.add(base))throw new SecurityException("cyclic_native_model_dependency");
                request=Integration.predecessor(tasks,store,request).getJSONObject("request");
            }else return;
        }
    }
    static final class Integration{
        static final String OPERATION="cognition.language.integrate";
        static boolean retained(JSONObject request){return OPERATION.equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedLanguageIntegration"));}
        static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String revision,String resultDigest,JSONArray observations,JSONArray retention,JSONObject policy)throws Exception{
            if(observations==null||observations.length()==0||retention==null||retention.length()==0||policy==null)
                throw new IllegalArgumentException("New original fit and selection observations and independent retention cases are required");
            JSONObject task=candidate(tasks,id,revision),result=task.getJSONObject("result"),parent=task.getJSONObject("request"),model=result.getJSONObject("model");
            if(!supportedModelResult(result)||!resultDigest.equals(ControlCognitiveTasks.requestSha256(result)))
                throw new SecurityException("Exact independently supported predecessor model unavailable");
            validateModelLineage(tasks,store,parent);
            JSONObject metadata=store.evidenceMetadata(),prior=ControlNativeCognition.evidenceDependencies(metadata,parent,model);
            JSONObject incoming=ControlNativeCognition.evidenceDependencies(metadata,observations,retention);
            String project=parent.optString("project","General");
            for(String field:new String[]{"source_ids","record_ids"}){
                JSONArray ids=incoming.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("source_ids")?"sources":"records");
                for(int i=0;i<ids.length();i++){
                    JSONObject row=current.getJSONObject(ids.getString(i));
                    if(!project.equals(row.optString("project"))||!row.optString("conversation_id","").isEmpty()||
                        field.equals("record_ids")&&!("project:"+project).equals(row.optString("scope")))
                        throw new SecurityException("New language evidence is outside the owner-reviewed project");
                }
            }
            java.util.TreeSet<String> sources=new java.util.TreeSet<>(),records=new java.util.TreeSet<>();
            for(JSONObject closure:new JSONObject[]{prior,incoming}){
                JSONArray s=closure.getJSONArray("source_ids"),r=closure.getJSONArray("record_ids");
                for(int i=0;i<s.length();i++)sources.add(s.getString(i));for(int i=0;i<r.length();i++)records.add(r.getString(i));
            }
            JSONArray sourcePins=new JSONArray(),recordPins=new JSONArray();
            for(String source:sources){JSONObject row=metadata.getJSONObject("sources").getJSONObject(source);
                sourcePins.put(new JSONObject().put("id",source).put("revision",row.optString("revision","")).put("sha256",row.optString("sha256","")));}
            for(String record:records){JSONObject row=metadata.getJSONObject("records").getJSONObject(record);
                recordPins.put(new JSONObject().put("id",record).put("digest",ControlCognitiveTasks.requestSha256(row)));}
            long modelBytes=model.toString().getBytes(StandardCharsets.UTF_8).length;
            long sourceBytes=Math.addExact((long)observations.toString().getBytes(StandardCharsets.UTF_8).length,retention.toString().getBytes(StandardCharsets.UTF_8).length);
            long nativeGrant=Math.max(16L<<20,Math.multiplyExact(Math.addExact(modelBytes,sourceBytes),64L));
            return new JSONObject().put("operation",OPERATION).put("retainedLanguageIntegration",true).put("ownerLanguageIntegrationPermission",true)
                .put("grant",new JSONObject().put("memoryBytes",nativeGrant))
                .put("project",project).put("candidateTaskId",id).put("candidateRevision",revision).put("candidateResultDigest",resultDigest)
                .put("candidateDigest",ControlCognitiveTasks.requestSha256(model)).put("candidateBytes",model.toString().getBytes(StandardCharsets.UTF_8).length)
                .put("observations",new JSONArray(observations.toString())).put("retention",new JSONArray(retention.toString())).put("policy",new JSONObject(policy.toString()))
                .put("sourceDependencies",new JSONArray(sources)).put("record_ids",new JSONArray(records))
                .put("integrationSourcePins",sourcePins).put("integrationRecordPins",recordPins);
        }
        /** Owner-entered ordinary wording pairs retain actual project source
         * identities. The native parser derives meaning and tree alignment;
         * this path never fabricates an independent retention label. */
        static JSONObject paraphrases(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String revision,String resultDigest,JSONArray examples)throws Exception{
            if(examples==null||examples.length()<3)throw new IllegalArgumentException("Confirm at least two learning pairs and one separate assessment pair.");
            JSONObject task=candidate(tasks,id,revision),result=task.getJSONObject("result"),parent=task.getJSONObject("request"),model=result.getJSONObject("model");
            if(!supportedModelResult(result)||!resultDigest.equals(ControlCognitiveTasks.requestSha256(result)))throw new SecurityException("Exact retained language model unavailable");
            validateModelLineage(tasks,store,parent);
            String project=parent.optString("project","General");JSONObject metadata=store.evidenceMetadata();
            java.util.Set<String> fitted=new java.util.HashSet<>();
            for(String key:new String[]{"evidence","sourceWorks"}){JSONArray rows=model.optJSONArray(key);for(int i=0;rows!=null&&i<rows.length();i++)fitted.add(rows.getString(i));}
            JSONArray retention=new JSONArray();java.util.Set<String> retained=new java.util.HashSet<>();
            JSONArray prior=parent.optJSONArray("retention");
            for(int i=0;prior!=null&&i<prior.length();i++){
                JSONObject row=prior.getJSONObject(i);String root=row.optString("sourceRoot");
                if(independentProjectSource(metadata,project,root,fitted)&&retained.add(root)&&!row.isNull("meaning"))retention.put(new JSONObject(row.toString()));
            }
            JSONArray original=parent.optJSONArray("observations");
            for(int i=0;original!=null&&i<original.length();i++){
                JSONObject row=original.getJSONObject(i);if(!"selection".equals(row.opt("partition")))continue;
                JSONObject tree=row.optJSONObject("tree");if(tree==null)continue;JSONArray nodes=tree.optJSONArray("nodes");JSONObject rootNode=null;
                for(int j=0;nodes!=null&&j<nodes.length();j++)if(tree.opt("root").equals(nodes.getJSONObject(j).opt("id")))rootNode=nodes.getJSONObject(j);
                if(rootNode==null||rootNode.isNull("meaning"))continue;
                JSONArray roots=row.optJSONArray("sourceRoots");String root="";
                for(int j=0;roots!=null&&j<roots.length();j++){String candidate=roots.getString(j);if(independentProjectSource(metadata,project,candidate,fitted)&&!retained.contains(candidate)){root=candidate;break;}}
                if(!root.isBlank()&&retained.add(root))retention.put(new JSONObject().put("id","retained:"+row.getString("id")).put("sourceRoot",root).put("text",row.getString("text")).put("language",row.getString("language")).put("meaning",rootNode.get("meaning")));
            }
            JSONArray priorPairs=parent.optJSONArray("paraphrasePairs"),receipts=result.optJSONArray("paraphraseDerivationReceipts");
            for(int i=0;priorPairs!=null&&i<priorPairs.length();i++){
                JSONObject pair=priorPairs.getJSONObject(i);if(!"selection".equals(pair.opt("partition"))&&!("evaluation".equals(pair.opt("partition"))&&Boolean.TRUE.equals(result.opt("independentTransferPassed"))))continue;String root=pair.optString("outerSource");
                if(!independentProjectSource(metadata,project,root,fitted)||retained.contains(root))continue;
                for(int j=0;receipts!=null&&j<receipts.length();j++){JSONObject receipt=receipts.getJSONObject(j);if(pair.opt("id").equals(receipt.opt("id"))&&!receipt.isNull("verifiedMeaning")){
                    retained.add(root);retention.put(new JSONObject().put("id","retained:"+pair.getString("id")).put("sourceRoot",root).put("text",pair.getString("outerText")).put("language",pair.getString("language")).put("meaning",receipt.get("verifiedMeaning")));break;
                }}
            }
            if(retention.length()==0)throw new IllegalStateException("This model has no retained independent original assessment cases for safe language extension.");
            int fit=0,held=0;long characters=0,maxText=1;java.util.Set<String> distinct=new java.util.HashSet<>();
            for(int i=0;i<examples.length();i++){
                JSONObject row=examples.getJSONObject(i);String inner=row.getString("innerText"),outer=row.getString("outerText"),language=row.getString("language"),partition=row.getString("partition");
                if(inner.isBlank()||outer.isBlank()||language.isBlank()||!distinct.add(outer)||!Boolean.TRUE.equals(row.opt("confirmedEquivalent")))throw new IllegalArgumentException("Original independently confirmed equivalent wording is required.");
                if("fit".equals(partition))fit++;else if("selection".equals(partition))held++;else if(!"evaluation".equals(partition))throw new IllegalArgumentException("Unknown evidence partition.");
                characters=Math.addExact(characters,Math.addExact(inner.codePointCount(0,inner.length()),outer.codePointCount(0,outer.length())));
                maxText=Math.max(maxText,outer.getBytes(StandardCharsets.UTF_8).length);
            }
            if(fit<2||held<1)throw new IllegalArgumentException("Use separate learning and assessment examples.");
            JSONArray pairs=new JSONArray();
            for(int i=0;i<examples.length();i++){
                JSONObject row=examples.getJSONObject(i);String inner=row.getString("innerText"),outer=row.getString("outerText"),language=row.getString("language");
                String prefix="owner-paraphrase:"+java.util.UUID.randomUUID(),innerId=prefix+":original",outerId=prefix+":new",confirmation=prefix+":confirmation";
                for(String[] input:new String[][]{{innerId,inner},{outerId,outer}})store.apply("source.put",new JSONObject().put("id",input[0]).put("kind","project").put("project",project)
                    .put("title","Owner language example").put("revision",input[0]).put("text",input[1]).put("retention","project").put("language",language),"project:"+project);
                JSONObject decision=new JSONObject().put("innerSource",innerId).put("outerSource",outerId).put("confirmedEquivalent",true);
                store.apply("source.put",new JSONObject().put("id",confirmation).put("kind","owner_decision").put("project",project).put("title","Owner confirmed equivalent wording")
                    .put("revision",confirmation).put("text",decision.toString()).put("retention","project").put("sourceRoots",new JSONArray().put(innerId).put(outerId)),"project:"+project);
                pairs.put(new JSONObject().put("id",prefix).put("sourceWork",prefix+":work").put("innerSource",innerId).put("outerSource",outerId).put("confirmationSource",confirmation)
                    .put("sourceRoots",new JSONArray().put(innerId).put(outerId).put(confirmation)).put("innerText",inner).put("outerText",outer).put("language",language)
                    .put("partition",row.getString("partition")).put("confirmedEquivalent",true));
            }
            JSONObject limits=new JSONObject(model.getJSONObject("grammar").getJSONObject("limits").toString());
            limits.put("maximumNodes",Math.max(limits.optLong("maximumNodes",1),characters)).put("maximumTextBytes",Math.max(limits.optLong("maximumTextBytes",1),maxText));
            JSONObject policy=new JSONObject().put("maximumObservations",pairs.length()).put("minimumFitWorks",2).put("minimumSelectionWorks",1)
                .put("maximumRules",Math.max(1,characters)).put("maximumLexemes",Math.max(1,characters)).put("costScale",1000).put("minimumSelectionExactFraction",1.0).put("grammarLimits",limits);
            JSONObject request=request(tasks,store,id,revision,resultDigest,pairs,retention,policy);
            request.remove("observations");return request.put("paraphrasePairs",pairs);
        }
        private static boolean independentProjectSource(JSONObject metadata,String project,String id,java.util.Set<String> fitted){
            if(id==null||id.isBlank()||fitted.contains(id))return false;
            JSONObject sources=metadata.optJSONObject("sources"),source=sources==null?null:sources.optJSONObject(id);
            return source!=null&&project.equals(source.optString("project"))&&source.optString("conversation_id","").isEmpty();
        }
        static JSONObject predecessor(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
            if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerLanguageIntegrationPermission")))throw new SecurityException("Owner-admitted native integration required");
            JSONObject task=candidate(tasks,request.getString("candidateTaskId"),request.getString("candidateRevision"));
            JSONObject result=task.getJSONObject("result"),model=result.getJSONObject("model"),parent=task.getJSONObject("request");
            if(!supportedModelResult(result)||!request.getString("candidateResultDigest").equals(ControlCognitiveTasks.requestSha256(result))||
                !request.getString("candidateDigest").equals(ControlCognitiveTasks.requestSha256(model))||
                request.getLong("candidateBytes")!=model.toString().getBytes(StandardCharsets.UTF_8).length||
                !request.getString("project").equals(parent.optString("project","General")))throw new SecurityException("Retained language integration predecessor changed");
            JSONObject metadata=store.evidenceMetadata();
            for(String field:new String[]{"sourceDependencies","record_ids"}){
                JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("sourceDependencies")?"sources":"records");
                for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Original model or integration evidence revoked");
            }
            JSONArray sources=request.getJSONArray("integrationSourcePins"),records=request.getJSONArray("integrationRecordPins");
            for(int i=0;i<sources.length();i++){JSONObject pin=sources.getJSONObject(i),row=metadata.getJSONObject("sources").optJSONObject(pin.getString("id"));
                if(row==null||!pin.getString("revision").equals(row.optString("revision",""))||!pin.getString("sha256").equals(row.optString("sha256","")))throw new SecurityException("Original language integration source revision changed");}
            for(int i=0;i<records.length();i++){JSONObject pin=records.getJSONObject(i),row=metadata.getJSONObject("records").optJSONObject(pin.getString("id"));
                if(row==null||!pin.getString("digest").equals(ControlCognitiveTasks.requestSha256(row)))throw new SecurityException("Original language integration record changed");}
            return task;
        }
        static JSONObject hydrate(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
            validateModelLineage(tasks,store,request);return predecessor(tasks,store,request).getJSONObject("result").getJSONObject("model");
        }
    }
    /** An owner-selected candidate may contribute to a real, transient Chat
     * objective. The exact Work lease remains the authority, never the model
     * bytes alone. It does not activate a canonical model or any action. */
    record ReviewedModel(ControlWorkEvidence.Lease lease,JSONObject model,String revision,String modelDigest){
        boolean current(){
            try{return lease.current()&&revision.equals(model.opt("revision"))&&modelDigest.equals(ControlCognitiveTasks.requestSha256(model));}
            catch(Exception unavailable){return false;}
        }
    }
    static ReviewedModel reviewedModel(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String id,String resultDigest,String revision)throws Exception{
        ControlWorkEvidence.Admission admission=ControlWorkEvidence.open(tasks,store,project,conversation,id,resultDigest);
        JSONObject task=candidate(tasks,id,revision),result=task.getJSONObject("result"),model=result.getJSONObject("model");
        if(!supportedModelResult(result)||!resultDigest.equals(ControlCognitiveTasks.requestSha256(result)))
            throw new SecurityException("Reviewed acquired model unavailable");
        ControlRepositoryAcquisition.validateGroundingCurrent(tasks,store,task.getJSONObject("request"));
        ReviewedModel selected=new ReviewedModel(admission.lease(),model,revision,ControlCognitiveTasks.requestSha256(model));
        if(!selected.current())throw new SecurityException("Reviewed acquired model revoked");
        return selected;
    }
    /** Owner-selected transition hypotheses can enter an isolated ordinary
     * language objective. They never gain execution authority or canonical
     * conversation memory, including after a successful hypothetical plan. */
    static final class TransitionTrial{
        private TransitionTrial(){}
        static boolean retained(JSONObject request){return "cognition.interact".equals(request.opt("operation"))&&Boolean.TRUE.equals(request.opt("retainedTransitionTrial"));}
        private static JSONObject candidate(ControlCognitiveTasks tasks,String id,String digest)throws Exception{
            JSONObject task=tasks.task(id),result=task.optJSONObject("result"),operator=result==null?null:result.optJSONObject("operator");
            if(!"cognition.plan.learn".equals(task.opt("operation"))||task.optBoolean("workerActive",false)||task.optBoolean("deletionPending",false)||!task.optString("requestedControl","").isEmpty())
                throw new SecurityException("Retained transition task is not a settled acquisition");
            if(!("completed".equals(task.opt("status"))||"blocked".equals(task.opt("status")))||"objective_completion_invalid".equals(task.opt("blockKind"))||"reconciliation_required".equals(task.opt("reason")))throw new SecurityException("Retained transition hypothesis is not a settled admissible candidate");
            if(result==null||operator==null||result.optBoolean("hostRejectedResult",false)||!"generalized-and-validated-on-supplied-evidence".equals(result.opt("state"))||!Boolean.TRUE.equals(result.opt("allMatchingBindingsChecked")))
                throw new SecurityException("Retained transition did not pass the declared assessment");
            if(!Boolean.FALSE.equals(result.opt("hostAuthorityGranted"))||!Boolean.FALSE.equals(operator.opt("independently_qualified")))
                throw new SecurityException("Retained transition candidate authority boundary changed");
            if(digest==null||!digest.matches("[0-9a-f]{64}")||!digest.equals(ControlCognitiveTasks.requestSha256(operator)))
                throw new SecurityException("Retained transition candidate digest changed");
            return task;
        }
        static JSONObject request(ControlCognitiveTasks tasks,ControlCognitiveStore store,String taskId,String digest,String text,String language,JSONArray premises)throws Exception{
            if(text==null||text.isBlank()||language==null||!language.matches("auto|[a-z]{2,3}")||premises==null)
                throw new IllegalArgumentException("Enter a new objective and explicit hypothetical initial conditions");
            JSONObject task=candidate(tasks,taskId,digest),operator=task.getJSONObject("result").getJSONObject("operator"),parent=task.getJSONObject("request");
            String project=parent.optString("project","General"),id="transition-trial:"+UUID.randomUUID();JSONArray facts=new JSONArray();
            for(int i=0;i<premises.length();i++){
                JSONObject atom=premises.getJSONObject(i);
                if(atom.length()!=3||atom.optString("predicate","").isBlank()||atom.optJSONArray("arguments")==null||!(atom.opt("negative") instanceof Boolean))
                    throw new IllegalArgumentException("Initial conditions require a predicate, arguments and explicit polarity");
                facts.put(new JSONObject().put("id",id+":"+i).put("atom",atom).put("epistemic","assumption").put("sources",new JSONArray().put(id)));
            }
            JSONObject provenance=ControlNativeCognition.evidenceDependencies(store.evidenceMetadata(),parent,operator);
            return new JSONObject().put("operation","cognition.interact").put("retainedTransitionTrial",true).put("ownerTransitionTrialPermission",true)
                .put("candidateTaskId",taskId).put("transitionDigest",digest).put("project",project).put("objectiveId",id).put("sourceId",id)
                .put("text",text).put("language",language).put("facts",facts).put("sourceDependencies",provenance.getJSONArray("source_ids"))
                .put("record_ids",provenance.getJSONArray("record_ids"));
        }
        static JSONObject current(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request)throws Exception{
            if(!retained(request)||!Boolean.TRUE.equals(request.opt("ownerTransitionTrialPermission")))throw new SecurityException("Owner-admitted transition hypothesis trial required");
            JSONObject task=candidate(tasks,request.getString("candidateTaskId"),request.getString("transitionDigest"));
            if(!request.getString("project").equals(task.getJSONObject("request").optString("project","General")))throw new SecurityException("Transition trial project changed");
            JSONObject metadata=store.evidenceMetadata();
            for(String field:new String[]{"sourceDependencies","record_ids"}){
                JSONArray ids=request.getJSONArray(field);JSONObject current=metadata.getJSONObject(field.equals("sourceDependencies")?"sources":"records");
                for(int i=0;i<ids.length();i++)if(!current.has(ids.getString(i)))throw new SecurityException("Original transition evidence revoked");
            }
            return task.getJSONObject("result").getJSONObject("operator");
        }
        static void verifyQuantum(JSONObject quantum,JSONObject current)throws Exception{
            JSONArray operators=quantum.optJSONArray("operators");String digest=ControlCognitiveTasks.requestSha256(current);
            if(operators==null||operators.length()!=1||!digest.equals(ControlCognitiveTasks.requestSha256(operators.getJSONObject(0))))
                throw new SecurityException("Pinned transition changed in native work");
            JSONObject cursor=quantum.optJSONObject("checkpoint");
            if(cursor!=null){JSONArray retained=cursor.getJSONObject("value").getJSONArray("operators");
                if(retained.length()!=1||!digest.equals(ControlCognitiveTasks.requestSha256(retained.getJSONObject(0))))throw new SecurityException("Pinned transition changed in native continuation");}
        }
    }
}
