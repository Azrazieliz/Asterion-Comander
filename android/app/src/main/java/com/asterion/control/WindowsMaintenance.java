package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Iterator;

/** Storage operations exposed by the paired Windows worker. */
final class WindowsMaintenance {
    static final String TARGET=AssistantActionRecord.WINDOWS_TARGET;
    private static final String STORAGE="/api/v1/maintenance/storage";
    private WindowsMaintenance() {}

    static String capabilities(Context context){
        if(!WindowsControlClient.configured(context))return "";
        return "Saved Windows pairing. The worker verifies scope at execution. "+
            "For asterion_action proposals use package windows.worker and one of "+
            "storage.inventory with {}, storage.analyze with optional path (default .), "+
            "storage.cache.plan with optional min_age_days (7–365, default 7), "+
            "or storage.cache.clean with the exact returned plan_id and min_age_days. "+
            "Propose cleanup only after inspection. Every operation requires owner review. "+
            "These capabilities provide no shell access.\n";
    }

    private static void keys(JSONObject args,String... allowed){
        Iterator<String> fields=args.keys();
        while(fields.hasNext()){
            String field=fields.next();
            if(!java.util.Arrays.asList(allowed).contains(field))
                throw new IllegalArgumentException("Invalid Windows storage argument");
        }
    }

    private static int age(JSONObject args){
        Object value=args.opt("min_age_days");
        if(!args.has("min_age_days"))return 7;
        if(!(value instanceof Number))throw new IllegalArgumentException("Use an integer cache age");
        Number number=(Number)value;
        int days=number.intValue();
        if(number.doubleValue()!=days||days<7||days>365)
            throw new IllegalArgumentException("Cache age must be 7–365 days");
        return days;
    }

    static void validate(String action,JSONObject args){
        switch(action){
            case "storage.inventory": keys(args);break;
            case "storage.analyze":
                keys(args,"path");
                if(args.has("path")){
                    Object path=args.opt("path");
                    if(!(path instanceof String)||((String)path).isBlank()||
                        ((String)path).length()>2048||((String)path).chars().anyMatch(c->c<32))
                        throw new IllegalArgumentException("Invalid authorized directory");
                }
                break;
            case "storage.cache.plan":keys(args,"min_age_days");age(args);break;
            case "storage.cache.clean":
                keys(args,"min_age_days","plan_id");age(args);
                if(!(args.opt("plan_id") instanceof String)||
                    !args.optString("plan_id").matches("[a-f0-9]{64}"))
                    throw new IllegalArgumentException("Select the exact inspected cache plan");
                break;
            default:throw new IllegalArgumentException("Windows storage operation unavailable");
        }
    }

    static String review(String action,JSONObject args){
        validate(action,args);
        switch(action){
            case "storage.inventory":return "Measure capacity and free space on the paired Windows PC.";
            case "storage.analyze":return "Measure files in the authorized Windows directory\n"+args.optString("path",".");
            case "storage.cache.plan":return "Inspect Windows pip downloads at least "+age(args)+" days old.";
            default:return "Remove only disposable pip downloads in the reviewed plan for "+
                age(args)+" days or older. Windows checks the plan again before deleting.\n\n"+
                args.optString("plan_id");
        }
    }

    static JSONObject execute(Context context,String action,JSONObject args)throws Exception{
        validate(action,args);
        switch(action){
            case "storage.inventory":return WindowsControlClient.request(context,STORAGE,"GET",null);
            case "storage.analyze":return WindowsControlClient.request(context,STORAGE+"/analyze","POST",args);
            case "storage.cache.plan":return WindowsControlClient.request(context,STORAGE+"/cache/plan","POST",args);
            default:return WindowsControlClient.request(context,STORAGE+"/cache/clean","POST",args);
        }
    }

    static String evidence(String action,JSONObject result)throws Exception{
        switch(action){
            case "storage.inventory":
                JSONArray volumes=result.getJSONArray("volumes");
                StringBuilder drives=new StringBuilder("Windows drive measurements");
                int measured=0;
                for(int i=0;i<volumes.length()&&i<32;i++){
                    JSONObject volume=volumes.getJSONObject(i);
                    String drive=volume.getString("mount");
                    if(!drive.matches("[A-Za-z]:[\\\\/]?"))continue;
                    drives.append('\n').append(drive.substring(0,2));
                    if(volume.has("free_bytes")&&volume.has("total_bytes")){
                        drives.append("  ").append(volume.getLong("free_bytes")).append(" bytes free of ")
                            .append(volume.getLong("total_bytes")).append(" bytes");
                        measured++;
                    }else drives.append("  measurement unavailable");
                }
                if(measured==0)throw new IllegalStateException("No Windows drive measurement returned");
                return drives.toString();
            case "storage.analyze":
                StringBuilder scan=new StringBuilder("Scanned ").append(result.getLong("scanned")).append(" entries, ")
                    .append(result.getLong("total_bytes_scanned")).append(" bytes");
                if(result.getBoolean("truncated"))scan.append(" · partial measurement");
                if(result.getInt("access_denied")>0)
                    scan.append(" · ").append(result.getInt("access_denied")).append(" inaccessible");
                JSONArray entries=result.getJSONArray("entries");
                for(int i=0;i<entries.length()&&i<10;i++){
                    JSONObject entry=entries.getJSONObject(i);
                    String name=entry.getString("name").replaceAll("[\\p{Cntrl}]", " ");
                    scan.append('\n').append(name,0,Math.min(96,name.length())).append("  ")
                        .append(entry.getLong("bytes")).append(" bytes");
                }
                return scan.toString();
            case "storage.cache.plan":
                String id=result.getString("plan_id");
                if(!id.matches("[a-f0-9]{64}"))throw new IllegalStateException("Invalid cache plan receipt");
                return result.getInt("files")+" disposable files · "+result.getLong("candidate_bytes")+
                    " bytes · "+result.getInt("min_age_days")+" days or older\nPlan ID "+id;
            default:return result.getInt("removed_files")+" cache files removed · "+
                result.getLong("removed_file_bytes")+" file bytes\nObserved volume free-space change "+
                result.getLong("observed_free_change_bytes")+" bytes\n"+
                result.getInt("changed")+" changed · "+result.getInt("access_denied")+
                " denied · "+result.getInt("other_errors")+" errors";
        }
    }
}
