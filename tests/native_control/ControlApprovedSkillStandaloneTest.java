package com.asterion.control;
import org.json.JSONObject;
/** Host-only source admission checks. No simulated skill result is a native execution. */
public final class ControlApprovedSkillStandaloneTest {
    private static void check(boolean yes,String message){if(!yes)throw new AssertionError(message);}
    public static void main(String[] args)throws Exception{
        String pin="a".repeat(64);JSONObject scope=new JSONObject().put("scopeDigest",pin).put("sourceKind",ControlApprovedSkillWork.SOURCE_KIND).put("project","Demo").put("originalSkillObjective","Frozen computation");
        JSONObject request=new JSONObject().put("standaloneSkillReviewDigest",pin).put("project","Demo").put("originalObjective","Frozen computation");
        check(ControlApprovedSkillWork.standalone(request,scope),"Exact reviewed standalone scope");
        for(String field:new String[]{"parallelBundleDigest","parallelBundleOwnerAdmitted","parallelLaneId","parallelSourceSnapshotDigest","parallelSourceKind","parallelCapability"})check(!ControlApprovedSkillWork.standalone(new JSONObject(request.toString()).put(field,"other"),scope),"Standalone must not masquerade as parallel: "+field);
        check(!ControlApprovedSkillWork.standalone(new JSONObject(request.toString()).put("standaloneSkillReviewDigest","b".repeat(64)),scope),"Changed review digest");
        check(!ControlApprovedSkillWork.standalone(new JSONObject(request.toString()).put("project","Other"),scope),"Changed project");
        check(!ControlApprovedSkillWork.standalone(new JSONObject(request.toString()).put("originalObjective","different"),scope),"Changed original objective");
        System.out.println("Approved standalone Skill Work scope binding passed");
    }
}
