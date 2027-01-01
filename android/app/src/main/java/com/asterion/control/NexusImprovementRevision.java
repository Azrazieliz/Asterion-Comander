package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.Set;

/** An actual failed independent candidate assessment may motivate a new
 * isolated investigation of the same originally reviewed source. It grants
 * neither candidate execution nor integration authority. */
final class NexusImprovementRevision {
    private NexusImprovementRevision(){}
    static String contentIdentity(JSONObject artifact)throws Exception{
        JSONArray edits=artifact.getJSONArray("sourceEdits");
        ArrayList<JSONArray> rows=new ArrayList<>();Set<String> paths=new HashSet<>();
        for(int i=0;i<edits.length();i++){
            JSONObject row=edits.getJSONObject(i);
            String path=row.getString("path"),before=row.getString("beforeSha256"),after=row.getString("afterSha256");
            NexusLibraryProtocol.require(paths.add(path)&&NexusLibraryProtocol.sha(before)&&NexusLibraryProtocol.sha(after),"Changed exact candidate contents");
            rows.add(new JSONArray().put(path).put(before).put(after));
        }
        rows.sort(Comparator.comparing(row->row.optString(0)));
        NexusLibraryProtocol.require(!rows.isEmpty(),"Actual candidate changes are required");
        return NexusLibraryProtocol.hash(new JSONArray(rows).toString().getBytes(StandardCharsets.UTF_8));
    }
    static String failureFingerprint(JSONObject host)throws Exception{
        if(!"asterion.control.nexus-repair-failure/1".equals(host.opt("schema"))||!"qualification-failed".equals(host.opt("phase"))||
            !Boolean.FALSE.equals(host.opt("behaviorQualified"))||!Boolean.FALSE.equals(host.opt("sourceModified"))||
            !Boolean.FALSE.equals(host.opt("publicationAuthorized"))||!Boolean.FALSE.equals(host.opt("installed")))return null;
        String stage=host.getString("failedStage");
        // A wrong baseline or failed preservation baseline cannot prove that
        // changes to the candidate would help. Only independently rejected
        // candidate behavior after its actual baseline evaluation qualifies.
        if(!Set.of("targetCandidate","regressionCandidate").contains(stage))return null;
        JSONObject test=host.getJSONObject("failedTest");
        long expected=NexusLibraryProtocol.integer(test,"expectedExitCode"),actual=NexusLibraryProtocol.integer(test,"exitCode");
        if(expected!=0||!(test.opt("witnessObserved") instanceof Boolean witness)||actual==0&&witness||
            !NexusLibraryProtocol.sha(test.getString("testReceipt")))return null;
        // Independent failure identity excludes candidate tree/attempt and
        // transient receipt identity, so repeated diagnostics stop a loop.
        return NexusLibraryProtocol.hash(new JSONArray().put(stage).put(test.getString("witness"))
            .put(expected).put(actual).put(witness).toString().getBytes(StandardCharsets.UTF_8));
    }
    static boolean contains(JSONArray rows,String identity){
        if(rows==null)return false;
        for(int i=0;i<rows.length();i++)if(identity.equals(rows.optString(i)))return true;
        return false;
    }
    static String objective(String original,JSONObject host,String priorContent)throws Exception{
        String identity=failureFingerprint(host);
        NexusLibraryProtocol.require(identity!=null&&NexusLibraryProtocol.sha(priorContent),"No candidate-specific independent failure");
        JSONObject test=host.getJSONObject("failedTest");
        String scope="targetCandidate".equals(host.getString("failedStage"))?"target behavior":"preserved behavior";
        // Human-readable structured observation only: the worker witness
        // itself is not copied into the instructions. The actual original
        // source and test declarations remain the repair engine's evidence.
        return original+" The independent worker rejected the prior isolated correction during "+scope+
            ". Actual exit code "+test.getLong("exitCode")+", expected 0; reviewed witness observed: "+test.getBoolean("witnessObserved")+
            ". Exact independent test receipt "+test.getString("testReceipt")+"; failure identity "+identity+
            "; prior replacement content identity "+priorContent+". Explore a materially different correction under the same original source scope. Keep original tests and prior correct behavior; no source activation, publication, installation or host execution is authorized by this Work.";
    }
}
