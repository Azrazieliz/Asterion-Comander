package com.asterion.control;

import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import org.json.JSONArray;
import org.json.JSONObject;

/** A previously discovered outside-origin or grant-limited same-origin link
 * is a proposal, never a new
 * permission. This host revalidates the exact original crawler witness and
 * explicitly reviewed new scope before reusing the ordinary native research
 * Work operation. No automatic navigation or network client exists here. */
final class ControlResearchFollowup {
    static final String FIELD="reviewedCrossOriginSourceFollowup";
    private static final String SCHEMA="asterion.control.reviewed-cross-origin-research-followup/1",RENEWAL_SCHEMA="asterion.control.reviewed-same-origin-research-renewal/1";
    private static final String RENEWAL="sameOriginContinuationProposals";
    private ControlResearchFollowup(){}
    private record Basis(String task,String resultPin,String project,String originalObjective,String originalOrigin,String scopePin,JSONObject scope,JSONObject discovery,HashMap<String,JSONObject> receipts){}
    private static String pin(JSONObject value)throws Exception{return ControlCognitiveTasks.requestSha256(value);}
    private static String sha(String value)throws Exception{return NexusLibraryProtocol.hash(value.getBytes(StandardCharsets.UTF_8));}
    static boolean supported(JSONObject result){JSONObject discovery=result==null?null:result.optJSONObject("discovery");return result!=null&&"completed-source-comparison".equals(result.opt("state"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(result.opt("crossOriginFetchAuthorized"))&&discovery!=null&&(nonempty(discovery.optJSONArray("crossOriginProposals"))||nonempty(discovery.optJSONArray(RENEWAL)));}
    private static boolean nonempty(JSONArray rows){return rows!=null&&rows.length()>0;}
    private static Basis basis(ControlCognitiveTasks tasks,String id,String resultPin)throws Exception{
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result");String project=request.getString("project");
        if(!supported(result)||!resultPin.equals(pin(result)))throw new SecurityException("The selected settled research result changed");
        JSONObject ledger=ControlPrivateResearchStudy.retainedPublicCaptureSet(task,project),publicScope=ledger.getJSONObject("scope"),scope=request.getJSONObject("reviewedScope"),discovery=result.getJSONObject("discovery");
        String objective=scope.getString("originalObjective"),origin=scope.getString("origin"),scopePin=request.getString("reviewedScopeSha256");
        if(!"asterion.control.native-evidence-directed-public-discovery/1".equals(discovery.opt("schema"))||!scopePin.equals(discovery.opt("reviewedScopeSha256"))||!scopePin.equals(publicScope.opt("originalPublicScopeSha256"))||!objective.equals(discovery.opt("originalObjective"))||!origin.equals(discovery.opt("actualOwnerOrigin"))||!Boolean.FALSE.equals(discovery.opt("newAuthorityGranted"))||!Boolean.FALSE.equals(discovery.opt("externalEffectsAuthorized")))throw new SecurityException("Original native cross-origin proposal scope changed");
        JSONArray receipts=ledger.getJSONArray("observations");HashMap<String,JSONObject> byPin=new HashMap<>();for(int i=0;i<receipts.length();i++){JSONObject raw=receipts.getJSONObject(i),receipt=raw.optJSONObject("observation");if(receipt==null)receipt=raw;String digest=receipt.getString("payloadSha256");if(byPin.put(digest,receipt)!=null)throw new SecurityException("Original crawler receipt identity repeated");}
        return new Basis(id,resultPin,project,objective,origin,scopePin,scope,discovery,byPin);
    }
    /** Match the native link normalization (same HTTPS host, raw path/query,
     * optional :443, no fragment). Do not resolve invented relative links. */
    static String normalizedPublicLink(String raw)throws Exception{
        if(raw==null||raw.getBytes(StandardCharsets.UTF_8).length>2048||!raw.startsWith("https://")||raw.codePoints().anyMatch(c->Character.isISOControl(c)||Character.isWhitespace(c)||Character.isSpaceChar(c))||raw.indexOf('\\')>=0)throw new SecurityException("Original HTTPS link identity required");
        URI parsed=new URI(raw);String origin=ControlPublicResearchWork.origin(raw);for(String label:parsed.getHost().split("\\.",-1))if(label.isEmpty()||label.startsWith("-")||label.endsWith("-"))throw new SecurityException("Exact public host required");String path=parsed.getRawPath(),query=parsed.getRawQuery();if(path==null||path.isEmpty())path="/";return origin+path+(query==null?"":"?"+query);
    }
    static String capturedAnchor(String source,int from,int to)throws Exception{
        int count=source.codePointCount(0,source.length());if(from<0||to<=from||to>count)throw new SecurityException("Original captured anchor span changed");return source.substring(source.offsetByCodePoints(0,from),source.offsetByCodePoints(0,to));
    }
    /** Check every source-bearing property the UI uses, against the actual
     * worker payload and exact link witness. Link text is evidence of a link,
     * not confirmation of the proposed external page's contents. */
    static void linkWitness(JSONObject proposal,JSONObject receipt,String oldOrigin)throws Exception{linkWitness(proposal,receipt,oldOrigin,false);}
    private static void linkWitness(JSONObject proposal,JSONObject receipt,String oldOrigin,boolean renewal)throws Exception{
        String raw=proposal.getString("originalLinkUrl"),destination=proposal.getString("url"),origin=proposal.getString("origin"),receiptPin=proposal.getString("sourceReceiptSha256");
        if(!destination.equals(normalizedPublicLink(raw))||!origin.equals(ControlPublicResearchWork.origin(destination))||renewal!=oldOrigin.equals(origin)||!Boolean.FALSE.equals(proposal.opt("externalPageContentVerified"))||
            proposal.optLong("directSignal",0)<=0&&(!renewal||!Boolean.TRUE.equals(proposal.opt("exactObservedAnchorAdmission"))))throw new SecurityException("Original public link proposal changed");
        String payloadJson=receipt.getString("payloadJson");JSONObject payload=receipt.getJSONObject("payload");
        if(!"asterion.control.integration-observation/1".equals(receipt.opt("schema"))||!"crawler.scoped_capture".equals(receipt.opt("capability"))||!"public-source-read".equals(receipt.opt("access"))||!Boolean.TRUE.equals(receipt.opt("observedOnly"))||!Boolean.FALSE.equals(receipt.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(receipt.opt("generalTruthEstablished"))||!receiptPin.equals(receipt.opt("payloadSha256"))||!receiptPin.equals(sha(payloadJson))||!pin(payload).equals(pin(new JSONObject(payloadJson)))||!Boolean.TRUE.equals(payload.opt("ok"))||!oldOrigin.equals(payload.opt("scopedOrigin"))||!Boolean.FALSE.equals(payload.opt("crossOriginRedirectsFollowed"))||!proposal.getString("sourceUrl").equals(payload.opt("source_url"))||!proposal.getString("sourceContentSha256").equals(payload.opt("content_sha256")))throw new SecurityException("Original captured source receipt changed");
        String text=payload.getString("text");if(!proposal.getString("textSha256").equals(sha(text)))throw new SecurityException("Original captured source text changed");
        JSONArray links=payload.getJSONArray("links");boolean found=false;for(int i=0;i<links.length();i++){
            JSONObject link=links.getJSONObject(i);if(!raw.equals(link.opt("url"))||!proposal.optString("originalLinkTitle","").equals(link.optString("label","")))continue;
            JSONArray anchor=proposal.optJSONArray("originalAnchorTextSpan");String original=proposal.optString("originalAnchor","");
            if(anchor==null){if(!link.isNull("anchorText")||!original.isEmpty()||!Boolean.FALSE.equals(proposal.opt("exactObservedAnchorAdmission")))continue;}
            else{if(anchor.length()!=2||!Boolean.TRUE.equals(proposal.opt("exactObservedAnchorAdmission"))||!"normalized-captured-text-unicode-positions".equals(link.opt("anchorBasis")))continue;int from=anchor.getInt(0),to=anchor.getInt(1);if(from!=link.optInt("anchorStart",-1)||to!=link.optInt("anchorEnd",-1)||!original.equals(link.opt("anchorText"))||!original.equals(capturedAnchor(text,from,to)))continue;}
            found=true;break;
        }if(!found)throw new SecurityException("The proposed public URL was not witnessed by the exact original captured link");
    }
    /** Recheck the reason a same-origin candidate could not be followed
     * within the previous finite grant. Never re-admit a previously visited
     * request/final URL as a renewal seed from that result. */
    static void sameOriginContinuation(JSONObject scope,JSONObject discovery,JSONObject proposal)throws Exception{
        String origin=scope.getString("origin"),url=proposal.getString("url"),reason=proposal.getString("continuationReason");
        int depth=proposal.getInt("depth"),maxDepth=scope.getInt("maxDepth");
        if(!origin.equals(proposal.opt("origin"))||!origin.equals(ControlPublicResearchWork.origin(url))||!"frontier-exhausted".equals(discovery.opt("state"))||depth<1||
            !("reviewed-page-limit".equals(reason)&&discovery.optInt("remainingReviewedPages",-1)==0&&depth<=maxDepth||
              "reviewed-depth-limit".equals(reason)&&depth==maxDepth+1))throw new SecurityException("Original reviewed source limit changed.");
        JSONArray completed=discovery.getJSONArray("actualCompletedObservations");
        if("reviewed-page-limit".equals(reason)&&completed.length()!=scope.getInt("maxPages"))throw new SecurityException("Original reviewed page extent changed.");
        boolean source=false;
        for(int i=0;i<completed.length();i++){
            JSONObject row=completed.getJSONObject(i);
            if(url.equals(row.opt("requestedUrl"))||url.equals(row.opt("finalUrl")))throw new SecurityException("This URL already has an original observation in the reviewed result.");
            if(proposal.getString("sourceReceiptSha256").equals(row.opt("actualReceiptSha256"))&&
                normalizedPublicLink(proposal.getString("sourceUrl")).equals(row.opt("finalUrl"))&&
                proposal.getString("sourceContentSha256").equals(row.opt("actualContentSha256"))&&row.optInt("depth",-1)==depth-1)source=true;
        }
        if(!source)throw new SecurityException("The renewal link's original completed capture changed.");
    }
    private static JSONObject selection(Basis basis,JSONObject proposal,boolean renewal)throws Exception{
        JSONObject receipt=basis.receipts.get(proposal.getString("sourceReceiptSha256"));if(receipt==null)throw new SecurityException("Original source receipt unavailable");
        if(renewal)sameOriginContinuation(basis.scope,basis.discovery,proposal);
        linkWitness(proposal,receipt,basis.originalOrigin,renewal);
        return new JSONObject().put("schema",renewal?RENEWAL_SCHEMA:SCHEMA).put("parentTaskId",basis.task).put("parentResultPin",basis.resultPin).put("project",basis.project).put("originalObjective",basis.originalObjective).put("originalOrigin",basis.originalOrigin).put("parentScopePin",basis.scopePin).put("proposalDigest",pin(proposal)).put("proposal",proposal).put("externalPageContentVerified",false).put("newAuthorityGranted",false).put("externalEffectsAuthorized",false);
    }
    static JSONArray choices(ControlCognitiveTasks tasks,String id,String resultPin)throws Exception{
        Basis original=basis(tasks,id,resultPin);JSONArray out=new JSONArray();
        for(String list:new String[]{RENEWAL,"crossOriginProposals"}){
            JSONArray proposals=original.discovery.optJSONArray(list);
            for(int i=0;proposals!=null&&i<proposals.length();i++){try{out.put(selection(original,proposals.getJSONObject(i),RENEWAL.equals(list)));}catch(InterruptedException stopped){throw stopped;}catch(Exception changed){/* no unverified link is presented */}}
        }return out;
    }
    private static JSONObject selected(ControlCognitiveTasks tasks,JSONObject chosen)throws Exception{
        Basis original=basis(tasks,chosen.getString("parentTaskId"),chosen.getString("parentResultPin"));String schema=chosen.getString("schema");
        boolean renewal=RENEWAL_SCHEMA.equals(schema);if(!renewal&&!SCHEMA.equals(schema))throw new SecurityException("Original source follow-up type changed.");
        JSONArray proposals=original.discovery.optJSONArray(renewal?RENEWAL:"crossOriginProposals");
        for(int i=0;proposals!=null&&i<proposals.length();i++){JSONObject proposal=proposals.getJSONObject(i);if(!chosen.getString("proposalDigest").equals(pin(proposal)))continue;JSONObject actual=selection(original,proposal,renewal);if(!pin(actual).equals(pin(chosen)))throw new SecurityException("Original selected public link changed");return actual;}throw new SecurityException("Original selected public link unavailable");
    }
    static JSONObject review(ControlCognitiveTasks tasks,JSONObject chosen,int pages,int depth)throws Exception{
        JSONObject exact=selected(tasks,chosen),proposal=exact.getJSONObject("proposal"),scope=ControlPublicResearchWork.scope(exact.getString("originalObjective"),proposal.getString("url"),pages,depth);
        JSONObject review=new JSONObject().put("schema",exact.getString("schema")).put("selected",exact).put("scope",scope).put("newAuthorityGranted",false).put("externalEffectsAuthorized",false);return review.put("reviewDigest",pin(review));
    }
    static JSONObject revalidate(ControlCognitiveTasks tasks,JSONObject reviewed)throws Exception{
        JSONObject scope=reviewed.getJSONObject("scope"),expected=review(tasks,reviewed.getJSONObject("selected"),scope.getInt("maxPages"),scope.getInt("maxDepth"));if(!pin(expected).equals(pin(reviewed)))throw new SecurityException("Exact owner-reviewed new origin or original source changed");return expected;
    }
    static void validateRequest(ControlCognitiveTasks tasks,JSONObject request)throws Exception{
        if(!request.has(FIELD))return;JSONObject reviewed=revalidate(tasks,request.getJSONObject(FIELD)),selected=reviewed.getJSONObject("selected");JSONArray deps=request.optJSONArray("hostEvidenceTaskDependencies");
        if(!ControlPublicResearchWork.OPERATION.equals(request.opt("operation"))||!ControlPublicResearchWork.AUTHORITY.equals(request.opt("hostPublicResearchAuthority"))||!selected.getString("project").equals(request.opt("project"))||!pin(reviewed.getJSONObject("scope")).equals(pin(request.getJSONObject("reviewedScope")))||deps==null||deps.length()!=1||!selected.getString("parentTaskId").equals(deps.optString(0)))throw new SecurityException("Exact research follow-up scope or original Work dependency changed");
    }
}
