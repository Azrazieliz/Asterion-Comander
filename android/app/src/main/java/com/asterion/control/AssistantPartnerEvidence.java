package com.asterion.control;

import org.json.JSONObject;

/** Receipt projection is local, typed and intentionally narrower than Binder output.
 * The provider is authoritative for its own observation, not independent proof of
 * completion. Free-form provider text, paths, account identifiers and payloads
 * must not become model instructions or persistent history. */
final class AssistantPartnerEvidence {
    private AssistantPartnerEvidence(){}
    private static void scalars(JSONObject from,JSONObject to,String... keys)throws Exception{
        if(from==null)return;
        for(String key:keys){
            Object value=from.opt(key);
            // The partner schema distinguishes facts from counters. A truthy
            // integer is not a verified engine, and a boolean is not a size.
            boolean flag=switch(key){
                case "process_response_verified","engine_telemetry_available","engine_queue_state_verified",
                     "models_available_verified","private_files_read","database_present","stored_queue_counts_verified",
                     "live_workers_verified","stored_work_counts_verified","work_execution_now_verified",
                     "model_loaded_verified","inference_available_to_control","model_download_active_verified",
                     "indexed","index_building","complete_for_index_generation","has_more" -> true;
                default -> false;
            };
            if(flag){if(value instanceof Boolean)to.put(key,value);}
            else if((value instanceof Integer||value instanceof Long)&&((Number)value).longValue()>=0)
                to.put(key,value);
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
    // Durable work and Chat use the same output projection. Neither a
    // successful Binder call nor a local retained status is provider proof.
    static JSONObject durable(String pkg,String action,String id,JSONObject envelope)throws Exception{
        JSONObject summary=new JSONObject().put("package",pkg).put("action",action).put("request_id",id)
            .put("receipt_bound",false).put("status","outcome_unknown");
        if(envelope==null||!id.equals(envelope.opt("request_id"))||!pkg.equals(envelope.opt("package"))||
            (envelope.has("action")&&!action.equals(envelope.opt("action"))))return summary;
        JSONObject receipt=envelope.optJSONObject("result");
        if(receipt==null||!(receipt.opt("ok") instanceof Boolean ok)||!ok.equals(envelope.opt("ok"))||
            !(receipt.opt("status") instanceof String state)||!state.equals(envelope.opt("status"))||
            !id.equals(receipt.opt("request_id"))||!PartnerDispatchPolicy.validReceipt(ok,state)||
            (receipt.has("package")&&!pkg.equals(receipt.opt("package")))||
            (receipt.has("action")&&!action.equals(receipt.opt("action"))))return summary;
        summary.put("status",state).put("ok",ok).put("receipt_bound",true);
        String data=capture(pkg,action,id,envelope);
        if(!data.isEmpty())summary.put("metadata",new JSONObject(data));
        return summary;
    }
    static String capture(AssistantActionRecord record,JSONObject envelope)throws Exception{
        return capture(record.appPackage,record.action,record.requestId,envelope);
    }
    static String capture(String pkg,String action,String requestId,JSONObject envelope)throws Exception{
        if(envelope==null||!Boolean.TRUE.equals(envelope.opt("ok"))||
            !requestId.equals(envelope.opt("request_id"))||!pkg.equals(envelope.opt("package"))||
            (envelope.has("action")&&!action.equals(envelope.opt("action")))||!"completed".equals(envelope.opt("status")))return "";
        JSONObject receipt=envelope.optJSONObject("result");
        if(receipt==null||!Boolean.TRUE.equals(receipt.opt("ok"))||!"completed".equals(receipt.opt("status"))||
            !requestId.equals(receipt.opt("request_id"))||
            (receipt.has("package")&&!pkg.equals(receipt.opt("package")))||
            (receipt.has("action")&&!action.equals(receipt.opt("action"))))return "";
        JSONObject result=new JSONObject();
        if("status".equals(action)||"diagnostics.summary".equals(action)||
           "models.status".equals(action)){
            JSONObject e=receipt.optJSONObject("evidence");
            if(e==null||!pkg.equals(e.optString("package")))return "";
            scalars(e,result,"version_code","android_sdk","process_response_verified","process_heap_used_bytes",
                "process_pss_kb","engine_telemetry_available","engine_queue_state_verified",
                "models_available_verified","private_files_read","android_historical_exits_count");
            nested(e,result,"videoflow","database_present","stored_queue_counts_verified","live_workers_verified",
                "items_counted","last_persisted_update_ms");
            nested(e,result,"workmanager","database_present","stored_work_counts_verified",
                "work_execution_now_verified","total_records");
            nested(e,result,"model_storage","installed_gguf_count","installed_bytes","model_loaded_verified",
                "inference_available_to_control","model_download_active_verified");
        }else if("rounder.inventory.meta".equals(action)){
            JSONObject e=receipt.optJSONObject("result");
            if(e==null||!"completed".equals(e.optString("status")))return "";
            scalars(e,result,"entries","folders","files","total_file_bytes","indexed","index_building",
                "complete_for_index_generation");
        }else if("rounder.inventory.page".equals(action)){
            JSONObject e=receipt.optJSONObject("result");
            if(e==null||!"completed".equals(e.optString("status")))return "";
            scalars(e,result,"count","has_more");
        }
        if(result.length()==0)return "";
        JSONObject projection=new JSONObject().put("observed_at_ms",System.currentTimeMillis())
            .put("scope","provider_reported_metadata_only").put("values",result);
        // Keep OS evidence separate from the provider's self-report. Do not
        // read a look-alike field from receipt or evidence. No version check
        // verifies a transfer, process health, or arbitrary generated output.
        Object os=envelope.opt("control_installed_version_code"),reported=result.opt("version_code");
        if((os instanceof Long||os instanceof Integer)&&((Number)os).longValue()>=0&&reported instanceof Number)
            projection.put("installation_check",new JSONObject().put("source","android_package_manager")
                .put("installed_version_code",os).put("matches_provider",((Number)os).longValue()==((Number)reported).longValue()));
        String data=projection.toString();
        return data.length()<=3000?data:"";
    }
}
