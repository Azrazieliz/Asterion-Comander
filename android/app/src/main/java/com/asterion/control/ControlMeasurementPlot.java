package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;

/** Exact completed native measurement results become a real visual artifact.
 * Source ownership and native evidence scope are rechecked before construction
 * and again before local save by the existing private Work export path. */
final class ControlMeasurementPlot {
    static boolean supported(JSONObject result){return result!=null&&"asterion.control.frozen-skill-blind-measured-assessment/1".equals(result.opt("schema"))&&
        "completed-local-blind-experiment".equals(result.opt("state"))&&Boolean.TRUE.equals(result.opt("complete"))&&
        Boolean.FALSE.equals(result.opt("blindOutcomesUsedToSelectOrFitMechanism"))&&Boolean.TRUE.equals(result.opt("measuredValuesAreOwnerProvidedNotGenerated"))&&
        Boolean.FALSE.equals(result.opt("automaticSkillAdmission"))&&Boolean.FALSE.equals(result.opt("publicationAuthorized"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"));}
    private static double number(JSONObject value,String field)throws Exception{
        Object item=value.get(field);if(!(item instanceof Number number)||!Double.isFinite(number.doubleValue()))throw new SecurityException("Exact finite native value required");
        return number.doubleValue();
    }
    static JSONObject prepare(ControlCognitiveTasks tasks,ControlCognitiveStore store,String id,String pin)throws Exception{
        JSONObject result=ControlPrivateEvidenceWorkbook.current(tasks,store,id,pin),task=tasks.task(id),request=task.getJSONObject("request"),scope=request.getJSONObject("reviewedLab");
        if(!supported(result)||!ControlMeasurementLabWork.OPERATION.equals(request.opt("operation"))||
            !ControlMeasurementLabWork.AUTHORITY.equals(request.opt("hostMeasurementLabAuthority"))||
            !scope.getString("project").equals(result.opt("project"))||!scope.getString("objective").equals(result.opt("originalObjective"))||
            !ControlCognitiveTasks.requestSha256(new JSONObject().put("originals",new JSONArray().put(scope.getJSONObject("construction")).put(scope.getJSONObject("blind"))))
                .equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("originals",result.getJSONArray("exactOriginals")))))
            throw new SecurityException("Actual local completed native measurement result required");
        JSONObject construction=scope.getJSONObject("construction"),blind=scope.getJSONObject("blind");
        JSONArray trials=result.getJSONArray("predictions");
        if(trials.length()==0||trials.length()!=result.getInt("blindRows")||trials.length()>4096)throw new SecurityException("Actual blind row count changed");
        ArrayList<ControlScienceScatterPlot.Point> rows=new ArrayList<>();
        for(int i=0;i<trials.length();i++){
            JSONObject row=trials.getJSONObject(i);
            if(!Boolean.TRUE.equals(row.opt("actualNativeExecution")))throw new SecurityException("Actual completed native row required");
            JSONObject inputs=row.getJSONObject("input");if(inputs.length()==0)throw new SecurityException("Actual trial input required");
            for(var keys=inputs.keys();keys.hasNext();)number(inputs,keys.next());
            rows.add(new ControlScienceScatterPlot.Point(row.getString("sourceRoot"),inputs.toString(),number(row,"measured"),number(row,"predicted"),number(row,"residual"),number(row,"measurementStandardDeviation")));
        }
        String capsule=result.getString("frozenSha256"),skill=result.getString("skillDigest");
        if(!NexusLibraryProtocol.sha(capsule)||!NexusLibraryProtocol.sha(skill)||!capsule.equals(NexusLibraryProtocol.hash(result.getString("frozenCapsuleJson").getBytes(StandardCharsets.UTF_8))))throw new SecurityException("Exact frozen mechanism identity changed");
        String svg=ControlScienceScatterPlot.render(new ControlScienceScatterPlot.Provenance(result.getString("project"),result.getString("originalObjective"),pin,
            construction.getString("sourceRoot"),construction.getString("sourceRevision"),construction.getString("sourceSha256"),
            blind.getString("sourceRoot"),blind.getString("sourceRevision"),blind.getString("sourceSha256"),capsule,skill,
            result.getJSONObject("responseUnit").toString(),result.getJSONArray("predictorUnits").toString(),number(result,"meanAbsoluteError"),number(result,"rootMeanSquareError")),rows);
        ControlPrivateEvidenceWorkbook.current(tasks,store,id,pin);
        byte[] bytes=svg.getBytes(StandardCharsets.UTF_8);
        return new JSONObject().put("schema","asterion.control.private-measurement-plot/1").put("svg",svg).put("bytesSha256",NexusLibraryProtocol.hash(bytes))
            .put("resultDigest",pin).put("blindSourceSha256",blind.getString("sourceSha256")).put("rows",rows.size())
            .put("filename","measurement-"+pin.substring(0,12)+".svg").put("mime","image/svg+xml").put("publicationAuthorized",false).put("externalEffectsAuthorized",false);
    }
}
