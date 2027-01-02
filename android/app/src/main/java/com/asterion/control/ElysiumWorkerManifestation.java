package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;

/** A display-only binding to one actual reviewed scheduler invocation. Not a
 * worker, an independent intelligence, or permission to operate that worker. */
final class ElysiumWorkerManifestation {
    static final String EXTRA="com.asterion.control.elysium.WORKER_REVIEW";
    record Pin(String taskId,long created,long attempt,String project,String conversation,String bundle,String lane,String source,String requestDigest){
        static Pin active(JSONObject row){
            try{
                if(!ElysiumInitiative.visible(row)||!Boolean.TRUE.equals(row.opt("workerActive"))||
                    !"running".equals(row.opt("status"))||!row.optString("requestedControl").isEmpty())return null;
                JSONObject request=row.optJSONObject("request");
                if(request==null||!Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted")))return null;
                String task=row.getString("id"),bundle=request.getString("parallelBundleDigest"),lane=request.getString("parallelLaneId"),source=request.getString("parallelSourceSnapshotDigest"),project=request.getString("project");
                long created=row.getLong("createdAt"),attempt=row.getLong("attempts");
                if(task.isBlank()||project.isBlank()||lane.isBlank()||created<=0||attempt<=0||
                    !NexusLibraryProtocol.sha(bundle)||!NexusLibraryProtocol.sha(source))return null;
                String conversation=request.optString("conversation_id",request.optString("conversationId",""));
                return new Pin(task,created,attempt,project,conversation,bundle,lane,source,ControlCognitiveTasks.requestSha256(request));
            }catch(Exception invalid){return null;}
        }
        int index(JSONObject snapshot,boolean requireActive){
            if(snapshot==null||snapshot.has("error"))return -1;
            JSONArray rows=snapshot.optJSONArray("tasks");if(rows==null)return -1;
            int index=-1;for(int i=0;i<rows.length();i++){
                JSONObject row=rows.optJSONObject(i);if(row==null||!taskId.equals(row.opt("id")))continue;
                if(index>=0)return -1;index=i;
            }
            if(index<0)return -1;JSONObject row=rows.optJSONObject(index);
            if(requireActive)return equals(active(row))?index:-1;
            try{
                if(!ElysiumInitiative.visible(row)||created!=row.getLong("createdAt")||attempt!=row.getLong("attempts"))return -1;
                JSONObject request=row.getJSONObject("request");
                return project.equals(request.opt("project"))&&bundle.equals(request.opt("parallelBundleDigest"))&&lane.equals(request.opt("parallelLaneId"))&&source.equals(request.opt("parallelSourceSnapshotDigest"))&&Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted"))&&requestDigest.equals(ControlCognitiveTasks.requestSha256(request))?index:-1;
            }catch(Exception unavailable){return -1;}
        }
    }
    record Choice(Pin pin,String title){}
    static List<Choice> choices(JSONObject snapshot,String project,String conversation){
        List<Choice> choices=new ArrayList<>();JSONArray rows=snapshot==null?null:snapshot.optJSONArray("tasks");if(rows==null)return choices;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.optJSONObject(i);Pin pin=Pin.active(row);
            if(pin!=null&&pin.project.equals(project)&&(pin.conversation.isEmpty()||pin.conversation.equals(conversation))&&pin.index(snapshot,true)==i)choices.add(new Choice(pin,row.optString("objective","Reviewed Work lane")));}
        return choices;
    }
    // Process-only opaque single-use navigation. No source body or action
    // grant is persisted in the Intent. An expired/replaced handoff is inert.
    private record Pending(String token,Pin pin,long expires){}
    private static Pending pending;
    static synchronized String offer(Pin pin){
        String token=java.util.UUID.randomUUID().toString();
        pending=new Pending(token,pin,android.os.SystemClock.elapsedRealtime()+30_000);return token;
    }
    static synchronized Pin claim(String token){
        Pending exact=pending;if(exact==null||!exact.token.equals(token))return null;pending=null;
        return android.os.SystemClock.elapsedRealtime()<exact.expires?exact.pin:null;
    }
    static synchronized void revoke(String token){if(pending!=null&&pending.token.equals(token))pending=null;}
}
