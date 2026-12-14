package com.asterion.control;

public final class EH05VoiceWorkflowIntentTest{
    private static int checks;
    private static void check(boolean value){checks++;if(!value)throw new AssertionError("Intent check "+checks);}
    private static void reject(String value){checks++;try{VoiceWorkflowIntent.fromAccepted(value);throw new AssertionError("Ambiguous identifier admitted");}
        catch(IllegalArgumentException expected){}}
    public static void main(String[] args){
        for(String exact:new String[]{"health_check","phone:read","review-workflow","task_42","a"+"x".repeat(71)}){
            check(VoiceWorkflowIntent.fromAccepted(exact).workflowId().equals(exact));
            check(VoiceWorkflowIntent.fromAccepted("review workflow "+exact).workflowId().equals(exact));
            check(VoiceWorkflowIntent.fromAccepted("examiner le workflow "+exact).workflowId().equals(exact));
        }
        for(String bad:new String[]{null,"","abc","Health_check","review workflow ","review workflow  health_check",
            "execute health_check","review workflow health check","health/check","health_check.","health_check\nother",
            "review workflow https://example.com","a"+"x".repeat(72),"x".repeat(257)})reject(bad);
        System.out.println("EH05VoiceWorkflowIntentTest: "+checks+" checks passed");
    }
}
