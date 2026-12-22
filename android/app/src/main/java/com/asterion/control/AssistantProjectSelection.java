package com.asterion.control;

import java.util.HashSet;
import java.util.List;

/** Read-only, exact project-source selection for one shared objective.
 * Store only reviewed identities; actual bytes stay in their encrypted owner. */
final class AssistantProjectSelection {
    record Ref(String id,String name,String sha256,long bytes){}
    record RepositoryRef(String taskId,String name,String snapshotDigest){}
    record WorkRef(String taskId,String name,String resultDigest){}
    final String project;
    final List<Ref> refs;
    final List<RepositoryRef> repositories;
    final List<WorkRef> work;
    AssistantProjectSelection(String project,List<Ref> refs){
        this(project,refs,List.of());
    }
    AssistantProjectSelection(String project,List<Ref> refs,List<RepositoryRef> repositories){
        this(project,refs,repositories,List.of());
    }
    AssistantProjectSelection(String project,List<Ref> refs,List<RepositoryRef> repositories,List<WorkRef> work){
        if(project==null||project.isBlank()||refs==null||repositories==null||work==null||(refs.isEmpty()&&repositories.isEmpty()&&work.isEmpty()))throw new IllegalArgumentException("empty_project_selection");
        HashSet<String> ids=new HashSet<>();
        for(Ref r:refs){
            if(r==null||r.id()==null||!r.id().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||
                r.name()==null||r.name().isBlank()||r.sha256()==null||!r.sha256().matches("[0-9a-f]{64}")||
                r.bytes()<0||!ids.add(r.id()))throw new IllegalArgumentException("invalid_project_source_selection");
        }
        HashSet<String> taskIds=new HashSet<>();
        for(RepositoryRef repository:repositories){
            if(repository==null||repository.taskId()==null||!repository.taskId().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||
                repository.name()==null||repository.name().isBlank()||repository.snapshotDigest()==null||
                !repository.snapshotDigest().matches("[0-9a-f]{64}")||!taskIds.add(repository.taskId()))
                throw new IllegalArgumentException("invalid_repository_selection");
        }
        HashSet<String> workIds=new HashSet<>();
        for(WorkRef selected:work){
            if(selected==null||selected.taskId()==null||!selected.taskId().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||
                selected.name()==null||selected.name().isBlank()||selected.resultDigest()==null||
                !selected.resultDigest().matches("[0-9a-f]{64}")||!workIds.add(selected.taskId()))throw new IllegalArgumentException("invalid_work_selection");
        }
        this.project=project;this.refs=List.copyOf(refs);this.repositories=List.copyOf(repositories);this.work=List.copyOf(work);
    }
    boolean contains(String id){return refs.stream().anyMatch(r->r.id().equals(id));}
    long bytes(){
        long count=0;for(Ref r:refs)count=Math.addExact(count,r.bytes());return count;
    }
    String summary(){
        String documents=refs.isEmpty()?"":refs.size()+" reviewed project source"+(refs.size()==1?"":"s");
        String repos=repositories.isEmpty()?"":repositories.size()+" indexed repositor"+(repositories.size()==1?"y":"ies");
        String workLabel=work.isEmpty()?"":work.size()+" native work result"+(work.size()==1?"":"s");
        return java.util.stream.Stream.of(documents,repos,workLabel).filter(s->!s.isEmpty()).collect(java.util.stream.Collectors.joining(" + "));
    }
}
