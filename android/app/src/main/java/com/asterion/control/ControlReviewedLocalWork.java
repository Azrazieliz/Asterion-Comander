package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Stable host argument contracts for local repository engineering. Learned
 * language can select any registered capability, but not create authority,
 * supply source bytes, bypass the exact reviewed snapshot or publish code.
 * The existing specialist repository engine owns all actual work. */
final class ControlReviewedLocalWork {
    private ControlReviewedLocalWork(){}
    record Capability(String id,String operation,String title,String description,String[] fields){
        boolean accepts(JSONObject values){
            if(values==null||values.length()!=fields.length)return false;
            for(String field:fields)if(!values.has(field))return false;
            if(values.has("entry")&&values.optJSONObject("entry")==null)return false;
            if(values.has("workshopDigest")&&!values.optString("workshopDigest","").matches("[0-9a-f]{64}"))return false;
            return !values.has("objective")||values.opt("objective") instanceof String text&&!text.isBlank();
        }
        JSONObject descriptor()throws Exception{
            JSONArray contracts=new JSONArray();for(String field:fields)contracts.put(new JSONObject().put("name",field)
                .put("role",switch(field){case "objective"->"original-user-objective";case "entry"->"reviewed-source-entry";default->"typed-input";}).put("required",true));
            // These are actual owning-engine operation contracts, not
            // keywords or user sentence patterns. A draft can subsume the
            // same engine's isolated investigation without duplicate work.
            JSONArray included=new JSONArray();if("repository.prepare_focused_draft".equals(id))included.put("repository.investigate");else if("repository.prepare_draft".equals(id))included.put("repository.maintain");
            return new JSONObject().put("id",id).put("title",title).put("description",description)
                .put("inputFields",new JSONArray(java.util.Arrays.asList(fields))).put("argumentContracts",contracts).put("includesCapabilities",included).put("sourceKind","exact-reviewed-repository")
                .put("entrySelectorRelation",java.util.Arrays.asList(fields).contains("entry")?"entry_selector":JSONObject.NULL)
                .put("pure",true).put("publicationAuthorized",false);
        }
    }
    private static final java.util.List<Capability> CAPABILITIES=java.util.List.of(
        new Capability("product.workshop_design",ControlRepositoryAcquisition.PRODUCT_DESIGN_OPERATION,"Resolve the reviewed product architecture","Use the original product workshop and exact reviewed repository mechanisms to prepare an executable typed architecture for isolated implementation.",new String[]{"objective","workshopDigest"}),
        new Capability("repository.prepare_objective_repair",ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION,"Prepare an isolated correction from explicit behavioral requirements","Discover the relevant original source role across the complete reviewed repository, derive behavioral requirements and cases, diagnose source contradictions, construct and re-link an isolated candidate and affected functions. No independent qualification or publication.",new String[]{"objective"}),
        new Capability("repository.invent_mechanism",ControlRepositoryAcquisition.SOURCE_MECHANISM_OPERATION,"Construct a mechanism using original source","Derive an objective-specific executable relation from the exact reviewed source, link its typed pure implementation and construct and evaluate a new isolated mechanism. No original source changes or publication.",new String[]{"objective"}),
        new Capability("repository.explore_behavior",ControlRepositoryAcquisition.PROBE_OPERATION,"Explore original source behavior without existing tests","Independently discover relevant original source declarations, construct inputs from actual typed source accesses and retrieve exact original authored test assertions. Read-only behavior and intended evidence remain distinct.",new String[]{"objective"}),
        new Capability("repository.maintain",ControlRepositoryAcquisition.MAINTENANCE_OPERATION,"Assess and repair original contracts","Assess mapped source entries against original tests and construct conditional repair proposals.",new String[]{}),
        new Capability("repository.prepare_draft",ControlRepositoryAcquisition.MAINTENANCE_OPERATION,"Prepare an isolated repository correction","Assess original contracts, construct source repairs, automatically assemble and independently assess a compatible isolated draft, and index its candidate source. No publication or installation.",new String[]{}),
        new Capability("repository.investigate",ControlRepositoryAcquisition.MAINTENANCE_OPERATION,"Investigate an original repository objective","Find source declarations relevant to the objective and candidate callers, then assess original contracts and supported isolated repairs.",new String[]{"objective"}),
        new Capability("repository.prepare_focused_draft",ControlRepositoryAcquisition.MAINTENANCE_OPERATION,"Prepare a focused isolated correction","Find original source declarations and affected caller candidates for this objective, assess original contracts, construct repairs, assemble a compatible isolated draft and index the candidate without publication.",new String[]{"objective"}),
        new Capability("repository.maintain_entry",ControlRepositoryAcquisition.MAINTENANCE_OPERATION,"Assess and repair a selected source entry","Assess one exact mapped function against its original source-authored contracts, using the whole reviewed repository reference context; construct only evidence-supported isolated repair candidates.",new String[]{"entry"}),
        new Capability("repository.contracts",ControlRepositoryAcquisition.CONTRACT_OPERATION,"Recover original test contracts","Recover exact source-authored contracts for the selected entry.",new String[]{"entry"}),
        new Capability("repository.compute",ControlRepositoryAcquisition.EXECUTE_OPERATION,"Compute from original source","Purely evaluate a selected source entry with supplied typed input; no ambient code.",new String[]{"entry","input"}));
    static final String COMPLETE_SYSTEM="repository.invent_complete_system";
    private static final Capability COMPLETE_SYSTEM_CAPABILITY=new Capability(COMPLETE_SYSTEM,ControlIndexedSystemInvention.OP,
        "Invent an original interconnected software system","Derive and construct a complete software project or Android application from its original natural-language objective, discovering and composing independently reviewed source interfaces, algorithms, architecture, lifecycle and state. Produce a distinct candidate package; no original changes or publication.",new String[]{"objective"});
    static JSONArray conversationDescriptors()throws Exception{return descriptors().put(COMPLETE_SYSTEM_CAPABILITY.descriptor());}
    static Capability capability(JSONObject plan){
        if(plan==null||plan.length()!=3||!"local-work".equals(plan.opt("kind"))||!(plan.opt("capability") instanceof String id))return null;
        for(Capability capability:CAPABILITIES)if(capability.id().equals(id)&&capability.accepts(plan.optJSONObject("inputs")))return capability;
        if(COMPLETE_SYSTEM.equals(id)&&COMPLETE_SYSTEM_CAPABILITY.accepts(plan.optJSONObject("inputs")))return COMPLETE_SYSTEM_CAPABILITY;
        return null;
    }
    static JSONArray descriptors()throws Exception{
        JSONArray rows=new JSONArray();for(Capability capability:CAPABILITIES)rows.put(capability.descriptor());return rows;
    }
    static JSONObject request(JSONObject plan,ControlCognitiveTasks tasks,ControlCognitiveStore store,String index,String digest)throws Exception{
        Capability capability=capability(plan);
        if(capability==null)throw new SecurityException("unregistered_reviewed_local_work");
        JSONObject inputs=plan.getJSONObject("inputs");
        return switch(capability.id()){
            case "product.workshop_design"->ControlRepositoryAcquisition.productWorkshopRequest(tasks,store,index,digest,inputs.getString("objective"),inputs.getString("workshopDigest"));
            case "repository.prepare_objective_repair"->ControlRepositoryAcquisition.objectiveRepairRequest(tasks,store,index,digest,inputs.getString("objective"));
            case "repository.invent_mechanism"->ControlRepositoryAcquisition.sourceMechanismRequest(tasks,store,index,digest,inputs.getString("objective"));
            case "repository.explore_behavior"->ControlRepositoryAcquisition.probeRequest(tasks,store,index,digest,inputs.getString("objective"));
            case "repository.maintain"->ControlRepositoryAcquisition.maintenanceRequest(tasks,store,index,digest);
            case "repository.prepare_draft"->ControlRepositoryAcquisition.maintenanceRequest(tasks,store,index,digest).put("reviewedDraftContinuationAuthorized",true);
            case "repository.investigate"->ControlRepositoryAcquisition.maintenanceFocusRequest(tasks,store,index,digest,inputs.getString("objective"));
            case "repository.prepare_focused_draft"->ControlRepositoryAcquisition.maintenanceFocusRequest(tasks,store,index,digest,inputs.getString("objective")).put("reviewedDraftContinuationAuthorized",true);
            case "repository.maintain_entry"->ControlRepositoryAcquisition.maintenanceEntryRequest(tasks,store,index,digest,inputs.getJSONObject("entry"));
            case "repository.contracts"->ControlRepositoryAcquisition.contractsRequest(tasks,store,index,digest,inputs.getJSONObject("entry"));
            case "repository.compute"->ControlRepositoryAcquisition.executionRequest(tasks,store,index,digest,inputs.getJSONObject("entry"),inputs.get("input"));
            default->throw new SecurityException("unregistered_reviewed_local_work");
        };
    }
}
