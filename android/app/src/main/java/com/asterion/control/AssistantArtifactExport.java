package com.asterion.control;

/** A document picker result is evidence for one exact source answer and artifact. */
final class AssistantArtifactExport {
    enum Outcome { CANCELLED, REFUSED, VERIFIED, UNVERIFIED }
    private static final int FIRST_REQUEST=0x3000,LAST_REQUEST=0x3fff;
    private static final java.util.concurrent.atomic.AtomicInteger NEXT_REQUEST=
        new java.util.concurrent.atomic.AtomicInteger(FIRST_REQUEST);
    static final class Attempt {
        final int requestCode;
        final AssistantArtifact artifact;
        private final AssistantConversation owner;
        private final AssistantConversation.Message source;
        private final String sourceText,sourceState,sourceVisualReceipt,artifactSha256,publicationChoiceReceipt,project;
        private final org.json.JSONObject originalPublication;
        final boolean publication,draft,localOffice,localVisual,localSkill;
        Attempt(int requestCode,AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact artifact,boolean publication){
            this.requestCode=requestCode;this.owner=owner;this.source=source;this.artifact=artifact;this.sourceText=source.text;this.sourceState=source.state;this.project=owner.project;
            this.sourceVisualReceipt=source.nativeVisual==null?"":source.nativeVisual.toString();this.originalPublication=source.nativePublication;this.publication=publication;this.localOffice=publication&&AssistantNativeOfficePublication.supports(source.nativePublication);this.localVisual=publication&&AssistantNativeVisualDocumentPublication.supports(source.nativePublication);this.localSkill=publication&&AssistantNativeSkillPublication.supports(source.nativePublication);this.draft=publication&&(localOffice||localVisual||localSkill||!"completed".equals(sourceState));this.artifactSha256=artifact.digest();
            String bound="";if(publication)for(var choice:AssistantNativePublication.choices(source))if(choice.filename().equals(artifact.filename)&&choice.mime().equals(artifact.mime)&&choice.sha256().equals(artifactSha256)){bound=choice.receiptDigest();break;}
            this.publicationChoiceReceipt=bound;
        }
        boolean belongsTo(AssistantConversation visible){
            if(owner!=visible||(artifact.ownerEdited||localSkill)&&!project.equals(visible.project)||!visible.messages.contains(source)||!sourceState.equals(source.state)||!sourceText.equals(source.text)||!artifactSha256.equals(artifact.digest())||
                !sourceVisualReceipt.equals(source.nativeVisual==null?"":source.nativeVisual.toString()))return false;
            if(!publication)return "completed".equals(source.state)&&originalPublication==source.nativePublication;
            if(publicationChoiceReceipt.isEmpty())return false;
            for(var current:AssistantNativePublication.choices(source))if(current.filename().equals(artifact.filename)&&current.mime().equals(artifact.mime)&&current.sha256().equals(artifactSha256)&&current.receiptDigest().equals(publicationChoiceReceipt))return true;
            return false;
        }
    }
    private Attempt active;
    private boolean writing;
    private String receiptOwner="",receipt="";
    static boolean isPickerRequest(int code){return code>=FIRST_REQUEST&&code<=LAST_REQUEST;}
    static int requestFloor(){return NEXT_REQUEST.get();}
    static void restoreRequestFloor(int floor){
        if(floor>=FIRST_REQUEST&&floor<=LAST_REQUEST+1)NEXT_REQUEST.accumulateAndGet(floor,Math::max);
    }
    boolean active(){return active!=null;}
    boolean writing(){return active!=null&&writing;}
    Attempt open(AssistantConversation origin,AssistantConversation.Message source,AssistantArtifact artifact){return open(origin,source,artifact,false);}
    Attempt open(AssistantConversation origin,AssistantConversation.Message source,AssistantArtifact artifact,boolean publication){
        if(active!=null)throw new IllegalStateException("export_pending");
        if(origin==null||source==null||artifact==null||!origin.messages.contains(source)||
            (publication?artifact.ownerEdited||!AssistantNativePublication.exactCurrentArtifact(source,artifact):!"completed".equals(source.state)))
            throw new IllegalStateException("artifact_source_changed");
        int code=NEXT_REQUEST.getAndUpdate(value->value<=LAST_REQUEST?value+1:value);
        if(code>LAST_REQUEST)throw new IllegalStateException("export_request_exhausted");
        Attempt candidate=new Attempt(code,origin,source,artifact,publication);if(!candidate.belongsTo(origin))throw new SecurityException("publication_export_binding_changed");
        active=candidate;writing=false;receiptOwner=origin.id;
        receipt=artifact.ownerEdited?"Choose a destination for your edited copy. The original answer remains unchanged.":candidate.draft?"Choose where to save this verified draft. The original objective is not thereby fulfilled.":"Choose where to save this answer's file.";
        return active;
    }
    Attempt pendingPicker(int request){return active!=null&&!writing&&active.requestCode==request?active:null;}
    boolean selectDestination(Attempt expected,AssistantConversation current,boolean validDocument){
        if(expected==null||active!=expected||writing)return false;
        if(!validDocument||!expected.belongsTo(current)){
            confirmOutcome(expected,Outcome.REFUSED);return false;
        }
        writing=true;receipt="Writing and checking the selected document…";return true;
    }
    boolean abandonPickerIfMoved(AssistantConversation current){
        return active!=null&&!writing&&!active.belongsTo(current)&&confirmOutcome(active,Outcome.REFUSED);
    }
    boolean confirmOutcome(Attempt expected,Outcome outcome){
        if(expected==null||active!=expected||(outcome==Outcome.VERIFIED&&!writing)||
           (outcome==Outcome.CANCELLED&&writing))return false;
        receiptOwner=expected.owner.id;
        switch(outcome){
            case CANCELLED: receipt="Export cancelled. Control wrote no file contents.";break;
            case REFUSED: receipt="Export not started. The answer or selected document could not be verified.";break;
            case VERIFIED: receipt=expected.artifact.ownerEdited?"Owner-edited copy saved and read-back verified ("+expected.artifact.size()+" bytes). Original answer unchanged.":
                (expected.draft?"Selected draft saved and read-back verified (":"Selected document saved and read-back verified (")+expected.artifact.size()+" bytes)."+(expected.draft?" This verifies the exported draft bytes, not the original objective.":"");break;
            case UNVERIFIED: receipt="Export could not be verified. The selected document may be empty or partial.";break;
        }
        active=null;writing=false;return true;
    }
    String receiptFor(AssistantConversation owner){return owner!=null&&receiptOwner.equals(owner.id)?receipt:"";}
}
