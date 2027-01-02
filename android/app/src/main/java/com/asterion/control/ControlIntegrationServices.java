package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.IOException;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.Set;

/** Native cognition's live view of existing authorized worker integrations.
 * A descriptor is a hypothesis source, not a credential. The only invocation
 * path is the original pinned reverse worker route or existing paired PC LAN,
 * with exact service revision, request identity and observed receipt. */
final class ControlIntegrationServices {
    private static final String CATALOG="/api/v1/v2/intelligence/capabilities", READ="/api/v1/v2/intelligence/read";
    private static final String SKILL_DRAFT="/api/v1/v2/intelligence/skills/draft", SKILL_RUN="/api/v1/v2/intelligence/skills/run";
    private static final String NATIVE_DRAFT="/api/v1/v2/intelligence/native-skills/draft", NATIVE_LOAD="/api/v1/v2/intelligence/native-skills/load-approved";
    private static final String ARTIFACT_INSPECT="/api/v1/v2/laboratory/artifacts/inspect",ARTIFACT_GRAPH="/api/v1/v2/laboratory/artifacts/control-flow",ARTIFACT_COMPATIBILITY="/api/v1/v2/laboratory/artifacts/compatibility";
    private static final String ARTIFACT_INVENTORY="/api/v1/v2/laboratory/artifacts/inventory",ARTIFACT_DEPENDENCIES="/api/v1/v2/laboratory/artifacts/dependency-fit",ARTIFACT_PICKER="/api/v1/phone/file-picker";
    private static final String CATALOG_SCHEMA="asterion.control.integration-catalog/1";
    private static final String OBSERVATION_SCHEMA="asterion.control.integration-observation/1";
    private record Cached(String pairing,WindowsReverseRpc.Session session,long time,JSONObject catalog){}
    private static volatile Cached cached;
    private static volatile JSONObject recentCombined;
    private static volatile String recentCombinedPairing="";
    private static volatile long recentCombinedTime;
    private ControlIntegrationServices(){}

