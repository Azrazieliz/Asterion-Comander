package com.asterion.control;

import java.util.*;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source-role measurements participate in the actual language
 * architecture retention decision. Do not trade a previously qualified
 * rare role for a larger aggregate next-token score. */
final class ControlSequenceRoleCompetition {
    private static String factorScope(String role){
        String[] parts=role.split(":",3);if(parts.length!=3||!"ud".equals(parts[0]))return "joint";
        if("*".equals(parts[1])&&"*".equals(parts[2]))throw new SecurityException("Unconstrained structural factor is not a measured role.");
        if("*".equals(parts[1]))return "dependency-relation";if("*".equals(parts[2]))return "part-of-speech";return "joint";
    }
    private static double[] interval(long correct,long total){
        if(total==0)return new double[]{0,1};
        double n=total,p=(double)correct/n,z=1.959963984540054,d=1+z*z/n,center=(p+z*z/(2*n))/d,radius=z*Math.sqrt(p*(1-p)/n+z*z/(4*n*n))/d;
        return new double[]{Math.max(0,center-radius),Math.min(1,center+radius)};
    }
    private record Measure(String language,String role,long actual,long predicted,long correct,long aligned,Set<String> groups){
        String key(){return language+"\037"+role;}
        boolean qualified(){return actual>0&&groups.size()>=2&&interval(correct,predicted)[0]>0.5&&interval(correct,predicted)[0]>interval(actual,aligned)[1];}
    }
    private record Receipt(String pin,String originalSource,Set<String> groups,Map<String,Measure> roles,boolean hasSubspanCohort,Receipt canonicalBoundary,Receipt interiorSubspan){}
    private static Receipt receipt(JSONObject assessment,String partition,String expectedPin)throws Exception{return receipt(assessment,partition,expectedPin,true);}
    private static Receipt receipt(JSONObject assessment,String partition,String expectedPin,boolean allowBoundary)throws Exception{
        if(assessment==null)return null;JSONObject row=assessment.optJSONObject("actualOriginalRoleAssessment");if(row==null)return null;
        if(!"asterion.control.native-original-role-assessment/2".equals(row.optString("schema"))||!partition.equals(row.optString("originalPartition"))||!expectedPin.equals(row.optString("exactCheckpointSha256"))||
            !row.optString("actualRoleAssessmentDigest").matches("[a-f0-9]{64}")||row.optBoolean("weightsUpdated",true)||row.optBoolean("candidateActivated",true)||!row.optBoolean("exactSourceAndTextDisjoint")||
            !assessment.optBoolean("assessmentComplete")||!assessment.optBoolean("exactSourceAndTextDisjoint")||!row.optString("originalRoleRowDigest").equals(assessment.optString("evaluationSourceDigest")))throw new SecurityException("Exact original structural role assessment changed.");
        Set<String> groups=new HashSet<>();JSONArray all=row.getJSONArray("originalIndependentSourceGroupDigests");for(int i=0;i<all.length();i++){String g=all.getString(i);if(!g.matches("[a-f0-9]{64}")||!groups.add(g))throw new SecurityException("Structural role source group identity changed.");}
        if(groups.size()!=row.optLong("independentOriginalGroups"))throw new SecurityException("Structural role source group extent changed.");
        Map<String,Long> aligned=new HashMap<>();JSONArray languages=row.getJSONArray("perLanguage");for(int i=0;i<languages.length();i++){JSONObject l=languages.getJSONObject(i);if(aligned.put(l.getString("language"),l.getLong("aligned"))!=null)throw new SecurityException("Repeated original role language.");}
        Map<String,Measure> roles=new TreeMap<>();JSONArray measures=row.getJSONArray("actualPerLanguageRoleMeasures");
        for(int i=0;i<measures.length();i++){JSONObject m=measures.getJSONObject(i);String lang=m.getString("language"),role=m.getString("role");if(!"joint".equals(factorScope(role))&&!row.optBoolean("actualIndependentMarginalRoleComponentsMeasured",false))throw new SecurityException("Independent marginal role component evidence missing.");long a=m.getLong("actual"),p=m.getLong("predicted"),c=m.getLong("correct"),extent=aligned.getOrDefault(lang,-1L);
            Set<String> observed=new HashSet<>();JSONArray roots=m.getJSONArray("predictedSourceGroupDigests");for(int j=0;j<roots.length();j++)observed.add(roots.getString(j));
            if(extent<0||a<0||p<0||c<0||c>Math.min(a,p)||Math.max(a,p)>extent||!groups.containsAll(observed))throw new SecurityException("Actual original role measure changed.");
            Measure measure=new Measure(lang,role,a,p,c,extent,observed);if(roles.put(measure.key(),measure)!=null)throw new SecurityException("Repeated original role measure.");
        }
        boolean subspan=row.has("actualInteriorCanonicalPieceRoleTargets");Receipt boundary=null,interior=null;
        if(subspan){if(!allowBoundary)throw new SecurityException("Nested structural role cohort is not canonical.");
            JSONObject boundaryRow=row.optJSONObject("actualExactCanonicalBoundaryRoleAssessment"),interiorRow=row.optJSONObject("actualExactInteriorSubspanRoleAssessment");
            if(boundaryRow!=null)boundary=cohort(assessment,partition,expectedPin,boundaryRow,groups,row.getString("originalRoleRowDigest"));
            if(interiorRow!=null)interior=cohort(assessment,partition,expectedPin,interiorRow,groups,row.getString("originalRoleRowDigest"));
            long inner=interiorRow==null?0:interiorRow.getLong("alignedOriginalTargets"),outer=boundaryRow==null?0:boundaryRow.getLong("alignedOriginalTargets");
            if(inner!=row.optLong("actualInteriorCanonicalPieceRoleTargets",-1)||inner+outer!=row.getLong("alignedOriginalTargets"))throw new SecurityException("Original structural representation cohorts changed.");
        }
        return new Receipt(expectedPin,row.getString("originalRoleRowDigest"),groups,roles,subspan,boundary,interior);
    }
    private static Receipt cohort(JSONObject assessment,String partition,String pin,JSONObject row,Set<String> groups,String source)throws Exception{
        JSONObject envelope=new JSONObject().put("actualOriginalRoleAssessment",row).put("assessmentComplete",true).put("exactSourceAndTextDisjoint",true).put("evaluationSourceDigest",assessment.getString("evaluationSourceDigest"));
        Receipt value=receipt(envelope,partition,pin,false);
        if(value==null||!value.groups().equals(groups)||!value.originalSource().equals(source))throw new SecurityException("Original exact structural representation cohort changed.");return value;
    }
    private static Receipt scope(Receipt r,String kind){if(r==null)return null;if("interior-subspan".equals(kind))return r.interiorSubspan();return r.hasSubspanCohort()?r.canonicalBoundary():r;}
    private static String roleKey(String language,String role,String kind){return language+"\037"+role+"\037"+kind;}
    private static Measure measure(Receipt r,String key){String[] parts=key.split("\037",-1);Receipt selected=scope(r,parts[2]);return selected==null?null:selected.roles().get(parts[0]+"\037"+parts[1]);}

