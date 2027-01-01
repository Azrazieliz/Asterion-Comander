package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.Set;
import org.json.JSONObject;

/** Exact signed Nexus preference partner wire. Unlike generic partner actions,
 * these nine mutations have the same byte-bounded transport as Nexus's own
 * preference authority, and an independently hash-checked durable receipt. */
final class NexusPreferenceWire {
    static final String PREFIX="asterion.control.preference.v1.";
    static final String PACKAGE="com.asterion.nexus";
    static final int REQUEST_BYTES=32*1024, RESPONSE_BYTES=96*1024;
    static final Set<String> REVIEWED=Set.of("statement","retract","objective_mutate","comparison","work_comparison","work_feature_rating","proposition","consumption_purpose","creative_ambition");
    private NexusPreferenceWire(){}
    static boolean reviewed(String pkg,String action){return PACKAGE.equals(pkg)&&action!=null&&action.startsWith(PREFIX)&&REVIEWED.contains(action.substring(PREFIX.length()));}
    static boolean payloadFits(String pkg,String action,String payload){return reviewed(pkg,action)?payload.getBytes(StandardCharsets.UTF_8).length<=REQUEST_BYTES:payload.length()<=4096;}
    static boolean receiptFits(String pkg,String action,String raw){return raw!=null&&!raw.isEmpty()&&(reviewed(pkg,action)?raw.getBytes(StandardCharsets.UTF_8).length<=RESPONSE_BYTES:raw.length()<=8192);}
    static void requireFence(JSONObject payload)throws Exception{
        String authority=NexusLibraryProtocol.text(payload,"expectedAuthority");
        NexusLibraryProtocol.require(java.util.UUID.fromString(authority).toString().equals(authority)&&NexusLibraryProtocol.integer(payload,"expectedRevision")>=0,"An exact reviewed preference authority/revision is required");
    }
    /** Validate the explicitly chosen mutation at the actual review boundary.
     * Nexus remains authoritative for identity membership, evidence and
     * specialist-specific invariants. No value is inferred from this shape. */
    static void requireMutation(String action,JSONObject p)throws Exception{
        NexusLibraryProtocol.require(reviewed(PACKAGE,action),"Exact reviewed Nexus method required");requireFence(p);
        String method=action.substring(PREFIX.length());
        if(p.has("ownerConfirmed"))NexusLibraryProtocol.require(Boolean.TRUE.equals(p.opt("ownerConfirmed")),"Conflicting owner confirmation");
        if(p.has("schema"))NexusLibraryProtocol.require("asterion.control.preference/1".equals(p.opt("schema")),"Preference protocol changed");
        if(p.has("ratingScale"))NexusLibraryProtocol.require("asterion.personal-rating.signed/1".equals(p.opt("ratingScale")),"Signed personal rating scale required");
        if(p.has("judgement"))NexusLibraryProtocol.require("personal-appreciation".equals(p.opt("judgement")),"Only actual personal appreciation can be entered");
        if(p.has("context")){JSONObject context=p.getJSONObject("context");var keys=context.keys();while(keys.hasNext())text(context,keys.next());}
        if(!Set.of("objective_mutate","retract","creative_ambition").contains(method))text(p,"domain");
        switch(method){
            case "statement"->{facet(p);score(p,false);}
            case "proposition"->{facet(p);booleanField(p,"affirmed");}
            case "retract"->{String id=text(p,"eventId");uuid(id.startsWith("control:")?id.substring(8):id);}
            case "comparison"->{different(text(p,"preferredEventId"),text(p,"otherEventId"));if(p.has("equal"))booleanField(p,"equal");}
            case "work_comparison"->{different(sha(p,"preferredSha256"),sha(p,"otherSha256"));if(p.has("equal"))booleanField(p,"equal");}
            case "work_feature_rating"->{sha(p,"sha256");facet(p);oneOf(p,"featureSource",Set.of("verified-facet","owner-described"));score(p,true);}
            case "consumption_purpose"->{sha(p,"sha256");oneOf(p,"action",Set.of("read","replay","return","choose","finish"));oneOf(p,"purpose",Set.of("personal-appreciation","inspection","translation","reference","work-task","other"));if(p.has("reason"))text(p,"reason");}
            case "creative_ambition"->{NexusLibraryProtocol.require(text(p,"profile").matches("E0[1-7]"),"Executable profile required");text(p,"direction");booleanField(p,"affirmed");JSONObject q=p.getJSONObject("context");NexusLibraryProtocol.require(q.length()==3&&"nexus".equals(q.opt("recipient"))&&"creation".equals(q.opt("purpose"))&&"ongoing".equals(q.opt("horizon")),"Specific ongoing Nexus creation context required");}
            case "objective_mutate"->{String command=oneOf(p,"action",Set.of("create","correct","pause","resume","cancel"));if(!"create".equals(command))uuid(text(p,"objectiveId"));if(Set.of("create","correct").contains(command)){JSONObject d=p.getJSONObject("definition");oneOf(d,"kind",Set.of("creative","character","learning","research","acquisition"));text(d,"mode");d.getJSONObject("scope");}else NexusLibraryProtocol.require(!p.has("definition"),"Unexpected definition for objective action");}
            default->throw new SecurityException("Unknown reviewed preference operation");
        }
    }
    private static String text(JSONObject p,String key)throws Exception{String v=NexusLibraryProtocol.text(p,key);NexusLibraryProtocol.require(!v.isBlank(),"Missing exact preference value: "+key);return v;}
    private static String oneOf(JSONObject p,String key,Set<String> options)throws Exception{String v=text(p,key);NexusLibraryProtocol.require(options.contains(v),"Invalid exact preference value: "+key);return v;}
    private static void uuid(String id){NexusLibraryProtocol.require(java.util.UUID.fromString(id).toString().equals(id),"Exact event or objective UUID required");}
    private static String sha(JSONObject p,String key)throws Exception{String v=text(p,key);NexusLibraryProtocol.require(NexusLibraryProtocol.sha(v),"Exact work digest required");return v;}
    private static void different(String a,String b){NexusLibraryProtocol.require(!a.equals(b),"Comparison requires distinct actual subjects");}
    private static void facet(JSONObject p)throws Exception{JSONObject f=p.getJSONObject("facet");NexusLibraryProtocol.keys(f,"role","key","value");text(f,"role");text(f,"key");text(f,"value");}
    private static void booleanField(JSONObject p,String key)throws Exception{NexusLibraryProtocol.require(p.get(key) instanceof Boolean,"Explicit affirmative or negative response required");}
    private static void score(JSONObject p,boolean optionalJudgement)throws Exception{if(optionalJudgement&&p.has("score")&&p.isNull("score"))return;long n=NexusLibraryProtocol.integer(p,"score");NexusLibraryProtocol.require(n>=-100&&n<=100,"Signed personal evaluation required");}
    static JSONObject completedReceipt(JSONObject raw,String action,String requestId)throws Exception{
        NexusLibraryProtocol.require(reviewed(PACKAGE,action)&&Boolean.TRUE.equals(raw.opt("ok"))&&"completed".equals(raw.opt("status"))&&requestId.equals(raw.opt("request_id"))&&PACKAGE.equals(raw.opt("package"))&&action.equals(raw.opt("action")),"Exact preference receipt identity required");
        JSONObject body=raw.getJSONObject("preference_receipt");
        NexusLibraryProtocol.require(NexusLibraryProtocol.hash(body.toString().getBytes(StandardCharsets.UTF_8)).equals(raw.opt("result_sha256")),"Exact preference receipt hash required");
        return body;
    }
}