    private static String token(Context app){return app.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","");}
    private static String pairing(Context app)throws Exception{
        var preferences=app.getSharedPreferences("control",Context.MODE_PRIVATE);
        return ControlReviewedEvidence.sha(preferences.getString("url","")+"\n"+token(app));
    }
    /** Exact current pairing identity, never exposes or stores the bearer. */
    static String pairedScope(Context app)throws Exception{
        if(token(app).length()<32)throw new IOException("Windows worker pairing unavailable");return pairing(app);
    }
    private static JSONObject request(Context app,String path,JSONObject body)throws Exception{
        return request(app,path,body,()->true);
    }
    private static JSONObject request(Context app,String path,JSONObject body,java.util.function.BooleanSupplier permit)throws Exception{
        if(!Set.of(CATALOG,READ,SKILL_DRAFT,SKILL_RUN,NATIVE_DRAFT,NATIVE_LOAD,ARTIFACT_INSPECT,ARTIFACT_GRAPH,ARTIFACT_COMPATIBILITY,
            ARTIFACT_INVENTORY,ARTIFACT_DEPENDENCIES,ARTIFACT_PICKER).contains(path)||path.equals(CATALOG)!=(body==null))throw new SecurityException("unregistered_worker_service_route");
        if(!permit.getAsBoolean())throw new SecurityException("original_worker_review_retired");
        String bearer=token(app),pin=pairing(app);if(bearer.length()<32)throw new IOException("Windows worker pairing unavailable");
        if(!permit.getAsBoolean())throw new SecurityException("original_worker_review_retired");
        WindowsReverseRpc.Session reverse=WindowsReverseRpc.currentSession();
        if(reverse!=null){
            if(!permit.getAsBoolean())throw new SecurityException("original_worker_review_retired");
            JSONObject receipt=WindowsReverseRpc.requestWindows(app,body==null?"GET":"POST",path,bearer,body);
            if(!permit.getAsBoolean()||!pin.equals(pairing(app))||receipt.getInt("status")!=200)throw new IOException("Worker service unavailable or pairing changed");
            return receipt.getJSONObject("body");
        }
        // Exactly the same phone-owned paired LAN route as existing workflow
        // controls. No public origin, redirected token, or alternate bridge.
        if(!ControlPrivateVpn.pairedLanStillValid(app))throw new IOException("No current authenticated Windows worker route");
        String origin=app.getSharedPreferences("control",Context.MODE_PRIVATE).getString("url","").replaceAll("/+$","");
        if(origin.isBlank())throw new IOException("Paired worker origin unavailable");
        HttpURLConnection conn=ControlPrivateVpn.openPairedPc(app,new URL(origin+path));
        try{
            conn.setInstanceFollowRedirects(false);conn.setConnectTimeout(4000);conn.setReadTimeout(30000);
            conn.setRequestProperty("Authorization","Bearer "+bearer);
            if(!permit.getAsBoolean())throw new SecurityException("original_worker_review_retired");
            if(body!=null){conn.setRequestMethod("POST");conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");
                byte[] raw=body.toString().getBytes(StandardCharsets.UTF_8);if(!permit.getAsBoolean())throw new SecurityException("original_worker_review_retired");try(var stream=conn.getOutputStream()){stream.write(raw);}}
            int code=conn.getResponseCode();if(code!=200||!pin.equals(pairing(app)))throw new IOException("Worker service returned HTTP "+code+" or changed pairing");
            byte[] data;try(var stream=conn.getInputStream()){data=stream.readNBytes(500001);}
            if(data.length>500000)throw new IOException("Worker integration receipt too large");
            if(!permit.getAsBoolean()||!pin.equals(pairing(app)))throw new SecurityException("original_worker_review_retired");
            return new JSONObject(new String(data,StandardCharsets.UTF_8));
        }finally{conn.disconnect();}
    }
    private static void artifactPin(JSONObject exact)throws Exception{if(exact==null||exact.length()!=2||exact.optString("path").isBlank()||exact.optString("path").length()>2048||!NexusLibraryProtocol.sha(exact.optString("expected_sha256")))throw new SecurityException("exact_owner_artifact_path_and_sha_required");}
    static JSONObject artifactInspect(Context app,JSONObject exact)throws Exception{artifactPin(exact);return request(app,ARTIFACT_INSPECT,exact);}
    static JSONObject artifactGraph(Context app,JSONObject exact)throws Exception{artifactPin(new JSONObject().put("path",exact.get("path")).put("expected_sha256",exact.get("expected_sha256")));JSONArray entries=exact.getJSONArray("entry_addresses");if(exact.length()!=6||entries.length()<1||entries.length()>64||exact.getInt("section")<0||exact.getInt("section")>=96||exact.getLong("offset")<0||exact.getLong("offset")>64L*1024*1024||exact.getInt("length")<1||exact.getInt("length")>16384)throw new SecurityException("exact_native_artifact_window_required");return request(app,ARTIFACT_GRAPH,exact);}
    static JSONObject artifactCompatibility(Context app,JSONObject exact)throws Exception{if(exact.length()!=2)throw new SecurityException("exact_reviewed_artifact_pair_required");artifactPin(exact.getJSONObject("left"));artifactPin(exact.getJSONObject("right"));return request(app,ARTIFACT_COMPATIBILITY,exact);}
    static String artifactReviewScope(Context app)throws Exception{
        String phone=app.getSharedPreferences("agent",Context.MODE_PRIVATE).getString("token",""),windows=token(app);
        if(phone.length()<32||windows.length()<32)throw new SecurityException("original_artifact_pairing_unavailable");
        return NexusLibraryProtocol.hash(("static-artifact-review-scope/1\0"+
            NexusLibraryProtocol.hash(phone.getBytes(StandardCharsets.UTF_8))+"\0"+
            NexusLibraryProtocol.hash(windows.getBytes(StandardCharsets.UTF_8))).getBytes(StandardCharsets.UTF_8));
    }
    static JSONObject artifactPicker(Context app,JSONObject query,java.util.function.BooleanSupplier permit)throws Exception{
        if(query==null||query.length()!=(query.has("after")?3:2)||!query.has("path")||!"files".equals(query.opt("mode"))||
            !(query.isNull("path")||query.opt("path") instanceof String path&&!path.isBlank()&&path.length()<=2048)||
            query.has("after")&&(query.optJSONObject("after")==null||query.getJSONObject("after").length()!=2||
            !(query.getJSONObject("after").opt("name") instanceof String name)||name.isEmpty()||name.length()>2048||
            !(query.getJSONObject("after").opt("directory") instanceof Boolean)))throw new SecurityException("exact_owner_artifact_picker_required");
        return request(app,ARTIFACT_PICKER,query,permit);
    }
    static JSONObject artifactInventory(Context app,String path,String scope,java.util.function.BooleanSupplier permit)throws Exception{
        if(path==null||path.isBlank()||path.length()>2048||!permit.getAsBoolean()||!scope.equals(artifactReviewScope(app)))throw new SecurityException("original_artifact_review_scope_changed");
        return request(app,ARTIFACT_INVENTORY,new JSONObject().put("path",path).put("scope_pin",scope),permit);
    }
    private static void artifactLocator(JSONObject source)throws Exception{
        if(source==null||source.length()!=3||!NexusLibraryProtocol.sha(source.optString("locator_sha256")))throw new SecurityException("exact_original_artifact_locator_required");
        artifactPin(new JSONObject().put("path",source.getString("path")).put("expected_sha256",source.getString("expected_sha256")));
    }
    static JSONObject artifactDependencyFit(Context app,JSONObject consumer,JSONObject provider,String scope,java.util.function.BooleanSupplier permit)throws Exception{
        artifactLocator(consumer);artifactLocator(provider);
        if(!permit.getAsBoolean()||!scope.equals(artifactReviewScope(app)))throw new SecurityException("original_artifact_review_scope_changed");
        return request(app,ARTIFACT_DEPENDENCIES,new JSONObject().put("consumer",consumer).put("provider",provider).put("scope_pin",scope),permit);
    }
    static JSONObject catalog(Context app,boolean fresh)throws Exception{
        String pin=pairing(app);WindowsReverseRpc.Session session=WindowsReverseRpc.currentSession();Cached old=cached;
        if(!fresh&&old!=null&&old.pairing.equals(pin)&&old.session==session&&System.currentTimeMillis()-old.time<60000)
            return new JSONObject(old.catalog.toString());
        JSONObject value=request(app,CATALOG,null);
        if(!CATALOG_SCHEMA.equals(value.opt("schema"))||!Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))||
           !Boolean.TRUE.equals(value.opt("catalogDoesNotAuthorizeExecution"))||!value.optString("catalogRevision").matches("[0-9a-f]{64}")||
           value.optJSONArray("descriptors")==null)throw new SecurityException("invalid_live_integration_catalog");
        cached=new Cached(pin,session,System.currentTimeMillis(),new JSONObject(value.toString()));return value;
    }
    /** Fetch metadata only for relevant original user goals, or reuse an
     * already observed live catalog. This is resource selection, never an
     * interpretation or permission to call a service. */
    static JSONObject contextCatalog(Context app,String original,ControlNativeCognition.Kernel invoke){
        try{
            Cached old=cached;String lower=original.toLowerCase(Locale.ROOT);
            boolean relevant=lower.matches("(?s).*\\b(skill[s]?|plug[- ]?in[s]?|connector[s]?|integrations?|laborator(y|ies)|labs?|crawl(er|ers|ing)?|research|experiment[s]?|sources?|website[s]?|capabilities|nexus|preferences?|ratings?|appreciation|objectives?|calibration|improvements?|comparison[s]?|feature rating[s]?|ambition[s]?)\\b.*")
                ||lower.startsWith("integration ")||lower.startsWith("confirm integration")||lower.startsWith("build hybrid workflow ")||lower.startsWith("create hybrid workflow ")||lower.startsWith("complete hybrid workflow ")||lower.startsWith("continue hybrid workflow ")||lower.startsWith("review hybrid draft ");
            if(old==null&&!relevant)return null;
            if((lower.startsWith("integration ")||lower.startsWith("confirm integration"))&&recentCombined!=null&&pairing(app).equals(recentCombinedPairing)&&System.currentTimeMillis()-recentCombinedTime<60000)
                return new JSONObject(recentCombined.toString());
            JSONObject worker=null;
            if(WindowsReverseRpc.currentSession()!=null||ControlPrivateVpn.pairedLanStillValid(app))try{worker=catalog(app,false);}catch(Exception unavailable){}
            JSONArray partners=new JSONArray();
            boolean connectors=lower.matches("(?s).*\\b(plug[- ]?in[s]?|connector[s]?|integrations?|specialist[s]?|apps?)\\b.*")||lower.startsWith("integration ")||lower.startsWith("confirm integration")||lower.startsWith("build hybrid workflow ")||lower.startsWith("create hybrid workflow ")||lower.startsWith("complete hybrid workflow ")||lower.startsWith("continue hybrid workflow ")||lower.startsWith("review hybrid draft ");
            // The Nexus preference authority advertises reviewed mutations through
            // the signed application bridge, not its read-only preference catalogue.
            // Include these actions for a relevant preference goal even when the
            // owner never says "plugin" or "connector".
            boolean preferenceGoal=lower.matches("(?s).*\\b(nexus|preferences?|ratings?|appreciation|objectives?|calibration|improvements?|comparison[s]?|feature rating[s]?|ambition[s]?)\\b.*");
            if(connectors||preferenceGoal)try{
                JSONArray apps=AppBridge.list(app).getJSONArray("apps");
                for(int i=0;i<apps.length();i++){JSONObject entry=apps.getJSONObject(i);if(!entry.optBoolean("approved"))continue;
                    String pkg=entry.getString("package");
                    if(!connectors&&!NexusLibraryProtocol.PACKAGE.equals(pkg))continue;
                    JSONObject pack=AppBridge.capabilities(app,pkg);
                    if(!pack.optBoolean("ok")||!pack.optBoolean("owner_approved")||!pack.optBoolean("capabilities_available"))continue;
                    JSONArray actions=pack.getJSONArray("actions"),unique=new JSONArray();
                    for(int j=0;j<actions.length();j++){JSONObject action=actions.getJSONObject(j);String name=action.getString("name");
                        // Route telemetry belongs exclusively to the authenticated
                        // VPN publisher. It must not be surfaced as an owner action.
                        if(NexusLibraryProtocol.PACKAGE.equals(pkg)&&"download.route.observe".equals(name))continue;
                        if(!connectors&&!NexusPreferenceClient.reviewedAction(pkg,name))continue;
                        if(AppBridge.uniqueAction(actions,name))unique.put(action);}
                    partners.put(new JSONObject().put("package",entry.getString("package")).put("name",entry.optString("name"))
                        .put("authorityRevision",pack.getString("authority_revision")).put("ownerApproved",true).put("actions",unique));}
            }catch(Exception unavailable){}
            JSONObject nexus=null;
            if(relevant||preferenceGoal)try{nexus=NexusPreferenceClient.catalogOffer(app);}catch(Exception unavailable){}
            if(partners.length()==0&&nexus==null){if(worker!=null){recentCombined=new JSONObject(worker.toString());recentCombinedPairing=pairing(app);recentCombinedTime=System.currentTimeMillis();}return worker;}
            JSONObject merged=invoke.call(new JSONObject().put("operation","cognition.integration.catalog.compose")
                .put("worker",worker==null?JSONObject.NULL:worker).put("partners",partners)
                .put("nexusPreference",nexus==null?JSONObject.NULL:nexus));
            if(CATALOG_SCHEMA.equals(merged.opt("schema"))){recentCombined=new JSONObject(merged.toString());recentCombinedPairing=pairing(app);recentCombinedTime=System.currentTimeMillis();return merged;}return worker;
        }catch(Exception unavailable){return null;}
    }
    private static JSONObject descriptor(JSONObject catalog,String capability,String revision,String access)throws Exception{
        JSONArray rows=catalog.getJSONArray("descriptors");JSONObject found=null;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);
            if(capability.equals(row.opt("id"))&&revision.equals(row.opt("revision"))&&access.equals(row.opt("access"))){
                if(found!=null)throw new SecurityException("ambiguous_live_worker_service");found=row;}}
        if(found==null)throw new SecurityException("live_worker_service_contract_changed");return found;
    }
    static JSONObject read(Context app,JSONObject catalog,JSONObject plan)throws Exception{
        if(Set.of("contract.public_json_read","crawler.scoped_capture","projects.verification_choices","projects.verification_receipt","projects.self_upgrade_choices","projects.self_upgrade_receipt","projects.whole_project_compiler_choices","projects.whole_project_compiler_receipt","projects.nexus_improvement_receipt").contains(plan.optString("capability")))throw new SecurityException("scoped_crawler_requires_exact_owner_review");return readInternal(app,catalog,plan);
    }
    static JSONObject reviewedContractRead(Context app,String pair,JSONObject approved)throws Exception{
        String id="contract.public_json_read",url=approved.getString("url"),origin=approved.getString("same_origin");if(!pair.equals(pairedScope(app))||!"GET".equals(approved.opt("method"))||!Boolean.TRUE.equals(approved.opt("requiresSeparateOwnerApproval"))||!Boolean.FALSE.equals(approved.opt("credentialsSent"))||!Boolean.FALSE.equals(approved.opt("redirectsFollowed"))||!origin.equals(ControlPublicResearchWork.origin(url))||!ControlReviewedEvidence.sha("GET\n"+origin+"\n"+url).equals(approved.opt("request_digest")))throw new SecurityException("Exact public GET approval changed.");
        JSONObject catalog=catalog(app,true);JSONArray ds=catalog.getJSONArray("descriptors");JSONObject found=null;for(int i=0;i<ds.length();i++){JSONObject d=ds.getJSONObject(i);if(id.equals(d.opt("id"))&&"public-source-read".equals(d.opt("access"))&&Boolean.TRUE.equals(d.opt("ownerScopeReviewRequired"))){if(found!=null)throw new SecurityException("Ambiguous paired JSON reader.");found=d;}}if(found==null||!pair.equals(pairedScope(app)))throw new SecurityException("Reviewed paired JSON reader unavailable.");
        JSONObject z=readInternal(app,catalog,new JSONObject().put("capability",id).put("revision",found.getString("revision")).put("access","public-source-read").put("request_id","contract-"+java.util.UUID.randomUUID()).put("inputs",new JSONObject().put("url",url).put("same_origin",origin).put("request_digest",approved.getString("request_digest"))));if(!pair.equals(pairedScope(app)))throw new SecurityException("Worker changed.");return z;
    }
    static JSONObject priorBuildRead(Context app,String pair,String id,JSONObject inputs)throws Exception{
        if(!Set.of("projects.verification_choices","projects.verification_receipt","projects.self_upgrade_choices","projects.self_upgrade_receipt","projects.whole_project_compiler_choices","projects.whole_project_compiler_receipt","projects.nexus_improvement_receipt").contains(id)||!pair.equals(pairedScope(app)))throw new SecurityException("exact_paired_build_observation_required");JSONObject catalog=catalog(app,true);JSONArray ds=catalog.getJSONArray("descriptors");JSONObject selected=null;for(int i=0;i<ds.length();i++){JSONObject d=ds.getJSONObject(i);if(id.equals(d.opt("id"))&&"local-read".equals(d.opt("access"))&&Boolean.TRUE.equals(d.opt("ownerScopeReviewRequired"))){if(selected!=null)throw new SecurityException("Ambiguous paired previous build");selected=d;}}if(selected==null)throw new SecurityException("No prior build reader");JSONObject z=readInternal(app,catalog,new JSONObject().put("capability",id).put("revision",selected.getString("revision")).put("access","local-read").put("request_id","prior-build-"+java.util.UUID.randomUUID()).put("inputs",inputs));if(!pair.equals(pairedScope(app)))throw new SecurityException("Worker changed");return z;
    }
    static JSONObject scopedRead(Context app,JSONObject catalog,JSONObject plan,JSONObject reviewedScope,String pairedPin)throws Exception{
        if(!"crawler.scoped_capture".equals(plan.opt("capability"))||!pairedPin.equals(pairedScope(app))||!Boolean.TRUE.equals(reviewedScope.opt("sameOriginOnly"))||!Boolean.FALSE.equals(reviewedScope.opt("externalEffectsAuthorized")))throw new SecurityException("exact_scoped_crawler_owner_authority_required");
        JSONObject inputs=plan.getJSONObject("inputs");String origin=reviewedScope.getString("origin");if(!origin.equals(inputs.opt("same_origin"))||!origin.equals(ControlPublicResearchWork.origin(inputs.getString("url")))||!Boolean.TRUE.equals(descriptor(catalog,plan.getString("capability"),plan.getString("revision"),plan.getString("access")).opt("ownerScopeReviewRequired")))throw new SecurityException("exact_scoped_crawler_origin_or_contract_changed");
        JSONObject value=readInternal(app,catalog,plan);if(!pairedPin.equals(pairedScope(app)))throw new SecurityException("scoped_crawler_pairing_changed");return value;
    }
    private static JSONObject readInternal(Context app,JSONObject catalog,JSONObject plan)throws Exception{
        String id=plan.getString("capability"),revision=plan.getString("revision"),access=plan.getString("access"),requestId=plan.getString("request_id");
        if(!Set.of("local-read","public-source-read").contains(access)||!requestId.matches("[a-zA-Z0-9_-]{8,100}")||!revision.matches("[0-9a-f]{64}"))
            throw new SecurityException("unsupported_worker_service_scope");
        descriptor(catalog,id,revision,access);
        JSONObject request=new JSONObject().put("capability",id).put("revision",revision).put("request_id",requestId).put("inputs",plan.getJSONObject("inputs"));
        JSONObject reply=request(app,READ,request);
        String payload=reply.getString("payloadJson"),digest=reply.getString("payloadSha256");
        if(!OBSERVATION_SCHEMA.equals(reply.opt("schema"))||!id.equals(reply.opt("capability"))||!revision.equals(reply.opt("revision"))||
            !requestId.equals(reply.opt("requestId"))||!access.equals(reply.opt("access"))||!ControlReviewedEvidence.sha(payload).equals(digest)||
            !Boolean.TRUE.equals(reply.opt("observedOnly"))||!Boolean.FALSE.equals(reply.opt("externalEffectsAuthorized"))||
            !ControlCognitiveTasks.requestSha256(new JSONObject(payload)).equals(ControlCognitiveTasks.requestSha256(reply.getJSONObject("payload"))))
            throw new SecurityException("worker_observation_identity_changed");
        return reply;
    }
    static JSONObject observeSkillCatalog(Context app)throws Exception{
        JSONObject c=catalog(app,false);JSONArray rows=c.getJSONArray("descriptors");
        for(int i=0;i<rows.length();i++){JSONObject d=rows.getJSONObject(i);if(!"skills.catalog".equals(d.opt("id")))continue;
            return read(app,c,new JSONObject().put("capability",d.getString("id")).put("revision",d.getString("revision"))
                .put("access",d.getString("access")).put("request_id","integration-"+java.util.UUID.randomUUID().toString()).put("inputs",new JSONObject()));}
        throw new IOException("Worker skill catalog unavailable");
    }
    static String describe(JSONObject receipt)throws Exception{
        JSONObject data=receipt.getJSONObject("payload");String id=receipt.getString("capability");
        StringBuilder text=new StringBuilder("Observed from the authorized worker:");
        JSONArray items=data.optJSONArray("items");if(items==null)items=data.optJSONArray("candidates");
        if(items!=null){
            text.append(" ").append(items.length()).append(" records.");
            for(int i=0;i<Math.min(items.length(),20);i++){JSONObject row=items.optJSONObject(i);if(row==null)continue;
                text.append("\n• ").append(row.optString("id",row.optString("repo","Record"))).append(" · ").append(row.optString("state","observed"));
                if(row.has("version"))text.append(" · version ").append(row.optInt("version"));}
            if(items.length()>20)text.append("\nAdditional records retained in the exact observation.");
        }else if(id.equals("skills.inspect")){
            text.append(" ").append(data.optString("id")).append(" · version ").append(data.optInt("version")).append(" · ").append(data.optString("state"));
        }else if(id.startsWith("crawler.")){
            JSONArray sources=data.optJSONArray("sources");
            if(sources==null)sources=data.optJSONArray("results");
            if(sources==null)sources=new JSONArray().put(data);
            for(int i=0;i<sources.length();i++){JSONObject row=sources.optJSONObject(i);if(row==null)continue;
                text.append("\n• ").append(row.optString("citation_id","Source")).append(" ").append(row.optString("final_url",row.optString("original_url","")));
                if(!row.optBoolean("ok",false)){text.append(" · ").append(row.optString("reason","capture not established"));continue;}
                String original=row.optString("text");if(!original.isBlank())text.append("\n").append(original,0,Math.min(original.length(),900));}
            text.append("\nOriginal captured evidence is retained with its source receipt; it is not automatically established as true.");
        }else text.append(" ").append(data.optInt("count",0)).append(" records returned.");
        return text.toString();
    }
    static JSONObject createSkillDraft(Context app,JSONObject owner,JSONObject result)throws Exception{
        JSONObject plan=result.getJSONObject("plan");
        String text=owner.optString("text","").toLowerCase(Locale.ROOT).trim();
        if(!(text.startsWith("create a skill")||text.startsWith("build a skill")||text.startsWith("design a skill")||text.startsWith("invent a skill")||text.startsWith("create a reusable skill")||text.startsWith("build a reusable skill")))
            throw new SecurityException("explicit_skill_creation_required");
        if(!"integration-skill-draft".equals(plan.opt("kind"))||!plan.optString("skill_id").matches("control:skill-[0-9a-f]{16}")||
            !Boolean.FALSE.equals(plan.getJSONObject("workflow").opt("externalEffectsAuthorized")))throw new SecurityException("source_typed_skill_draft_required");
        JSONObject draft=request(app,SKILL_DRAFT,new JSONObject().put("skill_id",plan.getString("skill_id")).put("description",plan.getString("description"))
            .put("workflow",plan.getJSONObject("workflow")));
        if(!plan.getString("skill_id").equals(draft.opt("id"))||!"draft".equals(draft.opt("state"))||!Boolean.TRUE.equals(draft.opt("owner_approval_required")))
            throw new SecurityException("actual_skill_draft_receipt_required");
        return result.put("state","answered").put("phase","done").put("blocker",JSONObject.NULL).put("blocked",false)
            .put("objectiveComplete",false).put("answers",new JSONObject().put("status","integration-skill-draft-created").put("actualSkillStudioDraft",draft).put("externalEffectsAuthorized",false))
            .put("answer","Created a reusable workflow draft in Skill Studio: "+draft.getString("id")+". It has "+plan.getJSONObject("workflow").getJSONArray("steps").length()+" executable source-bound steps. The exact version must be approved before running.");
    }
    static JSONObject runSkill(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject plan=result.getJSONObject("plan");
        String text=owner.optString("text","").toLowerCase(Locale.ROOT).trim();
        if(!(text.startsWith("run integration skill ")||text.startsWith("execute integration skill "))||!"integration-skill-run".equals(plan.opt("kind")))throw new SecurityException("explicit_integration_skill_execution_required");
        String id=plan.getString("skill_id");JSONObject catalog=catalog(app,true);JSONArray rows=catalog.getJSONArray("descriptors");JSONObject descriptor=null;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if("skills.inspect".equals(row.opt("id")))descriptor=row;}
        if(descriptor==null)throw new IOException("Current Skill Studio approval state unavailable");
        JSONObject inspected=read(app,catalog,new JSONObject().put("capability","skills.inspect").put("revision",descriptor.getString("revision")).put("access","local-read").put("request_id","integration-"+java.util.UUID.randomUUID()).put("inputs",new JSONObject().put("skill_id",id)));
        JSONObject current=inspected.getJSONObject("payload");
        if(!id.equals(current.opt("id"))||!"approved".equals(current.opt("state"))||!"service-workflow".equals(current.getJSONObject("definition").opt("kind")))throw new SecurityException("exact_integration_skill_approval_required");
        JSONObject executed=request(app,SKILL_RUN,new JSONObject().put("skill_id",id).put("revision",current.getString("sha256")).put("version",current.getInt("version"))
            .put("approval_ms",current.getLong("approved_ms")).put("request_id",plan.getString("request_id")).put("inputs",plan.getJSONObject("inputs")));
        if(!"asterion.control.integration-skill-run/1".equals(executed.opt("schema"))||!id.equals(executed.opt("skillId"))||!current.getString("sha256").equals(executed.opt("revision"))||!plan.getString("request_id").equals(executed.opt("requestId")))throw new SecurityException("exact_integration_skill_run_receipt_required");
        JSONArray observations=executed.getJSONArray("observations");StringBuilder answer=new StringBuilder("Skill ").append(id).append(": ").append(executed.optString("state")).append(". Actual observations: ").append(observations.length());
        JSONArray sourceDependencies=new JSONArray();JSONObject definition=current.getJSONObject("definition").getJSONObject("workflow");
        JSONArray steps=definition.getJSONArray("steps");
        ControlSkillReceipt.validate(executed,steps,id,current.getString("sha256"),current.getInt("version"),plan.getString("request_id"));
        for(int i=0;i<observations.length();i++){JSONObject wrapped=observations.getJSONObject(i),receipt=wrapped.getJSONObject("observation"),step=null;
            for(int j=0;j<steps.length();j++)if(steps.getJSONObject(j).getString("id").equals(wrapped.opt("step")))step=steps.getJSONObject(j);
            if(step==null||!step.getString("capability").equals(receipt.opt("capability"))||!step.getString("revision").equals(receipt.opt("revision"))||!ControlReviewedEvidence.sha(receipt.getString("payloadJson")).equals(receipt.opt("payloadSha256")))
                throw new SecurityException("skill_step_observation_identity_changed");
            JSONObject binding=new JSONObject().put("capability",receipt.getString("capability")).put("revision",receipt.getString("revision")).put("access",receipt.getString("access"))
                .put("request_id",receipt.getString("requestId")).put("originalSource",plan.getString("originalSource")).put("originalObjective",owner.getString("text"));
            JSONObject admitted=admit(app,store,owner,result,invoke,binding,receipt);if(admitted.has("sourceRoot"))sourceDependencies.put(admitted.getString("sourceRoot"));
            answer.append("\n").append(describe(receipt));}
        JSONObject context=result.optJSONObject("context");if(context!=null){JSONObject discourse=context.optJSONObject("discourse");if(discourse==null)context.put("discourse",discourse=new JSONObject());
            discourse.put("lastEvidenceObservationKind","skill").put("lastIntegrationSkillRun",new JSONObject().put("sourceDependencies",sourceDependencies).put("run",executed));}
        return result.put("state","answered").put("phase","done").put("blocker",JSONObject.NULL).put("blocked",false).put("objectiveComplete",false)
            .put("answers",new JSONObject().put("status","integration-skill-run-"+executed.getString("state")).put("actualSkillRun",executed).put("externalEffectsAuthorized",false)).put("answer",answer.toString());
    }
    private static String nativeCapsuleIdentity(JSONObject capsule,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject checked=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.inspect").put("capsule",capsule));
        String digest=capsule.getString("digest");
        if(!digest.matches("[0-9a-f]{64}")||!digest.equals(checked.opt("skillDigest"))||!"valid-portable-native-computation-skill".equals(checked.opt("state"))||!Boolean.FALSE.equals(checked.opt("externalEffectsAuthorized")))
            throw new SecurityException("native_portable_skill_semantic_validation_required");
        return digest;
    }
    static JSONObject draftNativeCapsule(Context app,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject plan=result.getJSONObject("plan");
        String text=owner.optString("text","").toLowerCase(Locale.ROOT).trim();
        if(!text.startsWith("register native skill ")||!text.endsWith(" in skill studio")||!"native-computation-skill-registry-draft".equals(plan.opt("kind"))||plan.optInt("expected_version",-1)!=0)
            throw new SecurityException("explicit_native_capsule_registration_required");
        JSONObject capsule=plan.getJSONObject("capsule");
        String requestedName=text.substring("register native skill ".length(),text.length()-" in skill studio".length()).trim();
        if(!requestedName.equals(capsule.getJSONObject("body").optString("name")))throw new SecurityException("native_capsule_name_does_not_match_owner_request");
        String digest=nativeCapsuleIdentity(capsule,invoke);
        String id="native:skill-"+digest.substring(0,16);
        if(!id.equals(plan.opt("skill_id")))throw new SecurityException("native_capsule_registry_identity_changed");
        JSONObject draft=request(app,NATIVE_DRAFT,new JSONObject().put("skill_id",id).put("description",plan.getString("description")).put("capsule",capsule).put("expected_version",0));
        if(!id.equals(draft.opt("id"))||!"draft".equals(draft.opt("state"))||!digest.equals(draft.opt("nativeCapsuleDigest"))||!Boolean.TRUE.equals(draft.opt("owner_approval_required"))||!Boolean.FALSE.equals(draft.opt("nativeProgramExecutedByWorker")))
            throw new SecurityException("exact_portable_skill_draft_receipt_required");
        return result.put("state","answered").put("phase","done").put("blocker",JSONObject.NULL).put("blocked",false).put("objectiveComplete",true)
            .put("answers",new JSONObject().put("status","native-computation-skill-registered-draft").put("draft",draft).put("externalEffectsAuthorized",false))
            .put("answer","Registered portable native skill "+id+" in Skill Studio as draft version "+draft.getInt("version")+". Its exact version still requires owner approval before registered execution.");
    }
    /** A separate explicit reviewed transfer of one retained private capsule
     * only to the already paired Skill Studio. Exact source bytes are carried
     * as JSON text so Android cannot change floating-point token types. */
    static JSONObject preciseRetainedNativeDraft(Context app,JSONObject review,String raw,ControlNativeCognition.Kernel invoke,java.util.function.BooleanSupplier current)throws Exception{
        String pairing=review.getString("pairingScope"),original=review.getString("localOriginalArtifactSha256"),skill=review.getString("nativeCapsuleDigest"),id=review.getString("registrySkillId");
        if(current==null||!current.getAsBoolean()||!pairing.equals(pairedScope(app))||!NexusLibraryProtocol.sha(original)||!NexusLibraryProtocol.sha(skill)||!id.equals("native:skill-"+skill.substring(0,16))||review.getInt("expectedVersion")!=0||!Boolean.TRUE.equals(review.opt("embeddedOriginalSourceWillBeCopiedToCurrentPairedWorker"))||!Boolean.TRUE.equals(review.opt("separateRegistryOwnerApprovalRequired"))||!Boolean.FALSE.equals(review.opt("activationAuthorized"))||!Boolean.FALSE.equals(review.opt("executionAuthorized"))||!Boolean.FALSE.equals(review.opt("publicPublicationAuthorized"))||!original.equals(NexusLibraryProtocol.hash(raw.getBytes(StandardCharsets.UTF_8))))throw new SecurityException("exact private native registry draft review required");
        verifyExactNativeDraftCarrier(raw,original,skill,invoke);
        if(!current.getAsBoolean()||!pairing.equals(pairedScope(app)))throw new SecurityException("draft transfer review retired");
        JSONObject draft=request(app,NATIVE_DRAFT,new JSONObject().put("skill_id",id).put("description","Owner-reviewed portable native candidate "+skill.substring(0,16)).put("capsule_json",raw).put("original_artifact_sha256",original).put("exact_encoding",true).put("expected_version",0));
        String stored=draft.getString("artifactSha256"),reopened=draft.getString("capsuleJson");
        if(!current.getAsBoolean()||!pairing.equals(pairedScope(app))||!id.equals(draft.opt("id"))||draft.getInt("version")!=1||!"draft".equals(draft.opt("state"))||!NexusLibraryProtocol.sha(draft.optString("sha256"))||!skill.equals(draft.opt("nativeCapsuleDigest"))||!original.equals(draft.opt("originalArtifactSha256"))||!NexusLibraryProtocol.sha(stored)||!stored.equals(NexusLibraryProtocol.hash(reopened.getBytes(StandardCharsets.UTF_8)))||!Boolean.TRUE.equals(draft.opt("actualReopenedDraftArtifactVerified"))||!Boolean.TRUE.equals(draft.opt("owner_approval_required"))||!Boolean.FALSE.equals(draft.opt("nativeSemanticValidationEstablishedByWorker"))||!Boolean.FALSE.equals(draft.opt("nativeProgramExecutedByWorker"))||!Boolean.FALSE.equals(draft.opt("externalEffectsAuthorized")))throw new SecurityException("actual exact paired registry draft receipt required");
        verifyExactNativeDraftCarrier(reopened,stored,skill,invoke);
        if(!current.getAsBoolean()||!pairing.equals(pairedScope(app)))throw new SecurityException("draft transfer owner scope changed after receipt");
        return new JSONObject().put("schema","asterion.control.private-portable-registry-draft-receipt/1").put("reviewDigest",review.getString("reviewDigest")).put("skillId",id).put("version",draft.getInt("version")).put("registryRevision",draft.getString("sha256")).put("localOriginalArtifactSha256",original).put("actualWorkerStoredArtifactSha256",stored).put("nativeCapsuleDigest",skill).put("actualWorkerReopenedCarrierNativeValidated",true).put("state","draft").put("separateRegistryOwnerApprovalRequired",true).put("activationAuthorized",false).put("executionAuthorized",false).put("independentQualificationEstablished",false).put("publicPublicationAuthorized",false);
    }
    private static void verifyExactNativeDraftCarrier(String raw,String artifact,String skill,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject observed=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("mode","inspect").put("capsuleJson",raw).put("artifactSha256",artifact).put("skillDigest",skill));
        if(!"valid-portable-native-computation-skill".equals(observed.opt("state"))||!skill.equals(observed.opt("skillDigest"))||!Boolean.FALSE.equals(observed.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(observed.opt("independentQualificationEstablished")))throw new SecurityException("native exact registry draft artifact validation required");
    }
    static JSONObject runNativeCapsule(Context app,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject plan=result.getJSONObject("plan");String text=owner.optString("text","").toLowerCase(Locale.ROOT).trim();
        boolean resume=text.startsWith("resume registered native skill ");
        if(!(resume||text.startsWith("run registered native skill ")||text.startsWith("execute registered native skill "))||!"native-computation-skill-registry-run".equals(plan.opt("kind")))
            throw new SecurityException("explicit_registered_native_skill_run_required");
        String id=plan.getString("skill_id");JSONObject retained=null;
        JSONObject context=result.getJSONObject("context"),discourse=context.optJSONObject("discourse");
        if(discourse==null)context.put("discourse",discourse=new JSONObject());
        JSONObject continuations=discourse.optJSONObject("registeredNativeSkillContinuations");
        if(continuations==null)discourse.put("registeredNativeSkillContinuations",continuations=new JSONObject());
        if(resume){
            retained=continuations.getJSONObject(id);
            if(!id.equals(text.substring("resume registered native skill ".length()).trim())||!id.equals(retained.opt("skillId"))||!plan.getString("request_id").equals(retained.opt("requestId"))||!ControlCognitiveTasks.requestSha256(retained).equals(ControlCognitiveTasks.requestSha256(plan.getJSONObject("retainedContinuation"))))
                throw new SecurityException("exact_retained_registered_native_skill_cursor_required");
        }else{
            String prefix=text.startsWith("run registered native skill ")?"run registered native skill ":"execute registered native skill ";
            int at=text.indexOf(" with ",prefix.length());
            if(at<0||!id.equals(text.substring(prefix.length(),at).trim())||!ControlCognitiveTasks.requestSha256(new JSONObject(owner.getString("text").trim().substring(at+6))).equals(ControlCognitiveTasks.requestSha256(plan.getJSONObject("inputs"))))
                throw new SecurityException("registered_native_skill_inputs_do_not_match_owner_request");
        }
        JSONObject admitted=approvedNativeCapsule(app,id,invoke),capsule=admitted.getJSONObject("capsule");String digest=capsule.getString("digest");
        JSONObject grant=owner.optJSONObject("grant");grant=grant==null?new JSONObject():new JSONObject(grant.toString());grant.put("steps",Math.max(1,Math.min(20000,grant.optLong("work",20000))));
        JSONObject run;
        if(resume){
            JSONObject prior=retained.getJSONObject("approvalReceipt"),checkpoint=retained.getJSONObject("checkpoint"),value=checkpoint.getJSONObject("value");
            if(!id.equals(prior.opt("skillId"))||prior.getInt("version")!=admitted.getInt("version")||!prior.getString("revision").equals(admitted.opt("revision"))||prior.getLong("approvalMs")!=admitted.getLong("approvalMs")||!prior.getString("artifactSha256").equals(admitted.opt("artifactSha256"))||!plan.getString("request_id").equals(value.opt("requestId"))||!digest.equals(value.getJSONObject("capsule").opt("digest")))
                throw new SecurityException("registered_native_skill_approval_or_cursor_changed");
            run=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.resume").put("checkpoint",checkpoint).put("grant",grant));
        }else{
            run=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.start").put("capsule",capsule).put("inputs",plan.getJSONObject("inputs")).put("requestId",plan.getString("request_id")).put("grant",grant));
            if("suspended".equals(run.opt("state")))run=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.resume").put("checkpoint",run.getJSONObject("checkpoint")).put("grant",grant));
        }
        boolean complete="completed".equals(run.opt("state"))&&Boolean.TRUE.equals(run.opt("executionEstablished"))&&digest.equals(run.opt("skillDigest"))&&plan.getString("request_id").equals(run.opt("requestId"));
        boolean suspended="suspended".equals(run.opt("state"));
        JSONObject receipt=new JSONObject(admitted.toString());receipt.remove("capsule");receipt.put("nativeCapsuleDigest",digest);
        if(suspended){
            String sourceRoot=resume?retained.getString("sourceRoot"):plan.getString("originalSource");
            continuations.put(id,new JSONObject().put("skillId",id).put("requestId",plan.getString("request_id")).put("sourceRoot",sourceRoot).put("approvalReceipt",receipt).put("checkpoint",run.getJSONObject("checkpoint")));
        }else continuations.remove(id);
        JSONObject answers=new JSONObject().put("status",complete?"registered-native-skill-executed":suspended?"registered-native-skill-suspended":"registered-native-skill-blocked").put("approvalReceipt",receipt).put("execution",run).put("externalEffectsAuthorized",false);
        if(complete)return result.put("state","answered").put("phase","done").put("blocker",JSONObject.NULL).put("blocked",false).put("objectiveComplete",true).put("answers",answers).put("answer","Executed approved native skill "+id+" locally. Results: "+run.getJSONObject("results"));
        return result.put("state","unresolved").put("phase","blocked").put("blocked",true).put("objectiveComplete",false).put("answers",answers).put("blocker",new JSONObject().put("kind","native-computation-skill-execution").put("detail",suspended?"Native work grant exhausted; exact approved continuation retained. Explicitly resume registered native skill "+id+".":"Native execution did not complete.")).put("answer",suspended?"The approved native skill did not finish in this grant. Resume registered native skill "+id+" to continue the exact approved cursor.":"The approved native skill did not finish. No completed result was asserted.");
    }
    /** Observe approval through the existing paired registry. No user inputs,
     * invocation, creation or approval request are sent to the worker. */
    static JSONObject approvedNativeDefinition(Context app,String id)throws Exception{
        JSONObject catalog=catalog(app,true);JSONArray rows=catalog.getJSONArray("descriptors");JSONObject descriptor=null;
        for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i);if("skills.inspect".equals(row.opt("id")))descriptor=row;}
        if(descriptor==null)throw new IOException("Exact Skill Studio approval unavailable");
        JSONObject observed=read(app,catalog,new JSONObject().put("capability","skills.inspect").put("revision",descriptor.getString("revision")).put("access","local-read").put("request_id","integration-"+java.util.UUID.randomUUID()).put("inputs",new JSONObject().put("skill_id",id)));
        JSONObject current=observed.getJSONObject("payload"),definition=current.getJSONObject("definition");
        if(!id.equals(current.opt("id"))||!"approved".equals(current.opt("state"))||!"native-computation-capsule".equals(definition.opt("kind"))||current.optLong("approved_ms")<=0)
            throw new SecurityException("exact_native_capsule_owner_approval_required");
        return current;
    }
    static JSONObject approvedNativeCapsule(Context app,String id,ControlNativeCognition.Kernel invoke)throws Exception{return approvedNativeCapsule(app,id,invoke,false);}
    static JSONObject approvedNativeCapsule(Context app,String id,ControlNativeCognition.Kernel invoke,boolean exactEncoding)throws Exception{
        JSONObject current=approvedNativeDefinition(app,id),definition=current.getJSONObject("definition");
        JSONObject query=new JSONObject().put("skill_id",id).put("version",current.getInt("version")).put("revision",current.getString("sha256")).put("approval_ms",current.getLong("approved_ms"));if(exactEncoding)query.put("exact_encoding",true);JSONObject admitted=request(app,NATIVE_LOAD,query);
        if(!"asterion.control.registered-native-computation-skill/1".equals(admitted.opt("schema"))||!id.equals(admitted.opt("skillId"))||current.getInt("version")!=admitted.getInt("version")||!current.getString("sha256").equals(admitted.opt("revision"))||current.getLong("approved_ms")!=admitted.getLong("approvalMs")||!definition.getString("artifactSha256").equals(admitted.opt("artifactSha256"))||!Boolean.TRUE.equals(admitted.opt("exactApprovedPortableDefinitionObserved"))||!Boolean.FALSE.equals(admitted.opt("nativeProgramExecutedByWorker")))
            throw new SecurityException("approved_native_capsule_receipt_identity_changed");
        String digest;if(exactEncoding){String raw=admitted.getString("capsuleJson"),expected=definition.getString("nativeCapsuleDigest");JSONObject verified=invoke.call(new JSONObject().put("operation","cognition.integration.native_skill.exact_transport").put("mode","inspect").put("capsuleJson",raw).put("artifactSha256",admitted.getString("artifactSha256")).put("skillDigest",expected));if(!"valid-portable-native-computation-skill".equals(verified.opt("state"))||!Boolean.FALSE.equals(verified.opt("externalEffectsAuthorized")))throw new SecurityException("exact native skill validation required");digest=verified.getString("skillDigest");admitted.put("capsule",new JSONObject(raw));}else digest=nativeCapsuleIdentity(admitted.getJSONObject("capsule"),invoke);
        if(!digest.equals(definition.opt("nativeCapsuleDigest")))throw new SecurityException("approved_native_capsule_semantics_changed");
        return admitted;
    }
    private static JSONObject admit(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke,JSONObject plan,JSONObject receipt)throws Exception{
        JSONObject context=result.optJSONObject("context");
        JSONObject admitted=new JSONObject().put("state","source-context-unavailable");
        if(context!=null){
            String conversation=owner.getString("conversation_id"),project=owner.optString("project","General");
            String utterance=result.getJSONObject("meaning").getString("utteranceSource");boolean transientTurn=utterance.startsWith("transient:");
            String sourceRoot=transientTurn?utterance:"acquired:"+ControlReviewedEvidence.sha(conversation+"\n"+receipt.getString("requestId")+"\n"+receipt.getString("payloadSha256"));
            if(!transientTurn)store.apply("source.put",new JSONObject().put("id",sourceRoot).put("kind","conversation").put("project",project).put("conversation_id",conversation)
                .put("text",receipt.getString("payloadJson")).put("sha256",receipt.getString("payloadSha256")).put("uri",(NexusPreferenceClient.readCapability(receipt.getString("capability"))?"asterion-nexus://preference/":"asterion-worker://integration/")+receipt.getString("capability"))
                .put("revision",receipt.getString("revision")),"conversation:"+conversation);
            admitted=invoke.call(new JSONObject().put("operation","cognition.integration.observe").put("plan",plan).put("receipt",receipt).put("sourceRoot",sourceRoot)
                .put("knowledge",context.getJSONObject("knowledge")).put("grant",new JSONObject().put("memoryBytes",Math.max(1L<<20,owner.optLong("memory_bytes",32L<<20)/4))));
            if("observed".equals(admitted.opt("state"))&&Boolean.FALSE.equals(admitted.opt("externalEffectsAuthorized"))){
                context.put("knowledge",admitted.getJSONObject("knowledge"));JSONArray dependencies=context.optJSONArray("sourceDependencies");if(dependencies==null)context.put("sourceDependencies",dependencies=new JSONArray());
                boolean found=false;for(int i=0;i<dependencies.length();i++)if(sourceRoot.equals(dependencies.optString(i)))found=true;if(!found)dependencies.put(sourceRoot);
            }
            JSONObject discourse=context.optJSONObject("discourse");if(discourse==null)context.put("discourse",discourse=new JSONObject());
            discourse.remove("pendingIntegrationIntent");discourse.put("lastEvidenceObservationKind","single");
            JSONObject actualObservation=new JSONObject().put("sourceRoot",sourceRoot).put("originalSource",plan.getString("originalSource")).put("sourceObjective",plan.getString("originalObjective")).put("receipt",receipt)
                .put("conversation",conversation).put("project",project);
            discourse.put("lastIntegrationObservation",actualObservation);
            // Retain a bounded series only for the exact current source-acquisition
            // objective. Native reasoning independently validates retained receipts
            // and actual admitted original facts before using any value.
            JSONObject acquisition=discourse.optJSONObject("projectSourceAcquisition");
            JSONObject body=acquisition==null?null:acquisition.optJSONObject("body");
            if(body!=null&&!transientTurn&&sourceRoot.startsWith("acquired:")&&"observed".equals(admitted.opt("state"))&&
                plan.getString("originalSource").equals(body.optString("originalSource"))&&plan.getString("originalObjective").equals(body.optString("originalObjective"))){
                JSONArray offered=body.optJSONArray("offeredReads");boolean nominated=false;
                if(offered!=null)for(int i=0;i<offered.length();i++){JSONObject opt=offered.optJSONObject(i);if(opt!=null&&receipt.optString("capability").equals(opt.optString("capability"))&&receipt.optString("revision").equals(opt.optString("revision"))){nominated=true;break;}}
                if(nominated){
                    JSONArray prior=discourse.optJSONArray("projectSourceAcquisitionObservations"),next=new JSONArray();
                    int retainedChars=actualObservation.toString().length();
                    if(prior!=null)for(int i=Math.max(0,prior.length()-11);i<prior.length();i++){JSONObject row=prior.optJSONObject(i);if(row!=null&&conversation.equals(row.optString("conversation"))&&project.equals(row.optString("project"))&&
                        plan.getString("originalSource").equals(row.optString("originalSource"))&&plan.getString("originalObjective").equals(row.optString("sourceObjective"))&&!sourceRoot.equals(row.optString("sourceRoot"))&&retainedChars+row.toString().length()<=1_000_000){next.put(row);retainedChars+=row.toString().length();}}
                    next.put(actualObservation);discourse.put("projectSourceAcquisitionObservations",next);
                }
            }
        }
        return admitted;
    }
    /** Recheck the independently returned original goal receipt before
     * allowing its useful local answer into the current read presentation. */
    static String verifiedOriginalReassessmentText(JSONObject result){
        try{
            JSONObject plan=result.getJSONObject("plan"),answers=result.getJSONObject("answers"),receipt=answers.getJSONObject("observed"),record=answers.getJSONObject("actualOriginalObjectiveReassessment");
            if(!"asterion.control.original-goal-read-reassessment/1".equals(record.opt("schema"))||!Boolean.FALSE.equals(record.opt("additionalToolInvocation"))||!Boolean.FALSE.equals(record.opt("externalEffectsAuthorized"))||
                !plan.optString("originalSource").equals(record.optString("originalSource"))||!receipt.optString("payloadSha256").equals(record.optString("originalReadReceiptSha256"))||
                !NexusLibraryProtocol.hash(plan.getString("originalObjective").getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(record.optString("originalObjectiveSha256")))return "";
            JSONObject nativeResult=record.getJSONObject("actualNativeOriginalObjectiveResult");
            if(!ControlCognitiveTasks.requestSha256(nativeResult).equals(record.optString("actualNativeResultSha256")))return "";
            ControlObjectiveOutcome.View proof=ControlObjectiveOutcome.inspectOwner(nativeResult,new JSONObject().put("text",plan.getString("originalObjective")).put("objectiveId",nativeResult.getString("objectiveId")),plan.getString("originalSource"));
            if(!proof.present()||!proof.valid()||!proof.meaningful()||proof.awaitingAction()||proof.suspended()||proof.verifiedExternalEffect()||!"none".equals(proof.effect())||!Boolean.FALSE.equals(nativeResult.getJSONObject("grounding").opt("worldEffectsExecuted")))return "";
            return nativeResult.optString("answer","");
        }catch(Exception invalid){return "";}
    }
    static JSONObject finish(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject plan=result.getJSONObject("plan");
        String user=owner.optString("text","").trim().toLowerCase(Locale.ROOT).replaceAll("[.!]$","");
        if(NexusPreferenceClient.readCapability(plan.optString("capability"))){
            if(!"integration-read".equals(plan.opt("kind"))||!plan.optString("originalSource").matches("(utterance|transient):[0-9a-f]{64}"))
                throw new SecurityException("source_bound_Nexus_preference_plan_required");
            JSONObject receipt=NexusPreferenceClient.observe(app,plan,invoke);
            JSONObject admitted=admit(app,store,owner,result,invoke,plan,receipt);
            JSONObject data=receipt.getJSONObject("payload");
            return result.put("state","answered").put("phase","done").put("blocked",false).put("blockKind",JSONObject.NULL).put("blocker",JSONObject.NULL)
                .put("objectiveComplete",false).put("answers",new JSONObject().put("status","integration-observation").put("observed",receipt)
                    .put("nativeObservationAdmission",new JSONObject().put("state",admitted.optString("state")).put("addedSourceAttributedFacts",admitted.optInt("addedSourceAttributedFacts")))
                    .put("externalEffectsAuthorized",false)).put("answer",NexusPreferencePresentation.describe(plan.getString("capability"),data));
        }
        if(!user.equals("confirm integration")&&!user.matches("integration [1-9][0-9]*"))throw new SecurityException("explicit_integration_selection_required");
        if(!"integration-read".equals(plan.opt("kind"))||!plan.optString("originalSource").matches("(utterance|transient):[0-9a-f]{64}"))
            throw new SecurityException("source_bound_integration_plan_required");
        JSONObject current=catalog(app,true);
        if(!current.getString("catalogRevision").equals(plan.optString("catalogRevision")))throw new SecurityException("live_integration_catalog_changed");
        JSONObject receipt=read(app,current,plan);
        JSONObject admitted=admit(app,store,owner,result,invoke,plan,receipt);
        return result.put("state","answered").put("phase","done").put("blocked",false).put("blockKind",JSONObject.NULL).put("blocker",JSONObject.NULL)
            .put("objectiveComplete",false).put("answers",new JSONObject().put("status","integration-observation").put("observed",receipt).put("nativeObservationAdmission",new JSONObject().put("state",admitted.optString("state")).put("addedSourceAttributedFacts",admitted.optInt("addedSourceAttributedFacts")))
                .put("externalEffectsAuthorized",false)).put("answer",describe(receipt));
    }
}
