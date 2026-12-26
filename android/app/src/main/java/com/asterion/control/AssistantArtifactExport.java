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
        private final String sourceText,sourceVisualReceipt,sourcePublicationReceipt;
        Attempt(int requestCode,AssistantConversation owner,AssistantConversation.Message source,AssistantArtifact artifact){
            this.requestCode=requestCode;this.owner=owner;this.source=source;this.artifact=artifact;this.sourceText=source.text;this.sourceVisualReceipt=source.nativeVisual==null?"":source.nativeVisual.toString();this.sourcePublicationReceipt=source.nativePublication==null?"":source.nativePublication.toString();
        }
        boolean belongsTo(AssistantConversation visible){
            return owner==visible&&visible.messages.contains(source)&&"completed".equals(source.state)&&sourceText.equals(source.text)&&sourceVisualReceipt.equals(source.nativeVisual==null?"":source.nativeVisual.toString())&&sourcePublicationReceipt.equals(source.nativePublication==null?"":source.nativePublication.toString());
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
    Attempt open(AssistantConversation origin,AssistantConversation.Message source,AssistantArtifact artifact){
        if(active!=null)throw new IllegalStateException("export_pending");
        if(origin==null||source==null||artifact==null||!origin.messages.contains(source)||!"completed".equals(source.state))
            throw new IllegalStateException("artifact_source_changed");
        int code=NEXT_REQUEST.getAndUpdate(value->value<=LAST_REQUEST?value+1:value);
        if(code>LAST_REQUEST)throw new IllegalStateException("export_request_exhausted");
        active=new Attempt(code,origin,source,artifact);writing=false;
        receiptOwner=origin.id;receipt="Choose where to save this answer's file.";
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
            case VERIFIED: receipt="Selected document saved and read-back verified ("+expected.artifact.size()+" bytes).";break;
            case UNVERIFIED: receipt="Export could not be verified. The selected document may be empty or partial.";break;
        }
        active=null;writing=false;return true;
    }
    String receiptFor(AssistantConversation owner){return owner!=null&&receiptOwner.equals(owner.id)?receipt:"";}
}
