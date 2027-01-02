package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/** Snapshot-local, read-only view of the existing owner-admitted Work lanes.
 * Do not create a second scheduler or assume every planned lane was admitted. */
final class ControlParallelBundleView {
    record Scope(String project,String digest){
        static Scope of(String project,String digest){return project!=null&&!project.isBlank()&&!"*".equals(project)&&NexusLibraryProtocol.sha(digest)?new Scope(project,digest):null;}
    }
    record View(List<Integer> rows,String objective,int active,int settled,boolean actualOverlap,boolean retainedOverlap){}
    static Scope scope(JSONObject task){
        if(!ElysiumInitiative.visible(task))return null;
        try{
            JSONObject request=task.getJSONObject("request");
            if(!Boolean.TRUE.equals(request.opt("parallelBundleOwnerAdmitted")))return null;
            Scope scope=Scope.of(request.getString("project"),request.getString("parallelBundleDigest"));
            String lane=request.getString("parallelLaneId"),objective=request.getString("parallelOriginalObjective");
            if(scope==null||lane.isBlank()||objective.isBlank()||!NexusLibraryProtocol.sha(request.optString("parallelSourceSnapshotDigest")))return null;
            String expected="parallel-work:"+NexusLibraryProtocol.hash((scope.digest()+"\n"+lane).getBytes(StandardCharsets.UTF_8));
            return expected.equals(task.opt("id"))?scope:null;
        }catch(Exception invalid){return null;}
    }
    static View project(JSONArray tasks,Scope selected){
        if(tasks==null||selected==null)return null;
        String objective=null;ArrayList<Integer> rows=new ArrayList<>();HashMap<String,Integer> ids=new HashMap<>();HashSet<String> activeSources=new HashSet<>();
        int active=0,settled=0;boolean retainedOverlap=false;
        for(int i=tasks.length()-1;i>=0;i--){
            JSONObject task=tasks.optJSONObject(i);
            JSONObject request=task==null?null:task.optJSONObject("request");
            if(request==null||!selected.project().equals(request.opt("project"))||!selected.digest().equals(request.opt("parallelBundleDigest")))continue;
            if(!ElysiumInitiative.visible(task))continue;
            if(!selected.equals(scope(task)))return null;
            String current=request.optString("parallelOriginalObjective"),id=task.optString("id");
            if(objective==null)objective=current;
            else if(!objective.equals(current))return null;
            if(ids.put(id,0)!=null)return null;
            rows.add(i);
            if(Boolean.TRUE.equals(task.opt("workerActive"))){active++;activeSources.add(request.optString("parallelSourceSnapshotDigest"));}
            else if(Set.of("completed","succeeded","failed","cancelled","canceled","blocked").contains(task.optString("status")))settled++;
            JSONArray history=task.optJSONArray("actualParallelWorkerObservations");if(history!=null&&history.length()>0)retainedOverlap=true;
        }
        // Identity collisions must also be detected on withheld or unrelated
        // rows before any actionable card references the original Work ID.
        for(int i=0;i<tasks.length();i++){
            JSONObject task=tasks.optJSONObject(i);if(task==null)continue;String id=task.optString("id");
            if(ids.containsKey(id)&&ids.compute(id,(key,n)->n+1)>1)return null;
        }
        if(rows.isEmpty())return null;
        // Same live-first ordering as Work; keep original task row indices.
        rows.sort((a,b)->{
            JSONObject x=tasks.optJSONObject(a),y=tasks.optJSONObject(b);
            int px=Boolean.TRUE.equals(x.opt("workerActive"))?0:terminal(x)?2:1,py=Boolean.TRUE.equals(y.opt("workerActive"))?0:terminal(y)?2:1;
            int c=Integer.compare(px,py);return c==0?Integer.compare(b,a):c;
        });
        return new View(List.copyOf(rows),objective,active,settled,activeSources.size()>1,retainedOverlap);
    }
    private static boolean terminal(JSONObject task){return Set.of("completed","succeeded","failed","cancelled","canceled","blocked").contains(task.optString("status"));}
}
