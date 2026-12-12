package com.asterion.control;

import java.io.InputStream;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.charset.CodingErrorAction;
import java.util.HashMap;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONObject;

/** Exact bounded receipt decoder used by the Android transfer workspace. */
final class TransferReceiptCodec {
    static final int MAX_RESPONSE=256*1024;
    private static final long MAX_EXACT=(1L<<53)-1;
    private static final java.util.Set<String> CHILD_STATES=java.util.Set.of(
        "pending","dispatching","queued","hashing","starting","transferring","verifying",
        "publishing","cancelling","completed","cancelled","failed","outcome_unknown","not_submitted");
    static JSONObject read(InputStream input)throws Exception{
        if(input==null)return new JSONObject();
        byte[] raw;
        try(InputStream stream=input){raw=stream.readNBytes(MAX_RESPONSE+1);}
        if(raw.length>MAX_RESPONSE)throw new IOException("Transfer receipt exceeds bounded response size");
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
        return new JSONObject(text);
    }
    private static long integer(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof Integer||value instanceof Long))
            throw new IllegalStateException("Expected exact integer: "+field);
        long number=((Number)value).longValue();
        if(number<0||number>MAX_EXACT)throw new IllegalStateException("Invalid receipt extent");
        return number;
    }
    private static String text(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof String))throw new IllegalStateException("Expected text: "+field);
        return (String)value;
    }
    private static boolean bool(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof Boolean))throw new IllegalStateException("Expected boolean: "+field);
        return (Boolean)value;
    }
    private static boolean safeName(String name){
        return name.length()<=180&&!name.startsWith(".")&&windowsLeaf(name);
    }
    private static final java.util.regex.Pattern DOWNLOAD_ROW=java.util.regex.Pattern.compile(
        "content://(?:downloads|media(?:/(?:external(?:_primary)?|[0-9a-fA-F]{4}-[0-9a-fA-F]{4})/downloads)?)/([1-9][0-9]{0,18})");

    private static boolean publishedDownload(JSONObject result,String name)throws Exception{
        // A collision suffix is valid. Bind the actual visible name to its
        // location and a MediaStore Downloads row, including legacy short IDs.
        if(!safeName(name)||!text(result,"location").equals("Downloads/Asterion Control/"+name)||
           (result.has("direction")&&!"pc_to_phone".equals(text(result,"direction")))||
           (result.has("verified_before_release")&&!(result.opt("verified_before_release") instanceof Boolean)))
            return false;
        java.util.regex.Matcher row=DOWNLOAD_ROW.matcher(text(result,"android_uri"));
        return row.matches()&&Long.parseLong(row.group(1))>0;
    }
    private static boolean windowsLeaf(String name){
        if(name.isEmpty()||name.equals(".")||name.equals("..")||name.indexOf('/')>=0||
           name.indexOf('\\')>=0||name.indexOf(':')>=0)return false;
        for(int i=0;i<name.length();i++)if(name.charAt(i)<32||name.charAt(i)==127)return false;
        return true;
    }
    private static boolean matchesBinding(JSONObject job,String digest){
        if(!digest.matches("[a-f0-9]{64}"))return false;
        for(String key:new String[]{"expected_sha256","prepared_bundle_sha256","expected_export_sha256"})
            if(!job.isNull(key)&&!digest.equals(job.opt(key)))return false;
        return true;
    }
    static final class Single {
        final String direction,digest;
        final long sent,total;
        final JSONObject publication;
        final boolean recoveryBound,awaitingPublication;
        private Single(String direction,String digest,long sent,long total,JSONObject publication,
                       boolean recoveryBound,boolean awaitingPublication){
            this.direction=direction;this.digest=digest;this.sent=sent;this.total=total;
            this.publication=publication;this.recoveryBound=recoveryBound;this.awaitingPublication=awaitingPublication;
        }
    }

    /** Inspect a normalized Windows job, never an Android start acknowledgement.
     * An incomplete observation is retryable, not a terminal or a new direction. */
    static Single single(JSONObject job,String id,String expectedDirection){
        try{
            if(!id.equals(text(job,"id"))||!id.matches("[a-f0-9]{32}")||
               job.has("kind")||job.has("children"))return null;
            // Only historical forward jobs may omit their direction.
            String direction=job.has("direction")?text(job,"direction"):"pc_to_phone";
            boolean reverse="phone_to_pc".equals(direction);
            if((!reverse&&!"pc_to_phone".equals(direction))||
               (!expectedDirection.isEmpty()&&!direction.equals(expectedDirection)))return null;
            String state=text(job,"state");
            boolean active=bool(job,"worker_active");
            if(!CHILD_STATES.contains(state)||"pending".equals(state)||"dispatching".equals(state)||
               "not_submitted".equals(state)||active!=TransferCapacityPolicy.isActive(state))return null;
            long total=integer(job,"size"),sent=integer(job,"bytes_sent");
            if(sent>total||(!job.isNull("android_publication_phase")&&!"outcome_unknown".equals(state)))return null;
            JSONObject result=null;
            boolean recoveryBound=false,awaitingPublication=false;
            String digest=job.opt("sha256") instanceof String value?value:null;
            if(active&&!job.isNull("sha256")&&(digest==null||!matchesBinding(job,digest)))return null;
            if("completed".equals(state)){
                result=job.getJSONObject("result");
                String name=text(result,"name");
                if(digest==null||sent!=total||integer(result,"size")!=total||!bool(result,"verified")||
                   !matchesBinding(job,digest)||!digest.equals(text(result,"sha256")))return null;
                if(reverse){
                    if(!direction.equals(text(result,"direction"))||!windowsLeaf(name)||
                       !name.equals(text(job,"pc_name")))return null;
                }else if(!publishedDownload(result,name))return null;
            }else if("outcome_unknown".equals(state)&&job.isNull("result")&&
                     (!job.has("cancellation_requested")||Boolean.FALSE.equals(job.opt("cancellation_requested")))&&
                     (!job.has("publication_pending")||Boolean.FALSE.equals(job.opt("publication_pending")))&&
                     digest!=null&&matchesBinding(job,digest)){
                // A matching identity only supports recovery guidance. The
                // original worker still decides whether recovery is possible.
                boolean partial=sent<total&&job.isNull("android_publication_phase");
                if(reverse)recoveryBound=partial&&job.opt("export_id") instanceof String exportId&&
                    exportId.matches("[a-f0-9]{32}")&&job.opt("pc_name") instanceof String name&&windowsLeaf(name);
                else if(job.opt("phone_transfer_id") instanceof String phoneId&&
                        phoneId.matches("[a-zA-Z0-9_-]{1,64}")&&job.opt("android_name") instanceof String name&&safeName(name)){
                    recoveryBound=partial;
                    Object phase=job.opt("android_publication_phase");
                    awaitingPublication=sent==total&&"durable_transfer_receipt".equals(job.opt("source"))&&
                        ("verifying".equals(phase)||"publishing".equals(phase));
                }
            }
            String observed=(active||result!=null||recoveryBound||awaitingPublication)?digest:null;
            return new Single(direction,observed,sent,total,result,recoveryBound,awaitingPublication);
        }catch(Exception invalid){return null;}
    }
    record Batch(String summary,Map<String,TransferCapacityPolicy.BatchMember> members){}
    static String summarizeBatch(JSONObject job)throws Exception{
        return batch(job).summary();
    }
    static Batch batch(JSONObject job)throws Exception{
        String parent=text(job,"id");
        if(!"batch".equals(text(job,"kind"))||!parent.matches("[a-f0-9]{32}"))
            throw new IllegalStateException("Expected batch receipt");
        boolean active=bool(job,"worker_active");
        JSONArray files=job.getJSONArray("children");
        String direction=text(job,"direction"),state=text(job,"state");
        if(files.length()<1||files.length()>64||integer(job,"files_total")!=files.length()||
           !("pc_to_phone".equals(direction)||"phone_to_pc".equals(direction))||
           (!active&&TransferCapacityPolicy.isActive(state))||
           !java.util.Set.of("queued","transferring","completed","failed","cancelled","outcome_unknown").contains(state))
            throw new IllegalStateException("Invalid batch manifest");
        // Preserve the admitted shape by child ID. Progress, ordering and the
        // actual Downloads collision suffix can change between observations.
        Map<String,TransferCapacityPolicy.BatchMember> members=new HashMap<>();
        long total=0,sent=0;int verified=0;
        for(int i=0;i<files.length();i++){
            JSONObject row=files.getJSONObject(i);
            String id=text(row,"id"),phase=text(row,"state"),name=text(row,"name");
            long size=integer(row,"size"),bytes=integer(row,"bytes_sent");
            if(!id.matches("[a-f0-9]{32}")||id.equals(parent)||members.containsKey(id)||bytes>size||
               !safeName(name)||!CHILD_STATES.contains(phase))
                throw new IllegalStateException("Invalid individual file progress");
            members.put(id,new TransferCapacityPolicy.BatchMember(name,size));
            total=Math.addExact(total,size);sent=Math.addExact(sent,bytes);
            if(bool(row,"verified")){
                JSONObject result=row.getJSONObject("result");
                String digest=text(row,"sha256"),actualName=text(result,"name");
                boolean valid="completed".equals(phase)&&bytes==size&&bool(result,"verified")&&
                    integer(result,"size")==size&&digest.matches("[a-f0-9]{64}")&&digest.equals(text(result,"sha256"))&&safeName(actualName);
                if("phone_to_pc".equals(direction))valid&=direction.equals(text(result,"direction"))&&name.equals(actualName);
                else valid&=publishedDownload(result,actualName);
                if(!valid)throw new IllegalStateException("Individual completion unverified");
                verified++;
            }else if("completed".equals(phase))throw new IllegalStateException("Missing file verification");
        }
        if(total!=integer(job,"size")||sent!=integer(job,"bytes_sent")||verified!=integer(job,"files_verified")||
           ("completed".equals(state)!=(verified==files.length())))
            throw new IllegalStateException("Inconsistent batch totals");
        return new Batch(verified+" / "+files.length()+" files verified · "+sent+" / "+total+" bytes",
            Map.copyOf(members));
    }
}
