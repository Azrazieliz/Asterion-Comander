package com.asterion.control;
import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.net.URI;
import java.util.Objects;
import java.util.UUID;

/** Existing encrypted Work scheduler's owner-reviewed public discovery quantum.
 * Actual read receipts are committed before new frontier planning. A reviewed
 * exact single origin and limits cannot be broadened by captured content. */
final class ControlPublicResearchWork {
    static final String OPERATION="cognition.integration.public_discovery.work";
    static final String AUTHORITY="asterion.control.owner-admitted-public-discovery-work/1";
    private static final String CURSOR="asterion.control.public-discovery-host-cursor/1";
    private static final String CAPABILITY="crawler.scoped_capture";
    private ControlPublicResearchWork(){}
    static String origin(String value)throws Exception{URI uri=new URI(value);String host=uri.getHost();if(!"https".equalsIgnoreCase(uri.getScheme())||host==null||uri.getRawUserInfo()!=null||uri.getPort()!=-1&&uri.getPort()!=443||!host.matches("[A-Za-z0-9.-]+"))throw new SecurityException("credential-free public HTTPS origin required");return "https://"+host.toLowerCase(java.util.Locale.ROOT);}
    private static JSONObject descriptor(JSONObject catalog)throws Exception{JSONObject found=null;JSONArray rows=catalog.getJSONArray("descriptors");for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if(!CAPABILITY.equals(row.opt("id")))continue;if(found!=null||!"public-source-read".equals(row.opt("access"))||!Boolean.FALSE.equals(row.opt("externalEffectsAuthorized"))||!Boolean.TRUE.equals(row.opt("ownerScopeReviewRequired"))||!NexusLibraryProtocol.sha(row.optString("revision")))throw new SecurityException("exact scoped crawler contract required");found=row;}if(found==null)throw new SecurityException("existing paired scoped crawler unavailable");return found;}
    static final String SUPERVISOR_SOURCE_KIND="exact-reviewed-public-research-origin",SUPERVISOR_CAPABILITY="research.discover_public_sources";
    static JSONObject supervisorDescriptor()throws Exception{return new JSONObject().put("id",SUPERVISOR_CAPABILITY).put("title","Research and compare original public source evidence").put("description","Discover relevant public documents from the exact reviewed origin using original captured source links, compare source claims and evidence, preserve disagreement and coverage.").put("sourceKind",SUPERVISOR_SOURCE_KIND).put("inputFields",new JSONArray().put("objective")).put("argumentContracts",new JSONArray().put(new JSONObject().put("name","objective").put("role","original-user-objective").put("required",true))).put("includesCapabilities",new JSONArray()).put("pure",true).put("publicationAuthorized",false);}
    static JSONObject supervisorScope(Context app,JSONObject selected,String project)throws Exception{
        if(!SUPERVISOR_SOURCE_KIND.equals(selected.opt("sourceKind"))||project.isBlank())throw new SecurityException("owner public source scope required");String alias=selected.getString("alias").trim(),seed=selected.getString("seed").trim();int pages=selected.getInt("maxPages"),depth=selected.getInt("maxDepth");if(alias.isBlank()||alias.length()>160)throw new IllegalArgumentException("unique owner scope label required");JSONObject validated=scope("Owner-selected public source scope",seed,pages,depth);String origin=validated.getString("origin"),pair=ControlIntegrationServices.pairedScope(app);JSONObject d=descriptor(ControlIntegrationServices.catalog(app,true));if(!pair.equals(ControlIntegrationServices.pairedScope(app)))throw new SecurityException("paired source scope changed");
        JSONObject body=new JSONObject().put("sourceKind",SUPERVISOR_SOURCE_KIND).put("alias",alias).put("name",alias+" @ "+origin).put("shortAlias",alias).put("project",project).put("seed",seed).put("origin",origin).put("maxPages",pages).put("maxDepth",depth).put("pairedScopePin",pair).put("descriptorRevision",d.getString("revision")).put("resourceScope","control:scoped-public-research:"+NexusLibraryProtocol.hash((pair+"\n"+origin).getBytes(java.nio.charset.StandardCharsets.UTF_8)));String pin=ControlCognitiveTasks.requestSha256(body);return body.put("scopeDigest",pin);
    }
    static boolean currentSupervisorScope(Context app,JSONObject old)throws Exception{JSONObject current=supervisorScope(app,old,old.getString("project"));return ControlCognitiveTasks.requestSha256(old).equals(ControlCognitiveTasks.requestSha256(current));}
    static JSONObject admitSupervisorLane(Context app,JSONObject source,JSONObject plan,String project,ControlNativeCognition.Kernel nativeCall)throws Exception{
        if(!currentSupervisorScope(app,source)||!project.equals(source.opt("project"))||!"public-discovery-work".equals(plan.opt("kind"))||!SUPERVISOR_CAPABILITY.equals(plan.opt("capability"))||plan.getJSONObject("inputs").length()!=1)throw new SecurityException("exact reviewed public supervisor lane changed");
        JSONObject exact=scope(plan.getJSONObject("inputs").getString("objective"),source.getString("seed"),source.getInt("maxPages"),source.getInt("maxDepth")),review=prepare(app,exact,nativeCall);if(!source.getString("pairedScopePin").equals(review.opt("pairedScopePin"))||!source.getString("descriptorRevision").equals(review.opt("descriptorRevision")))throw new SecurityException("original public source scope changed");return admit(app,review,project,nativeCall).put("parallelPublicSourceScope",source);
    }
    static JSONObject scope(String objective,String seed,int pages,int depth)throws Exception{if(objective.isBlank()||objective.length()>4000||seed.length()>2048||pages<1||pages>16||depth<0||depth>4)throw new IllegalArgumentException("reviewed source discovery bounds");String origin=origin(seed);return new JSONObject().put("schema","asterion.control.reviewed-public-discovery-scope/1").put("originalObjective",objective).put("origin",origin).put("seedUrls",new JSONArray().put(seed)).put("maxPages",pages).put("maxDepth",depth).put("sameOriginOnly",true).put("externalEffectsAuthorized",false);}
    static JSONObject prepare(Context app,JSONObject scope,ControlNativeCognition.Kernel nativeCall)throws Exception{
        String pairing=ControlIntegrationServices.pairedScope(app);JSONObject catalog=ControlIntegrationServices.catalog(app,true),descriptor=descriptor(catalog);JSONObject nativeReview=nativeCall.call(new JSONObject().put("operation","cognition.integration.discovery.scope").put("reviewedScope",scope));
        if(!pairing.equals(ControlIntegrationServices.pairedScope(app))||!"review-required".equals(nativeReview.opt("state"))||!Boolean.FALSE.equals(nativeReview.opt("authorityGranted"))||!Boolean.FALSE.equals(nativeReview.opt("externalEffectsAuthorized"))||!NexusLibraryProtocol.sha(nativeReview.optString("scopeSha256"))||!ControlCognitiveTasks.requestSha256(scope).equals(ControlCognitiveTasks.requestSha256(nativeReview.getJSONObject("scope"))))throw new SecurityException("exact native public discovery review not established");
        return new JSONObject().put("scope",scope).put("nativeReview",nativeReview).put("scopeSha256",nativeReview.getString("scopeSha256")).put("pairedScopePin",pairing).put("descriptorRevision",descriptor.getString("revision"));
    }
    static JSONObject admit(Context app,JSONObject reviewed,String project,ControlNativeCognition.Kernel nativeCall)throws Exception{
        JSONObject fresh=prepare(app,reviewed.getJSONObject("scope"),nativeCall);if(!ControlCognitiveTasks.requestSha256(reviewed).equals(ControlCognitiveTasks.requestSha256(fresh)))throw new SecurityException("original owner reviewed crawler scope changed");
        return new JSONObject().put("operation",OPERATION).put("hostPublicResearchAuthority",AUTHORITY).put("reviewedScope",fresh.getJSONObject("scope")).put("reviewedScopeSha256",fresh.getString("scopeSha256")).put("pairedScopePin",fresh.getString("pairedScopePin")).put("descriptorRevision",fresh.getString("descriptorRevision")).put("researchRunId",UUID.randomUUID().toString()).put("incrementalOriginalResearchProtocol",fresh.getJSONObject("nativeReview").optInt("incrementalOriginalResearchProtocol",0)).put("project",project);
    }
    private static JSONObject validate(Context app,JSONObject request)throws Exception{
        if(!OPERATION.equals(request.opt("operation"))||!AUTHORITY.equals(request.opt("hostPublicResearchAuthority"))||!NexusLibraryProtocol.sha(request.optString("reviewedScopeSha256"))||!NexusLibraryProtocol.sha(request.optString("descriptorRevision"))||request.optString("researchRunId").isBlank())throw new SecurityException("host_owner_public_discovery_required");
        if(!request.getString("pairedScopePin").equals(ControlIntegrationServices.pairedScope(app)))throw new SecurityException("paired_public_discovery_authority_changed");JSONObject reviewed=request.getJSONObject("reviewedScope");if(request.has("parallelPublicSourceScope")){JSONObject original=request.getJSONObject("parallelPublicSourceScope"),body=new JSONObject(original.toString());String digest=body.getString("scopeDigest");body.remove("scopeDigest");if(!digest.equals(ControlCognitiveTasks.requestSha256(body))||!digest.equals(request.opt("parallelSourceSnapshotDigest"))||!SUPERVISOR_SOURCE_KIND.equals(request.opt("parallelSourceKind"))||!original.getString("pairedScopePin").equals(request.opt("pairedScopePin"))||!original.getString("descriptorRevision").equals(request.opt("descriptorRevision"))||!original.getString("origin").equals(reviewed.opt("origin"))||!original.getString("seed").equals(reviewed.getJSONArray("seedUrls").getString(0))||original.getInt("maxPages")!=reviewed.getInt("maxPages")||original.getInt("maxDepth")!=reviewed.getInt("maxDepth"))throw new SecurityException("exact reviewed public supervisor scope changed");}if(!Boolean.TRUE.equals(reviewed.opt("sameOriginOnly"))||!Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized")))throw new SecurityException("same-origin scope required");return reviewed;
    }
    private static JSONObject ledger(JSONObject req,JSONArray observed,JSONObject analysisCursor,JSONObject frontier)throws Exception{return new JSONObject().put("schema",CURSOR).put("scopeSha256",req.getString("reviewedScopeSha256")).put("pairedScopePin",req.getString("pairedScopePin")).put("researchRunId",req.getString("researchRunId")).put("observations",observed).put("analysisCursor",analysisCursor==null?JSONObject.NULL:analysisCursor).put("retainedFinalFrontier",frontier==null?JSONObject.NULL:frontier);}
    private static JSONObject suspended(JSONObject cp,String blocker)throws Exception{JSONObject result=new JSONObject().put("schema","asterion.control.public-discovery-work-task/1").put("state","suspended").put("complete",false).put("objectiveComplete",false).put("checkpoint",cp).put("progress",new JSONObject().put("actualReadReceiptsRetained",cp.getJSONArray("observations").length()).put("phase",cp.isNull("analysisCursor")?"discovery":"native-source-analysis")).put("externalEffectsAuthorized",false);if(blocker!=null)result.put("blocker",new JSONObject().put("kind","paired-read-or-native-resource-unavailable").put("detail",blocker));return result;}
    private static JSONObject plan(JSONObject req,JSONObject scope,JSONArray receipts,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject p=call.call(new JSONObject().put("operation","cognition.integration.discovery.plan").put("objective",scope.getString("originalObjective")).put("reviewedScope",scope).put("reviewedScopeSha256",req.getString("reviewedScopeSha256")).put("observations",receipts));
        return validatedFrontier(req,scope,receipts,p);
    }
    private static JSONObject validatedFrontier(JSONObject req,JSONObject scope,JSONArray receipts,JSONObject p)throws Exception{
        if(!"asterion.control.native-evidence-directed-public-discovery/1".equals(p.opt("schema"))||!req.getString("reviewedScopeSha256").equals(p.opt("reviewedScopeSha256"))||!scope.getString("origin").equals(p.opt("actualOwnerOrigin"))||!scope.getString("originalObjective").equals(p.opt("originalObjective"))||!Boolean.FALSE.equals(p.opt("newAuthorityGranted"))||!Boolean.FALSE.equals(p.opt("externalEffectsAuthorized")))throw new SecurityException("original native scoped frontier changed");
        JSONArray completed=p.getJSONArray("actualCompletedObservations");
        if(completed.length()!=receipts.length())throw new SecurityException("original native scoped receipt count changed");
        for(int i=0;i<receipts.length();i++){
            JSONObject row=completed.getJSONObject(i),receipt=receipts.getJSONObject(i),payload=receipt.getJSONObject("payload");
            if(!receipt.getString("payloadSha256").equals(row.opt("actualReceiptSha256"))||!payload.getString("original_url").equals(row.opt("requestedUrl")))throw new SecurityException("original native scoped receipt lineage changed");
            if(Boolean.TRUE.equals(payload.opt("ok"))&&!payload.getString("content_sha256").equals(row.opt("actualContentSha256")))throw new SecurityException("original native scoped content identity changed");
            if(Boolean.FALSE.equals(payload.opt("ok"))&&!Objects.equals(payload.opt("reason"),row.opt("actualFailure")))throw new SecurityException("original native scoped failure identity changed");
        }
        return p;
    }
    private static Object optionalCitation(JSONObject value,String name){return value.isNull(name)?null:value.opt(name);}
    private record OriginalCapture(String receipt,String url,String revision,String textSha,byte[] utf8,Object citation){}
    /** The standalone public Work route delivers the actual retained source
     * witnesses. Checking only the ordered receipt digests cannot establish
     * that a returned claim's URL, span or original text belongs to them.
     * Match first actual original captures, retaining every read in the
     * untouched ledger; aliases are not a second content witness. */
    static void validateOriginalClaims(JSONObject research,JSONArray observed)throws Exception{
        java.util.Map<String,OriginalCapture> originals=new java.util.LinkedHashMap<>();
        for(int i=0;i<observed.length();i++){
            JSONObject receipt=observed.getJSONObject(i),payload=receipt.getJSONObject("payload");
            if(!Boolean.TRUE.equals(payload.opt("ok")))continue;
            String url=payload.getString("source_url"),revision=payload.getString("content_sha256");
            byte[] text=payload.getString("text").getBytes(java.nio.charset.StandardCharsets.UTF_8);
            OriginalCapture capture=new OriginalCapture(receipt.getString("payloadSha256"),url,revision,NexusLibraryProtocol.hash(text),text,optionalCitation(payload,"citation_id"));
            OriginalCapture prior=originals.putIfAbsent(url,capture);
            if(prior!=null&&(!prior.revision().equals(revision)||!java.util.Arrays.equals(prior.utf8(),text)))throw new SecurityException("Public source changed during capture; select versions explicitly.");
        }
        JSONArray rows=research.getJSONArray("sourceRows");if(rows.length()!=originals.size())throw new SecurityException("Original public source inventory changed.");
        java.util.Map<String,OriginalCapture> byRoot=new java.util.HashMap<>();java.util.Set<String> usedUrls=new java.util.HashSet<>();
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.getJSONObject(i);String root=row.getString("sourceRoot"),url=row.getString("url");OriginalCapture original=originals.get(url);
            if(original==null||!usedUrls.add(url)||!root.startsWith("crawler-source:")||!original.receipt().equals(row.opt("receiptSha256"))||
                !original.revision().equals(row.opt("sourceRevision"))||!original.textSha().equals(row.opt("sourceSha256"))||
                !Objects.equals(original.citation(),optionalCitation(row,"citation"))||byRoot.putIfAbsent(root,original)!=null)throw new SecurityException("Original public source row identity changed.");
        }
        JSONArray claims=research.getJSONArray("claims");
        for(int i=0;i<claims.length();i++){
            JSONObject claim=claims.getJSONObject(i);OriginalCapture original=byRoot.get(claim.getString("sourceRoot"));
            if(original==null||!original.receipt().equals(claim.opt("sourceReceiptSha256"))||!original.url().equals(claim.opt("url"))||
                !original.textSha().equals(claim.opt("sourceTextSha256"))||!Objects.equals(original.citation(),optionalCitation(claim,"citation")))throw new SecurityException("Original public claim citation changed.");
            JSONArray span=claim.getJSONArray("sourceSpan");if(span.length()!=2)throw new SecurityException("Original public claim byte span changed.");
            long start=span.getLong(0),end=span.getLong(1);
            if(start<0||end<=start||end>original.utf8().length)throw new SecurityException("Original public claim byte span changed.");
            byte[] quoted=claim.getString("originalSpan").getBytes(java.nio.charset.StandardCharsets.UTF_8);
            if(end-start!=quoted.length)throw new SecurityException("Original public claim is not the captured UTF-8 byte span.");
            for(int j=0;j<quoted.length;j++)if(original.utf8()[(int)start+j]!=quoted[j])throw new SecurityException("Original public claim is not the captured UTF-8 byte span.");
        }
    }
    static JSONObject quantum(Context app,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject scope=validate(app,req),saved=req.optJSONObject("checkpoint"),analysis=null,finalFrontier=null;JSONArray observed=new JSONArray();
        if(saved!=null){if(!CURSOR.equals(saved.opt("schema"))||!req.getString("reviewedScopeSha256").equals(saved.opt("scopeSha256"))||!req.getString("pairedScopePin").equals(saved.opt("pairedScopePin"))||!req.getString("researchRunId").equals(saved.opt("researchRunId")))throw new SecurityException("exact durable public discovery cursor required");observed=saved.getJSONArray("observations");analysis=saved.optJSONObject("analysisCursor");finalFrontier=saved.optJSONObject("retainedFinalFrontier");}
        JSONObject grant=req.optJSONObject("grant");grant=grant==null?new JSONObject():new JSONObject(grant.toString());grant.put("memoryBytes",grant.optLong("memoryBytes",64L<<20)).put("work",Math.max(1,grant.optLong("work",20000)));
        boolean incremental=req.optInt("incrementalOriginalResearchProtocol",0)==1;JSONObject stream=null,frontier;
        if(incremental){
            JSONObject q=new JSONObject().put("operation","cognition.integration.hybrid_workflow.scoped_research_step").put("objective",scope.getString("originalObjective")).put("reviewedScope",scope).put("reviewedScopeSha256",req.getString("reviewedScopeSha256")).put("observations",observed).put("grant",grant);
            if(analysis!=null)q.put("checkpoint",analysis);stream=call.call(q);validate(app,req);
            if(!"asterion.control.incremental-scoped-research/1".equals(stream.opt("schema"))||!req.getString("reviewedScopeSha256").equals(stream.opt("reviewedScopeSha256"))||!Boolean.FALSE.equals(stream.opt("newAuthorityGranted"))||!Boolean.FALSE.equals(stream.opt("externalEffectsAuthorized")))throw new SecurityException("changed native incremental source scope");
            String phase=stream.getString("state");analysis=stream.optJSONObject("checkpoint");
            if(phase.equals("acquiring-original")||phase.equals("proving-across-originals")){if(analysis==null)throw new SecurityException("original research cursor missing");return suspended(ledger(req,observed,analysis,null),null).put("blocker",stream.opt("blocker"));}
            if(!(phase.equals("source-read-required")||phase.equals("completed")||phase.equals("unavailable")))throw new SecurityException("unknown incremental research stage");
            frontier=validatedFrontier(req,scope,observed,stream.getJSONObject("frontier"));
            if((frontier.getJSONArray("nextCandidates").length()>0)!=phase.equals("source-read-required"))throw new SecurityException("incremental research frontier and phase differ");
        }else{frontier=plan(req,scope,observed,call);validate(app,req);}
        if(finalFrontier!=null){
            // A pre-renewal legacy cursor never retained this additive
            // witness inventory. Compare every original field unchanged;
            // current continuation proposals are freshly derived from the
            // same actual retained receipts, never copied from caller data.
            JSONObject comparable=frontier;
            if(!finalFrontier.has("sameOriginContinuationProposals")&&frontier.has("sameOriginContinuationProposals")){
                comparable=new JSONObject(frontier.toString());comparable.remove("sameOriginContinuationProposals");
            }
            if(!ControlCognitiveTasks.requestSha256(comparable).equals(ControlCognitiveTasks.requestSha256(finalFrontier)))throw new SecurityException("retained exact discovery result changed");
        }
        JSONArray next=frontier.getJSONArray("nextCandidates");if(next.length()>0){if((!incremental&&analysis!=null)||finalFrontier!=null||!"reviewed-frontier-ready".equals(frontier.opt("state"))||observed.length()>=scope.getInt("maxPages"))throw new SecurityException("invalid public discovery frontier extent");JSONObject candidate=next.getJSONObject(0);String url=candidate.getString("url"),origin=scope.getString("origin");if(!origin.equals(origin(url))||!origin.equals(candidate.opt("origin"))||candidate.getInt("depth")>scope.getInt("maxDepth"))throw new SecurityException("native discovery exceeded reviewed origin or depth");
            // Actual receipt is persisted by the scheduler before the next
            // native discovery or analysis quantum consumes it.
            try{JSONObject catalog=ControlIntegrationServices.catalog(app,true),d=descriptor(catalog);if(!req.getString("descriptorRevision").equals(d.opt("revision")))throw new SecurityException("reviewed scoped crawler revision changed");validate(app,req);JSONObject receipt=ControlIntegrationServices.scopedRead(app,catalog,new JSONObject().put("capability",CAPABILITY).put("revision",d.getString("revision")).put("access","public-source-read").put("request_id", req.getString("researchRunId")+"-"+observed.length()).put("inputs",new JSONObject().put("url",url).put("same_origin",origin).put("text_limit",Math.min(20000,Math.max(1000, (int)Math.min(20000,ProjectSourceText.availableHeap()/2048))))),scope,req.getString("pairedScopePin"));validate(app,req);JSONObject p=receipt.getJSONObject("payload");if(!url.equals(p.opt("original_url"))||!origin.equals(p.opt("scopedOrigin"))||!Boolean.FALSE.equals(p.opt("crossOriginRedirectsFollowed")))throw new SecurityException("actual worker scoped request changed");observed=new JSONArray(observed.toString()).put(receipt);return suspended(ledger(req,observed,incremental?analysis:null,null),null);
            }catch(SecurityException revoked){throw revoked;}catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){return suspended(ledger(req,observed,incremental?analysis:null,null),"The existing paired scoped crawler is unavailable. Actual retained reads were not repeated or replaced.");}}
        if(!"frontier-exhausted".equals(frontier.opt("state")))throw new SecurityException("unestablished discovery completion");int successes=0;for(int i=0;i<observed.length();i++)if(observed.getJSONObject(i).getJSONObject("payload").optBoolean("ok"))successes++;
        if(successes==0)return new JSONObject().put("schema","asterion.control.public-discovery-work-task/1").put("state","completed-with-unavailable-sources").put("complete",true).put("objectiveComplete",false).put("discovery",frontier).put("externalEffectsAuthorized",false);
        if(!incremental&&analysis==null){JSONObject started=call.call(new JSONObject().put("operation","cognition.integration.hybrid_workflow.research_start").put("objective",scope.getString("originalObjective")).put("observations",observed).put("grant",grant));validate(app,req);return suspended(ledger(req,observed,started.getJSONObject("checkpoint"),frontier),null);}
        JSONObject result=incremental?stream.getJSONObject("research"):call.call(new JSONObject().put("operation","cognition.integration.hybrid_workflow.research_advance").put("checkpoint",analysis).put("grant",grant));validate(app,req);if("suspended".equals(result.opt("state")))return suspended(ledger(req,observed,result.getJSONObject("checkpoint"),frontier),null).put("blocker",result.opt("blocker"));
        if(!"asterion.control.hybrid-research-comparison/1".equals(result.opt("schema"))||!"completed".equals(result.opt("state"))||(result.has("originalObjective")&&!scope.getString("originalObjective").equals(result.opt("originalObjective")))||!Boolean.FALSE.equals(result.opt("sourceTruthIndependentlyEstablished"))||!Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))throw new SecurityException("native original source comparison unavailable");JSONArray digests=result.getJSONArray("sourceReceiptDigests");if(digests.length()!=observed.length())throw new SecurityException("research comparison receipt count changed");for(int i=0;i<digests.length();i++)if(!Objects.equals(digests.getString(i),observed.getJSONObject(i).opt("payloadSha256")))throw new SecurityException("research comparison exact receipt lineage changed");
        validateOriginalClaims(result,observed);
        return new JSONObject().put("schema","asterion.control.public-discovery-work-task/1").put("state","completed-source-comparison").put("complete",true).put("objectiveComplete",false).put("scopeSha256",req.getString("reviewedScopeSha256")).put("discovery",frontier).put("research",result).put("actualOriginalAcquisitionHistory",incremental?stream.opt("actualOriginalAcquisitionHistory"):JSONObject.NULL).put("lastOriginalMissingPremiseEvaluation",incremental?stream.opt("lastOriginalMissingPremiseEvaluation"):JSONObject.NULL).put("independentSourceTruthEstablished",false).put("crossOriginFetchAuthorized",false).put("externalEffectsAuthorized",false);
    }
}
