// Reusable exact typed graph index, incremental dependency evaluation, and journal.
import java.util.*;
import java.nio.file.*;
import java.nio.charset.StandardCharsets;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.security.MessageDigest;
import org.json.*;
public final class __SESSION__ {
 private static final String CONTRACT="__CONTRACT__",LOCAL=__LOCAL__,DEPS=__DEPS__,RESULT=__RESULT__;
 private final Path path;private JSONObject state;
 public __SESSION__(Path path)throws Exception{
  this.path=path.toAbsolutePath();
  if(Files.exists(this.path)){
   JSONObject envelope=new JSONObject(Files.readString(this.path));String payload=envelope.getString("payload");
   if(!CONTRACT.equals(envelope.getString("contract"))||!sha(payload).equals(envelope.getString("sha256")))throw new IllegalStateException("original graph journal identity changed");
   JSONObject prior=new JSONObject(payload),verified=evaluate(prior.getJSONArray("nodes"),null);
   if(!sameValues(verified.getJSONObject("values"),prior.getJSONObject("values"))||!RESULT.equals(prior.getString("resultField")))throw new IllegalStateException("original persisted recurrence values invalid");
   state=prior;
  }
 }
 static String sha(String value)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8)));}
 record Node(String id,long local,List<String> deps){}
 private static long integral(Object v){if(v instanceof Long||v instanceof Integer||v instanceof Short||v instanceof Byte)return ((Number)v).longValue();throw new IllegalArgumentException("original exact signed integer required");}
 private static Map<String,Node> typed(JSONArray nodes)throws Exception{
  Map<String,Node> result=new LinkedHashMap<>();
  for(int i=0;i<nodes.length();i++){JSONObject r=nodes.getJSONObject(i);String id=r.getString("id");if(id.isEmpty()||result.containsKey(id))throw new IllegalArgumentException("distinct original node identity required");
   long local=integral(r.get(LOCAL));JSONArray d=r.getJSONArray(DEPS);List<String> deps=new ArrayList<>();Set<String> seen=new HashSet<>();
   for(int j=0;j<d.length();j++){String dep=d.getString(j);if(dep.isEmpty()||!seen.add(dep))throw new IllegalArgumentException("distinct dependency identities required");deps.add(dep);}
   result.put(id,new Node(id,local,List.copyOf(deps)));
  }return result;
 }
 private static boolean sameValues(JSONObject a,JSONObject b)throws Exception{
  if(a.length()!=b.length())return false;for(Iterator<String> it=a.keys();it.hasNext();){String key=it.next();if(!b.has(key)||integral(a.get(key))!=integral(b.get(key)))return false;}return true;
 }
 // Unicode code-point order matches Python's original string ordering.
 private static int compareIds(String a,String b){int[] aa=a.codePoints().toArray(),bb=b.codePoints().toArray();for(int i=0;i<Math.min(aa.length,bb.length);i++){int c=Integer.compare(aa[i],bb[i]);if(c!=0)return c;}return Integer.compare(aa.length,bb.length);}
 private static JSONObject evaluate(JSONArray nodes,JSONObject prior)throws Exception{
  Map<String,Node> records=typed(nodes);Map<String,List<String>> reverse=new HashMap<>();Map<String,Integer> waiting=new HashMap<>();
  for(String key:records.keySet())reverse.put(key,new ArrayList<>());
  for(Node node:records.values()){waiting.put(node.id(),node.deps().size());for(String dep:node.deps()){
   if(!records.containsKey(dep))throw new IllegalArgumentException("unknown original dependency "+dep);reverse.get(dep).add(node.id());}}
  Set<String> changed=new HashSet<>(records.keySet());JSONObject oldValues=new JSONObject();
  if(prior!=null){Map<String,Node> old=typed(prior.getJSONArray("nodes"));oldValues=prior.getJSONObject("values");changed.clear();for(Node r:records.values())if(!r.equals(old.get(r.id())))changed.add(r.id());
   ArrayDeque<String> frontier=new ArrayDeque<>(changed);while(!frontier.isEmpty())for(String child:reverse.get(frontier.removeLast()))if(changed.add(child))frontier.add(child);
  }
  PriorityQueue<String> ready=new PriorityQueue<>(__SESSION__::compareIds);for(var e:waiting.entrySet())if(e.getValue()==0)ready.add(e.getKey());
  JSONObject values=new JSONObject();JSONArray order=new JSONArray(),recomputed=new JSONArray();
  while(!ready.isEmpty()){
   String key=ready.remove();Node r=records.get(key);order.put(key);
   if(changed.contains(key)||!oldValues.has(key)){
    List<Long> depValues=new ArrayList<>();for(String dep:r.deps())depValues.add(integral(values.get(dep)));
    Object computed=__RECURRENCE__.solve(Map.of("problem",Map.of("local",r.local(),"dependencyValues",depValues)));
    values.put(key,integral(computed));recomputed.put(key);
   }else values.put(key,integral(oldValues.get(key)));
   for(String child:reverse.get(key)){int remain=waiting.compute(child,(k,v)->v-1);if(remain==0)ready.add(child);}
  }
  if(values.length()!=records.size())throw new IllegalArgumentException("cyclic original dependencies");
  List<String> sorted=new ArrayList<>(records.keySet());sorted.sort(__SESSION__::compareIds);JSONArray normalized=new JSONArray();
  for(String key:sorted){Node r=records.get(key);normalized.put(new JSONObject().put("id",key).put(LOCAL,r.local()).put(DEPS,new JSONArray(r.deps())));}
  return new JSONObject().put("nodes",normalized).put("values",values).put("order",order).put("recomputed",recomputed).put("resultField",RESULT);
 }
 public static JSONObject evaluateFull(JSONArray nodes)throws Exception{return evaluate(nodes,null);}
 private void commit(JSONObject candidate)throws Exception{
  Files.createDirectories(path.getParent());String payload=candidate.toString();
  byte[] bytes=new JSONObject().put("contract",CONTRACT).put("payload",payload).put("sha256",sha(payload)).toString().getBytes(StandardCharsets.UTF_8);
  Path temporary=Files.createTempFile(path.getParent(),".graph-",".tmp");
  try{try(FileChannel ch=FileChannel.open(temporary,StandardOpenOption.WRITE)){ByteBuffer b=ByteBuffer.wrap(bytes);while(b.hasRemaining())ch.write(b);ch.force(true);}
   Files.move(temporary,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
  }finally{Files.deleteIfExists(temporary);}
 }
 public synchronized JSONObject replace(JSONArray nodes)throws Exception{JSONObject candidate=evaluate(nodes,state);commit(candidate);state=candidate;return snapshot();}
 public synchronized JSONObject snapshot()throws Exception{return state==null?null:new JSONObject(state.toString());}
}
