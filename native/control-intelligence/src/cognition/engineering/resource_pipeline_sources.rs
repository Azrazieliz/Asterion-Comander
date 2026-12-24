//! Generic transport and atomic sink lowering. The native lifecycle compiler
//! chooses these primitives only from original read/write effect declarations.
//! Generated orchestration is determined by the inferred event graph. No
//! ambient effect executes during source construction.
pub(super) const PY:&str=r#"
import asyncio, json, os, tempfile, hashlib, threading
from pathlib import Path
from urllib.parse import urlparse
from urllib.request import urlopen
from lifecycle import LifecycleWorker, CONTRACT_DIGEST
START_EVENT=__START__
SUCCESS_EVENT=__SUCCESS__
FAIL_EVENT=__FAIL__
RETRY_EVENT=__RETRY__
CANCEL_EVENT=__CANCEL__
CREATE_EVENT=__CREATE__
INITIAL_STATE=__INITIAL__
ACTIVE_STATE=__ACTIVE__
RECOVERY_EVENT=__RECOVERY__
class CancelledResource(Exception): pass
def atomic_bytes(path,data):
    path=Path(path);path.parent.mkdir(parents=True,exist_ok=True)
    fd,tmp=tempfile.mkstemp(prefix=".resource-state-",dir=path.parent)
    try:
        with os.fdopen(fd,"wb") as stream:
            stream.write(data);stream.flush();os.fsync(stream.fileno())
        os.replace(tmp,path)
    finally:
        if os.path.exists(tmp):os.unlink(tmp)
def stream_effect(source,destination,stop,idle_timeout):
    if urlparse(source).scheme.lower() not in ("http","https"):raise ValueError("the original transport is HTTP")
    if stop.is_set():raise CancelledResource()
    path=Path(destination);path.parent.mkdir(parents=True,exist_ok=True)
    fd,tmp=tempfile.mkstemp(prefix=".resource-",dir=path.parent)
    received=0
    try:
        with os.fdopen(fd,"wb") as output:
            with urlopen(source,timeout=idle_timeout) as response:
                declared=response.headers.get("Content-Length")
                while True:
                    if stop.is_set():raise CancelledResource()
                    block=response.read(65536)
                    if not block:break
                    output.write(block);received+=len(block)
                if declared is not None and received!=int(declared):raise IOError("incomplete source resource")
            if stop.is_set():raise CancelledResource()
            output.flush();os.fsync(output.fileno())
        if stop.is_set():raise CancelledResource()
        os.replace(tmp,path);return received
    finally:
        if os.path.exists(tmp):os.unlink(tmp)
class ResourcePipeline:
    def __init__(self,journal,parallelism,idle_timeout):
        if parallelism<1 or idle_timeout<=0:raise ValueError("require caller-supplied physical worker and idle transport budgets")
        self.lifecycle=LifecycleWorker(journal);self.manifest=Path(str(journal)+".jobs");self.jobs={}
        self.workers=asyncio.Semaphore(parallelism);self.idle_timeout=idle_timeout
        self.lock=asyncio.Lock();self.running={};self.stops={}
        if self.manifest.exists():
            envelope=json.loads(self.manifest.read_text(encoding="utf-8"));payload=envelope["payload"]
            if envelope["contract"]!=CONTRACT_DIGEST or hashlib.sha256(payload.encode()).hexdigest()!=envelope["sha256"]:raise ValueError("resource manifest identity changed")
            self.jobs=json.loads(payload)
    async def _save(self):
        payload=json.dumps(self.jobs,ensure_ascii=False,sort_keys=True,separators=(",",":"))
        envelope=json.dumps({"contract":CONTRACT_DIGEST,"payload":payload,"sha256":hashlib.sha256(payload.encode()).hexdigest()},ensure_ascii=False)
        await asyncio.to_thread(atomic_bytes,self.manifest,envelope.encode())
    def _launch(self,key):
        stop=threading.Event();self.stops[key]=stop
        task=asyncio.create_task(self._run(key,stop));self.running[key]=task;return task
    async def enqueue(self,key,source_url,destination_file):
        async with self.lock:
            if not isinstance(key,str) or not key or key in self.jobs:raise ValueError("original resource member needs a distinct nonempty identity")
            if not isinstance(source_url,str) or not source_url:raise ValueError("original resource source URL is required")
            # Path objects are ordinary platform file inputs. Persist their
            # exact path text, not the process-specific Python object.
            self.jobs[key]={"source_url":source_url,"destination_file":str(Path(destination_file))}
            try:await self._save()
            except Exception:
                self.jobs.pop(key,None);raise
            registered=await self.lifecycle.submit(key,CREATE_EVENT)
            if not registered["accepted"]:raise ValueError("original lifecycle rejected creation")
            return self._launch(key)
    async def _run(self,key,stop):
        async with self.workers:
            if stop.is_set():return await self.lifecycle.submit(key,CANCEL_EVENT)
            active=await self.lifecycle.submit(key,START_EVENT)
            if not active["accepted"]:return active
            job=self.jobs[key]
            try:
                await asyncio.to_thread(stream_effect,job["source_url"],job["destination_file"],stop,self.idle_timeout)
                return await self.lifecycle.submit(key,SUCCESS_EVENT)
            except CancelledResource:return await self.lifecycle.submit(key,CANCEL_EVENT)
            except Exception:
                return await self.lifecycle.submit(key,CANCEL_EVENT if stop.is_set() else FAIL_EVENT)
    async def retry(self,key):
        async with self.lock:
            if key in self.running and not self.running[key].done():raise ValueError("resource member still active")
            result=await self.lifecycle.submit(key,RETRY_EVENT)
            if not result["accepted"]:raise ValueError("original lifecycle rejected retry")
            return self._launch(key)
    async def cancel(self,key):
        if key not in self.running or self.running[key].done():return await self.lifecycle.submit(key,CANCEL_EVENT)
        self.stops[key].set();return await self.running[key]
    async def recover_queued(self):
        # The caller explicitly authorizes recovery; no remote request occurs
        # merely by constructing this worker or opening its saved state.
        async with self.lock:
            snapshot=await self.lifecycle.snapshot()
            states={row["id"]:row["state"] for row in (snapshot or {"records":[]})["records"]}
            recovered=[]
            for key in self.jobs:
                if key in self.running and not self.running[key].done():continue
                if key not in states:
                    created=await self.lifecycle.submit(key,CREATE_EVENT)
                    if created["accepted"]:recovered.append(self._launch(key))
                elif states[key]==INITIAL_STATE:
                    recovered.append(self._launch(key))
                elif states[key]==ACTIVE_STATE and RECOVERY_EVENT is not None:
                    # The original graph supplies an interrupted-work event;
                    # no completed remote effect or automatic retry is asserted.
                    await self.lifecycle.submit(key,RECOVERY_EVENT)
            return recovered
    async def snapshot(self):return await self.lifecycle.snapshot()
    async def close(self):
        await asyncio.gather(*self.running.values(),return_exceptions=True)
        await self.lifecycle.close()
