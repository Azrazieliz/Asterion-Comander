package com.asterion.control;

import org.json.JSONObject;

/** Receipt projection is local, typed and intentionally narrower than Binder output.
 * The provider is authoritative for its own observation, not independent proof of
 * completion. Free-form provider text, paths, account identifiers and payloads
 * must not become model instructions or persistent history. */
final class AssistantPartnerEvidence {
    private AssistantPartnerEvidence(){}
    /** AppBridge has already authenticated signer and durable authority.
     * This second fence prevents unbound outer statuses or stale replies from
     * being promoted to provider observations in Chat/Work history. */
    static JSONObject exact(AssistantActionRecord record,JSONObject envelope){
        if(envelope==null||!record.requestId.equals(envelope.opt("request_id"))||
            !record.appPackage.equals(envelope.opt("package")))return null;
        Object state=envelope.opt("status"),ok=envelope.opt("ok");
        JSONObject receipt=envelope.optJSONObject("result");
        if(!(state instanceof String)||!(ok instanceof Boolean)||receipt==null||
            !state.equals(receipt.opt("status"))||!ok.equals(receipt.opt("ok"))||
            !PartnerDispatchPolicy.validReceipt((Boolean)ok,(String)state)||
            !record.requestId.equals(receipt.opt("request_id"))||
            !PartnerDispatchPolicy.matchingOptionalReceiptField(record.appPackage,receipt.has("package"),receipt.opt("package"))||
            !PartnerDispatchPolicy.matchingOptionalReceiptField(record.action,receipt.has("action"),receipt.opt("action")))return null;
        if(!((Boolean)ok)&&!PartnerDispatchPolicy.terminal((String)state))return null;
        return receipt;
    }
    /** Older histories included an outer status without exact nested
     * request proof. It must not be retroactively certified or prevent
     * reconciliation of a fresh bound result. */
    static String boundStatus(AssistantActionRecord record){
        try{
            JSONObject data=new JSONObject(record.data);
            if("exact_request_receipt_v2".equals(data.opt("binding"))&&record.observation.equals(data.opt("last_bound_status")))
                return record.observation;
        }catch(Exception invalid){}
        return "outcome_unknown";
    }
    static AssistantActionRecord observe(AssistantActionRecord record,JSONObject envelope)throws Exception{
        JSONObject receipt=exact(record,envelope);
        if(receipt==null){
            // Preserve a previously bound terminal/progress result as
            // historical, not a fresh provider response. The check itself
            // is separately marked unavailable in a bounded projection.
            return record.withData(checkData(record,"unconfirmed"));
        }
        String state=receipt.getString("status");
        if(!PartnerDispatchPolicy.canObserve(boundStatus(record),state))
            return record.withData(checkData(record,"conflicting"));
        String data=capture(record, envelope);
        AssistantActionRecord next=record.observed(state);
        JSONObject fresh=data.isEmpty()?new JSONObject().put("scope","provider_reported_metadata_only"):new JSONObject(data);
        fresh.put("binding","exact_request_receipt_v2").put("last_check","confirmed").put("last_bound_status",state)
            .put("checked_at_ms",System.currentTimeMillis());
        // Retain prior typed values only if they were bound to exactly
        // this same status and the new receipt has no replacement values.
        if(!fresh.has("values")&&state.equals(boundStatus(record))){
            JSONObject prior=new JSONObject(record.data);
            if(prior.optJSONObject("values")!=null&&prior.opt("observed_at_ms") instanceof Number)
                fresh.put("values",prior.getJSONObject("values")).put("observed_at_ms",prior.get("observed_at_ms"));
        }
        if(fresh.toString().length()>3000){fresh.remove("values");fresh.remove("observed_at_ms");}
        return next.withData(fresh.toString());
    }
    private static String checkData(AssistantActionRecord record,String status)throws Exception{
        JSONObject previous;
        try{previous=record.data.isEmpty()?new JSONObject():new JSONObject(record.data);}
        catch(Exception malformed){previous=new JSONObject();}
        // Legacy stored metadata remains historical; do not allow arbitrary
        // new provider fields to enter the evidence via this recovery path.
        String bound=boundStatus(record);
        JSONObject next=new JSONObject().put("scope","provider_reported_metadata_only")
            .put("last_check",status).put("checked_at_ms",System.currentTimeMillis());
        if(!"outcome_unknown".equals(bound)){
            next.put("binding","exact_request_receipt_v2").put("last_bound_status",bound);
            JSONObject values=previous.optJSONObject("values");
            if(values!=null&&previous.opt("observed_at_ms") instanceof Number)
                next.put("values",values).put("observed_at_ms",previous.get("observed_at_ms"));
        }else{
            next.put("historical_unbound_status",record.observation);
            // Preserve the old bounded projection as explicitly legacy
            // metadata, never as current or exact provider evidence.
            JSONObject values=previous.optJSONObject("legacy_values");
            if(values==null)values=previous.optJSONObject("values");
            if(values!=null)next.put("legacy_values",values);
        }
        if(next.toString().length()>3000){next.remove("values");next.remove("legacy_values");next.remove("observed_at_ms");}
        return next.toString();
    }
    private static void scalars(JSONObject from,JSONObject to,String... keys)throws Exception{
        if(from==null)return;
        for(String key:keys){
            Object value=from.opt(key);
            if(value instanceof Boolean)to.put(key,value);
            else if(value instanceof Number){
                double number=((Number)value).doubleValue();
                if(Double.isFinite(number)&&number>=0)to.put(key,value);
            }
        }
    }
    private static void nested(JSONObject from,JSONObject to,String key,String... fields)throws Exception{
        JSONObject source=from.optJSONObject(key);
        if(source==null)return;
        JSONObject out=new JSONObject();scalars(source,out,fields);
        JSONObject counts=source.optJSONObject("counts");
        if(counts!=null){
            JSONObject safe=new JSONObject();
            scalars(counts,safe,"queued","running","completed","failed","cancelled","paused",
                "ENQUEUED","RUNNING","SUCCEEDED","FAILED","BLOCKED","CANCELLED",
                "enqueued","succeeded","blocked","pending","downloading");
            if(safe.length()>0)out.put("counts",safe);
        }
        if(out.length()>0)to.put(key,out);
    }
    static String capture(AssistantActionRecord record,JSONObject envelope)throws Exception{
        JSONObject receipt=exact(record,envelope);
        if(receipt==null||!Boolean.TRUE.equals(receipt.opt("ok"))||!"completed".equals(receipt.opt("status")))return "";
        JSONObject result=new JSONObject();
        if("status".equals(record.action)||"diagnostics.summary".equals(record.action)||
           "models.status".equals(record.action)){
            JSONObject e=receipt.optJSONObject("evidence");
            if(e==null||!record.appPackage.equals(e.optString("package")))return "";
            scalars(e,result,"version_code","android_sdk","process_response_verified","process_heap_used_bytes",
                "process_pss_kb","engine_telemetry_available","engine_queue_state_verified",
                "models_available_verified","private_files_read","android_historical_exits_count");
            nested(e,result,"videoflow","database_present","stored_queue_counts_verified","live_workers_verified",
                "items_counted","last_persisted_update_ms");
            nested(e,result,"workmanager","database_present","stored_work_counts_verified",
                "work_execution_now_verified","total_records");
            nested(e,result,"model_storage","installed_gguf_count","installed_bytes","model_loaded_verified",
                "inference_available_to_control","model_download_active_verified");
        }else if("rounder.inventory.meta".equals(record.action)){
            JSONObject e=receipt.optJSONObject("result");
            if(e==null||!"completed".equals(e.optString("status")))return "";
            scalars(e,result,"entries","folders","files","total_file_bytes","indexed","index_building",
                "complete_for_index_generation");
        }else if("rounder.inventory.page".equals(record.action)){
            JSONObject e=receipt.optJSONObject("result");
            if(e==null||!"completed".equals(e.optString("status")))return "";
            scalars(e,result,"count","has_more");
        }
        if(result.length()==0)return "";
        String data=new JSONObject().put("observed_at_ms",System.currentTimeMillis())
            .put("scope","provider_reported_metadata_only").put("values",result).toString();
        return data.length()<=3000?data:"";
    }
}
