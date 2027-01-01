package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;

/** Host authority for native call meanings. A plan supplies arguments only.
 * Workspace paths, executable revisions and provider identities come from live
 * host records. Partner effects still use the existing single-use review. */
final class ControlNativeActions {
    private ControlNativeActions(){}
    static JSONObject finish(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,
                             ControlNativeCognition.Kernel invoke,java.util.List<AssistantActionRecord> live)throws Exception{
        if(!"awaiting-action".equals(result.optString("state"))){
            bindFormalResultScope(owner,result);
            return result;
        }
        JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
        if(meaning==null||!"invoke".equals(meaning.opt("act"))||plan==null)return result;
        switch(plan.getString("kind")){
            case "signed-action":return proposal(app,plan,result,invoke);
            case "partner-observation":return observed(app,owner,plan,result,invoke,live);
            case "catalog":return catalog(store,owner,plan,result,invoke);
            case "retained-skill":return skill(store,owner,plan,result,invoke,false);
            case "integration-skill-run":try{return ControlIntegrationServices.runSkill(app,store,owner,result,invoke);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Exact approved integration skill or actual run receipt unavailable.");}
            case "integration-skill-draft":try{return ControlIntegrationServices.createSkillDraft(app,owner,result);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Live Skill Studio or exact workflow draft unavailable.");}
            case "native-computation-skill-registry-draft":try{return ControlIntegrationServices.draftNativeCapsule(app,owner,result,invoke);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Exact portable capsule or Skill Studio draft unavailable.");}
            case "native-computation-skill-registry-run":try{return ControlIntegrationServices.runNativeCapsule(app,owner,result,invoke);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Exact approved portable capsule or native execution unavailable.");}
            case "hybrid-workflow-background":try{
                String task=ControlCognitionRuntime.get(app).submitHybridWorkflow(owner,result);
                return result.put("state","answered").put("phase","done").put("blocked",false).put("objectiveComplete",false).put("blocker",JSONObject.NULL).put("blockKind",JSONObject.NULL)
                    .put("workTaskId",task).put("answers",new JSONObject().put("status","hybrid-workflow-work-queued").put("queuedTaskId",task).put("externalEffectsAuthorized",false))
                    .put("answer","Queued the exact hybrid workflow in Work. Its actual read and native computation progress is retained; no completed result is claimed yet.");
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Exact owner-admitted durable hybrid Work could not be submitted.");}
            case "hybrid-workflow-run":try{return ControlHybridWorkflow.run(app,owner,result,invoke);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Exact hybrid workflow or current authorized read unavailable.");}
            case "integration-read":try{return ControlIntegrationServices.finish(app,store,owner,result,invoke);}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return unresolved(result,"Live integration unavailable, changed, or did not return an authenticated observation.");}
            default:return result;
        }
    }
    /** Reviewed document/image/Work content never authorizes invocation.
     * Only the native interpreter's direct owner utterance can request a
     * live read-only catalog or a signed proposal. No provider is invoked. */
    static JSONObject finishReviewedProposal(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,
                                              ControlNativeCognition.Kernel inspect)throws Exception{
        if(!ControlCognitivePresentation.directReviewedInvocation(owner,result))return result;
        JSONObject plan=result.getJSONObject("plan");
        if("catalog".equals(plan.opt("kind")))return catalog(store,owner,plan,result,inspect);
        if("signed-action".equals(plan.opt("kind"))){
            JSONObject proposed=proposal(app,plan,result,inspect);
            if(Boolean.TRUE.equals(proposed.opt("authorizationPending"))&&Boolean.FALSE.equals(proposed.opt("providerCompleted"))&&
                "reviewable-proposal".equals(proposed.getJSONObject("answers").opt("status")))
                proposed.put("reviewedOwnerActionProposal",true);
            return proposed;
        }
        if("local-work".equals(plan.opt("kind"))){
            ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(plan);
            if(capability==null)return unresolved(result,"No registered local Work capability matches the requested typed arguments.");
            return result.put("reviewedOwnerWorkProposal",true).put("answers",new JSONObject().put("status","reviewable-local-work")
                .put("capability",capability.descriptor()).put("externalEffectsAuthorized",false));
        }
        // Retained computations have their own scoped result provenance.
        // Do not widen the reviewed route to arbitrary capability dispatch.
        return result;
    }
    private static void bindFormalResultScope(JSONObject owner,JSONObject result)throws Exception{
        JSONObject meaning=result.optJSONObject("meaning"),grounding=result.optJSONObject("grounding"),
            context=result.optJSONObject("context"),answers=result.optJSONObject("answers");
        if(!"answered".equals(result.opt("state"))||!result.optBoolean("objectiveComplete")||meaning==null||
            !"formal-computation".equals(meaning.opt("act"))||answers==null||!"formal-computed".equals(answers.opt("status"))||
            grounding==null||context==null)return;
        JSONObject discourse=context.optJSONObject("discourse");
        String source=grounding.optString("utteranceSource","");
        if(discourse==null||source.isEmpty()||!source.equals(discourse.opt("lastValueSource")))return;
        discourse.put("lastValueConversation",owner.getString("conversation_id"))
            .put("lastValueProject",owner.optString("project","General"));
        discourse.remove("pendingSkillInputs");
    }
    private static JSONObject unresolved(JSONObject result,String why)throws Exception{
        return result.put("state","unresolved").put("phase","blocked").put("blocked",true)
            .put("objectiveComplete",false).put("blockKind","invocation")
            .put("blocker",new JSONObject().put("kind","invocation").put("detail",why));
    }
    private static JSONObject delivered(JSONObject result,String status,String text)throws Exception{
        return result.put("state","answered").put("phase","done").put("blocked",false)
            .put("blockKind",JSONObject.NULL).put("objectiveComplete",true)
            .put("answers",new JSONObject().put("status",status)).put("answer",text);
    }
    static JSONObject editSelectedSource(ControlCognitiveStore store,JSONObject owner,ControlNativeCognition.Kernel invoke)throws Exception{
        if(owner.has("resolvedProjectSkill"))throw new SecurityException("host_selected_skill_required");
        JSONObject inspected=invoke.call(owner);
        if(!"requires-skill".equals(inspected.opt("state")))return inspected;
        if(!owner.getString("baseRevision").equals(inspected.opt("baseRevision")))throw new SecurityException("project_revision_changed");
        JSONObject plan=inspected.getJSONObject("plan");
        JSONObject binding=skill(store,owner,plan,new JSONObject(),invoke,true);
        if(binding.optJSONObject("expression")==null){
            JSONObject blocker=binding.optJSONObject("blocker");
            return new JSONObject().put("state","unresolved").put("objectiveComplete",false)
                .put("detail",blocker==null?"Skill source unavailable":blocker.optString("detail"));
        }
        return invoke.call(new JSONObject(owner.toString()).put("resolvedProjectSkill",binding));
    }
    private static JSONObject skill(ControlCognitiveStore store,JSONObject owner,JSONObject plan,
                                    JSONObject result,ControlNativeCognition.Kernel invoke,boolean forSource)throws Exception{
        String name=plan.getString("skill_id"),project=owner.optString("project","General");
        String conversation=owner.getString("conversation_id");
        JSONObject snapshot=store.metadataSnapshot();
        JSONObject rows=snapshot.getJSONObject("records");
        JSONObject descriptor=null;
        JSONObject context=forSource?null:result.getJSONObject("context");
        JSONObject discourse=context==null?null:context.optJSONObject("discourse");
        if(context!=null&&discourse==null)context.put("discourse",discourse=new JSONObject());
        // Resolve authority from the live store on
        // every turn; a saved signature is not permission to execute a skill.
        JSONObject pending=discourse==null?null:discourse.optJSONObject("pendingSkillInputs");
        JSONObject reusable=discourse==null?null:discourse.optJSONObject("lastReusableSkill");
        JSONObject prior=reusable!=null?reusable:discourse==null?null:discourse.optJSONObject("lastInvocation");
        JSONObject grounding=result.optJSONObject("grounding");
        String utterance=grounding==null?"":grounding.optString("utteranceSource","");
        boolean transientTurn=utterance.startsWith("transient:");
        boolean continuing=Boolean.TRUE.equals(plan.opt("completePendingInputs"));
        boolean repeating=Boolean.TRUE.equals(plan.opt("repeatInvocation"));
        if(discourse!=null&&!continuing)discourse.remove("pendingSkillInputs");
        if(continuing&&(pending==null||!name.equals(pending.opt("skill_id"))||
                !project.equals(pending.opt("project"))||!conversation.equals(pending.opt("conversation_id"))))
            return unresolved(result,"The requested skill inputs are no longer pending.");
        if(repeating&&(!activeOperandSkill(rows,prior,project,conversation)||
                (reusable!=null&&!ownedOperandSource(snapshot,reusable,project,conversation,transientTurn)))){
            String detail="The previous skill revision is no longer available for reuse. Name the skill to make a new request.";
            return unresolved(result,detail).put("answer",detail);
        }
        String revisionPrefix=plan.optString("revisionPrefix","");
        if(!revisionPrefix.isEmpty()&&!revisionPrefix.matches("[a-f0-9]{12,64}"))
            return unresolved(result,"Use a revision ID from the available skill list.");
        java.util.ArrayList<SkillChoice> eligible=new java.util.ArrayList<>();
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){
            String id=it.next();JSONObject row=rows.getJSONObject(id);
            JSONObject candidate=ControlNativeCognition.qualifiedRetainedInvocation(row);
            int rank=rank(row,candidate,project,conversation);
            if(candidate==null||!name.equalsIgnoreCase(candidate.optString("skill_id")))continue;
            if(rank==0)continue;
            if(repeating&&!id.equals(prior.opt("recordId")))continue;
            if(continuing&&(!id.equals(pending.opt("recordId"))||
                !candidate.getString("expectedRevision").equals(pending.opt("revision"))||
                !candidate.getString("source_generation").equals(pending.opt("sourceGeneration"))))continue;
            String revision=candidate.getString("expectedRevision");
            if(!plan.isNull("expectedRevision")&&!plan.getString("expectedRevision").equals(revision))continue;
            if(!revisionPrefix.isEmpty()&&!revision.startsWith(revisionPrefix))continue;
            eligible.add(new SkillChoice(id,candidate,rank,revision));
        }
        if(eligible.size()>1){
            // Memory attests qualification, but only the owning native workspace
            // knows which revision is active. Probe each authorized generation at
            // most once; never convert an unavailable answer into a selection.
            java.util.Map<SkillWorkspace,JSONObject> probes=new java.util.HashMap<>();
            java.util.ArrayList<SkillChoice> active=new java.util.ArrayList<>();
            int unknownRank=0,activeRank=0;
            for(SkillChoice choice:eligible){
                SkillWorkspace scope=SkillWorkspace.of(choice.descriptor());
                if(!probes.containsKey(scope))probes.put(scope,inspectSkill(owner,scope,invoke));
                JSONObject observed=probes.get(scope);
                if(observed==null){unknownRank=Math.max(unknownRank,choice.rank());continue;}
                if(confirmedActive(choice,observed)){active.add(choice);activeRank=Math.max(activeRank,choice.rank());}
                else if(choice.revision().equals(observed.opt("current"))&&!observed.optBoolean("requalificationRequired"))
                    unknownRank=Math.max(unknownRank,choice.rank());
            }
            if(unknownRank>0&&(unknownRank>=activeRank||!revisionPrefix.isEmpty())){
                String detail="Control cannot verify every matching revision of "+name+" right now. No skill was run.";
                return unresolved(result,detail).put("answer",detail);
            }
            eligible=active;
        }
        String recordId="";int best=0;boolean ambiguous=false;
        java.util.SortedSet<String> topRevisions=new java.util.TreeSet<>();
        java.util.SortedSet<String> visibleRevisions=new java.util.TreeSet<>();
        for(SkillChoice choice:eligible){
            visibleRevisions.add(choice.revision());
            if(choice.rank()<best)continue;
            if(best==choice.rank()){topRevisions.add(choice.revision());ambiguous=true;continue;}
            best=choice.rank();descriptor=choice.descriptor();recordId=choice.recordId();ambiguous=false;
            topRevisions.clear();topRevisions.add(choice.revision());
        }
        if(descriptor==null){
            if(continuing)discourse.remove("pendingSkillInputs");
            return unresolved(result,"No qualified revision of "+name+" is available in this scope.");
        }
        boolean prefixAmbiguous=!revisionPrefix.isEmpty()&&visibleRevisions.size()>1;
        if(prefixAmbiguous||ambiguous){
            java.util.SortedSet<String> choices=prefixAmbiguous?visibleRevisions:topRevisions;
            String detail=choices.size()==1?
                "More than one active record advertises the same revision of "+name+". No skill was run.":
                "Choose a revision of "+name+": "+String.join(", ",distinctPrefixes(choices,visibleRevisions))+
                ". Use: run skill "+name+" at revision <ID>.";
            return unresolved(result,detail).put("answer",detail)
                .put("answers",new JSONObject().put("status","needs-skill-revision"));
        }
        JSONObject domain=descriptor.getJSONObject("domain");
        if(forSource){
            JSONArray parameters=plan.getJSONArray("parameters");
            if(parameters.length()!=domain.length())return unresolved(result,"The selected signature differs from "+domain);
            JSONObject sample=new JSONObject();
            for(int i=0;i<parameters.length();i++){
                String key=parameters.getString(i);
                if(!domain.has(key))return unresolved(result,"The selected parameters must match "+domain);
                sample.put(key,domain.getJSONArray(key).getLong(0));
            }
            plan.put("inputs",sample).put("positional",new JSONArray());
        }
        JSONObject given=plan.getJSONObject("inputs");
        JSONArray args=plan.getJSONArray("positional");
        JSONObject previous=continuing?pending.getJSONObject("inputs"):repeating?prior.getJSONObject("inputs"):null;
        JSONObject previousEvidence=continuing?pending.optJSONObject("inputEvidence"):repeating?prior.optJSONObject("inputEvidence"):null;
        JSONObject inputs=previous==null?new JSONObject():new JSONObject(previous.toString());
        JSONObject inputEvidence=previousEvidence==null?new JSONObject():new JSONObject(previousEvidence.toString());
        java.util.Set<String> assigned=new java.util.HashSet<>();
        for(java.util.Iterator<String> it=given.keys();it.hasNext();){
            String supplied=it.next(),key=domain.has(supplied)?supplied:null;
            if(key==null)for(java.util.Iterator<String> dt=domain.keys();dt.hasNext();){
                String candidate=dt.next();
                if(!candidate.equalsIgnoreCase(supplied))continue;
                if(key!=null)return unresolved(result,"Use the exact case of "+supplied+" in "+domain);
                key=candidate;
            }
            if(key==null||!assigned.add(key))return unresolved(result,"Check the name and uniqueness of "+supplied+" in "+domain);
            inputs.put(key,given.get(supplied));
            inputEvidence.remove(key);
        }
        JSONObject priorBinding=null;boolean priorChecked=false;
        if(args.length()!=0){
            JSONArray order=positionalOrder(descriptor,domain);
            if(continuing)order=pendingOrder(order,domain,pending);
            if(!forSource&&!continuing&&given.length()==0&&args.length()==1&&resultReference(args.opt(0))){
                priorBinding=bindPriorValue(snapshot,discourse,project,conversation,transientTurn);priorChecked=true;
                Object reference=args.opt(0);
                Object previousResult=projectPriorValue(priorBinding,reference);
                if(previousResult instanceof JSONObject||previousResult instanceof JSONArray){
                    JSONObject bound=structuredInputs(domain,order,previousResult);
                    if(bound==null){
                        String detail="The previous verified result does not match the input names or order for "+name+
                            ". Supply named inputs: "+describeDomain(domain)+".";
                        return unresolved(result,detail).put("answer",detail);
                    }
                    for(java.util.Iterator<String> it=bound.keys();it.hasNext();){
                        String key=it.next();assigned.add(key);inputs.put(key,bound.get(key));
                        String component=previousResult instanceof JSONArray?tupleComponent(order,key):key;
                        inputEvidence.put(key,projectedEvidence(priorBinding,reference,component));
                    }
                }else if(previousResult==null){
                    String detail="The requested field is not available in a verified result from this conversation.";
                    return unresolved(result,detail).put("answer",detail);
                }else if(order!=null&&order.length()>0){
                    String key=order.getString(0);assigned.add(key);inputs.put(key,previousResult);
                    inputEvidence.put(key,projectedEvidence(priorBinding,reference,null));
                }else return unresolved(result,"Supply named inputs for "+name+": "+describeDomain(domain)+".");
            }else{
                if(order==null||args.length()>order.length())return unresolved(result,"Supply named inputs for "+name+": "+describeDomain(domain)+".");
                for(int i=0;i<args.length();i++){
                    String key=order.getString(i);
                    if(!assigned.add(key)){
                        String detail="Input "+key+" was supplied both by position and by name. No skill was run.";
                        return unresolved(result,detail).put("answer",detail);
                    }
                    inputs.put(key,args.get(i));inputEvidence.remove(key);
                }
            }
        }
        if(repeating&&reusable!=null&&previous!=null){
            // A carried literal is also evidence. Attach its original turn
            // once so another repeat does not grow the same lineage.
            JSONObject origin=new JSONObject();
            for(String field:new String[]{"sourceId","conversation","project","recordId","revision","sourceGeneration","skill_id"})
                origin.put(field,reusable.get(field));
            for(java.util.Iterator<String> it=previous.keys();it.hasNext();){
                String key=it.next();
                if(!assigned.contains(key)&&!inputEvidence.has(key))inputEvidence.put(key,new JSONArray().put(origin));
            }
        }
        java.util.SortedSet<String> missing=new java.util.TreeSet<>();
        java.util.SortedMap<String,String> rejected=new java.util.TreeMap<>();
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){
            String key=it.next();JSONArray bounds=domain.getJSONArray(key);
            if(!inputs.has(key)){missing.add(key);continue;}
            Object value=inputs.opt(key);
            if(inputEvidence.has(key)&&!qualifiedOperandSources(snapshot,inputEvidence.optJSONArray(key),project,conversation,transientTurn)){
                rejectInput(inputs,inputEvidence,missing,rejected,key,"Its previous source is no longer available.");
                continue;
            }
            if(!forSource&&!inputEvidence.has(key)){
                boolean reference=resultReference(value);
                JSONArray expression=integerExpression(value);
                if(!priorChecked&&(reference||hasResultOperand(expression))){
                    priorBinding=bindPriorValue(snapshot,discourse,project,conversation,transientTurn);priorChecked=true;
                }
                if(reference||expression!=null){
                    try{
                        ResolvedOperand resolved=reference?resultOperand(priorBinding,value,key):calculateOperand(priorBinding,expression,key);
                        if(resolved.evidence().length()>0)inputEvidence.put(key,resolved.evidence());
                        inputs.put(key,value=resolved.value());
                    }catch(ArithmeticException overflow){
                        rejectInput(inputs,inputEvidence,missing,rejected,key,"The calculation is outside the supported whole-number range.");
                        continue;
                    }catch(IllegalArgumentException unavailable){
                        rejectInput(inputs,inputEvidence,missing,rejected,key,unavailable.getMessage());
                        continue;
                    }
                }
            }
            if(!(value instanceof Integer||value instanceof Long)||inputs.getLong(key)<bounds.getLong(0)||inputs.getLong(key)>bounds.getLong(1))
                rejectInput(inputs,inputEvidence,missing,rejected,key,"Enter a whole number from "+bounds.getLong(0)+" to "+bounds.getLong(1)+".");
        }
        if(!missing.isEmpty()){
            StringBuilder instruction=new StringBuilder("To run ").append(descriptor.getString("skill_id"))
                .append(", supply ").append(String.join(", ",missing)).append(".");
            for(String key:rejected.keySet())instruction.append("\n").append(key).append(": ").append(rejected.get(key));
            if(forSource)return unresolved(result,instruction.toString());
            String next=rejected.isEmpty()?missing.first():rejected.firstKey();
            JSONObject waiting=new JSONObject().put("skill_id",descriptor.getString("skill_id"))
                .put("project",project).put("conversation_id",conversation).put("recordId",recordId)
                .put("sourceGeneration",descriptor.getString("source_generation")).put("revision",descriptor.getString("expectedRevision"))
                .put("inputs",inputs).put("inputEvidence",inputEvidence).put("missing",new JSONArray(missing));
            instruction.append("\nReply in the form: with ").append(next).append("=<value>.");
            JSONArray gaps=pendingOrder(positionalOrder(descriptor,domain),domain,waiting);
            if(gaps!=null&&gaps.length()>1){
                java.util.List<String> sequence=new java.util.ArrayList<>();
                for(int i=0;i<gaps.length();i++)sequence.add(gaps.getString(i));
                instruction.append(" For positional values, use this order: ").append(String.join(", ",sequence)).append(".");
            }
            String detail=instruction.toString();
            discourse.put("pendingSkillInputs",waiting);
            linkSkillEvidence(discourse,recordId);
            linkInputEvidence(context,discourse,inputEvidence);
            return unresolved(result,detail).put("answer",detail).put("answers",new JSONObject().put("status","needs-input"));
        }
        if(inputs.length()!=domain.length())return unresolved(result,"Required inputs for "+name+": "+describeDomain(domain)+".");
        OperandStatus operands=verifyInputEvidence(owner,snapshot,inputEvidence,project,conversation,transientTurn,invoke);
        if(operands!=OperandStatus.VERIFIED){
            String detail=operands==OperandStatus.UNAVAILABLE?
                "Control couldn’t check a previous input’s skill revision. No skill was run; try again.":
                "A previous input’s verified source is no longer active. Supply that value again.";
            return unresolved(result,detail).put("answer",detail);
        }
        JSONObject request=new JSONObject(descriptor.toString()).put("inputs",inputs)
            .put("requestId",owner.getString("requestId")).put("memory_bytes",owner.optLong("memory_bytes",32L<<20));
        if(forSource)request.put("includeSourceExpression",true);
        JSONObject output;
        try{output=invoke.call(request);}
        catch(IllegalStateException unavailable){
            String reason=unavailable.getMessage();
            if(reason==null||!(reason.startsWith("E_CONFLICT: requested executable revision is no longer active")||
                reason.startsWith("E_REQUALIFY:")))throw unavailable;
            if(discourse!=null)discourse.remove("pendingSkillInputs");
            String detail="The selected revision of "+name+" is no longer active or needs requalification. No alternate revision was run.";
            return unresolved(result,detail).put("answer",detail);
        }
        JSONObject receipt=output.optJSONObject("receipt");
        if(!Boolean.TRUE.equals(output.opt("verified"))||!descriptor.getString("expectedRevision").equals(output.opt("revision"))
            ||receipt==null||!(receipt.opt("result") instanceof Integer||receipt.opt("result") instanceof Long))
            return unresolved(result,"Execution did not produce a verified integer for "+name+".");
        JSONObject latest=store.metadataSnapshot();
        JSONObject live=latest.getJSONObject("records").optJSONObject(recordId);
        JSONObject current=live==null?null:ControlNativeCognition.qualifiedRetainedInvocation(live);
        if(current==null||rank(live,current,project,conversation)!=best||
           !descriptor.getString("expectedRevision").equals(current.opt("expectedRevision"))||
           !descriptor.getString("source_generation").equals(current.opt("source_generation")))
            return unresolved(result,"The retained mechanism is no longer active.");
        // A producer can be superseded during execution even when the
        // remembered evidence record has not changed. Do not retain that result.
        OperandStatus retained=verifyInputEvidence(owner,latest,inputEvidence,project,conversation,transientTurn,invoke);
        if(retained!=OperandStatus.VERIFIED){
            String detail=retained==OperandStatus.UNAVAILABLE?
                "Control couldn’t recheck a previous input’s skill revision. The result was not retained.":
                "A previous input lost its verified source during execution. The result was not retained.";
            return unresolved(result,detail).put("answer",detail);
        }
        if(forSource)return new JSONObject().put("skill_id",name).put("domain",domain)
            .put("revision",output.getString("revision")).put("expression",output.getJSONObject("sourceExpression"))
            .put("inputs",inputs).put("result",receipt.get("result"));
        discourse.remove("pendingSkillInputs");
        linkSkillEvidence(discourse,recordId);
        linkInputEvidence(context,discourse,inputEvidence);
        JSONObject observed=new JSONObject().put("skill_id",descriptor.getString("skill_id")).put("inputs",inputs)
            .put("revision",output.getString("revision")).put("result",receipt.get("result"))
            .put("recordId",recordId).put("sourceGeneration",descriptor.getString("source_generation"))
            .put("inputEvidence",inputEvidence);
        JSONObject reusableInvocation=new JSONObject(observed.toString());
        reusableInvocation.remove("result");
        reusableInvocation.put("sourceId",utterance).put("conversation",conversation).put("project",project);
        discourse.remove("lastValueSources");discourse.remove("lastGroundedValue");discourse.remove("exactValueSource");
        context.put("discourse",discourse.put("lastInvocation",observed).put("lastReusableSkill",reusableInvocation)
            .put("lastValue",receipt.get("result")).put("lastValueSource",utterance)
            .put("lastValueConversation",conversation).put("lastValueProject",project));
        result.put("verified",true).put("invocation",observed).put("receipt",receipt);
        return delivered(result,"verified-execution",descriptor.getString("skill_id")+" = "+receipt.get("result"));
    }
    private record SkillChoice(String recordId,JSONObject descriptor,int rank,String revision){}
    private record SkillWorkspace(String project,String conversation,String skill,String generation){
        static SkillWorkspace of(JSONObject descriptor){
            return new SkillWorkspace(descriptor.optString("project","General"),descriptor.optString("conversation_id",""),
                descriptor.optString("skill_id","primary"),descriptor.optString("source_generation","initial"));
        }
    }
    private static JSONObject inspectSkill(JSONObject owner,SkillWorkspace workspace,ControlNativeCognition.Kernel invoke)throws Exception{
        return ControlRetainedSkill.inspect(owner,new ControlRetainedSkill.Workspace(workspace.project(),workspace.conversation(),workspace.skill(),workspace.generation()),invoke);
    }
    private static boolean confirmedActive(SkillChoice choice,JSONObject inspected)throws Exception{
        return confirmedActive(choice.descriptor(),choice.revision(),inspected);
    }
    private static boolean confirmedActive(JSONObject descriptor,String revision,JSONObject inspected)throws Exception{
        return ControlRetainedSkill.active(descriptor,revision,inspected);
    }
    private static void rejectInput(JSONObject inputs,JSONObject evidence,java.util.Set<String> missing,
                                    java.util.Map<String,String> rejected,String key,String reason){
        inputs.remove(key);evidence.remove(key);missing.add(key);rejected.put(key,reason);
    }
    private static boolean resultReference(Object value){
        if(!(value instanceof JSONObject token)||!"prior-result".equals(token.opt("kind")))return false;
        if(token.length()==1)return true;
        JSONArray path=token.optJSONArray("path");
        if(token.length()!=2||path==null||path.length()==0)return false;
        for(int i=0;i<path.length();i++)
            if(!(path.opt(i) instanceof String key)||key.isEmpty()||
                key.codePoints().anyMatch(c->!Character.isLetterOrDigit(c)&&c!='_'&&c!='-'))return false;
        return true;
    }
    private static JSONArray resultPath(Object value){
        if(value instanceof JSONObject token){
            JSONArray path=token.optJSONArray("path");if(path!=null)return path;
        }
        return new JSONArray();
    }
    private static Object projectPriorValue(JSONObject prior,Object reference){
        if(prior==null)return null;
        Object current=prior.opt("value");JSONArray path=resultPath(reference);
        for(int i=0;i<path.length();i++){
            String key=path.optString(i);
            if(current instanceof JSONObject record)current=record.opt(key);
            else if(current instanceof JSONArray list&&key.matches("0|[1-9][0-9]*")){
                try{current=list.opt(Integer.parseInt(key));}
                catch(NumberFormatException outsideList){return null;}
            }else return null;
            if(current==null||current==JSONObject.NULL)return null;
        }
        return current;
    }
    private record ResolvedOperand(long value,JSONArray evidence){}
    private static JSONArray integerExpression(Object value){
        if(!(value instanceof JSONObject token)||token.length()!=2||!"integer-expression".equals(token.opt("kind")))return null;
        return token.optJSONArray("postfix");
    }
    private static boolean hasResultOperand(JSONArray expression){
        if(expression!=null)for(int i=0;i<expression.length();i++)if(resultReference(expression.opt(i)))return true;
        return false;
    }
    private static ResolvedOperand resultOperand(JSONObject binding,Object reference,String key)throws Exception{
        Object derived=projectPriorValue(binding,reference);
        String component=null;
        if(derived instanceof JSONObject fields&&resultPath(reference).length()==0){derived=fields.opt(key);component=key;}
        if(!(derived instanceof Integer||derived instanceof Long))
            throw new IllegalArgumentException("The previous verified result has no whole number at this input's field.");
        return new ResolvedOperand(((Number)derived).longValue(),projectedEvidence(binding,reference,component));
    }
    private static ResolvedOperand calculateOperand(JSONObject binding,JSONArray expression,String key)throws Exception{
        java.util.ArrayDeque<Long> stack=new java.util.ArrayDeque<>();
        java.util.Map<String,Long> projected=new java.util.HashMap<>();
        java.util.Map<String,JSONObject> evidence=new java.util.LinkedHashMap<>();
        for(int i=0;i<expression.length();i++){
            Object token=expression.get(i);
            if(token instanceof Integer||token instanceof Long)stack.push(((Number)token).longValue());
            else if(resultReference(token)){
                String pin=token.toString();
                Long previous=projected.get(pin);
                if(previous==null){
                    ResolvedOperand operand=resultOperand(binding,token,key);previous=operand.value();
                    projected.put(pin,previous);
                    for(int j=0;j<operand.evidence().length();j++){
                        JSONObject source=operand.evidence().getJSONObject(j);
                        evidence.putIfAbsent(source.toString(),source);
                    }
                }
                stack.push(previous);
            }else if(token instanceof String op){
                if("neg".equals(op)&&!stack.isEmpty())stack.push(Math.negateExact(stack.pop()));
                else if(stack.size()>=2){
                    long right=stack.pop(),left=stack.pop();
                    switch(op){
                        case "add":stack.push(Math.addExact(left,right));break;
                        case "sub":stack.push(Math.subtractExact(left,right));break;
                        case "mul":stack.push(Math.multiplyExact(left,right));break;
                        default:throw new IllegalArgumentException("Supply a complete whole-number calculation.");
                    }
                }else throw new IllegalArgumentException("Supply a complete whole-number calculation.");
            }else throw new IllegalArgumentException("Supply a complete whole-number calculation.");
        }
        if(stack.size()!=1)throw new IllegalArgumentException("Supply a complete whole-number calculation.");
        JSONArray sources=new JSONArray();
        for(JSONObject source:evidence.values())sources.put(source);
        return new ResolvedOperand(stack.pop(),sources);
    }
    private static String tupleComponent(JSONArray order,String key)throws Exception{
        for(int i=0;i<order.length();i++)if(key.equals(order.getString(i)))return Integer.toString(i);
        throw new IllegalStateException("verified_tuple_argument_order_changed");
    }
    private static JSONArray projectedEvidence(JSONObject binding,Object reference,String component)throws Exception{
        JSONArray inherited=binding.getJSONArray("sources"),result=new JSONArray(),path=resultPath(reference);
        JSONObject direct=new JSONObject(inherited.getJSONObject(0).toString());
        if(component!=null||path.length()>0){
            JSONArray projection=new JSONArray();
            for(int i=0;i<path.length();i++)projection.put(path.getString(i));
            if(component!=null)projection.put(component);
            direct.put("resultPath",projection);
        }
        result.put(direct);
        for(int i=1;i<inherited.length();i++)result.put(inherited.getJSONObject(i));
        return result;
    }
    private static JSONArray positionalOrder(JSONObject descriptor,JSONObject domain){
        JSONArray order=descriptor.optJSONArray("variables");
        if(order==null&&domain.length()==1)order=domain.names();
        if(order==null||order.length()!=domain.length())return null;
        java.util.Set<String> used=new java.util.HashSet<>();
        for(int i=0;i<order.length();i++)
            if(!(order.opt(i) instanceof String key)||!domain.has(key)||!used.add(key))return null;
        return order;
    }
    /** Fill gaps in the qualified declaration order, never in the stored
     * display order (the prompt sorts its missing keys alphabetically). */
    private static JSONArray pendingOrder(JSONArray order,JSONObject domain,JSONObject pending)throws Exception{
        JSONArray missing=pending.optJSONArray("missing");
        if(missing==null||missing.length()==0)return null;
        java.util.Set<String> gaps=new java.util.HashSet<>();
        for(int i=0;i<missing.length();i++){
            if(!(missing.opt(i) instanceof String key)||!domain.has(key)||!gaps.add(key))return null;
        }
        if(gaps.size()==1)return new JSONArray().put(missing.getString(0));
        if(order==null)return null;
        JSONArray filtered=new JSONArray();
        for(int i=0;i<order.length();i++)if(gaps.contains(order.getString(i)))filtered.put(order.getString(i));
        return filtered.length()==gaps.size()?filtered:null;
    }
    private static JSONObject structuredInputs(JSONObject domain,JSONArray order,Object value)throws Exception{
        JSONObject bound=new JSONObject();
        if(value instanceof JSONObject map){
            if(map.length()==0||map.length()>domain.length())return null;
            for(java.util.Iterator<String> it=map.keys();it.hasNext();){
                String key=it.next();
                if(!domain.has(key))return null;
                bound.put(key,map.get(key));
            }
        }else if(value instanceof JSONArray tuple){
            if(order==null||tuple.length()==0||tuple.length()>domain.length())return null;
            for(int i=0;i<tuple.length();i++)bound.put(order.getString(i),tuple.get(i));
        }else return null;
        return bound;
    }
    private static boolean activeOperandSkill(JSONObject rows,JSONObject binding,String project,String conversation){
        return retainedOperandSkill(rows,binding,project,conversation)!=null;
    }
    private static JSONObject retainedOperandSkill(JSONObject rows,JSONObject binding,String project,String conversation){
        if(binding==null)return null;
        JSONObject row=rows.optJSONObject(binding.optString("recordId",""));
        JSONObject candidate=row==null?null:ControlNativeCognition.qualifiedRetainedInvocation(row);
        return rank(row,candidate,project,conversation)>0&&candidate.optString("expectedRevision","").equals(binding.opt("revision"))&&
            candidate.optString("source_generation","").equals(binding.opt("sourceGeneration"))&&
            candidate.optString("skill_id","").equals(binding.opt("skill_id"))?candidate:null;
    }
    private enum OperandStatus{VERIFIED,INACTIVE,UNAVAILABLE}
    private static OperandStatus verifyInputEvidence(JSONObject owner,JSONObject snapshot,JSONObject evidence,
                                                    String project,String conversation,boolean transientTurn,
                                                    ControlNativeCognition.Kernel invoke)throws Exception{
        if(!qualifiedInputEvidence(snapshot,evidence,project,conversation,transientTurn))return OperandStatus.INACTIVE;
        JSONObject rows=snapshot.getJSONObject("records");
        // Resolve scope from the registered qualification, never a path or
        // workspace suggested by the current utterance or a result field.
        java.util.Map<SkillWorkspace,JSONObject> probes=new java.util.HashMap<>();
        java.util.Set<String> confirmed=new java.util.HashSet<>();
        for(java.util.Iterator<String> it=evidence.keys();it.hasNext();){
            JSONArray sources=evidence.getJSONArray(it.next());
            for(int i=0;i<sources.length();i++){
                JSONObject source=sources.getJSONObject(i);
                if(!source.has("recordId"))continue; // Attributed formal result, not a skill.
                String id=source.getString("recordId");
                if(!confirmed.add(id))continue;
                JSONObject descriptor=retainedOperandSkill(rows,source,project,conversation);
                if(descriptor==null)return OperandStatus.INACTIVE;
                SkillWorkspace scope=SkillWorkspace.of(descriptor);
                if(!probes.containsKey(scope))probes.put(scope,inspectSkill(owner,scope,invoke));
                JSONObject observed=probes.get(scope);
                if(observed==null)return OperandStatus.UNAVAILABLE;
                String revision=descriptor.getString("expectedRevision");
                if(!confirmedActive(descriptor,revision,observed)){
                    // A matching pointer without a usable artifact is not a
                    // verified producer, but may be a temporary read failure.
                    return revision.equals(observed.opt("current"))&&!observed.optBoolean("requalificationRequired")?
                        OperandStatus.UNAVAILABLE:OperandStatus.INACTIVE;
                }
            }
        }
        return OperandStatus.VERIFIED;
    }
    private static boolean ownedOperandSource(JSONObject snapshot,JSONObject source,String project,String conversation,
                                               boolean transientTurn)throws Exception{
        if(!conversation.equals(source.opt("conversation"))||!project.equals(source.opt("project")))return false;
        String id=source.optString("sourceId","");
        if(transientTurn){
            // Only the app's live history-disabled context carries these sources.
            if(!id.matches("transient:[a-f0-9]{64}"))return false;
        }else{
            if(!id.matches("utterance:[a-f0-9]{64}"))return false;
            JSONObject registered=snapshot.getJSONObject("sources").optJSONObject(id);
            if(registered==null||!"conversation".equals(registered.opt("kind"))||
                !project.equals(registered.opt("project"))||!conversation.equals(registered.opt("conversation_id")))return false;
        }
        return !source.has("recordId")||activeOperandSkill(snapshot.getJSONObject("records"),source,project,conversation);
    }
    private static boolean qualifiedInputEvidence(JSONObject snapshot,JSONObject evidence,String project,String conversation,
                                                  boolean transientTurn)throws Exception{
        for(java.util.Iterator<String> it=evidence.keys();it.hasNext();){
            if(!qualifiedOperandSources(snapshot,evidence.optJSONArray(it.next()),project,conversation,transientTurn))return false;
        }
        return true;
    }
    private static boolean qualifiedOperandSources(JSONObject snapshot,JSONArray sources,String project,String conversation,
                                                   boolean transientTurn)throws Exception{
        if(sources==null||sources.length()==0)return false;
        for(int i=0;i<sources.length();i++){
            JSONObject source=sources.optJSONObject(i);
            if(source==null||!ownedOperandSource(snapshot,source,project,conversation,transientTurn))return false;
        }
        return true;
    }
    private static JSONObject bindPriorValue(JSONObject snapshot,JSONObject discourse,String project,String conversation,
                                               boolean transientTurn)throws Exception{
        if(discourse==null||!conversation.equals(discourse.opt("lastValueConversation"))||
            !project.equals(discourse.opt("lastValueProject")))return null;
        Object value=discourse.opt("lastValue");
        if(!(value instanceof Integer||value instanceof Long||value instanceof JSONObject||value instanceof JSONArray))return null;
        JSONObject source=new JSONObject().put("sourceId",discourse.optString("lastValueSource",""))
            .put("conversation",conversation).put("project",project);
        JSONObject prior=discourse.optJSONObject("lastInvocation");
        if(prior!=null){
            Object outcome=prior.opt("result");
            if(!(outcome instanceof Integer||outcome instanceof Long)||!(value instanceof Integer||value instanceof Long)||
                ((Number)outcome).longValue()!=((Number)value).longValue())return null;
            for(String key:new String[]{"recordId","revision","sourceGeneration","skill_id"})
                source.put(key,prior.optString(key,""));
        }
        if(!ownedOperandSource(snapshot,source,project,conversation,transientTurn))return null;
        JSONArray sources=new JSONArray().put(source);
        JSONObject inherited=prior==null?null:prior.optJSONObject("inputEvidence");
        if(inherited!=null){
            if(!qualifiedInputEvidence(snapshot,inherited,project,conversation,transientTurn))return null;
            java.util.Set<String> seen=new java.util.HashSet<>();seen.add(source.toString());
            for(java.util.Iterator<String> it=inherited.keys();it.hasNext();){
                JSONArray items=inherited.getJSONArray(it.next());
                for(int i=0;i<items.length();i++){
                    JSONObject item=items.getJSONObject(i);
                    if(seen.add(item.toString()))sources.put(item);
                }
            }
        }
        return new JSONObject().put("value",value).put("sources",sources);
    }
    private static void linkInputEvidence(JSONObject context,JSONObject discourse,JSONObject evidence)throws Exception{
        JSONArray dependencies=context.getJSONArray("sourceDependencies");
        java.util.Set<String> linked=new java.util.HashSet<>();
        for(int i=0;i<dependencies.length();i++)linked.add(dependencies.getString(i));
        for(java.util.Iterator<String> it=evidence.keys();it.hasNext();){
            JSONArray sources=evidence.getJSONArray(it.next());
            for(int i=0;i<sources.length();i++){
                JSONObject source=sources.getJSONObject(i);
                String id=source.getString("sourceId");
                if(linked.add(id))dependencies.put(id);
                if(source.has("recordId"))linkSkillEvidence(discourse,source.getString("recordId"));
            }
        }
    }
    private static java.util.List<String> distinctPrefixes(java.util.SortedSet<String> revisions,java.util.SortedSet<String> eligible){
        java.util.ArrayList<String> ids=new java.util.ArrayList<>();
        for(String revision:revisions){
            int length=12;
            for(String other:eligible){
                if(revision.equals(other))continue;
                while(length<revision.length()&&other.startsWith(revision.substring(0,length)))length++;
            }
            ids.add(revision.substring(0,length));
        }
        return ids;
    }
    private static String describeDomain(JSONObject domain){
        java.util.SortedSet<String> inputs=new java.util.TreeSet<>();
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){
            String key=it.next();JSONArray bounds=domain.optJSONArray(key);
            inputs.add(bounds==null||bounds.length()!=2?key:key+" ("+bounds.opt(0)+" to "+bounds.opt(1)+")");
        }
        return inputs.isEmpty()?"no inputs":String.join(", ",inputs);
    }
    private static void linkSkillEvidence(JSONObject discourse,String recordId)throws Exception{
        JSONArray ids=discourse.optJSONArray("record_ids");
        if(ids==null)discourse.put("record_ids",ids=new JSONArray());
        for(int i=0;i<ids.length();i++)if(recordId.equals(ids.opt(i)))return;
        ids.put(recordId);
    }
    private static JSONObject observed(Context app,JSONObject owner,JSONObject plan,JSONObject result,
                                       ControlNativeCognition.Kernel invoke,java.util.List<AssistantActionRecord> live)throws Exception{
        String id=plan.optString("request_id","");
        if(plan.isNull("request_id"))id="";
        java.util.LinkedHashMap<String,AssistantActionRecord> receipts=new java.util.LinkedHashMap<>();
        java.util.Set<String> conflicts=new java.util.HashSet<>();
        if(live==null){
            AssistantConversation chat=ControlAssistantMemory.loadConversation(app,owner.getString("conversation_id"));
            if(!chat.project.equals(owner.optString("project","General")))return unresolved(result,"Conversation project changed.");
            for(AssistantConversation.Message m:chat.messages)registerPartnerReceipt(receipts,conflicts,m.actionRecord);
        }else for(AssistantActionRecord record:live)registerPartnerReceipt(receipts,conflicts,record);
        JSONObject context=result.getJSONObject("context"),discourse=context.optJSONObject("discourse");
        if(discourse==null)context.put("discourse",discourse=new JSONObject());
        JSONObject previous=discourse.optJSONObject("partnerObservations"),focus=discourse.optJSONObject("lastPartnerObservation");
        JSONObject observations=new JSONObject();
        String newest="";
        for(AssistantActionRecord receipt:receipts.values()){
            newest=receipt.requestId;
            JSONObject saved=previous==null?null:previous.optJSONObject(receipt.requestId);
            if(!matchesPartnerReceipt(receipt,saved)&&matchesPartnerReceipt(receipt,focus))saved=focus;
            if(matchesPartnerReceipt(receipt,saved))observations.put(receipt.requestId,saved);
        }
        // Keep only observations belonging to receipts this host can still find in
        // this conversation. The cache is evidence and cannot authorize a query.
        if(observations.length()>0)discourse.put("partnerObservations",observations);
        else discourse.remove("partnerObservations");
        if(focus!=null&&!receipts.containsKey(focus.optString("requestId",""))){
            discourse.remove("lastPartnerObservation");focus=null;
        }
        if(id.isEmpty()){
            // Follow up the last observed request unless a newer operation arrived.
            String focused=focus!=null&&!focus.optBoolean("authorityUnavailable")&&newest.equals(focus.opt("newestRequestAtSelection"))?
                focus.optString("requestId",""):"";
            id=receipts.containsKey(focused)?focused:newest;
        }
        AssistantActionRecord found=receipts.get(id);
        if(found==null)return unresolved(result,"No matching plugin receipt in this conversation.");
        found=withLastObservation(found,observations.optJSONObject(id));
        // Partner status and projected metadata are not independently verified
        // scalar outputs. Do not bind a subsequent result reference to an older calculation.
        discourse.remove("lastValue");discourse.remove("lastValueSource");
        discourse.remove("lastValueSources");discourse.remove("lastGroundedValue");discourse.remove("exactValueSource");
        discourse.remove("lastValueConversation");discourse.remove("lastValueProject");
        boolean refresh=plan.optBoolean("refresh",false);
        JSONObject typedReview=null;
        boolean observed=false,authorityUnavailable=false;
        String noUpdate="";
        if(refresh){
            JSONObject latest=null;
            try{
                latest=invoke.call(new JSONObject().put("operation","ecosystem.observe")
                    .put("request_id",found.requestId).put("package",found.appPackage));
            }catch(InterruptedException stopped){throw stopped;}
            catch(SecurityException unavailable){
                authorityUnavailable=true;noUpdate="Control can no longer verify permission to check this request.";
            }
            catch(Exception unavailable){noUpdate="The plugin did not confirm a new status.";}
            if(latest!=null){
                if(!found.requestId.equals(latest.opt("request_id"))||!found.appPackage.equals(latest.opt("package")))
                    noUpdate="The observed status did not match the saved receipt.";
                else if("receipt_authority_changed".equals(latest.opt("status"))){
                    authorityUnavailable=true;noUpdate="The plugin or its approval changed. Control cannot check this older request.";
                }
                else if(freshReceipt(found,latest)){
                    AssistantActionRecord next=found.observed(latest.getString("status"))
                        .withData(AssistantPartnerEvidence.capture(found,latest));
                    observations.put(next.requestId,partnerObservation(next));
                    discourse.put("partnerObservations",observations);
                    found=next;observed=true;
                    JSONObject typedOutcome=latest.optJSONObject("typed_outcome");
                    if(typedOutcome!=null)try{
                        typedReview=ControlTypedToolEvidence.preview(typedOutcome,invoke);
                    }catch(InterruptedException stopped){throw stopped;}catch(Exception invalidTypedResult){}

                }else if("stale_or_conflicting_partner_observation".equals(latest.opt("reason")))
                    noUpdate="The plugin returned a status that conflicts with the saved receipt.";
                else noUpdate="The plugin did not confirm a new status.";
            }
            if(!observed&&noUpdate.isEmpty())noUpdate="The plugin did not confirm a new status.";
        }
        if(authorityUnavailable){
            observations.remove(found.requestId);
            if(observations.length()==0)discourse.remove("partnerObservations");
            found=new AssistantActionRecord(found.requestId,found.appPackage,found.action,found.submission,found.observation);
        }
        discourse.put("lastPartnerObservation",partnerObservation(found).put("newestRequestAtSelection",newest)
            .put("authorityUnavailable",authorityUnavailable));
        JSONObject receipt=presentedReceipt(found,observed,authorityUnavailable);
        StringBuilder text=new StringBuilder(found.appPackage).append(" / ").append(found.action)
            .append("\nRequest: ").append(found.requestId)
            .append("\nSubmission: ").append(found.submission).append(" · ")
            .append(observed?"confirmed status: ":"last known status: ").append(found.observation);
        if(!noUpdate.isEmpty())text.append("\n").append(noUpdate);
        JSONObject values=receipt.optJSONObject("providerReportedValues");
        if(values!=null){
            text.append("\nReported values at ").append(java.time.Instant.ofEpochMilli(receipt.getLong("valuesObservedAtMs")));
            appendObservations(text,"",values);
        }
        JSONObject install=receipt.optJSONObject("installationCheck");
        if(install!=null)text.append("\nAndroid independently reported installed version code ")
            .append(install.getLong("installedVersionCode")).append(install.getBoolean("matchesProvider")?
                ", matching the plugin.":", which conflicts with the plugin's version.");
        if("completed".equals(found.observation))text.append(install==null?
            "\nThe plugin reports completion. Its output was not independently verified.":
            "\nOnly the installed version was checked independently, not the plugin's work.");
        else if("failed".equals(found.observation)||"rejected".equals(found.observation)||"cancelled".equals(found.observation))
            text.append("\nThe plugin reported ").append(found.observation).append(". No successful output was verified.");
        else if(!authorityUnavailable&&!found.ownerStep().isEmpty())text.append("\n").append(found.ownerStep());
        else if(java.util.Set.of("accepted","running","queued","pending","in_progress","paused","cancel_requested").contains(found.observation))
            text.append("\nCheck this request again to see if it finished. Do not resubmit it.");
        else text.append("\nCompletion remains unconfirmed. Check the original request before retrying.");
        result.put("providerRequestId",found.requestId).put("providerObservation",found.observation)
            .put("providerObservationRefreshed",observed).put("worldEffectsExecuted",false).put("outputVerified",false);
        JSONObject answer=refresh&&!observed?unresolved(result,noUpdate).put("answer",text.toString())
            .put("answers",new JSONObject().put("status","provider-observation-unconfirmed")):
            delivered(result,"provider-observation",text.toString());
        answer.getJSONObject("answers").put("receipt",receipt);
        if(typedReview!=null){
            answer.getJSONObject("answers").put("typedOutcomeFieldReview",typedReview);
            answer.put("answer",answer.getString("answer")+"\nDeclared typed result fields are available for explicit selection in further reasoning or follow-up work; no output was independently verified.");
        }
        return answer;
    }
    private static void registerPartnerReceipt(java.util.LinkedHashMap<String,AssistantActionRecord> receipts,
                                               java.util.Set<String> conflicts,AssistantActionRecord record){
        if(record==null||conflicts.contains(record.requestId))return;
        AssistantActionRecord old=receipts.get(record.requestId);
        if(old==null){receipts.put(record.requestId,record);return;}
        if(!record.appPackage.equals(old.appPackage)||!record.action.equals(old.action)){
            receipts.remove(record.requestId);conflicts.add(record.requestId);return;
        }
        if(!"outcome_unknown".equals(record.observation)&&PartnerDispatchPolicy.canObserve(old.observation,record.observation,record.appPackage,record.action)){
            if(old.observation.equals(record.observation)&&reportedAt(old.data)>reportedAt(record.data))
                record=record.withData(old.data);
            receipts.put(record.requestId,record);
        }
    }
    private static boolean matchesPartnerReceipt(AssistantActionRecord record,JSONObject cache){
        return cache!=null&&!cache.optBoolean("authorityUnavailable")&&record.requestId.equals(cache.opt("requestId"))&&
            record.appPackage.equals(cache.opt("package"))&&record.action.equals(cache.opt("action"));
    }
    private static JSONObject partnerObservation(AssistantActionRecord record)throws Exception{
        return new JSONObject().put("requestId",record.requestId).put("package",record.appPackage)
            .put("action",record.action).put("status",record.observation).put("data",record.data);
    }
    private static JSONObject presentedReceipt(AssistantActionRecord record,boolean refreshed,boolean authorityUnavailable)throws Exception{
        JSONObject view=new JSONObject().put("requestId",record.requestId).put("package",record.appPackage)
            .put("action",record.action).put("submission",record.submission).put("status",record.observation)
            .put("statusSource",refreshed?"fresh_signed_receipt":"retained_operation_receipt")
            .put("authorityUnavailable",authorityUnavailable)
            .put("operationTerminal",PartnerDispatchPolicy.terminal(record.observation))
            .put("outputIndependentlyVerified",false);
        if(!authorityUnavailable&&!record.data.isEmpty()){
            JSONObject data=new JSONObject(record.data);
            if("provider_reported_metadata_only".equals(data.opt("scope"))&&data.optLong("observed_at_ms",-1)>0){
                JSONObject values=typedProviderValues(data.optJSONObject("values"),0);
                if(values.length()>0)view.put("valuesScope","provider_reported_metadata_only")
                    .put("valuesObservedAtMs",data.getLong("observed_at_ms")).put("providerReportedValues",values);
                JSONObject comparison=data.optJSONObject("installation_check");
                Object version=comparison==null?null:comparison.opt("installed_version_code"),reported=values.opt("version_code");
                if(comparison!=null&&"android_package_manager".equals(comparison.opt("source"))&&
                    (version instanceof Long||version instanceof Integer)&&((Number)version).longValue()>=0&&
                    (reported instanceof Long||reported instanceof Integer)&&((Number)reported).longValue()>=0)
                    view.put("installationCheck",new JSONObject().put("source","android_package_manager")
                        .put("installedVersionCode",version).put("matchesProvider",((Number)version).longValue()==((Number)reported).longValue()));
            }
        }
        return view;
    }
    private static JSONObject typedProviderValues(JSONObject source,int depth)throws Exception{
        JSONObject values=new JSONObject();
        if(source==null||depth>3)return values;
        for(java.util.Iterator<String> it=source.keys();it.hasNext();){
            String key=it.next();Object item=source.get(key);
            if(!key.matches("[A-Za-z0-9_]+"))continue;
            if(item instanceof JSONObject nested){
                JSONObject child=typedProviderValues(nested,depth+1);
                if(child.length()>0)values.put(key,child);
            }else if(item instanceof Boolean)values.put(key,item);
            else if(item instanceof Number number&&Double.isFinite(number.doubleValue())&&number.doubleValue()>=0)
                values.put(key,item);
        }
        return values;
    }
    private static boolean freshReceipt(AssistantActionRecord saved,JSONObject envelope){
        JSONObject receipt=envelope.optJSONObject("result");
        String status=envelope.optString("status","");
        if(receipt==null||!(receipt.opt("ok") instanceof Boolean)||!receipt.opt("ok").equals(envelope.opt("ok"))||
            !status.equals(receipt.opt("status"))||!saved.requestId.equals(receipt.opt("request_id"))||
            (receipt.has("package")&&!saved.appPackage.equals(receipt.opt("package")))||
            (receipt.has("action")&&!saved.action.equals(receipt.opt("action"))))return false;
        // An unsuccessful status query is not proof of failure of the original request.
        return (receipt.optBoolean("ok")||PartnerDispatchPolicy.terminal(status))&&
            PartnerDispatchPolicy.validReceipt(receipt.optBoolean("ok"),status,saved.appPackage,saved.action)&&
            PartnerDispatchPolicy.canObserve(saved.observation,status,saved.appPackage,saved.action);
    }
    private static AssistantActionRecord withLastObservation(AssistantActionRecord record,JSONObject cache){
        if(!matchesPartnerReceipt(record,cache))return record;
        String status=cache.optString("status","");
        if("outcome_unknown".equals(status)||!PartnerDispatchPolicy.canObserve(record.observation,status,record.appPackage,record.action))return record;
        String data=cache.optString("data","");
        if(status.equals(record.observation)&&reportedAt(record.data)>=reportedAt(data))return record;
        return record.observed(status).withData(data);
    }
    private static long reportedAt(String data){
        if(data.isEmpty())return -1;
        try{return new JSONObject(data).optLong("observed_at_ms",-1);}
        catch(org.json.JSONException invalid){return -1;}
    }
    private static void appendObservations(StringBuilder out,String prefix,JSONObject values)throws Exception{
        for(java.util.Iterator<String> it=values.keys();it.hasNext();){
            String key=it.next();Object value=values.get(key);
            if(!key.matches("[A-Za-z0-9_]+"))continue;
            String label=prefix+key.replace('_',' ');
            if(value instanceof JSONObject nested)appendObservations(out,label+" / ",nested);
            else if(value instanceof Number||value instanceof Boolean)out.append("\n").append(label).append(" = ").append(value);
        }
    }
    private static int rank(JSONObject row,JSONObject candidate,String project,String conversation){
        return ControlRetainedSkill.rank(row,candidate,project,conversation);
    }
    private static JSONObject catalog(ControlCognitiveStore store,JSONObject owner,JSONObject plan,
                                      JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        if("capabilities".equals(plan.opt("resource")))return ControlCapabilityReadout.resolve(owner,result,invoke);
        java.util.SortedSet<String> lines=new java.util.TreeSet<>();
        if("skills".equals(plan.opt("resource"))){
            JSONArray skills=ControlRetainedSkill.catalog(store,owner,invoke);
            for(int i=0;i<skills.length();i++){
                JSONObject row=skills.getJSONObject(i);
                String state=switch(row.getString("state")){
                    case "active-verified"->"active at observation";
                    case "retained-not-verified-active"->"retained, not verified active";
                    default->"current state unverified";
                };
                lines.add(row.getString("skillId")+" · "+describeDomain(row.getJSONObject("domain"))+
                    " · "+row.getString("scope")+" · "+state+" · revision "+row.getString("revision"));
            }
            result.put("retainedSkillCatalog",skills);
            try{JSONObject worker=invoke.call(new JSONObject().put("operation","control.integration.skill_catalog"));
                JSONArray rows=worker.getJSONObject("payload").getJSONArray("items");
                for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);lines.add(row.getString("id")+" · worker Skill Studio · version "+row.getInt("version")+" · "+row.getString("state"));}
                result.put("workerSkillObservation",worker);
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){lines.add("Worker Skill Studio unavailable");}
        }else if(java.util.Set.of("integrations","connectors","crawlers","laboratory").contains(plan.optString("resource"))){
            try{JSONObject worker=invoke.call(new JSONObject().put("operation","control.integration.catalog"));result.put("liveIntegrationCatalog",worker);
                JSONArray rows=worker.getJSONArray("descriptors");String resource=plan.getString("resource");
                for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);String kind=row.getString("category");
                    if(resource.equals("integrations")||resource.equals("crawlers")&&kind.equals("research")||resource.equals("laboratory")&&kind.equals("laboratory")||resource.equals("connectors")&&kind.equals("connectors"))lines.add(row.getString("title")+" · "+row.getString("access"));}
                JSONArray delegated=worker.getJSONArray("delegated");for(int i=0;i<delegated.length();i++){JSONObject row=delegated.getJSONObject(i);String kind=row.getString("category");if(resource.equals("integrations")||resource.equals("connectors")&&kind.equals("connectors")||resource.equals("laboratory")&&kind.equals("laboratory"))lines.add(row.getString("title")+" · "+row.getString("authority"));}
            }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){lines.add("Live worker integration catalog unavailable");}
            if(!"connectors".equals(plan.opt("resource")))return delivered(result,"catalog",lines.isEmpty()?"No matching integration mechanisms observed.":String.join("\n",lines));
            JSONArray apps=invoke.call(new JSONObject().put("operation","ecosystem.discover")).getJSONArray("apps");
            for(int i=0;i<apps.length();i++){JSONObject row=apps.getJSONObject(i);lines.add(row.optString("name",row.optString("package"))+" · "+(row.optBoolean("approved")?"locally approved":"separate local approval required"));}
        }else if("plugins".equals(plan.opt("resource"))){
            JSONArray apps=invoke.call(new JSONObject().put("operation","ecosystem.discover")).getJSONArray("apps");
            for(int i=0;i<apps.length();i++){
                JSONObject row=apps.getJSONObject(i);
                if(!row.optBoolean("approved"))continue;
                String pkg=row.getString("package");
                try{
                    JSONObject pack=invoke.call(new JSONObject().put("operation","ecosystem.capabilities").put("package",pkg));
                    if(!pack.optBoolean("ok")||!pack.optBoolean("owner_approved")||!pack.optBoolean("capabilities_available"))continue;
                    JSONArray actions=pack.getJSONArray("actions");
                    for(int j=0;j<actions.length();j++){
                        String name=actions.getJSONObject(j).getString("name");
                        if(name.matches("[a-z][a-z0-9_.-]*")&&AppBridge.uniqueAction(actions,name))lines.add(pkg+" · "+name);
                    }
                }catch(InterruptedException stopped){throw stopped;}
                catch(Exception unavailable){lines.add(pkg+" · capabilities unavailable");}
            }
        }
        else return unresolved(result,"Unknown catalog resource");
        return delivered(result,"catalog",lines.isEmpty()?"No matching entries in the current scope.":String.join("\n",lines));
    }
    private static JSONObject proposal(Context app,JSONObject plan,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        String partner=plan.getString("partner"),action=plan.getString("action");
        JSONArray apps=invoke.call(new JSONObject().put("operation","ecosystem.discover")).getJSONArray("apps");
        java.util.SortedSet<String> exact=new java.util.TreeSet<>(),packages=new java.util.TreeSet<>(),labels=new java.util.TreeSet<>();
        for(int i=0;i<apps.length();i++){
            JSONObject row=apps.getJSONObject(i);
            if(!row.optBoolean("approved"))continue;
            String id=row.getString("package");
            if(partner.equals(id))exact.add(id);
            if(partner.equalsIgnoreCase(id))packages.add(id);
            if(partner.equalsIgnoreCase(row.optString("name")))labels.add(id);
        }
        // A display name is not an identity. If the owner supplies an actual
        // package ID, a second app using that label must not capture the choice.
        java.util.SortedSet<String> matches=!exact.isEmpty()?exact:!packages.isEmpty()?packages:labels;
        if(matches.isEmpty())return unresolved(result,"No approved plugin matches "+partner+".");
        if(matches.size()!=1)return unresolved(result,"The plugin name is ambiguous. Use its exact package ID.");
        String selected=matches.first();
        JSONObject payload=new JSONObject(plan.getJSONObject("payload").toString());
        if(!NexusPreferenceWire.payloadFits(selected,action,payload.toString()))return unresolved(result,"The plugin payload is too large for the signed action interface.");
        JSONObject pending=new JSONObject().put("package",selected).put("action",action).put("payload",payload);
        if(plan.has("expected_authority_revision"))pending.put("expected_authority_revision",plan.getString("expected_authority_revision"));
        // Keep the opaque pack revision that was actually validated. The
        // single-use review and invoke path must not silently bind a new pack.
        try{NexusPreferenceClient.prepareForReview(app,pending);AssistantCapabilities.validate(app,pending);}
        catch(Exception unavailable){return unresolved(result,"The requested action or its exact reviewed input is not currently established by "+selected+".");}
        String revision=pending.optString("expected_authority_revision","");
        if(!revision.matches("[a-f0-9]{64}"))return unresolved(result,"The plugin did not provide a verifiable action revision.");
        String text="Review "+action+" for "+selected+". No action has run.\n\n```asterion_action\n"+pending+"\n```";
        JSONObject reviewed=AssistantCapabilities.proposal(text);
        if(reviewed==null||!revision.equals(reviewed.opt("expected_authority_revision")))
            return unresolved(result,"The exact action cannot be reviewed. Nothing was submitted.");
        result.put("authorizationPending",true).put("providerCompleted",false)
            .put("partnerPackage",selected).put("partnerAction",action).put("worldEffectsExecuted",false);
        return result.put("answer",text).put("answers",new JSONObject().put("status","reviewable-proposal")
            .put("action",pending));
    }
}
