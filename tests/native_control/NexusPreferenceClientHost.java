package com.asterion.control;

import android.content.Context;
import android.os.CancellationSignal;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Set;

/** Production preference client + reviewed-wire logic; only Android's
 * installed provider and signed Binder boundary are controlled doubles. */
public final class NexusPreferenceClientHost {
    static final String AUTH="123e4567-e89b-12d3-a456-426614174000";
    static final String PIN="a".repeat(64), SHA="b".repeat(64);
    static final String PREFIX=NexusPreferenceClient.PREFIX;
    private static void check(boolean ok){if(!ok)throw new AssertionError();}
    interface Checked{void run()throws Exception;}
    private static void denied(Checked operation)throws Exception{try{operation.run();throw new AssertionError("Expected rejection");}catch(SecurityException|java.io.IOException|org.json.JSONException|IllegalArgumentException expected){}}
    private static JSONObject scoped()throws Exception{return new JSONObject().put("domain","Audio").put("expectedAuthority",AUTH).put("expectedRevision",7L);}
    static JSONObject state()throws Exception{return new JSONObject().put("knowledgeAuthority",AUTH).put("revision",7L);}
    static JSONObject pack()throws Exception{
        JSONArray ops=new JSONArray();for(String name:NexusPreferenceClient.READS)ops.put(new JSONObject().put("method",PREFIX+name).put("access","read"));
        for(String name:NexusPreferenceClient.REVIEWED)ops.put(new JSONObject().put("method",PREFIX+name).put("access","reviewed"));
        for(String name:NexusPreferenceClient.DELIVERY)ops.put(new JSONObject().put("method",PREFIX+name).put("access","delivery"));
        return new JSONObject().put("schema",NexusPreferenceClient.SCHEMA).put("authority","Nexus").put("libraryGrant",false).put("requestBytes",32768).put("responseBytes",98304).put("operations",ops);
    }
    public static JSONObject fixture(String action,JSONObject request)throws Exception{
        if(action.equals("capabilities"))return pack();
        check(NexusPreferenceClient.SCHEMA.equals(request.opt("schema")));
        JSONObject out=state();
        switch(action){
            case "objective_query":return new JSONObject().put("objectiveAuthority",AUTH).put("objectiveStateRevision",12L).put("objectives",new JSONArray());
            case "calibration_agenda":{
                JSONObject candidate=new JSONObject().put("id","candidate-001").put("role","work").put("key","pace").put("value","measured").put("reason","Sparse evidence");
                return out.put("proposals",new JSONArray().put(new JSONObject().put("domain","Audio").put("context",new JSONObject()).put("candidates",new JSONArray().put(candidate))));}
            case "usage_agenda":return out.put("proposals",new JSONArray().put(new JSONObject().put("displayName","Existing work").put("prompt","Why? ").put("optional",true).put("appreciationEstablished",false).put("domain","Audio").put("sha256",SHA).put("observedAt",123L)));
            case "improvement_query":return new JSONObject().put("issues",new JSONArray().put(new JSONObject().put("reportId",SHA).put("route","recovery-required").put("distinctOutcomes",2).put("communicationReceipt",JSONObject.NULL)));
            case "calibration_receipt":return out.put("candidateId",request.getString("candidateId"));
            case "usage_receipt":return out.put("sha256",request.getString("sha256"));
            case "improvement_receipt":return new JSONObject().put("profile",request.getString("profile")).put("reportId",request.getString("reportId")).put("softwareChangeAuthorized",false);
            default:return out.put("marker",action);
        }
    }
    public static void main(String[] args)throws Exception{
        Context c=new Context();CancellationSignal stop=new CancellationSignal();
        JSONObject catalog=NexusPreferenceClient.catalogOffer(c);check(catalog.getJSONArray("readMethods").length()==10);
        for(String method:NexusPreferenceClient.READS){
            JSONObject payload=switch(method){case "objective_query"->new JSONObject().put("kind","creative").put("expectedAuthority",AUTH).put("expectedStateRevision",12L);
                case "calibration_agenda","usage_agenda"->new JSONObject().put("limit",4).put("expectedAuthority",AUTH).put("expectedRevision",7L);
                case "maintenance_query"->new JSONObject().put("series","SE1").put("character","CH1");
                case "unknown_subject_query"->new JSONObject().put("limit",4);case "improvement_query"->new JSONObject().put("profile","E01");
                case "work_assessment"->scoped().put("workSha256s",new JSONArray().put(SHA));default->scoped();};
            JSONObject result=NexusPreferenceClient.read(c,method,payload,stop);check(result.length()>0);
        }
        c.resolver.sizeProbe=true;
        check(NexusPreferenceClient.read(c,"snapshot",scoped().put("offset",19).put("limit",8),stop).getLong("revision")==7L);
        check(c.resolver.sizeRequests==3);c.resolver.sizeProbe=false;
        // Fences are not silently rebound and all nine advertised reviewed
        // routes use the same real pre-review authorization helper.
        for(String method:NexusPreferenceClient.REVIEWED){
            JSONObject input=new JSONObject();
            if(!Set.of("retract","creative_ambition","objective_mutate").contains(method))input.put("domain","Audio");
            JSONObject facet=new JSONObject().put("role","work").put("key","pace").put("value","measured");
            switch(method){
                case "statement"->input.put("facet",facet).put("score",0);
                case "proposition"->input.put("facet",facet).put("affirmed",true);
                case "retract"->input.put("eventId","123e4567-e89b-12d3-a456-426614174001");
                case "comparison"->input.put("preferredEventId","source-A").put("otherEventId","source-B").put("equal",true);
                case "work_comparison"->input.put("preferredSha256",SHA).put("otherSha256","c".repeat(64)).put("equal",true);
                case "work_feature_rating"->input.put("sha256",SHA).put("facet",facet).put("featureSource","owner-described").put("score",-50);
                case "consumption_purpose"->input.put("sha256",SHA).put("action","read").put("purpose","inspection");
                case "creative_ambition"->input.put("profile","E07").put("direction","An ongoing mystery").put("affirmed",true).put("context",new JSONObject().put("recipient","nexus").put("purpose","creation").put("horizon","ongoing"));
                case "objective_mutate"->input.put("action","create").put("definition",new JSONObject().put("kind","creative").put("mode","once").put("scope",new JSONObject().put("profile","E07").put("brief","Original short fable")));
                default->throw new AssertionError(method);
            }
            JSONObject proposal=new JSONObject().put("package",NexusPreferenceWire.PACKAGE).put("action",PREFIX+method).put("payload",input);
            NexusPreferenceClient.prepareForReview(c,proposal);NexusPreferenceWire.requireMutation(PREFIX+method,input);
            check(input.getString("expectedAuthority").equals(AUTH));
            if(Set.of("comparison","work_comparison").contains(method))denied(()->NexusPreferenceWire.requireMutation(PREFIX+method,new JSONObject(input.toString()).put("equal","true")));
            denied(()->NexusPreferenceWire.requireMutation(PREFIX+method,new JSONObject(input.toString()).put("ownerConfirmed",false)));check(input.getLong("expectedRevision")== (method.equals("objective_mutate")?0:7));
            String req="test-operation-"+method;
            JSONObject body=new JSONObject().put("revision",8L).put("eventId","123e4567-e89b-12d3-a456-426614174001");
            JSONObject raw=new JSONObject().put("ok",true).put("status","completed").put("package",NexusPreferenceWire.PACKAGE).put("action",PREFIX+method).put("request_id",req).put("preference_receipt",body).put("result_sha256",NexusLibraryProtocol.hash(body.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)));
            check(NexusPreferenceWire.completedReceipt(raw,PREFIX+method,req).getLong("revision")==8L);
            denied(()->NexusPreferenceWire.completedReceipt(raw,PREFIX+method,"wrong-request-id"));
            body.put("revision",9L);denied(()->NexusPreferenceWire.completedReceipt(raw,PREFIX+method,req));
            // Every direct reviewed mutation enters the actual sealed
            // producer/receiver client path, not just the wire validator.
            AssistantCapabilities.validate(c,proposal);proposal.put("request_id",req);
            JSONObject delivered=NexusPreferenceClient.submitReviewedMutation(c,proposal,PIN);
            check(NexusPreferenceClient.completedAnswer(delivered,req));
            int submitted=AppBridge.submissions;
            check(NexusPreferenceClient.completedAnswer(NexusPreferenceClient.submitReviewedMutation(c,proposal,PIN),req)&&AppBridge.submissions==submitted);
        }
        denied(()->NexusPreferenceClient.read(c,"snapshot",scoped().put("expectedRevision",6L),stop));
        denied(()->NexusPreferenceClient.read(c,"statement",scoped(),stop));
        denied(()->NexusPreferenceClient.prepareForReview(c,new JSONObject().put("package",NexusPreferenceWire.PACKAGE).put("action",PREFIX+"objective_mutate").put("payload",new JSONObject().put("action","pause"))));
        check(NexusPreferenceWire.payloadFits(NexusPreferenceWire.PACKAGE,PREFIX+"proposition","é".repeat(16000)));
        check(!NexusPreferenceWire.payloadFits(NexusPreferenceWire.PACKAGE,PREFIX+"proposition","é".repeat(17000)));
        check(!NexusPreferenceWire.payloadFits("other.pkg","proposition","x".repeat(4097)));
        // Three actual caller paths each acknowledge only their returned offer.
        var calibration=NexusPreferenceClient.nextOffer(c,stop);check(calibration.kind().equals("calibration"));
        check(NexusPreferenceClient.currentOffer(c,calibration,stop));NexusPreferenceClient.acknowledge(c,calibration,"presented",stop);
        var usage=NexusPreferenceClient.nextOffer(c,stop);check(usage.kind().equals("usage"));NexusPreferenceClient.acknowledge(c,usage,"skipped",stop);
        var improvement=NexusPreferenceClient.nextOffer(c,stop);check(improvement.kind().equals("improvement"));NexusPreferenceClient.acknowledge(c,improvement,"dismissed",stop);
        check(c.resolver.seen.containsAll(NexusPreferenceClient.READS)&&c.resolver.seen.containsAll(NexusPreferenceClient.DELIVERY));
        // Same signed agenda answer path produces and checks the actual app receipt.
        var answer=NexusPreferenceClient.prepareAnswer(c,calibration,0,null,null);check(answer.proposal().getJSONObject("payload").getInt("score")==0);
        check(NexusPreferenceClient.completedAnswer(NexusPreferenceClient.submitReviewedAnswer(c,answer),answer.requestId()));
        var purpose=NexusPreferenceClient.prepareAnswer(c,usage,null,"read","inspection");
        check(NexusPreferenceClient.completedAnswer(NexusPreferenceClient.submitReviewedAnswer(c,purpose),purpose.requestId()));
        // The real encrypted outbox survives an uncertain transport. Only the
        // same exact approved payload is supplied to the receiver on recovery.
        var delayed=NexusPreferenceClient.prepareAnswer(c,calibration,23,null,null);AppBridge.deferNext=true;
        check("outcome_unknown".equals(NexusPreferenceClient.submitReviewedAnswer(c,delayed).opt("status")));
        String owed=c.getSharedPreferences("nexus-preference-communication",0).getString("pendingAnswer:"+delayed.requestId(),"");
        check(NexusPreferenceOutbox.sealed(owed)&&!owed.contains("measured")&&!owed.contains("expectedAuthority"));
        JSONObject opened=NexusPreferenceOutbox.open(delayed.requestId(),owed);
        check(opened.getJSONObject("proposal").getJSONObject("payload").getInt("score")==23);
        try{NexusPreferenceOutbox.open("wrong-id",owed);throw new AssertionError("Wrong AAD accepted");}catch(javax.crypto.AEADBadTagException expected){}
        check(NexusPreferenceClient.hasPendingAnswers(c));
        check(NexusPreferenceClient.recoverAnswer(c).contains("confirmed")&&!NexusPreferenceClient.hasPendingAnswers(c));
        var revoked=NexusPreferenceClient.prepareAnswer(c,calibration,41,null,null);AppBridge.deferNext=true;
        check("outcome_unknown".equals(NexusPreferenceClient.submitReviewedAnswer(c,revoked).opt("status")));
        int beforeRevocation=AppBridge.submissions;
        AppBridge.version="c".repeat(64);
        check(NexusPreferenceClient.recoverAnswer(c).contains("older approval")&&AppBridge.submissions==beforeRevocation&&!NexusPreferenceClient.hasPendingAnswers(c));
        denied(()->NexusPreferenceClient.acknowledge(c,calibration,"presented",stop));
        stop.cancel();denied(()->NexusPreferenceClient.read(c,"snapshot",scoped(),stop));
        System.out.println("NexusPreferenceClient: ten reads, nine reviewed prep/receipt policies, three real delivery callers, signed zero/purpose, fencing, revocation and fair scheduling passed");
        System.exit(0);
    }
}
