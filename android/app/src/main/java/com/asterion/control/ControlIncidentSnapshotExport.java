package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;

/** Freezes precisely the visible incident selection. No logs, process traces,
 * raw exception messages, user documents, credentials or other-app content
 * are acquired. The owner chooses and reviews all emitted fields. */
final class ControlIncidentSnapshotExport {
    private static final int FIRST=0x5000,LAST=0x5fff;
    private static final AtomicInteger NEXT=new AtomicInteger(FIRST);
    private ControlIncidentSnapshotExport(){}
    static boolean request(int code){return code>=FIRST&&code<=LAST;}
    static int floor(){return NEXT.get();}
    static void restoreFloor(int floor){if(floor>=FIRST&&floor<=LAST+1)NEXT.accumulateAndGet(floor,Math::max);}
    static int next(){int next=NEXT.getAndUpdate(v->v<=LAST?v+1:v);if(next>LAST)throw new IllegalStateException("Incident export request exhausted");return next;}
    static boolean localDestination(String scheme,String authority){
        return "content".equals(scheme)&&Set.of("com.android.externalstorage.documents","com.android.providers.downloads.documents").contains(authority==null?"":authority);
    }
    static boolean forReview(JSONObject event){
        String kind=event.optString("kind"),state=event.optString("state"),reason=event.optString("reason_code");
        if("owner_requested".equals(reason)||"owner_policy_denied".equals(reason))return false;
        return kind.endsWith("_error")||kind.endsWith("_failure")||
            Set.of("failed","error","timeout","unavailable","outcome_unknown").contains(state);
    }
    private static String identifier(Object raw){
        if(!(raw instanceof String value)||!value.matches("[a-z0-9_.:-]{1,80}"))return "redacted_non_identifier";
        String v=value.toLowerCase(Locale.ROOT);
        for(String sensitive:new String[]{"secret","token","password","cookie","credential","bearer"})
            if(v.contains(sensitive))return "redacted_non_identifier";
        return value;
    }
    private static long integer(JSONObject row,String field)throws Exception {
        Object value=row.opt(field);
        if(!(value instanceof Integer||value instanceof Long))throw new IllegalArgumentException("Invalid incident number");
        return ((Number)value).longValue();
    }
    private static JSONObject event(JSONObject raw)throws Exception{
        return new JSONObject().put("seq",integer(raw,"seq")).put("utc_ms",integer(raw,"utc_ms"))
            .put("kind",identifier(raw.opt("kind"))).put("stage",identifier(raw.opt("stage")))
            .put("state",identifier(raw.opt("state"))).put("reason_code",identifier(raw.opt("reason_code")))
            .put("duration_ms",integer(raw,"duration_ms"));
    }
    private static JSONObject exit(JSONObject raw)throws Exception{
        JSONObject result=new JSONObject();
        for(String key:new String[]{"timestamp_ms","reason_code","status","importance","pss_kb","rss_kb"})
            result.put(key,integer(raw,key));
        // The real process name is not necessary to identify same-app
        // evidence; retain only our known role (or explicitly unknown role).
        String process=raw.optString("process");
        return result.put("process_role",switch(process){
            case "com.asterion.control" -> "main";
            case "com.asterion.control:asterion_browser" -> "browser";
            case "com.asterion.control:asterion_tor" -> "tor";
            case "com.asterion.control:asterion_vpn_setup" -> "vpn_setup";
            case "com.asterion.control:assistant_pdf" -> "assistant_pdf";
            default -> "other_control_process";
        });
    }
    static final class Snapshot {
        final String selection,sha256,payloadSha256,filename;
        final int count;
        private byte[] bytes;
        Snapshot(String selection,int count,JSONObject payload)throws Exception{
            this.selection=selection;this.count=count;
            byte[] content=payload.toString().getBytes(StandardCharsets.UTF_8);
            try{
                payloadSha256=NexusLibraryProtocol.hash(content);
                bytes=new JSONObject().put("schema","asterion.control.redacted-incident-snapshot/1")
                    .put("payload_encoding","UTF-8 JSON string").put("payload_sha256",payloadSha256)
                    .put("payload_json",new String(content,StandardCharsets.UTF_8))
                    .toString(2).getBytes(StandardCharsets.UTF_8);
                sha256=NexusLibraryProtocol.hash(bytes);
                filename="Control-incidents-"+sha256.substring(0,12)+".json";
            }finally{Arrays.fill(content,(byte)0);}
        }
        byte[] copy(){if(bytes==null)throw new IllegalStateException("Incident snapshot no longer available");return bytes.clone();}
        String preview()throws Exception{if(bytes==null)throw new IllegalStateException("Incident snapshot no longer available");
            JSONObject envelope=new JSONObject(new String(bytes,StandardCharsets.UTF_8));
            return new JSONObject(envelope.getString("payload_json")).toString(2);}
        void wipe(){if(bytes!=null){Arrays.fill(bytes,(byte)0);bytes=null;}}
        boolean verifies(byte[] value)throws Exception{return bytes!=null&&value!=null&&Arrays.equals(bytes,value)&&sha256.equals(NexusLibraryProtocol.hash(value));}
    }
    static Snapshot prepare(JSONObject journal,JSONObject exits,int filter,long capturedMs)throws Exception{
        if(filter<0||filter>2||capturedMs<=0)throw new IllegalArgumentException("Invalid incident snapshot selection");
        String selection=switch(filter){case 0->"all_recorded_activity";case 1->"events_for_review";default->"android_process_exits";};
        JSONArray rows=new JSONArray();
        JSONObject payload=new JSONObject().put("selection",selection).put("captured_utc_ms",capturedMs)
            .put("scope","asterion_control_process_only").put("historical_evidence",true)
            .put("global_logcat",false).put("user_content_included",false);
        if(filter==2){
            JSONArray history=exits.optJSONArray("exits");
            if(history==null||!Boolean.TRUE.equals(exits.opt("supported"))||!"own_process_only".equals(exits.opt("scope")))
                throw new IllegalStateException("Android exit history is unavailable");
            for(int i=0;i<history.length();i++)rows.put(exit(history.getJSONObject(i)));
            payload.put("snapshot_exit_count",history.length());
        }else{
            JSONArray events=journal.optJSONArray("events");
            if(events==null||!"asterion_control_process_only".equals(journal.opt("scope")))throw new IllegalStateException("Control journal unavailable");
            for(int i=0;i<events.length();i++){
                JSONObject row=events.getJSONObject(i);
                if(filter==0||forReview(row))rows.put(event(row));
            }
            payload.put("retained_event_count_at_snapshot",integer(journal,"retained_count"))
                .put("available_event_count_in_snapshot",events.length());
        }
        payload.put("exported_count",rows.length()).put("records",rows);
        return new Snapshot(selection,rows.length(),payload);
    }
}