    private static Set<String> qualified(Receipt selection,Receipt held)throws Exception{
        Set<String> result=new TreeSet<>();if(selection==null||held==null)return result;
        if(!Collections.disjoint(selection.groups(),held.groups())||!selection.pin().equals(held.pin()))throw new SecurityException("Structural role partitions or checkpoint overlap.");
        for(String kind:List.of("canonical-boundary","interior-subspan")){Receipt first=scope(selection,kind),second=scope(held,kind);if(first==null||second==null)continue;
            for(Measure m:first.roles().values()){Measure other=second.roles().get(m.key());if(m.qualified()&&other!=null&&other.qualified())result.add(roleKey(m.language(),m.role(),kind));}}
        return result;
    }
    static JSONArray protectedRoles(JSONObject selection,JSONObject held,String pin)throws Exception{
        Receipt a=receipt(selection,"selection",pin),b=receipt(held,"heldout",pin);JSONArray out=new JSONArray();
        for(String key:qualified(a,b)){String[] parts=key.split("\037",-1);JSONObject row=new JSONObject().put("language",parts[0]).put("role",parts[1]);if(!"joint".equals(factorScope(parts[1])))row.put("roleFactorScope",factorScope(parts[1])).put("completeJointRoleQualified",false);if(!"canonical-boundary".equals(parts[2]))row.put("representationCohort",parts[2]);out.put(row);}return out;
    }
    static boolean hasQualifiedRolePartition(JSONObject assessment,String partition,String pin)throws Exception{
        Receipt measures=receipt(assessment,partition,pin);for(String kind:List.of("canonical-boundary","interior-subspan")){Receipt cohort=scope(measures,kind);if(cohort!=null&&cohort.roles().values().stream().anyMatch(Measure::qualified))return true;}return false;
    }
    static JSONObject compare(JSONObject prior,JSONObject candidateSelection,JSONObject candidateHeld,JSONObject baselineSelection,JSONObject baselineHeld,String candidatePin)throws Exception{
        String oldPin=prior.getString("checkpointSha256");
        Receipt pa=receipt(baselineSelection,"selection",oldPin),pb=receipt(baselineHeld,"heldout",oldPin),ca=receipt(candidateSelection,"selection",candidatePin),cb=receipt(candidateHeld,"heldout",candidatePin);
        Set<String> incumbent=new TreeSet<>();JSONArray protectedRows=prior.optJSONArray("actualIndependentlyQualifiedStructuralRoles");if(protectedRows!=null)for(int i=0;i<protectedRows.length();i++){JSONObject role=protectedRows.getJSONObject(i);incumbent.add(roleKey(role.getString("language"),role.getString("role"),role.optString("representationCohort","canonical-boundary")));}
        incumbent.addAll(qualified(pa,pb));Set<String> challenger=qualified(ca,cb);boolean comparable=pa!=null&&pb!=null&&ca!=null&&cb!=null&&pa.originalSource().equals(ca.originalSource())&&pb.originalSource().equals(cb.originalSource())&&pa.groups().equals(ca.groups())&&pb.groups().equals(cb.groups());
        JSONArray deficits=new JSONArray(),novel=new JSONArray();boolean preserve=true,improved=false;
        for(String key:incumbent){boolean covered=comparable;boolean better=false;
            if(covered)for(Receipt[] pair:new Receipt[][]{{pa,ca},{pb,cb}}){
                Measure old=measure(pair[0],key),fresh=measure(pair[1],key);
                boolean matched=old!=null&&fresh!=null&&old.actual()==fresh.actual()&&old.actual()>0&&fresh.qualified()&&fresh.correct()>=old.correct()&&((double)fresh.correct()/Math.max(1,fresh.predicted()))>=((double)old.correct()/Math.max(1,old.predicted()));
                covered&=matched;if(matched)better|=fresh.correct()>old.correct()||((double)fresh.correct()/Math.max(1,fresh.predicted()))>((double)old.correct()/Math.max(1,old.predicted()));
            }
            preserve&=covered;improved|=covered&&better;
            if(!covered){String[] parts=key.split("\037",-1);deficits.put(new JSONObject().put("language",parts[0]).put("role",parts[1]).put("representationCohort",parts[2]).put("reason","original-role-nonregression-or-fresh-coverage-not-established"));}
        }
        for(String key:challenger)if(!incumbent.contains(key)){String[] parts=key.split("\037",-1);JSONObject row=new JSONObject().put("language",parts[0]).put("role",parts[1]).put("representationCohort",parts[2]);if(!"joint".equals(factorScope(parts[1])))row.put("roleFactorScope",factorScope(parts[1])).put("completeJointRoleQualified",false);novel.put(row);}
        // A newly qualified role can be retained as a separate read-only
        // specialist even when the incumbent cannot safely be replaced.
        return new JSONObject().put("actualProtectedRoleCount",incumbent.size()).put("actualIndependentRoleComparisonsMatched",comparable).put("actualPriorQualifiedRolesPreserved",preserve).put("actualQualifiedRoleImprovement",improved||novel.length()>0).put("actualNewIndependentlyQualifiedRoles",novel).put("actualProtectedRoleDeficiencies",deficits).put("actualRoleSpecialistCanBeRetainedSeparately",novel.length()>0).put("candidateActivated",false);
    }
}