"#;
pub(super) const JAVA:&str=r#"
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicBoolean;
import java.nio.file.*;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.io.*;
import java.net.*;
import org.json.*;
public final class __PIPELINE__ implements AutoCloseable{
 static final String CONTRACT="__DIGEST__";
 static final String CREATE=__CREATE__,START=__START__,SUCCESS=__SUCCESS__,FAIL=__FAIL__,RETRY=__RETRY__,CANCEL=__CANCEL__,INITIAL=__INITIAL__,ACTIVE=__ACTIVE__,RECOVERY=__RECOVERY__;
 private final __LIFECYCLE__ lifecycle;
 private final Path manifest;private final int idleTimeout;
 private final ExecutorService effects;
 private final Map<String,JSONObject> jobs=new LinkedHashMap<>();
 private final Map<String,CompletableFuture<JSONObject>> running=new ConcurrentHashMap<>();
 private final Map<String,AtomicBoolean> stops=new ConcurrentHashMap<>();
 static class CancelledResource extends IOException{}
 public __PIPELINE__(Path journal,int parallelism,int idleTimeout)throws Exception{
  if(parallelism<1||idleTimeout<1)throw new IllegalArgumentException("require caller-supplied worker and idle transport budgets");
  lifecycle=new __LIFECYCLE__(journal);manifest=Path.of(journal.toString()+".jobs").toAbsolutePath();effects=Executors.newFixedThreadPool(parallelism);this.idleTimeout=idleTimeout;
  if(Files.exists(manifest)){JSONObject envelope=new JSONObject(Files.readString(manifest));String payload=envelope.getString("payload");
   if(!CONTRACT.equals(envelope.getString("contract"))||!sha(payload).equals(envelope.getString("sha256")))throw new IllegalStateException("resource manifest identity changed");
   JSONObject records=new JSONObject(payload);for(Iterator<String> it=records.keys();it.hasNext();){String key=it.next();jobs.put(key,records.getJSONObject(key));}}
 }
 static String sha(String value)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8)));}
 static void atomicBytes(Path path,byte[] data)throws Exception{
  Files.createDirectories(path.getParent());Path temp=Files.createTempFile(path.getParent(),".resource-state-",".tmp");
  try{
   try(FileChannel channel=FileChannel.open(temp,StandardOpenOption.WRITE)){ByteBuffer buffer=ByteBuffer.wrap(data);while(buffer.hasRemaining())channel.write(buffer);channel.force(true);}
   Files.move(temp,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
  }finally{Files.deleteIfExists(temp);}
 }
 synchronized void save()throws Exception{
  JSONObject data=new JSONObject();for(var entry:jobs.entrySet())data.put(entry.getKey(),entry.getValue());String payload=data.toString();
  atomicBytes(manifest,new JSONObject().put("contract",CONTRACT).put("payload",payload).put("sha256",sha(payload)).toString().getBytes(StandardCharsets.UTF_8));
 }
 static long stream(String source,Path destination,AtomicBoolean stop,int timeout)throws Exception{
  URI uri=URI.create(source);if(!Set.of("http","https").contains(uri.getScheme()==null?"":uri.getScheme().toLowerCase(Locale.ROOT)))throw new IllegalArgumentException("the original transport is HTTP");
  if(stop.get())throw new CancelledResource();Path path=destination.toAbsolutePath();Files.createDirectories(path.getParent());Path temporary=Files.createTempFile(path.getParent(),".resource-",".tmp");
  HttpURLConnection connection=null;long received=0;
  try{
   connection=(HttpURLConnection)uri.toURL().openConnection();connection.setConnectTimeout(timeout);connection.setReadTimeout(timeout);
   int status=connection.getResponseCode();if(status<200||status>=300)throw new IOException("source HTTP status "+status);
   long declared=connection.getContentLengthLong();
   try(InputStream input=connection.getInputStream();FileChannel output=FileChannel.open(temporary,StandardOpenOption.WRITE)){
    byte[] block=new byte[65536];while(true){if(stop.get())throw new CancelledResource();int read=input.read(block);if(read<0)break;if(read==0)continue;
     ByteBuffer bytes=ByteBuffer.wrap(block,0,read);while(bytes.hasRemaining())output.write(bytes);received+=read;}
    if(declared>=0&&declared!=received)throw new IOException("incomplete source resource");
    if(stop.get())throw new CancelledResource();output.force(true);
   }
   if(stop.get())throw new CancelledResource();Files.move(temporary,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);return received;
  }finally{if(connection!=null)connection.disconnect();Files.deleteIfExists(temporary);}
 }
 private CompletableFuture<JSONObject> launch(String key,JSONObject job){
  AtomicBoolean stop=new AtomicBoolean(false);stops.put(key,stop);
  CompletableFuture<JSONObject> future=CompletableFuture.supplyAsync(()->{
   try{
    if(stop.get())return lifecycle.submit(key,CANCEL).join();
    JSONObject active=lifecycle.submit(key,START).join();if(!active.getBoolean("accepted"))return active;
    try{stream(job.getString("source_url"),Path.of(job.getString("destination_file")),stop,idleTimeout);return lifecycle.submit(key,SUCCESS).join();}
    catch(CancelledResource cancelled){return lifecycle.submit(key,CANCEL).join();}
    catch(Exception failure){return lifecycle.submit(key,stop.get()?CANCEL:FAIL).join();}
   }catch(Exception e){throw new CompletionException(e);}
  },effects);running.put(key,future);return future;
 }
 public synchronized CompletableFuture<JSONObject> enqueue(String key,String sourceUrl,String destinationFile)throws Exception{
  if(key==null||key.isEmpty()||jobs.containsKey(key))throw new IllegalArgumentException("original resource member needs a distinct nonempty identity");
  if(sourceUrl==null||sourceUrl.isEmpty()||destinationFile==null||destinationFile.isEmpty())throw new IllegalArgumentException("original resource source and destination are required");
  JSONObject job=new JSONObject().put("source_url",sourceUrl).put("destination_file",destinationFile);jobs.put(key,job);
  try{save();}catch(Exception failure){jobs.remove(key);throw failure;}
  if(!lifecycle.submit(key,CREATE).join().getBoolean("accepted"))throw new IllegalStateException("original lifecycle rejected creation");
  return launch(key,job);
 }
 public synchronized CompletableFuture<JSONObject> retry(String key)throws Exception{
  if(running.containsKey(key)&&!running.get(key).isDone())throw new IllegalStateException("resource member still active");
  if(!lifecycle.submit(key,RETRY).join().getBoolean("accepted"))throw new IllegalStateException("original lifecycle rejected retry");
  return launch(key,jobs.get(key));
 }
 public CompletableFuture<JSONObject> cancel(String key){
  AtomicBoolean stop=stops.get(key);if(stop!=null&&running.containsKey(key)&&!running.get(key).isDone()){stop.set(true);return running.get(key);}
  return lifecycle.submit(key,CANCEL);
 }
 public synchronized List<CompletableFuture<JSONObject>> recoverQueued()throws Exception{
  Map<String,String> states=new HashMap<>();JSONObject snap=lifecycle.snapshot().join();
  if(snap!=null){JSONArray records=snap.getJSONArray("records");for(int i=0;i<records.length();i++){JSONObject row=records.getJSONObject(i);states.put(row.getString("id"),row.getString("state"));}}
  List<CompletableFuture<JSONObject>> recovered=new ArrayList<>();
  for(var entry:jobs.entrySet()){String key=entry.getKey(),state=states.get(key);
   if(running.containsKey(key)&&!running.get(key).isDone())continue;
   if(state==null){if(lifecycle.submit(key,CREATE).join().getBoolean("accepted"))recovered.add(launch(key,entry.getValue()));}
   else if(INITIAL.equals(state))recovered.add(launch(key,entry.getValue()));
   else if(ACTIVE.equals(state)&&RECOVERY!=null)lifecycle.submit(key,RECOVERY).join();}
  return recovered;
 }
 public CompletableFuture<JSONObject> snapshot(){return lifecycle.snapshot();}
 public void close()throws InterruptedException{effects.shutdown();while(!effects.awaitTermination(1,TimeUnit.DAYS)){}lifecycle.close();}
}
"#;
