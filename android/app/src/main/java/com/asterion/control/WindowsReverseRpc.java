package com.asterion.control;

import android.content.Context;
import org.json.JSONObject;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.SSLSocket;

/** Optional controller-side reverse operations; phone-owned transport admission
 * never depends on the unrelated Windows pairing preference. */
final class WindowsReverseRpc {
  private static volatile Session active;
  private WindowsReverseRpc(){}
  static synchronized Session attach(Context context,SSLSocket socket,OutputStream output,
      java.util.function.BooleanSupplier transportCurrent){
    Session old=active;
    if(old!=null)old.close();
    Session next=new Session(context,socket,output,transportCurrent);
    active=next;return next;
  }
  static synchronized void detach(Session session){
    if(active==session)active=null;
    session.close();
  }
  static Session currentSession(){
    Session session=active;
    return session!=null&&session.current()?session:null;
  }
  // A phone-originated Windows operation uses the same pinned TLS connection.
  // Never send the Windows bearer to a public or arbitrary HTTP origin.
  static boolean supportsWindowsOperation(String method,String path){
    if("GET".equals(method))return path.equals("/api/v1/recovery/status")||path.matches("/api/v1/recovery/status\\?request_id=[a-f0-9]{32}")||path.equals("/api/v1/vpn/default-regional")||path.equals("/api/v1/device-health")||path.equals("/api/v1/performance/jobs")||path.equals("/api/v1/monitors")||
      path.equals("/api/v1/phone")||path.equals("/api/v1/phone/exports")||
      path.matches("/api/v1/phone/managed-jobs\\?scope=(active|history)(&before=[a-f0-9]{32})?")||
      path.matches("/api/v1/phone/managed-jobs/[a-f0-9]{32}(\\?output=1)?")||
      path.matches("/api/v1/phone/file-safety/scans/[a-f0-9]{32}")||
      path.matches("/api/v1/phone/(transfers|folder-operations)/[a-f0-9]{32}")||
      path.equals("/api/v1/v2/skills?limit=100")||path.equals("/api/v1/v2/intelligence/capabilities")||
      path.matches("/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}")||
      path.matches("/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/runs\\?limit=100(?:&request_id=phone-workflow-[a-f0-9]{32})?")||
      path.matches("/api/v1/sessions/[a-f0-9]{32}");
    if(!"POST".equals(method))return false;
    return path.equals("/api/v1/recovery/start")||path.equals("/api/v1/vpn/default-regional")||path.equals("/api/v1/performance/jobs")||
      path.matches("/api/v1/phone/managed-jobs/[a-f0-9]{32}/stop")||path.equals("/api/v1/v2/intelligence/read")||path.equals("/api/v1/v2/intelligence/skills/draft")||path.equals("/api/v1/v2/intelligence/skills/run")||
      path.equals("/api/v1/v2/intelligence/native-skills/draft")||path.equals("/api/v1/v2/intelligence/native-skills/load-approved")||
      path.equals("/api/v1/v2/laboratory/artifacts/inspect")||path.equals("/api/v1/v2/laboratory/artifacts/inventory")||path.equals("/api/v1/v2/laboratory/artifacts/dependency-fit")||path.equals("/api/v1/v2/laboratory/artifacts/control-flow")||path.equals("/api/v1/v2/laboratory/artifacts/compatibility")||
      path.equals("/api/v1/phone/windows-ui/observe")||path.equals("/api/v1/phone/windows-ui/action")||
      path.equals("/api/v1/phone/windows-system/snapshot")||path.equals("/api/v1/phone/windows-system/page")||
      path.equals("/api/v1/phone/windows-tasks/observe")||path.equals("/api/v1/phone/windows-tasks/action")||
      path.equals("/api/v1/phone/windows-apps/observe")||path.equals("/api/v1/phone/windows-apps/review")||path.equals("/api/v1/phone/windows-apps/activate")||
      path.equals("/api/v1/phone/file-safety/scans")||path.matches("/api/v1/phone/file-safety/scans/[a-f0-9]{32}/cancel")||
      path.equals("/api/v1/phone/windows-files/search")||path.equals("/api/v1/phone/windows-files/search-page")||path.equals("/api/v1/phone/windows-files/search-close")||
      path.equals("/api/v1/phone/windows-files/text-preview")||path.equals("/api/v1/phone/windows-files/text-page")||
      path.equals("/api/v1/phone/windows-files/move-review")||path.equals("/api/v1/phone/windows-files/move-apply")||path.equals("/api/v1/phone/windows-files/move-status")||
      path.equals("/api/v1/phone/file-picker")||path.equals("/api/v1/phone/transfers")||path.equals("/api/v1/phone/transfer-batches")||
      path.equals("/api/v1/phone/exports/receive")||path.equals("/api/v1/phone/exports/identity")||path.equals("/api/v1/phone/exports/receipt")||
      path.equals("/api/v1/phone/folder-operations")||
      path.matches("/api/v1/phone/transfers/[a-f0-9]{32}/(resume|cancel)")||
      path.matches("/api/v1/phone/exports/[a-f0-9]{32}/resume")||
      path.matches("/api/v1/phone/folder-operations/[a-f0-9]{32}/cancel")||
      path.matches("/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/run")||
      path.matches("/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/runs/phone-workflow-[a-f0-9]{32}/cancel")||
      path.matches("/api/v1/sessions/[a-f0-9]{32}/partner-status/(?:[0-9]|[1-7][0-9])");
  }
  static JSONObject requestWindows(Context context,String method,String path,String bearer,JSONObject body)throws Exception{
    if(!supportsWindowsOperation(method,path))throw new IOException("Unsupported paired Windows operation");
    if(android.os.Looper.myLooper()==android.os.Looper.getMainLooper())
      throw new IllegalStateException("Windows operation requires background execution");
    if(bearer==null||bearer.length()<32||bearer.length()>512||
       !bearer.equals(context.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","")))
      throw new IOException("Original Windows pairing changed");
    Session session=active;
    if(session==null||!session.current())throw new IOException("No authenticated Windows reverse session");
    JSONObject answer=session.request(method,path,bearer,body);
    if(!session.current()||!bearer.equals(context.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","")))
      throw new IOException("Windows operation outcome unknown after route or pairing change");
    return answer;
  }
  static final class Session {
    final Context owner;
    final java.util.function.BooleanSupplier transportCurrent;
    final SSLSocket socket;
    final OutputStream out;
    final java.util.concurrent.Semaphore slots=new java.util.concurrent.Semaphore(4);
    final java.util.concurrent.ConcurrentHashMap<String,java.util.concurrent.CompletableFuture<JSONObject>> pending=
        new java.util.concurrent.ConcurrentHashMap<>();
    final java.util.concurrent.ExecutorService writer=java.util.concurrent.Executors.newSingleThreadExecutor(r->{
      Thread thread=new Thread(r,"asterion-windows-rpc-writer");thread.setDaemon(true);return thread;
    });
    volatile boolean closed=false;
    Session(Context owner,SSLSocket socket,OutputStream out,java.util.function.BooleanSupplier current){
      this.owner=owner.getApplicationContext();this.socket=socket;this.out=out;this.transportCurrent=current;
    }
    boolean current(){return !closed&&active==this&&transportCurrent.getAsBoolean();}
    JSONObject request(String method,String path,String bearer,JSONObject body)throws Exception{
      if(!slots.tryAcquire())throw new IOException("Windows operation concurrency limit reached");
      String id=java.util.UUID.randomUUID().toString().replace("-","");
      java.util.concurrent.CompletableFuture<JSONObject> result=new java.util.concurrent.CompletableFuture<>();
      pending.put(id,result);
      try{
        JSONObject command=new JSONObject().put("method",method).put("path",path)
          .put("bearer",bearer).put("body",body==null?JSONObject.NULL:body);
        byte[] raw=new JSONObject().put("windows_request",id).put("operation",command)
          .toString().getBytes(StandardCharsets.UTF_8);
        if(raw.length>128*1024)throw new IOException("Windows operation exceeds request budget");
        writer.execute(()->{
          try{
            if(!current()||pending.get(id)!=result||
                !bearer.equals(owner.getSharedPreferences("control",Context.MODE_PRIVATE).getString("token","")))
              throw new IOException("Original Windows session changed before dispatch");
            PhoneDirectMcp.writeMasked(out,1,raw);
          }catch(Exception e){
            result.completeExceptionally(new IOException("Windows operation outcome unknown"));
            try{socket.close();}catch(IOException ignored){}
          }
        });
        // The deadline includes queued or blocked TLS writes. Abort only this
        // exact session; a successor connection must never be closed here.
        try{return result.get(18,java.util.concurrent.TimeUnit.SECONDS);}
        catch(java.util.concurrent.TimeoutException|InterruptedException e){
          if(e instanceof InterruptedException)Thread.currentThread().interrupt();
          try{socket.close();}catch(IOException ignored){}
          throw new IOException("Windows operation outcome unknown; do not replay",e);
        }catch(java.util.concurrent.ExecutionException e){
          throw new IOException("Windows operation outcome unknown; do not replay",e);
        }
      }finally{pending.remove(id,result);slots.release();}
    }
    void receive(JSONObject message)throws Exception{
      String id=message.optString("windows_response","");
      if(!id.matches("[a-f0-9]{32}")||message.length()!=3)
        throw new IOException("Invalid Windows reverse response");
      java.util.concurrent.CompletableFuture<JSONObject> result=pending.get(id);
      if(result==null)return; // late receipt cannot satisfy a successor operation
      Object code=message.opt("status");
      if(!(code instanceof Integer)||((Integer)code)<200||((Integer)code)>599||
          message.optJSONObject("body")==null)
        throw new IOException("Invalid Windows reverse receipt");
      if(!current())throw new IOException("Windows reverse session changed");
      result.complete(message);
    }
    void close(){
      closed=true;writer.shutdownNow();
      for(java.util.concurrent.CompletableFuture<JSONObject> result:pending.values())
        result.completeExceptionally(new IOException("Windows session disconnected; outcome unknown"));
    }
  }
}
