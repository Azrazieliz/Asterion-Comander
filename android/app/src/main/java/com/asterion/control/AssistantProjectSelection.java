package com.asterion.control;

import java.util.HashSet;
import java.util.List;

/** Read-only, exact project-source selection for one shared objective.
 * Store only reviewed identities; actual bytes stay in their encrypted owner. */
final class AssistantProjectSelection {
    record Ref(String id,String name,String sha256,long bytes){}
    record RepositoryRef(String taskId,String name,String snapshotDigest){}
    record WorkRef(String taskId,String name,String resultDigest,String modelRevision){
        WorkRef(String taskId,String name,String resultDigest){this(taskId,name,resultDigest,"");}
        boolean modelSelected(){return modelRevision!=null&&!modelRevision.isEmpty();}
    }
    final String project;
    final List<Ref> refs;
    // Explicitly reviewed Browser Research sources remain in their original owner.
    final List<Ref> captures;
    final List<RepositoryRef> repositories;
    final List<WorkRef> work;
    AssistantProjectSelection(String project,List<Ref> refs){
        this(project,refs,List.of());
    }
    AssistantProjectSelection(String project,List<Ref> refs,List<RepositoryRef> repositories){
        this(project,refs,repositories,List.of());
    }
    AssistantProjectSelection(String project,List<Ref> refs,List<RepositoryRef> repositories,List<WorkRef> work){this(project,refs,repositories,work,List.of());}
    AssistantProjectSelection(String project,List<Ref> refs,List<RepositoryRef> repositories,List<WorkRef> work,List<Ref> captures){
        if(project==null||project.isBlank()||refs==null||repositories==null||work==null||captures==null||(refs.isEmpty()&&repositories.isEmpty()&&work.isEmpty()&&captures.isEmpty()))throw new IllegalArgumentException("empty_project_selection");
        HashSet<String> ids=new HashSet<>();
        for(Ref r:refs){
            if(r==null||r.id()==null||!r.id().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||
                r.name()==null||r.name().isBlank()||r.sha256()==null||!r.sha256().matches("[0-9a-f]{64}")||
                r.bytes()<0||!ids.add(r.id()))throw new IllegalArgumentException("invalid_project_source_selection");
        }
        HashSet<String> captureIds=new HashSet<>();
        for(Ref r:captures){if(r==null||r.id()==null||!r.id().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||r.name()==null||r.name().isBlank()||r.sha256()==null||!r.sha256().matches("[0-9a-f]{64}")||r.bytes()<0||!captureIds.add(r.id()))throw new IllegalArgumentException("invalid_browser_capture_selection");}
        HashSet<String> taskIds=new HashSet<>();
        for(RepositoryRef repository:repositories){
            if(repository==null||!ControlTaskIdentity.valid(repository.taskId())||
                repository.name()==null||repository.name().isBlank()||repository.snapshotDigest()==null||
                !repository.snapshotDigest().matches("[0-9a-f]{64}")||!taskIds.add(repository.taskId()))
                throw new IllegalArgumentException("invalid_repository_selection");
        }
        HashSet<String> workIds=new HashSet<>();int modelCount=0;
        for(WorkRef selected:work){
            if(selected==null||!ControlTaskIdentity.valid(selected.taskId())||
                selected.name()==null||selected.name().isBlank()||selected.resultDigest()==null||
                !selected.resultDigest().matches("[0-9a-f]{64}")||!workIds.add(selected.taskId())||selected.modelRevision()==null||
                selected.modelSelected()&&!selected.modelRevision().matches("[0-9a-f]{64}"))throw new IllegalArgumentException("invalid_work_selection");
            if(selected.modelSelected()&&++modelCount>1)throw new IllegalArgumentException("multiple_reviewed_native_models");
        }
        this.project=project;this.refs=List.copyOf(refs);this.captures=List.copyOf(captures);this.repositories=List.copyOf(repositories);this.work=List.copyOf(work);
    }
    AssistantProjectSelection withoutNativeModel(){
        java.util.ArrayList<WorkRef> ordinary=new java.util.ArrayList<>();for(WorkRef row:work)if(!row.modelSelected())ordinary.add(row);
        return refs.isEmpty()&&captures.isEmpty()&&repositories.isEmpty()&&ordinary.isEmpty()?null:new AssistantProjectSelection(project,refs,repositories,ordinary,captures);
    }
    /** Attach both exact snapshots and the assessed revision receipt as
     * independent evidence, without replacing an earlier selection/draft. */
    static AssistantProjectSelection isolatedDraft(String project,String originalGoal,org.json.JSONObject draft)throws Exception{
        if(draft==null||originalGoal==null||originalGoal.isBlank()||!"asterion.control.reviewed-draft-progress/1".equals(draft.opt("schema"))||
            !Boolean.TRUE.equals(draft.opt("reviewable"))||!Boolean.FALSE.equals(draft.opt("publicationAuthorized"))||
            !originalGoal.equals(draft.opt("originalGoalRoot")))throw new SecurityException("isolated_draft_scope_changed");
        org.json.JSONObject base=draft.getJSONObject("base"),candidate=draft.getJSONObject("candidate"),assembly=draft.getJSONObject("assembly");
        if(base.getString("taskId").equals(candidate.getString("taskId"))||base.getString("snapshotDigest").equals(candidate.getString("snapshotDigest"))||
            !assembly.getString("taskId").equals(draft.opt("assemblyTaskId")))throw new SecurityException("isolated_draft_identity_changed");
        return new AssistantProjectSelection(project,List.of(),List.of(
            new RepositoryRef(base.getString("taskId"),base.getString("name"),base.getString("snapshotDigest")),
            new RepositoryRef(candidate.getString("taskId"),candidate.getString("name"),candidate.getString("snapshotDigest"))),List.of(
            new WorkRef(assembly.getString("taskId"),assembly.getString("name"),assembly.getString("resultDigest"))));
    }
    static AssistantProjectSelection combine(AssistantProjectSelection first,AssistantProjectSelection second){
        if(first==null)return second;if(second==null)return first;
        if(!first.project.equals(second.project))throw new SecurityException("pinned_project_selection_scope");
        java.util.LinkedHashMap<String,Ref> docs=new java.util.LinkedHashMap<>();
        java.util.LinkedHashMap<String,Ref> captures=new java.util.LinkedHashMap<>();
        java.util.LinkedHashMap<String,RepositoryRef> repos=new java.util.LinkedHashMap<>();
        java.util.LinkedHashMap<String,WorkRef> work=new java.util.LinkedHashMap<>();
        for(AssistantProjectSelection selection:new AssistantProjectSelection[]{first,second}){
            for(Ref row:selection.refs){
                Ref previous=docs.putIfAbsent(row.id(),row);
                if(previous!=null&&(!previous.sha256().equals(row.sha256())||previous.bytes()!=row.bytes()))throw new SecurityException("pinned_source_revision_conflict");
            }
            for(Ref row:selection.captures){Ref previous=captures.putIfAbsent(row.id(),row);if(previous!=null&&(!previous.sha256().equals(row.sha256())||previous.bytes()!=row.bytes()))throw new SecurityException("pinned_capture_revision_conflict");}
            for(RepositoryRef row:selection.repositories){
                RepositoryRef previous=repos.putIfAbsent(row.taskId(),row);
                if(previous!=null&&!previous.snapshotDigest().equals(row.snapshotDigest()))throw new SecurityException("pinned_repository_revision_conflict");
            }
            for(WorkRef row:selection.work){
                WorkRef previous=work.putIfAbsent(row.taskId(),row);
                if(previous!=null){
                    if(!previous.resultDigest().equals(row.resultDigest())||previous.modelSelected()&&row.modelSelected()&&!previous.modelRevision().equals(row.modelRevision()))
                        throw new SecurityException("pinned_work_revision_conflict");
                    if(row.modelSelected())work.put(row.taskId(),row);
                }
            }
        }
        return new AssistantProjectSelection(first.project,List.copyOf(docs.values()),List.copyOf(repos.values()),List.copyOf(work.values()),List.copyOf(captures.values()));
    }
    boolean contains(String id){return refs.stream().anyMatch(r->r.id().equals(id))||captures.stream().anyMatch(r->r.id().equals(id));}
    long bytes(){
        long count=0;for(Ref r:refs)count=Math.addExact(count,r.bytes());for(Ref r:captures)count=Math.addExact(count,r.bytes());return count;
    }
    String summary(){
        String documents=refs.isEmpty()?"":refs.size()+" reviewed project source"+(refs.size()==1?"":"s");
        String repos=repositories.isEmpty()?"":repositories.size()+" indexed repositor"+(repositories.size()==1?"y":"ies");
        long count=work.stream().filter(r->!r.modelSelected()).count();
        String workLabel=count==0?"":count+" native work result"+(count==1?"":"s");
        String model=work.stream().anyMatch(WorkRef::modelSelected)?"1 reviewed acquired model":"";
        String captureLabel=captures.isEmpty()?"":captures.size()+" reviewed browser capture"+(captures.size()==1?"":"s");
        return java.util.stream.Stream.of(documents,captureLabel,repos,workLabel,model).filter(s->!s.isEmpty()).collect(java.util.stream.Collectors.joining(" + "));
    }
}
