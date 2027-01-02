package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Set;

/** The schedule journal remains the existing encrypted owner-owned store.
 * Admit real memory/disk work, not a lifetime count of owner assignments.
 * Per-wake work is still bounded so reminders cannot starve the device. */
final class AssistantScheduleAdmission {
    private AssistantScheduleAdmission(){}
    static final String DURABLE_NATIVE="control_native_durable/1";
    static long availableHeap(){
        Runtime runtime=Runtime.getRuntime();
        return Math.max(0,runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory()));
    }
    private static long size(long value,long factor,long overhead){
        if(value<0)throw new IllegalArgumentException("negative_schedule_extent");
        try{return Math.addExact(Math.multiplyExact(value,factor),overhead);}
        catch(ArithmeticException overflow){return Long.MAX_VALUE;}
    }
    static long utf8Bytes(String text){
        long bytes=0;
        for(int i=0;i<text.length();i++){
            char ch=text.charAt(i);
            if(ch<0x80)bytes++;
            else if(ch<0x800)bytes+=2;
            else if(Character.isHighSurrogate(ch)&&i+1<text.length()&&Character.isLowSurrogate(text.charAt(i+1))){bytes+=4;i++;}
            else if(Character.isSurrogate(ch))bytes++; // Java UTF-8 replacement for an unpaired surrogate
            else bytes+=3;
        }
        return bytes;
    }
    // Estimate the actual UTF-8 journal extent one existing row at a time,
    // before allocating a second serialized copy of the complete schedule set.
    static long journalUtf8Bytes(JSONArray rows){
        long extent=2;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);
            if(row==null)throw new IllegalArgumentException("invalid_schedule_row");
            extent=Math.addExact(extent,Math.addExact(utf8Bytes(row.toString()),i==0?0L:1L));
        }
        return extent;
    }
    private static void heap(long bytes,long available){
        if(bytes>available)throw new IllegalStateException("schedule_memory_budget: requires "+bytes+" available bytes");
    }
    static void admitEncryptedRead(long encodedChars,long availableHeap){
        // Base64 decode, cipher plaintext, UTF-16/string and parsed JSON
        // coexist during a read; retain headroom for essential services.
        heap(size(encodedChars,12,4096),availableHeap);
    }
    static void admitCachedRead(long plainBytes,long availableHeap){
        heap(size(plainBytes,8,4096),availableHeap);
    }
    static void admitWrite(long plainBytes,long availableHeap,long availableStorage){
        heap(size(plainBytes,8,4096),availableHeap);
        // GCM adds 12-byte nonce and 16-byte tag; base64 and the atomic
        // preferences replacement require working disk, including backup.
        long sealed=size(plainBytes,1,28);
        long encoded=size(sealed/3+(sealed%3==0?0L:1L),4,0);
        long disk=size(encoded,2,8192);
        if(disk>availableStorage)throw new IllegalStateException("schedule_storage_budget: requires "+disk+" available bytes");
    }
    static boolean active(JSONObject row){
        return "submitted".equals(row.optString("last_state"))||"reserved".equals(row.optString("last_state"));
    }
    /** Receipt for the exact encrypted schedule row the owner reviewed.
     * Future cadence and current occurrence controls are deliberately separate. */
    record ReviewedOccurrence(String scheduleId,String kind,String engine,String occurrence,String prompt,long claimedMs) {
        static ReviewedOccurrence of(JSONObject row){
            String id=row.optString("id"),kind=row.optString("kind"),engine=row.optString("execution_engine"),occurrence=row.optString("occurrence_id"),prompt=row.optString("prompt");
            if(id.isBlank()||occurrence.isBlank()||prompt.isBlank()||!Set.of("inference","conditional_inference").contains(kind)||!active(row))return null;
            return new ReviewedOccurrence(id,kind,engine,occurrence,prompt,row.optLong("last_claimed_ms"));
        }
        boolean current(JSONObject row){return equals(of(row));}
        boolean durable(){return DURABLE_NATIVE.equals(engine);}
    }
    record ReviewedReminder(String scheduleId,String kind,String occurrence,String prompt,long claimedMs,String resultState,String notification){
        static ReviewedReminder of(JSONObject row){
            String id=row.optString("id"),kind=row.optString("kind"),occurrence=row.optString("occurrence_id");
            if(id.isBlank()||occurrence.isBlank()||!Set.of("reminder","conditional").contains(kind)||active(row))return null;
            return new ReviewedReminder(id,kind,occurrence,row.optString("prompt"),row.optLong("last_claimed_ms"),row.optString("last_state"),row.optString("notification"));
        }
        boolean current(JSONObject row){return equals(of(row));}
        boolean retryEligible(){return "outcome_unknown".equals(resultState)||"notification_unavailable".equals(notification)||"notification_post_requested".equals(notification);}
    }
    record ReviewedRun(ReviewedOccurrence occurrence,long taskCreatedAt,String operation,String status,String primary,String requested,boolean cancel){
        boolean permits(String action){return "cancel".equals(action)?cancel:("pause".equals(action)||"resume".equals(action))&&action.equals(primary);}
    }
    /** The oldest eligible due item anywhere in the owner collection. A
     * per-wake quantum does not restrict which rows can ever run. */
    static JSONObject nextConditionalDue(JSONArray rows,long now,Set<String> checked){
        JSONObject selected=null;long earliest=Long.MAX_VALUE;String id="";
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null||!"conditional".equals(row.optString("kind"))||
                active(row)||!row.optBoolean("enabled"))continue;
            String candidate=row.optString("id");long due=row.optLong("next_ms");
            if(candidate.isBlank()||checked.contains(candidate)||due<=0||due>now)continue;
            if(selected==null||due<earliest||due==earliest&&candidate.compareTo(id)<0){
                selected=row;earliest=due;id=candidate;
            }
        }
        return selected;
    }
    /** Local notification alarms never select a native computation. The
     * existing foreground service chooses the oldest due inference/check. */
    static JSONObject nextInferenceDue(JSONArray rows,long now,Set<String> checked){
        JSONObject selected=null;long earliest=Long.MAX_VALUE;String id="";
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null||active(row)||!row.optBoolean("enabled"))continue;
            String kind=row.optString("kind");if(!"inference".equals(kind)&&!"conditional_inference".equals(kind))continue;
            String candidate=row.optString("id");long due=row.optLong("next_ms");if(candidate.isBlank()||checked.contains(candidate)||due<=0||due>now)continue;
            if(selected==null||due<earliest||due==earliest&&candidate.compareTo(id)<0){selected=row;earliest=due;id=candidate;}
        }return selected;
    }
    /** A scheduled answer is prerequisite evidence only after the durable
     * native route independently returned and bound both answer and cursor. */
    static boolean verifiedNativeOccurrence(JSONObject occurrence){return occurrence!=null&&"completed".equals(occurrence.optString("state"))&&DURABLE_NATIVE.equals(occurrence.optString("execution_engine"))&&!occurrence.optBoolean("manual_retry")&&occurrence.optString("native_answer_sha256").matches("[0-9a-f]{64}")&&occurrence.optString("native_checkpoint_sha256").matches("[0-9a-f]{64}");}
}
