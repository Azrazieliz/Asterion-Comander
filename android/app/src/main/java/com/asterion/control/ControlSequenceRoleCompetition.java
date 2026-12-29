package com.asterion.control;

import java.util.*;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact source-role measurements participate in the actual language
 * architecture retention decision. Do not trade a previously qualified
 * rare role for a larger aggregate next-token score. */
final class ControlSequenceRoleCompetition {
    private static double[] interval(long correct,long total){
        if(total==0)return new double[]{0,1};
        double n=total,p=(double)correct/n,z=1.959963984540054,d=1+z*z/n,center=(p+z*z/(2*n))/d,radius=z*Math.sqrt(p*(1-p)/n+z*z/(4*n*n))/d;
        return new double[]{Math.max(0,center-radius),Math.min(1,center+radius)};
    }
    private record Measure(String language,String role,long actual,long predicted,long correct,long aligned,Set<String> groups){
        String key(){return language+"\037"+role;}
        boolean qualified(){return actual>0&&groups.size()>=2&&interval(correct,predicted)[0]>0.5&&interval(correct,predicted)[0]>interval(actual,aligned)[1];}
    }
    private record Receipt(String pin,String originalSource,Set<String> groups,Map<String,Measure> roles){}
    private static Receipt receipt(JSONObject assessment,String partition,String expectedPin)throws Exception{
        if(assessment==null)return null;JSONObject row=assessment.optJSONObject("actualOriginalRoleAssessment");if(row==null)return null;
        if(!"asterion.control.native-original-role-assessment/2".equals(row.optString("schema"))||!partition.equals(row.optString("originalPartition"))||!expectedPin.equals(row.optString("exactCheckpointSha256"))||
            !row.optString("actualRoleAssessmentDigest").matches("[a-f0-9]{64}")||row.optBoolean("weightsUpdated",true)||row.optBoolean("candidateActivated",true)||!row.optBoolean("exactSourceAndTextDisjoint")||
            !assessment.optBoolean("assessmentComplete")||!assessment.optBoolean("exactSourceAndTextDisjoint")||!row.optString("originalRoleRowDigest").equals(assessment.optString("evaluationSourceDigest")))throw new SecurityException("Exact original structural role assessment changed.");
        Set<String> groups=new HashSet<>();JSONArray all=row.getJSONArray("originalIndependentSourceGroupDigests");for(int i=0;i<all.length();i++){String g=all.getString(i);if(!g.matches("[a-f0-9]{64}")||!groups.add(g))throw new SecurityException("Structural role source group identity changed.");}
        if(groups.size()!=row.optLong("independentOriginalGroups"))throw new SecurityException("Structural role source group extent changed.");
        Map<String,Long> aligned=new HashMap<>();JSONArray languages=row.getJSONArray("perLanguage");for(int i=0;i<languages.length();i++){JSONObject l=languages.getJSONObject(i);if(aligned.put(l.getString("language"),l.getLong("aligned"))!=null)throw new SecurityException("Repeated original role language.");}
        Map<String,Measure> roles=new TreeMap<>();JSONArray measures=row.getJSONArray("actualPerLanguageRoleMeasures");
        for(int i=0;i<measures.length();i++){JSONObject m=measures.getJSONObject(i);String lang=m.getString("language"),role=m.getString("role");long a=m.getLong("actual"),p=m.getLong("predicted"),c=m.getLong("correct"),extent=aligned.getOrDefault(lang,-1L);
            Set<String> observed=new HashSet<>();JSONArray roots=m.getJSONArray("predictedSourceGroupDigests");for(int j=0;j<roots.length();j++)observed.add(roots.getString(j));
            if(extent<0||a<0||p<0||c<0||c>Math.min(a,p)||Math.max(a,p)>extent||!groups.containsAll(observed))throw new SecurityException("Actual original role measure changed.");
            Measure measure=new Measure(lang,role,a,p,c,extent,observed);if(roles.put(measure.key(),measure)!=null)throw new SecurityException("Repeated original role measure.");
        }return new Receipt(expectedPin,row.getString("originalRoleRowDigest"),groups,roles);
    }
    private static Set<String> qualified(Receipt selection,Receipt held)throws Exception{
        Set<String> result=new TreeSet<>();if(selection==null||held==null)return result;
        if(!Collections.disjoint(selection.groups(),held.groups())||!selection.pin().equals(held.pin()))throw new SecurityException("Structural role partitions or checkpoint overlap.");
        for(Measure m:selection.roles().values()){Measure other=held.roles().get(m.key());if(m.qualified()&&other!=null&&other.qualified())result.add(m.key());}return result;
    }
    static JSONArray protectedRoles(JSONObject selection,JSONObject held,String pin)throws Exception{
        Receipt a=receipt(selection,"selection",pin),b=receipt(held,"heldout",pin);JSONArray out=new JSONArray();
        for(String key:qualified(a,b)){Measure m=a.roles().get(key);out.put(new JSONObject().put("language",m.language()).put("role",m.role()));}return out;
    }
    static boolean hasQualifiedRolePartition(JSONObject assessment,String partition,String pin)throws Exception{
        Receipt measures=receipt(assessment,partition,pin);return measures!=null&&measures.roles().values().stream().anyMatch(Measure::qualified);
    }
    static JSONObject compare(JSONObject prior,JSONObject candidateSelection,JSONObject candidateHeld,JSONObject baselineSelection,JSONObject baselineHeld,String candidatePin)throws Exception{
        String oldPin=prior.getString("checkpointSha256");
        Receipt pa=receipt(baselineSelection,"selection",oldPin),pb=receipt(baselineHeld,"heldout",oldPin),ca=receipt(candidateSelection,"selection",candidatePin),cb=receipt(candidateHeld,"heldout",candidatePin);
        Set<String> incumbent=new TreeSet<>();JSONArray protectedRows=prior.optJSONArray("actualIndependentlyQualifiedStructuralRoles");if(protectedRows!=null)for(int i=0;i<protectedRows.length();i++){JSONObject role=protectedRows.getJSONObject(i);incumbent.add(role.getString("language")+"\037"+role.getString("role"));}
        incumbent.addAll(qualified(pa,pb));Set<String> challenger=qualified(ca,cb);boolean comparable=pa!=null&&pb!=null&&ca!=null&&cb!=null&&pa.originalSource().equals(ca.originalSource())&&pb.originalSource().equals(cb.originalSource())&&pa.groups().equals(ca.groups())&&pb.groups().equals(cb.groups());
        JSONArray deficits=new JSONArray(),novel=new JSONArray();boolean preserve=true,improved=false;
        for(String key:incumbent){boolean covered=comparable;boolean better=false;
            if(covered)for(Receipt[] pair:new Receipt[][]{{pa,ca},{pb,cb}}){Measure old=pair[0].roles().get(key),fresh=pair[1].roles().get(key);
                boolean matched=old!=null&&fresh!=null&&old.actual()==fresh.actual()&&old.actual()>0&&fresh.qualified()&&fresh.correct()>=old.correct()&&((double)fresh.correct()/Math.max(1,fresh.predicted()))>=((double)old.correct()/Math.max(1,old.predicted()));
                covered&=matched;if(matched)better|=fresh.correct()>old.correct()||((double)fresh.correct()/Math.max(1,fresh.predicted()))>((double)old.correct()/Math.max(1,old.predicted()));
            }
            preserve&=covered;improved|=covered&&better;
            if(!covered){String[] parts=key.split("\037",-1);deficits.put(new JSONObject().put("language",parts[0]).put("role",parts[1]).put("reason","original-role-nonregression-or-fresh-coverage-not-established"));}
        }
        for(String key:challenger)if(!incumbent.contains(key)){Measure m=ca.roles().get(key);novel.put(new JSONObject().put("language",m.language()).put("role",m.role()));}
        // A newly qualified role can be retained as a separate read-only
        // specialist even when the incumbent cannot safely be replaced.
        return new JSONObject().put("actualProtectedRoleCount",incumbent.size()).put("actualIndependentRoleComparisonsMatched",comparable).put("actualPriorQualifiedRolesPreserved",preserve).put("actualQualifiedRoleImprovement",improved||novel.length()>0).put("actualNewIndependentlyQualifiedRoles",novel).put("actualProtectedRoleDeficiencies",deficits).put("actualRoleSpecialistCanBeRetainedSeparately",novel.length()>0).put("candidateActivated",false);
    }
}
