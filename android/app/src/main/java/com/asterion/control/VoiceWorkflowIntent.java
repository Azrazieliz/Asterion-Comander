package com.asterion.control;

/** Exact review-only workflow reference from a separately selected voice mode.
 * Recognition is owned by NativeVoiceRuntime; this class does not recognize
 * audio, resolve aliases, construct steps, approve a workflow or execute it. */
record VoiceWorkflowIntent(String workflowId){
    VoiceWorkflowIntent{
        if(!validId(workflowId))throw new IllegalArgumentException("Invalid exact workflow identifier");
    }
    static boolean validId(String value){return value!=null&&value.matches("[a-z][a-z0-9_:-]{3,71}");}
    static VoiceWorkflowIntent fromAccepted(String transcript){
        if(transcript==null||transcript.length()>256)throw new IllegalArgumentException("No bounded workflow reference");
        String exact=transcript.strip();
        if(exact.startsWith("review workflow "))exact=exact.substring("review workflow ".length());
        else if(exact.startsWith("examiner le workflow "))exact=exact.substring("examiner le workflow ".length());
        return new VoiceWorkflowIntent(exact);
    }
}
