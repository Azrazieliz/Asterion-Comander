package com.asterion.control;

/** One transient owner-authored edit of an exact completed Chat artifact.
 * It does not modify the source answer, approve an action or send a turn. */
final class AssistantArtifactEdit {
    final AssistantConversation owner;
    final AssistantConversation.Message source;
    final AssistantArtifact original;
    private final String project,answer,originalText;
    private String draft,preserved;
    AssistantArtifactEdit(AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact original){
        this.owner=owner;this.source=source;this.original=original;
        project=owner.project;answer=source.text;originalText=original.editableText();
        draft=preserved=originalText;
        if(!current(owner))throw new IllegalStateException("artifact_editor_source_changed");
    }
    boolean current(AssistantConversation visible){
        return owner==visible&&project.equals(owner.project)&&owner.messages.contains(source)&&"assistant".equals(source.role)&&
            "completed".equals(source.state)&&answer.equals(source.text);
    }
    boolean sameOriginal(AssistantConversation visible,AssistantConversation.Message message,AssistantArtifact artifact){
        return current(visible)&&source==message&&original.same(artifact);
    }
    String text(){return draft;}
    void replace(String value){if(value==null)throw new IllegalArgumentException("artifact_draft");draft=value;}
    void reset(){draft=originalText;}
    boolean unsaved(){return !draft.equals(preserved);}
    AssistantArtifact copy(){return original.editedCopy(draft);}
    void markPreserved(AssistantArtifact saved){
        try{if(saved.ownerEdited&&copy().same(saved))preserved=draft;}
        catch(IllegalArgumentException incomplete){/* A newer draft may not fit the export admission. */}
    }
    String appendTo(String prior,AssistantArtifact copy){
        if(!copy.ownerEdited||!copy().same(copy))throw new IllegalStateException("artifact_draft_changed");
        String divider=prior.isEmpty()?"":"\n\n";
        // Show the exact owner-authored text in the composer, with identity.
        // The owner adds instructions and explicitly sends if desired.
        return prior+divider+"Owner-edited artifact copy: "+copy.filename+"\nSHA-256: "+copy.digest()+
            "\nText ("+copy.size()+" UTF-8 bytes):\n"+draft;
    }
}
