package com.asterion.control;

/** A transient history view, not a saved source or a grant to reuse it.
 * Project equality is deliberately exact and case-sensitive; free text search
 * remains optional within the reviewed scope. No second project database. */
record AssistantHistoryScope(String project) {
    static AssistantHistoryScope all(){return new AssistantHistoryScope(null);}
    static AssistantHistoryScope exact(String project){
        if(!validProject(project))throw new IllegalArgumentException("invalid_history_project");
        return new AssistantHistoryScope(project);
    }
    AssistantHistoryScope {
        if(project!=null&&!validProject(project))throw new IllegalArgumentException("invalid_history_project");
    }
    static boolean validProject(String name){return name!=null&&!name.isBlank()&&name.matches("[A-Za-z0-9_. -]{1,80}");}
    boolean exact(){return project!=null;}
    boolean includes(String storedProject){return project==null||project.equals(storedProject);}
    boolean matches(String storedProject,String title,String lowerTerm){
        return includes(storedProject)&&(lowerTerm.isEmpty()||(title+" "+storedProject).toLowerCase(java.util.Locale.ROOT).contains(lowerTerm));
    }
    String label(){return exact()?project:"All projects";}
    String newProject(){return exact()?project:"General";}
    static AssistantHistoryScope initial(String current){return validProject(current)&&!"General".equals(current)?exact(current):all();}
}
