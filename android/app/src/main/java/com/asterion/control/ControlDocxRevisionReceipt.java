package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.HashSet;

/** Every exact owner-selected Word run must be reopened in the native
 * candidate, with all original occurrence identities preserved. */
final class ControlDocxRevisionReceipt {
    private static String id(JSONObject o)throws Exception{return o.getInt("paragraphOrdinal")+"/"+o.getInt("runOrdinal");}
    static void verify(JSONArray expected,JSONArray observed)throws Exception{
        if(expected.length()==0||expected.length()!=observed.length())throw new SecurityException("Word candidate edited run count changed");
        HashMap<String,JSONObject> byId=new HashMap<>();
        for(int i=0;i<expected.length();i++){JSONObject edit=expected.getJSONObject(i);if(byId.put(id(edit),edit)!=null)throw new SecurityException("Duplicate exact original Word run");}
        HashSet<String> seen=new HashSet<>();
        for(int i=0;i<observed.length();i++){
            JSONObject row=observed.getJSONObject(i),edit=byId.get(id(row));
            if(edit==null||!seen.add(id(row))||!edit.getString("expectedTextSha256").equals(row.opt("beforeTextSha256"))||
                !NexusLibraryProtocol.hash(edit.getString("replacementText").getBytes(StandardCharsets.UTF_8)).equals(row.opt("afterTextSha256")))
                throw new SecurityException("Reopened exact Word run revision changed");
        }
    }
}
