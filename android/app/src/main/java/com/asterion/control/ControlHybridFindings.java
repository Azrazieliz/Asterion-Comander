package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;

/** Present exact admitted native findings rather than cluttering Chat or
 * Elysium with raw workflow receipt JSON. Full evidence remains retained. */
final class ControlHybridFindings {
    private ControlHybridFindings(){}
    static String render(JSONObject outputs)throws Exception{
        StringBuilder text=new StringBuilder();
        for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){
            String key=it.next();JSONObject value=outputs.optJSONObject(key);if(value==null)continue;
            if("asterion.control.hybrid-research-comparison/1".equals(value.opt("schema"))&&"completed".equals(value.opt("state"))){
                if(!Boolean.TRUE.equals(value.opt("sameNativeDocumentInterpreter"))||!Boolean.FALSE.equals(value.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized")))throw new SecurityException("exact_native_research_findings_required");
                JSONArray sources=value.getJSONArray("sourceRows"),agreements=value.getJSONArray("agreements"),oppositions=value.getJSONArray("oppositions"),failed=value.getJSONArray("failures");
                if(text.length()>0)text.append("\n\n");text.append("Compared ").append(sources.length()).append(" captured sources; ").append(agreements.length()).append(" agreement groups and ").append(oppositions.length()).append(" opposing claim groups.");
                appendFindings(text,agreements,"Agreement",new String[]{"witnesses"});appendFindings(text,oppositions,"Opposition",new String[]{"affirmedBy","deniedBy"});
                if(failed.length()>0){text.append("\nUnavailable sources: ").append(failed.length()).append('.');for(int i=0;i<Math.min(3,failed.length());i++){JSONObject source=failed.getJSONObject(i);text.append("\n").append(source.optString("url","Unknown source")).append(": ").append(shorten(source.optString("reason","unavailable"),160));}}
                text.append("\nThese are attributed source claims, not independently established truth. Full source and receipt evidence remains in the workflow.");
            }else if("asterion.control.hybrid-foreach-execution/1".equals(value.opt("schema"))&&"completed".equals(value.opt("state"))){
                if(!Boolean.TRUE.equals(value.opt("actualEveryItemExecuted"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized")))throw new SecurityException("exact_collection_execution_required");
                JSONArray records=value.getJSONArray("records");if(records.length()!=value.getInt("itemCount"))throw new SecurityException("collection_result_extent_changed");
                if(text.length()>0)text.append("\n\n");text.append("Executed the native computation for all ").append(records.length()).append(" actual source items. ");
                for(int i=0;i<Math.min(5,records.length());i++){JSONObject record=records.getJSONObject(i);if(!Boolean.TRUE.equals(record.getJSONObject("execution").opt("executionEstablished")))throw new SecurityException("actual_item_execution_required");text.append("\nItem ").append(i+1).append(": ").append(shorten(record.getJSONObject("results").toString(),400));}
                if(records.length()>5)text.append("\nRemaining item results and every exact execution receipt are retained.");
            }
        }
        return text.length()==0?null:text.toString();
    }
    static String renderExecution(JSONObject execution)throws Exception{
        JSONObject outputs=execution.getJSONObject("outputs");String summary=render(outputs);if(summary==null)return null;StringBuilder text=new StringBuilder(summary);boolean mapped=false;
        JSONArray receipts=execution.getJSONArray("receipts");for(int i=0;i<receipts.length();i++){JSONObject row=receipts.getJSONObject(i),receipt=row.getJSONObject("receipt");String kind=row.getString("kind");if("foreach".equals(kind)){mapped=true;continue;}if(mapped&&"native".equals(kind)&&"completed".equals(receipt.opt("state"))&&Boolean.TRUE.equals(receipt.opt("executionEstablished"))&&Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))){JSONObject result=outputs.getJSONObject(row.getString("node"));if(!ControlCognitiveTasks.requestSha256(result).equals(ControlCognitiveTasks.requestSha256(receipt.getJSONObject("results"))))throw new SecurityException("actual_reducer_output_required");text.append("\nCombined native computation result: ").append(shorten(result.toString(),1000));}}
        return text.toString();
    }
    static boolean verifyNode(JSONObject node,JSONObject receipt,JSONObject outputs,JSONArray receipts)throws Exception{
        String kind=node.getString("kind"),id=node.getString("id");JSONObject value=outputs.getJSONObject(id);
        if("research-analysis".equals(kind)){
            if(!"asterion.control.hybrid-research-comparison/1".equals(value.opt("schema"))||!"completed".equals(value.opt("state"))||!Boolean.TRUE.equals(value.opt("sameNativeDocumentInterpreter"))||!Boolean.FALSE.equals(value.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||!receipt.optString("researchDigest").matches("[a-f0-9]{64}"))return false;
            JSONArray expected=node.getJSONArray("sourceNodes"),digestList=value.getJSONArray("sourceReceiptDigests");if(expected.length()!=digestList.length()||!digestList.toString().equals(receipt.getJSONArray("sourceReceiptDigests").toString()))return false;
            java.util.Map<String,JSONObject> original=new java.util.HashMap<>();
            for(int i=0;i<expected.length();i++){String source=expected.getString(i);JSONObject observation=null;for(int j=0;j<receipts.length();j++){JSONObject row=receipts.getJSONObject(j);if(source.equals(row.opt("node")))observation=row.getJSONObject("receipt").optJSONObject("observation");}if(observation==null||!digestList.getString(i).equals(observation.opt("payloadSha256")))return false;original.put(observation.getString("payloadSha256"),observation.getJSONObject("payload"));}
            JSONArray claims=value.getJSONArray("claims");for(int i=0;i<claims.length();i++){JSONObject claim=claims.getJSONObject(i),payload=original.get(claim.getString("sourceReceiptSha256"));if(payload==null)return false;JSONArray sources=payload.optJSONArray("sources");if(sources==null)sources=new JSONArray().put(payload);JSONObject found=null;for(int j=0;j<sources.length();j++){JSONObject r=sources.getJSONObject(j);if(claim.optString("url").equals(r.optString("source_url",r.optString("original_url"))))found=r;}if(found==null)return false;byte[] text=found.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8);JSONArray span=claim.getJSONArray("sourceSpan");int a=span.getInt(0),b=span.getInt(1);if(a<0||b<a||b>text.length||!claim.getString("originalSpan").equals(new String(text,a,b-a,java.nio.charset.StandardCharsets.UTF_8)))return false;}
            return true;
        }
        if("foreach".equals(kind)){
            if(!"asterion.control.hybrid-foreach-execution/1".equals(value.opt("schema"))||!"completed".equals(value.opt("state"))||!Boolean.TRUE.equals(value.opt("actualEveryItemExecuted"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||!Boolean.TRUE.equals(receipt.opt("actualEveryItemExecuted"))||!receipt.optString("foreachDigest").matches("[a-f0-9]{64}")||!node.optString("sourceNode").equals(value.optString("sourceNode"))||!node.optString("sourceNode").equals(receipt.optString("sourceNode"))||!value.optString("collectionDigest").equals(receipt.optString("collectionDigest")))return false;
            Object source=pointer(outputs.get(node.getString("sourceNode")),value.getString("collectionPath"));if(!(source instanceof JSONArray array))return false;
            if(node.isNull("collectionPath")){JSONObject witness=value.optJSONObject("selectionEvidence"),receiptWitness=receipt.optJSONObject("selectionEvidence");if(witness==null||receiptWitness==null||!java.util.Set.of("unique-compatible-actual-collection","owner-clarified-original-collection").contains(witness.optString("selectionBasis"))||!value.optString("collectionPath").equals(witness.optString("path"))||!value.optString("collectionDigest").equals(witness.optString("collectionDigest"))||!ControlCognitiveTasks.requestSha256(witness).equals(ControlCognitiveTasks.requestSha256(receiptWitness)))return false;if("owner-clarified-original-collection".equals(witness.opt("selectionBasis"))){JSONObject clarification=witness.optJSONObject("ownerClarificationEvidence");if(clarification==null||!Boolean.TRUE.equals(clarification.opt("originalAuthorityUnchanged"))||!Boolean.FALSE.equals(clarification.opt("additionalConnectorInvocationAuthorized"))||!value.optString("collectionPath").equals(clarification.optString("collectionPath")))return false;}}
            else if(!node.optString("collectionPath").equals(value.optString("collectionPath")))return false;
            JSONArray records=value.getJSONArray("records"),results=value.getJSONArray("results");if(array.length()!=records.length()||records.length()!=results.length()||records.length()!=value.getInt("itemCount")||records.length()!=receipt.getInt("itemCount"))return false;
            java.util.HashSet<String> requests=new java.util.HashSet<>();String skill=node.getJSONObject("capsule").getString("digest");for(int i=0;i<records.length();i++){JSONObject record=records.getJSONObject(i),execution=record.getJSONObject("execution");if(record.getInt("index")!=i||!skill.equals(execution.optString("skillDigest"))||!"completed".equals(execution.opt("state"))||!Boolean.TRUE.equals(execution.opt("executionEstablished"))||!Boolean.FALSE.equals(execution.opt("externalEffectsAuthorized"))||!requests.add(execution.getString("requestId"))||!ControlCognitiveTasks.requestSha256(record.getJSONObject("results")).equals(ControlCognitiveTasks.requestSha256(execution.getJSONObject("results")))||!ControlCognitiveTasks.requestSha256(record.getJSONObject("results")).equals(ControlCognitiveTasks.requestSha256(results.getJSONObject(i))))return false;}
            return true;
        }
        return false;
    }
    private static Object pointer(Object value,String path)throws Exception{
        if(path.isEmpty())return value;if(!path.startsWith("/"))return null;
        for(String raw:path.substring(1).split("/",-1)){String key=raw.replace("~1","/").replace("~0","~");if(value instanceof JSONObject object)value=object.get(key);else if(value instanceof JSONArray array)value=array.get(Integer.parseInt(key));else return null;}return value;
    }
    private static void appendFindings(StringBuilder text,JSONArray findings,String label,String[] groups)throws Exception{
        for(int i=0;i<Math.min(3,findings.length());i++){
            JSONObject row=findings.getJSONObject(i);text.append("\n").append(label).append(":");
            for(String group:groups){JSONArray witnesses=row.getJSONArray(group);for(int j=0;j<Math.min(3,witnesses.length());j++){JSONObject witness=witnesses.getJSONObject(j);text.append("\n• ").append(shorten(witness.getString("originalSpan"),240)).append(" (").append(witness.getString("url")).append(")");}}
        }
        if(findings.length()>3)text.append("\nAdditional exact ").append(label.toLowerCase(java.util.Locale.ROOT)).append(" findings retained.");
    }
    private static String shorten(String text,int max){return text.length()<=max?text:text.substring(0,max)+"…";}
}
