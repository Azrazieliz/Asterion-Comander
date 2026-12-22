package com.asterion.control;

import java.util.HashSet;
import java.util.List;

/** Read-only, exact project-source selection for one shared objective.
 * Store only reviewed identities; actual bytes stay in their encrypted owner. */
final class AssistantProjectSelection {
    record Ref(String id,String name,String sha256,long bytes){}
    final String project;
    final List<Ref> refs;
    AssistantProjectSelection(String project,List<Ref> refs){
        if(project==null||project.isBlank()||refs==null||refs.isEmpty())throw new IllegalArgumentException("empty_project_selection");
        HashSet<String> ids=new HashSet<>();
        for(Ref r:refs){
            if(r==null||r.id()==null||!r.id().matches("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")||
                r.name()==null||r.name().isBlank()||r.sha256()==null||!r.sha256().matches("[0-9a-f]{64}")||
                r.bytes()<0||!ids.add(r.id()))throw new IllegalArgumentException("invalid_project_source_selection");
        }
        this.project=project;this.refs=List.copyOf(refs);
    }
    boolean contains(String id){return refs.stream().anyMatch(r->r.id().equals(id));}
    long bytes(){
        long count=0;for(Ref r:refs)count=Math.addExact(count,r.bytes());return count;
    }
    String summary(){return refs.size()+" reviewed project source"+(refs.size()==1?"":"s");}
}
