package __PACKAGE__;
import android.util.AtomicFile;
import org.json.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
final class ReplicaStore {
    private final AtomicFile file; private final String site;
    private Map<String,Set<GeneratedReplicaMerge.Version>> records=new TreeMap<>();
    ReplicaStore(File path,String site)throws Exception {
        this.file=new AtomicFile(path);this.site=site;
        if(path.exists()){try(FileInputStream in=file.openRead()){JSONObject doc=new JSONObject(ReplicaStore.readUtf8(in));if(!site.equals(doc.getString("site")))throw new IOException("Replica identity changed");records=parse(doc.getJSONObject("records"));}}
    }
    static String readUtf8(InputStream in)throws IOException{ByteArrayOutputStream out=new ByteArrayOutputStream();byte[] b=new byte[8192];for(int n;(n=in.read(b))!=-1;)out.write(b,0,n);return new String(out.toByteArray(),StandardCharsets.UTF_8);}
    static JSONArray encodeVersions(Set<GeneratedReplicaMerge.Version> versions)throws JSONException{
        JSONArray rows=new JSONArray();List<GeneratedReplicaMerge.Version> sorted=new ArrayList<>(versions);
        sorted.sort(Comparator.comparing(v->new TreeMap<>(v.clock()).toString()+"|"+(v.value()==null?"":v.value())));
        for(var v:sorted){JSONObject clock=new JSONObject();for(var e:new TreeMap<>(v.clock()).entrySet())clock.put(e.getKey(),e.getValue());rows.put(new JSONObject().put("clock",clock).put("value",v.value()==null?JSONObject.NULL:v.value()));}return rows;
    }
    static Set<GeneratedReplicaMerge.Version> parseVersions(JSONArray rows)throws JSONException{
        Set<GeneratedReplicaMerge.Version> versions=new HashSet<>();for(int i=0;i<rows.length();i++){JSONObject row=rows.getJSONObject(i),j=row.getJSONObject("clock");Map<String,Long> clock=new TreeMap<>();for(Iterator<String> it=j.keys();it.hasNext();){String k=it.next();clock.put(k,j.getLong(k));}
          versions.add(new GeneratedReplicaMerge.Version(clock,row.isNull("value")?null:row.getString("value")));}return Collections.unmodifiableSet(versions);
    }
    private static JSONObject encode(Map<String,Set<GeneratedReplicaMerge.Version>> data)throws JSONException {
        JSONObject out=new JSONObject();for(var e:data.entrySet())out.put(e.getKey(),encodeVersions(e.getValue()));return out;
    }
    private static Map<String,Set<GeneratedReplicaMerge.Version>> parse(JSONObject value)throws JSONException{
        Map<String,Set<GeneratedReplicaMerge.Version>> out=new TreeMap<>();for(Iterator<String> it=value.keys();it.hasNext();){String key=it.next();if(key.isEmpty())throw new JSONException("Empty record name");out.put(key,parseVersions(value.getJSONArray(key)));}return out;
    }
    private void commit(Map<String,Set<GeneratedReplicaMerge.Version>> data)throws Exception {
        byte[] raw=new JSONObject().put("site",site).put("records",encode(data)).toString().getBytes(StandardCharsets.UTF_8);
        FileOutputStream out=null;try{out=file.startWrite();out.write(raw);file.finishWrite(out);records=data;}catch(Exception ex){if(out!=null)file.failWrite(out);throw ex;}
    }
    synchronized Map<String,Set<GeneratedReplicaMerge.Version>> snapshot(){return new TreeMap<>(records);}
    synchronized JSONObject payload()throws JSONException{return encode(records);}
    synchronized Set<GeneratedReplicaMerge.Version> versions(String key){return records.getOrDefault(key,Collections.emptySet());}
    synchronized void edit(String key,String value,Set<GeneratedReplicaMerge.Version> expected)throws Exception {
        if(key.isEmpty()||!versions(key).equals(expected))throw new IllegalStateException("Record changed. Review current versions before saving.");
        var copy=new TreeMap<>(records);copy.put(key,GeneratedReplicaMerge.update(versions(key),site,value));commit(copy);
    }
    synchronized void incorporate(JSONObject payload)throws Exception{
        var remote=parse(payload);var copy=new TreeMap<>(records);
        for(var e:remote.entrySet())copy.put(e.getKey(),GeneratedReplicaMerge.merge(versions(e.getKey()),e.getValue()));commit(copy);
    }
}
