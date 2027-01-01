package com.asterion.control;

/** Actual schedule transition and interval arithmetic, without sampling a
 * physical device or running a model. Unknown never rearms the occurrence. */
public final class ControlConditionalNativeScheduleTest {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    public static void main(String[] args){
        var yes=ConditionalScheduleRule.Match.TRUE;var no=ConditionalScheduleRule.Match.FALSE;var unknown=ConditionalScheduleRule.Match.UNKNOWN;
        check(!ConditionalScheduleRule.shouldFire(yes,false,false),"Unsatisfied prerequisite triggered work");
        check(ConditionalScheduleRule.shouldFire(yes,true,false),"Fresh observed match failed to trigger work");
        check(!ConditionalScheduleRule.shouldFire(yes,true,true),"Latched true state duplicated work");
        check(ConditionalScheduleRule.nextLatch(unknown,true),"Unknown state falsely rearmed work");
        check(!ConditionalScheduleRule.nextLatch(no,true),"Observed false did not rearm work");
        check(!ConditionalScheduleRule.shouldFire(unknown,true,false),"Missing observation triggered work");
        check(ConditionalScheduleRule.shouldFire(yes,true,ConditionalScheduleRule.nextLatch(no,true)),"Fresh false-to-true transition lost");
        check(AssistantSchedulePlan.next(1000,1000+4*15*60000L,15)==1000+5*15*60000L,"Delayed conditional check generated catch-up occurrences");
        check(AssistantSchedulePlan.next(1000,1000,0)==0,"One-time matched native condition rearmed");
        System.out.println("Conditional native schedule transitions and no-backlog timing passed");
    }
}
