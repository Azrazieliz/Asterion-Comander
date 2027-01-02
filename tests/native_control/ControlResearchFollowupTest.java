package com.asterion.control;
import org.json.JSONObject;
import org.json.JSONArray;

/** Host original link normalization and Unicode evidence coordinates. Native
 * research and source capture behavior require the integrated paired worker. */
public final class ControlResearchFollowupTest {
    private static void equal(String a,String b){if(!a.equals(b))throw new AssertionError(a+" != "+b);}
    private static void rejected(String raw)throws Exception{try{ControlResearchFollowup.normalizedPublicLink(raw);throw new AssertionError("Invalid link accepted: "+raw);}catch(SecurityException|java.net.URISyntaxException expected){}}
    static void continuationLimits()throws Exception{
        String origin="https://example.org",seed=origin+"/seed",next=origin+"/next",receipt="a".repeat(64),content="b".repeat(64);
        JSONObject scope=new JSONObject().put("origin",origin).put("maxPages",1).put("maxDepth",2);
        JSONObject observed=new JSONObject().put("requestedUrl",seed).put("finalUrl",seed).put("depth",0).put("actualReceiptSha256",receipt).put("actualContentSha256",content);
        JSONObject discovery=new JSONObject().put("state","frontier-exhausted").put("remainingReviewedPages",0).put("actualCompletedObservations",new JSONArray().put(observed));
        JSONObject proposal=new JSONObject().put("origin",origin).put("url",next).put("depth",1).put("continuationReason","reviewed-page-limit").put("sourceReceiptSha256",receipt).put("sourceUrl",seed).put("sourceContentSha256",content);
        ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);
        proposal.put("url",seed);boolean rejected=false;try{ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);}catch(SecurityException expected){rejected=true;}if(!rejected)throw new AssertionError("Previous source was offered as new seed");
        proposal.put("url",next).put("sourceReceiptSha256","c".repeat(64));rejected=false;try{ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);}catch(SecurityException expected){rejected=true;}if(!rejected)throw new AssertionError("Replaced renewal source accepted");
        proposal.put("sourceReceiptSha256",receipt);discovery.put("remainingReviewedPages",1);rejected=false;try{ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);}catch(SecurityException expected){rejected=true;}if(!rejected)throw new AssertionError("Non-exhausted page grant renewed");
        scope.put("maxPages",2).put("maxDepth",0);proposal.put("continuationReason","reviewed-depth-limit");ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);
        proposal.put("depth",2);rejected=false;try{ControlResearchFollowup.sameOriginContinuation(scope,discovery,proposal);}catch(SecurityException expected){rejected=true;}if(!rejected)throw new AssertionError("Invented link depth accepted");
    }
    public static void main(String[] args)throws Exception{
        continuationLimits();
        equal(ControlResearchFollowup.normalizedPublicLink("https://Example.org:443?q=x#part"),"https://example.org/?q=x");
        equal(ControlResearchFollowup.normalizedPublicLink("https://Example.org/a%20b/../c?x=%2F"),"https://example.org/a%20b/../c?x=%2F");
        rejected("http://example.org/a");rejected("/invented-relative");rejected("https://u@example.org/a");rejected("https://example.org:444/a");rejected("https://bad-.example.org/a");rejected("https://example.org./a");rejected("https://example.org/a\u00a0b");
        equal(ControlResearchFollowup.capturedAnchor("🙂π link λ end",3,9),"link λ");
        try{ControlResearchFollowup.capturedAnchor("🙂x",1,3);throw new AssertionError("Out-of-range anchor accepted");}catch(SecurityException expected){}
        System.out.println("Original research HTTPS link and Unicode anchor coordinates passed");
    }
}
