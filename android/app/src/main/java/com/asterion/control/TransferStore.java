package com.asterion.control;

import android.content.ContentValues;
import android.content.ContentResolver;
import android.content.Context;
import android.net.Uri;
import android.os.Environment;
import android.provider.MediaStore;
import android.util.AtomicFile;
import android.database.Cursor;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import org.json.JSONObject;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.Arrays;
import java.util.Base64;
import java.util.HashMap;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.Executor;
import java.util.concurrent.Executors;

/** Authenticated, chunked Wi-Fi receive. Android owns the files; no ADB is used. */
final class TransferStore {
  static final int CHUNK_MAX = 1024 * 1024;
  private static final long FILE_MAX = TransferCapacityPolicy.MAX_FILE_BYTES;
  private final Context app;
  private final File journalDir;
  private final File stagingDir;
  private boolean journalHealthy=true;
  private final Map<String, Job> jobs = new HashMap<>();
  private final SecureRandom random = new SecureRandom();
  // Dedicated original TransferStore commit worker. An APK ~505 MB must not
  // occupy a network request for re-hashing + MediaStore publication.
  private static Executor commitWorker(){return Executors.newSingleThreadExecutor(r->{
    Thread thread=new Thread(r,"asterion-android-transfer-publisher");
    thread.setDaemon(false);
    return thread;
  });}
  private final Executor publisher;
  private final MediaAccess media;

  /** Narrow provider seam; production always uses system MediaStore. */
  interface MediaAccess {
    Uri insert(ContentValues values)throws Exception;
    OutputStream write(Uri target)throws Exception;
    InputStream read(Uri target)throws Exception;
    Cursor query(Uri target,String[] projection)throws Exception;
    int update(Uri target,ContentValues values,String where,String[] arguments)throws Exception;
    int delete(Uri target,String where,String[] arguments)throws Exception;
  }
  private static MediaAccess systemMedia(Context app){
    ContentResolver resolver=app.getContentResolver();
    return new MediaAccess(){
      public Uri insert(ContentValues values){
        return resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,values);
      }
      public OutputStream write(Uri target)throws Exception{return resolver.openOutputStream(target,"w");}
      public InputStream read(Uri target)throws Exception{return resolver.openInputStream(target);}
      public Cursor query(Uri target,String[] projection){return resolver.query(target,projection,null,null,null);}
      public int update(Uri target,ContentValues values,String where,String[] arguments){
        return resolver.update(target,values,where,arguments);
      }
      public int delete(Uri target,String where,String[] arguments){return resolver.delete(target,where,arguments);}
    };
  }

  private static final class Job {
    String id, name, expected;
    File path;
    long size, written, created;
    String publicationUri="";
    String phase="receiving";
    String failureCode="";
    JSONObject finalReceipt=null;
    long completedAt=0;
    boolean commitStarted=false;
    boolean appendActive=false;
    volatile boolean cancelRequested=false;
    boolean releaseStarted=false;
    boolean pendingVerified=false;
  }

  TransferStore(Context context){this(context,commitWorker());}
  TransferStore(Context context,Executor publisher){this(context,publisher,systemMedia(context.getApplicationContext()));}
  TransferStore(Context context,Executor publisher,MediaAccess media){
    app=context.getApplicationContext();
    this.publisher=publisher;
    this.media=media;
    journalDir=new File(app.getNoBackupFilesDir(),"transfer-receipts-v1");
    stagingDir=new File(app.getCacheDir(),"incoming-asterion");
    restoreJournal();
  }

  private AtomicFile record(Job job){
    return new AtomicFile(new File(journalDir,job.id+".json"));
  }
  private void persist(Job job)throws Exception{persist(job,job.cancelRequested);}
  private void persist(Job job,boolean cancelRequested)throws Exception{
    if(!journalDir.isDirectory()&&!journalDir.mkdirs())
      throw new IllegalStateException("Transfer receipt storage unavailable");
    JSONObject value=new JSONObject().put("schema",1).put("id",job.id)
      .put("name",job.name).put("sha256",job.expected).put("size",job.size)
      .put("written",job.written).put("created",job.created).put("phase",job.phase)
      .put("publication_uri",job.publicationUri).put("error_code",job.failureCode)
      .put("completed_at",job.completedAt).put("cancel_requested",cancelRequested)
      .put("release_started",job.releaseStarted).put("pending_verified",job.pendingVerified);
    if(job.finalReceipt!=null)value.put("result",job.finalReceipt);
    byte[] encoded=value.toString().getBytes(StandardCharsets.UTF_8);
    AtomicFile disk=record(job);FileOutputStream stream=disk.startWrite();
    try{
      stream.write(encoded);
      stream.flush();
    }catch(Exception e){disk.failWrite(stream);throw e;}
    disk.finishWrite(stream);
    // AtomicFile's completion API can log an I/O failure without throwing.
    // Never acknowledge a different checkpoint than the stable receipt.
    if(!Arrays.equals(encoded,disk.readFully()))
      throw new IllegalStateException("Transfer journal did not retain the exact receipt");
  }
  private void persistOrClose(Job job){
    try{persist(job);}catch(Exception e){journalHealthy=false;}
  }
  private void restoreJournal(){
    if(!journalDir.exists())return;
    File[] entries=journalDir.listFiles();
    if(entries==null){journalHealthy=false;return;}
    HashSet<String> ids=new HashSet<>();
    for(File entry:entries){
      String name=entry.getName();
      if(name.matches("(?:[A-Za-z0-9_-]{24}|[a-f0-9]{32})\\.json(?:\\.bak|\\.new)?"))
        ids.add(name.substring(0,name.indexOf('.')));
    }
    for(String id:ids){
      try{
        Job job=new Job();job.id=id;
        byte[] raw=record(job).readFully();
        if(raw.length>16384)throw new IllegalStateException("Invalid receipt length");
        JSONObject saved=new JSONObject(new String(raw,StandardCharsets.UTF_8));
        if(saved.getInt("schema")!=1||!id.equals(saved.getString("id")))
          throw new IllegalStateException("Receipt identity mismatch");
        job.name=filename(saved.getString("name"));job.expected=saved.getString("sha256");
        job.size=saved.getLong("size");job.written=saved.getLong("written");
        job.created=saved.getLong("created");job.phase=saved.getString("phase");
        job.completedAt=saved.optLong("completed_at",0);
        job.failureCode=saved.optString("error_code","");
        job.publicationUri=saved.optString("publication_uri","");
        job.cancelRequested=saved.optBoolean("cancel_requested",false);
        // A legacy publishing receipt did not record the release boundary.
        // Treat it as possibly visible; never infer permission to delete.
        job.releaseStarted=saved.optBoolean("release_started",
          "publishing".equals(job.phase)||"outcome_unknown".equals(job.phase)||"completed".equals(job.phase));
        job.pendingVerified=saved.optBoolean("pending_verified",false);
        if(job.pendingVerified&&!job.releaseStarted)
          throw new IllegalStateException("Prepared publication release receipt is inconsistent");
        job.finalReceipt=saved.optJSONObject("result");
        if(job.finalReceipt!=null&&(!job.finalReceipt.optBoolean("ok")||
           !job.expected.equals(job.finalReceipt.optString("sha256"))||
           job.size!=job.finalReceipt.optLong("size",-1)||
           !job.publicationUri.equals(job.finalReceipt.optString("uri"))||
           (job.finalReceipt.has("verified_before_release")&&
            !Boolean.valueOf(job.pendingVerified).equals(job.finalReceipt.opt("verified_before_release")))))
          throw new IllegalStateException("Persisted completion receipt identity mismatch");
        job.path=new File(stagingDir,id+".part");
        if(job.size<0||job.size>FILE_MAX||job.written<0||job.written>job.size||
           !job.expected.matches("[a-f0-9]{64}"))
          throw new IllegalStateException("Invalid saved transfer identity");
        String action=TransferCapacityPolicy.recoveryAction(job.phase,
          job.path.isFile(),job.path.length(),job.written,job.size,
          !job.publicationUri.isEmpty(),job.finalReceipt!=null);
        jobs.put(id,job);
        if("receive".equals(action)){
          // A crash between data fsync and receipt publication leaves a
          // longer file. Only the recorded offset authorizes that prefix.
          if(job.path.length()!=job.written)
            try(RandomAccessFile staged=new RandomAccessFile(job.path,"rw")){
              truncateUncommitted(staged,job.written);
            }catch(Exception e){
              flagUncertainAppend(job,"staging_recovery_unverified");throw e;
            }
          if(job.cancelRequested)finishCancellation(job);
        }else if("verify".equals(action)){
          job.commitStarted=true;publisher.execute(()->commitInBackground(job));
        }else if("reconcile".equals(action)){
          boolean originalReleaseStillPending="publishing".equals(job.phase)&&
            Boolean.FALSE.equals(saved.opt("release_started"))&&job.written==job.size;
          job.phase="publishing";job.commitStarted=true;
          // Only an exact, explicitly pre-release publication may finish
          // after restart. Legacy and possibly released rows are read-only.
          if(job.cancelRequested&&!job.releaseStarted)
            publisher.execute(()->recoverCancelledPublication(job));
          else if(originalReleaseStillPending)
            publisher.execute(()->resumePendingPublication(job));
          else publisher.execute(()->recoverPublication(job));
        }else if("unknown".equals(action)){
          job.phase="outcome_unknown";job.failureCode="publication_outcome_unknown_after_restart";
          persist(job);
        }else if("failed".equals(action)){
          job.phase="failed";job.failureCode="staging_missing_or_changed_after_restart";persist(job);
        }else if(!"retain".equals(action)){
          throw new IllegalStateException("Unrecognized persisted transfer phase");
        }
      }catch(Exception e){journalHealthy=false;}
    }
  }

  private static final String PENDING_SELECTION=MediaStore.MediaColumns.IS_PENDING+"=? AND "+
    MediaStore.MediaColumns.RELATIVE_PATH+"=? AND "+MediaStore.MediaColumns.OWNER_PACKAGE_NAME+"=?";
  private static final class PublicationIdentity {
    final String name,relative,owner;
    PublicationIdentity(String name,String relative,String owner){
      this.name=name;this.relative=relative;this.owner=owner;
    }
    boolean matches(PublicationIdentity other){
      return name.equals(other.name)&&relative.equals(other.relative)&&java.util.Objects.equals(owner,other.owner);
    }
    String[] pendingArguments(){return new String[]{"1",relative,owner};}
  }
  private PublicationIdentity publicationIdentity(Uri uri,boolean pending)throws Exception{
    if(!mediaUri(uri))
      throw new IllegalStateException("Invalid MediaStore receipt URI");
    try(Cursor row=media.query(uri,new String[]{
      MediaStore.MediaColumns.DISPLAY_NAME,MediaStore.MediaColumns.RELATIVE_PATH,
      MediaStore.MediaColumns.IS_PENDING,MediaStore.MediaColumns.OWNER_PACKAGE_NAME})){
      if(row==null||!row.moveToFirst()||row.isNull(2)||row.getInt(2)!=(pending?1:0))
        throw new IllegalStateException("MediaStore publication not verified");
      String name=filename(row.getString(0)),relative=row.getString(1),owner=row.getString(3);
      if(!isTransferDirectory(relative)||(pending&&!app.getPackageName().equals(owner))||row.moveToNext())
        throw new IllegalStateException("Unexpected publication identity");
      return new PublicationIdentity(name,relative,owner);
    }
  }
  private PublicationIdentity verifiedBytes(Job job,Uri scoped,boolean pending)throws Exception{
    PublicationIdentity before=publicationIdentity(scoped,pending);
    MessageDigest digest=MessageDigest.getInstance("SHA-256");long size=0;
    try(InputStream input=media.read(scoped)){
      if(input==null)throw new IllegalStateException("Publication bytes unavailable");
      byte[] block=new byte[256*1024];int count;
      while((count=input.read(block))!=-1){
        if(pending)checkCancellation(job);
        size+=count;
        if(count==0||size>job.size)throw new IllegalStateException("Publication extent changed");
        digest.update(block,0,count);
      }
    }
    if(pending)checkCancellation(job);
    if(size!=job.size||!job.expected.equals(hex(digest.digest()))||!before.matches(publicationIdentity(scoped,pending)))
      throw new IllegalStateException("Publication integrity or identity changed");
    return before;
  }
  private JSONObject verifiedPublication(Job job,Uri uri)throws Exception{
    PublicationIdentity visible=verifiedBytes(job,uri,false);
    return new JSONObject().put("ok",true).put("name",visible.name)
      .put("size",job.size).put("sha256",job.expected).put("verified_before_release",job.pendingVerified)
      .put("location","Downloads/Asterion Control/"+visible.name).put("uri",uri.toString());
  }
  private static boolean mediaUri(Uri uri){
    return "content".equals(uri.getScheme())&&"media".equals(uri.getAuthority());
  }
  private static boolean isTransferDirectory(String relative){
    return "Downloads/Asterion Control/".equals(relative)||"Download/Asterion Control/".equals(relative);
  }
  private boolean deleteStillPending(Uri uri)throws Exception{
    if(!mediaUri(uri))return false;
    Uri scoped=MediaStore.setIncludePending(uri);
    PublicationIdentity pending=publicationIdentity(scoped,true);
    // Both the observation and the provider mutation are conditional.
    // An unsupported selection, changed ownership, or a now-visible row
    // must not fall through to an unqualified delete.
    return media.delete(scoped,PENDING_SELECTION,pending.pendingArguments())==1;
  }
  private void recoverCancelledPublication(Job job){
    boolean removed=false;
    try{removed=deleteStillPending(Uri.parse(job.publicationUri));}
    catch(Exception ignored){}
    synchronized(this){
      job.commitStarted=false;
      if(removed){
        finishCancellation(job);
      }else{
        job.phase="outcome_unknown";job.failureCode="cancellation_pending_row_unverified";
        persistOrClose(job);
      }
    }
  }
  private void finishCancellation(Job job){
    job.phase="cancelled";job.failureCode="";job.created=System.currentTimeMillis();
    try{persist(job);}catch(Exception e){
      job.phase="outcome_unknown";job.failureCode="cancellation_receipt_unverified";journalHealthy=false;
      return;
    }
    if(job.path.exists())job.path.delete();
  }
  private static void checkCancellation(Job job)throws InterruptedException{
    if(job.cancelRequested)throw new InterruptedException("Transfer cancellation requested");
  }
  private synchronized void recordVerifiedPublication(Job job,JSONObject receipt)throws Exception{
    job.finalReceipt=receipt;job.phase="completed";job.failureCode="";
    job.completedAt=System.currentTimeMillis();job.created=job.completedAt;
    try{persist(job);}catch(Exception e){job.finalReceipt=null;throw e;}
  }
  private synchronized void beginVerifiedRelease(Job job)throws Exception{
    checkCancellation(job);
    // Persist the replay barrier before the provider call. If its result
    // becomes ambiguous, only independent readback is permitted.
    job.pendingVerified=true;
    job.releaseStarted=true;
    persist(job);
  }
  private void releasePendingRow(Uri scoped,PublicationIdentity pending)throws Exception{
    ContentValues release=new ContentValues();
    release.put(MediaStore.MediaColumns.IS_PENDING,0);
    if(media.update(scoped,release,PENDING_SELECTION,pending.pendingArguments())!=1)
      throw new IllegalStateException("MediaStore did not confirm release");
  }
  private synchronized void unknownPublication(Job job,String reason){
    job.finalReceipt=null;job.phase="outcome_unknown";job.commitStarted=false;
    job.failureCode=reason;persistOrClose(job);
  }
  private void resumePendingPublication(Job job){
    Uri uri=Uri.parse(job.publicationUri),scoped=MediaStore.setIncludePending(uri);
    boolean releaseAuthorized=false;
    try{
      PublicationIdentity pending=verifiedBytes(job,scoped,true);
      // The exact full destination is already hidden in the provider.
      // Do not insert again and do not overwrite even a partial row.
      beginVerifiedRelease(job);
      releaseAuthorized=true;
      releasePendingRow(scoped,pending);
    }catch(Exception e){
      if(!releaseAuthorized){
        synchronized(this){
          if(job.releaseStarted||!job.cancelRequested){
            unknownPublication(job,job.releaseStarted?
              "publication_release_receipt_unverified":"pending_destination_not_verified_after_restart");
            return;
          }
        }
        recoverCancelledPublication(job);
        return;
      }
      // An acknowledged update is not needed to read the result, but we
      // must never update it twice (including on a later restart).
    }
    recoverPublication(job);
  }
  private void recoverPublication(Job job){
    try{
      JSONObject receipt=verifiedPublication(job,Uri.parse(job.publicationUri));
      recordVerifiedPublication(job,receipt);
      synchronized(this){job.commitStarted=false;}
      if(job.path.exists())job.path.delete();
    }catch(Exception e){
      unknownPublication(job,"publication_outcome_unknown_after_restart");
    }
  }
  private static String hex(byte[] buf){
    StringBuilder s=new StringBuilder(buf.length*2);
    for(byte b:buf)s.append(String.format(Locale.ROOT,"%02x",b&255));
    return s.toString();
  }
  private static boolean clientSelectedId(String id){
    return id!=null&&id.matches("[a-f0-9]{32}");
  }
  private void cleanup(){
    long now=System.currentTimeMillis();
    jobs.entrySet().removeIf(e->{
      Job j=e.getValue();
      if(j.appendActive)return false;
      if("publishing".equals(j.phase)||"verifying".equals(j.phase)||"outcome_unknown".equals(j.phase))
        return false;
      // V2 caller IDs are replay barriers. Expire unused staging, not its
      // durable identity: the same request must not publish again after the
      // normal cache TTL. Legacy random IDs retain their old lifecycle.
      if(clientSelectedId(j.id)){
        if("receiving".equals(j.phase)&&now-j.created>3600000L){
          j.phase="failed";j.failureCode="staging_expired";
          try{persist(j);}catch(Exception failure){journalHealthy=false;return false;}
          if(j.path!=null&&j.path.exists())j.path.delete();
        }else if(("cancelled".equals(j.phase)||"completed".equals(j.phase)||
                  ("failed".equals(j.phase)&&"staging_expired".equals(j.failureCode)))
                 &&j.path!=null&&j.path.exists()){
          j.path.delete();
        }
        return false;
      }
      // Legacy final SHA receipts remain available for 24h; pending files 1h.
      long expiry="completed".equals(j.phase)?86400000L:3600000L;
      if(now-j.created>expiry){
        if(j.path!=null&&j.path.exists()&&!j.path.delete())return false;
        record(j).delete();
        return true;
      }
      return false;
    });
  }
  private Job get(String id) {
    Job j=jobs.get(id);
    if(j==null)throw new IllegalArgumentException("Unknown or expired transfer ID");
    return j;
  }
  private static String filename(String name){
    if(name==null||name.length()<1||name.length()>180||
       name.contains("/")||name.contains("\\")||name.contains(":")||
       name.equals(".")||name.equals("..")||name.startsWith(".")||
       name.chars().anyMatch(c->c<32||c==127))throw new IllegalArgumentException("Unsafe filename");
    return name;
  }
  synchronized JSONObject start(JSONObject request)throws Exception {
    if(!journalHealthy)throw new IllegalStateException("Transfer journal requires local review");
    cleanup();
    if(!journalHealthy)throw new IllegalStateException("Transfer journal requires local review");
    String name=filename(request.optString("name",""));
    String requested="";
    if(request.has("request_id")){
      Object value=request.get("request_id");
      if(!(value instanceof String)||!((String)value).matches("[a-f0-9]{32}"))
        throw new IllegalArgumentException("Invalid client transfer identity");
      requested=(String)value;
    }
    if(request.length()!=(requested.isEmpty()?3:4))
      throw new IllegalArgumentException("Unexpected transfer start arguments");
    // Retry of the SAME original must resume the existing staging file,
    // not create another download after an uncertain reply.
    // Do not guess equivalence from filenames alone.
    long size=request.getLong("size");
    String digest=request.getString("sha256").toLowerCase(Locale.ROOT);
    if(size<0||size>FILE_MAX||!digest.matches("^[a-f0-9]{64}$"))
      throw new IllegalArgumentException("Invalid transfer size/checksum");
    if(!requested.isEmpty()){
      Job existing=jobs.get(requested);
      if(existing!=null){
        if(!existing.name.equals(name)||existing.size!=size||!existing.expected.equals(digest))
          throw new IllegalArgumentException("Client transfer identity is already bound to another file");
        return status(existing.id).put("resumed",true).put("stored_location","Downloads/Asterion Control");
      }
    }else{
      // Legacy clients retain content-based resume. A v2 request never
      // aliases an unrelated transfer with the same filename or checksum.
      for(Job existing:jobs.values()){
        if(existing.name.equals(name)&&existing.size==size&&existing.expected.equals(digest)
           &&!"cancelled".equals(existing.phase)){
          if(!existing.appendActive&&!existing.cancelRequested){existing.created=System.currentTimeMillis();persist(existing);}
          return status(existing.id).put("resumed",true).put("stored_location","Downloads/Asterion Control");
        }
      }
    }
    // Completed/failed receipts are retained for reconciliation, but never
    // consume an active receive/publish slot.
    long active=jobs.values().stream().filter(j->TransferCapacityPolicy.isActive(j.phase)).count();
    if(active>=4)throw new IllegalStateException("Too many active transfers");
    byte[] bytes=new byte[18];random.nextBytes(bytes);
    String id=requested.isEmpty()?Base64.getUrlEncoder().withoutPadding().encodeToString(bytes):requested;
    File dir=stagingDir;
    if(!dir.isDirectory()&&!dir.mkdirs())throw new IllegalStateException("Cannot create transfer cache");
    Job job=new Job();
    job.id=id;job.name=name;job.size=size;job.expected=digest;
    job.created=System.currentTimeMillis();
    job.path=new File(dir,id+".part");
    if(!job.path.createNewFile())throw new IllegalStateException("Transfer path already exists");
    try{persist(job);}catch(Exception failure){
      if(job.path.exists())job.path.delete();journalHealthy=false;throw failure;
    } // No accepted transfer ID before its identity is durable.
    jobs.put(id,job);
    return new JSONObject().put("id",id).put("chunk_max",CHUNK_MAX)
      .put("received",0).put("size",size).put("sha256",digest)
      .put("phase","receiving").put("name",name)
      .put("resumed",false).put("stored_location","Downloads/Asterion Control");
  }

  private static void truncateUncommitted(RandomAccessFile staged,long offset)throws Exception{
    if(staged.length()<offset)throw new IllegalStateException("Committed transfer prefix is missing");
    staged.setLength(offset);staged.getFD().sync();
    if(staged.length()!=offset)throw new IllegalStateException("Transfer staging rollback was not verified");
  }
  private void flagUncertainAppend(Job job,String reason){
    journalHealthy=false;
    job.phase="outcome_unknown";job.failureCode=reason;
    // Do not write an uncertain in-memory phase over the last durable
    // receipt. Restart can compare that receipt to actual staging bytes.
  }

  JSONObject append(String id,long offset,InputStream in,int length)throws Exception {
    final Job job;
    // Reserve only this job's append slot. Neither stream reads, file writes
    // nor data fsync are performed while holding the inventory monitor.
    synchronized(this){
      if(!journalHealthy)throw new IllegalStateException("Transfer journal requires local review");
      job=get(id);
      if(!"receiving".equals(job.phase)||job.cancelRequested||job.appendActive)
        throw new IllegalStateException("Transfer is not accepting an additional chunk");
      if(offset!=job.written)throw new IllegalArgumentException("Unexpected chunk offset");
      if(length<1||length>CHUNK_MAX||length>job.size-job.written)
        throw new IllegalArgumentException("Invalid chunk size");
      job.appendActive=true;
    }
    boolean checkpointAttempted=false;
    try{
      byte[] buf=new byte[65536];int remaining=length;
      if(!job.path.isFile()||job.path.length()!=offset)
        throw new IllegalStateException("Transfer staging length changed");
      try(RandomAccessFile out=new RandomAccessFile(job.path,"rw")){
        if(out.length()!=offset)throw new IllegalStateException("Transfer staging length changed");
        out.seek(offset);
        try{
          while(remaining>0){
            checkCancellation(job);
            int n=in.read(buf,0,Math.min(buf.length,remaining));
            if(n<=0)throw new IllegalArgumentException("Truncated file chunk");
            checkCancellation(job);out.write(buf,0,n);remaining-=n;
          }
          if(out.length()!=offset+length)throw new IllegalStateException("Transfer chunk extent changed");
          out.getFD().sync();
          synchronized(this){
            checkCancellation(job);
            if(!journalHealthy||!"receiving".equals(job.phase)||job.written!=offset)
              throw new IllegalStateException("Transfer checkpoint authority changed");
            long previousCreated=job.created;
            job.written=offset+length;job.created=System.currentTimeMillis();
            checkpointAttempted=true;
            try{persist(job);}catch(Exception receiptFailure){
              // A receipt write may already have reached disk. Never truncate
              // a suffix that a durable receipt might have committed.
              job.written=offset;job.created=previousCreated;
              flagUncertainAppend(job,"chunk_checkpoint_outcome_unknown");throw receiptFailure;
            }
            return new JSONObject().put("id",id).put("received",job.written).put("total",job.size);
          }
        }catch(Exception packetFailure){
          if(!checkpointAttempted){
            try{truncateUncommitted(out,offset);}
            catch(Exception rollbackFailure){
              synchronized(this){flagUncertainAppend(job,"staging_rollback_unverified");}
              throw rollbackFailure;
            }
          }
          throw packetFailure;
        }
      }
    }finally{
      synchronized(this){
        job.appendActive=false;
        if(job.cancelRequested&&"receiving".equals(job.phase))finishCancellation(job);
      }
    }
  }

  synchronized JSONObject status(String id)throws Exception {
    Job job=get(id);
    JSONObject response=new JSONObject().put("id",job.id)
      .put("received",job.written).put("size",job.size)
      .put("sha256",job.expected).put("name",job.name)
      .put("phase",job.phase).put("last_progress_ms",job.created)
      .put("chunk_max",CHUNK_MAX);
    if("completed".equals(job.phase)&&job.finalReceipt!=null){
      response.put("result",job.finalReceipt);
      response.put("verified",true);
    }
    if("failed".equals(job.phase)||"outcome_unknown".equals(job.phase))
      response.put("error_code",job.failureCode);
    if(job.appendActive)response.put("append_active",true);
    if(job.cancelRequested&&("receiving".equals(job.phase)||"verifying".equals(job.phase)||"publishing".equals(job.phase)||
       "outcome_unknown".equals(job.phase)))
      response.put("cancellation_requested",true);
    return response;
  }

  /**
   * Idempotent, quick-ACK publication. No 500MB hashing/copying while an HTTP
   * handler waits (the previous 30s caller timeout lost genuine finalization
   * outcomes). Repeated finish returns the same job state and never creates a
   * second Android Downloads item. Source remains staged on failure.
   */
  synchronized JSONObject finish(String id)throws Exception {
    Job job=get(id);
    if("cancelled".equals(job.phase)||job.appendActive||job.cancelRequested)return status(id);
    if(job.written!=job.size)
      throw new IllegalArgumentException("File transfer incomplete");
    if("completed".equals(job.phase)&&job.finalReceipt!=null)
      return status(id);
    if(job.commitStarted||"verifying".equals(job.phase)||
       "publishing".equals(job.phase))
      return status(id);
    if("failed".equals(job.phase)||"outcome_unknown".equals(job.phase))
      return status(id); // No blind replay of uncertain MediaStore publication.
    if(!"receiving".equals(job.phase))
      throw new IllegalStateException("Transfer has an invalid phase");
    if(!journalHealthy)throw new IllegalStateException("Transfer journal requires local review");
    job.phase="verifying";
    job.created=System.currentTimeMillis();
    try{persist(job);}catch(Exception e){job.phase="receiving";journalHealthy=false;throw e;}
    job.commitStarted=true;
    publisher.execute(()->commitInBackground(job));
    return status(id);
  }

  private void commitInBackground(Job job){
    String failure="unknown_publication_failure";
    Uri uri=null;
    boolean published=false,insertionAttempted=false,releaseAttempted=false;
    try{
      checkCancellation(job);
      // Re-hash stable private staging; MessageDigest.digest() consumes state
      // and cannot safely be reused after an ambiguous final HTTP response.
      MessageDigest digest=MessageDigest.getInstance("SHA-256");
      long bytes=0;
      try(InputStream source=new FileInputStream(job.path)){
        byte[] block=new byte[256*1024];int n;
        while((n=source.read(block))!=-1){
          checkCancellation(job);
          digest.update(block,0,n);
          bytes+=n;
        }
      }
      String actual=hex(digest.digest());
      if(bytes!=job.size||!MessageDigest.isEqual(
          actual.getBytes(java.nio.charset.StandardCharsets.US_ASCII),
          job.expected.getBytes(java.nio.charset.StandardCharsets.US_ASCII))){
        failure="staged_sha256_or_size_mismatch";
        return;
      }
      synchronized(this){
        checkCancellation(job);
        job.phase="publishing";
        job.created=System.currentTimeMillis();
        persist(job); // Record intent BEFORE any MediaStore insertion.
      }
      ContentValues values=new ContentValues();
      values.put(MediaStore.MediaColumns.DISPLAY_NAME,job.name);
      values.put(MediaStore.MediaColumns.MIME_TYPE,
        job.name.toLowerCase(Locale.ROOT).endsWith(".apk")?
          "application/vnd.android.package-archive":
        job.name.toLowerCase(Locale.ROOT).endsWith(".txt")?
          "text/plain":"application/octet-stream");
      values.put(MediaStore.MediaColumns.RELATIVE_PATH,
        Environment.DIRECTORY_DOWNLOADS+"/Asterion Control/");
      values.put(MediaStore.MediaColumns.IS_PENDING,1);
      checkCancellation(job);
      insertionAttempted=true;
      uri=media.insert(values);
      if(uri==null){
        failure="downloads_insert_denied";
        return;
      }
      if(!mediaUri(uri))throw new IllegalStateException("MediaStore returned an unbound publication URI");
      synchronized(this){job.publicationUri=uri.toString();persist(job);}
      checkCancellation(job);
      long count=0;
      try(InputStream source=new FileInputStream(job.path);
          OutputStream dest=media.write(uri)){
        if(dest==null){
          failure="downloads_write_denied";
          return;
        }
        byte[] block=new byte[256*1024];int n;
        while((n=source.read(block))!=-1){
          checkCancellation(job);
          dest.write(block,0,n);count+=n;
          if(count>job.size){
            failure="publication_size_mismatch";
            return;
          }
        }
      }
      if(count!=job.size){
        failure="publication_size_mismatch";
        return;
      }
      Uri scoped=MediaStore.setIncludePending(uri);
      PublicationIdentity pending;
      try{
        pending=verifiedBytes(job,scoped,true);
      }catch(InterruptedException cancelled){throw cancelled;}
      catch(Exception integrity){
        failure="pending_destination_not_verified";
        return;
      }
      beginVerifiedRelease(job);
      releaseAttempted=true;
      try{releasePendingRow(scoped,pending);}catch(Exception unconfirmed){
        // A provider exception may be a lost reply after release. Resolve
        // it from the actual row, never by repeating the update.
      }
      JSONObject visible=verifiedPublication(job,uri);
      published=true;
      recordVerifiedPublication(job,visible);
      // Only after final Android MediaStore ACK is private staging deleted.
      job.path.delete();
    }catch(Exception problem){
      // A source file may be private. Never log exception messages, paths,
      // content, credentials or partial APK bytes.
      failure="publication_"+problem.getClass().getSimpleName();
    }finally{
      // After an attempted release, deletion could destroy a successfully
      // published file. Reconcile read-only; never delete or republish it.
      boolean uncertain=(insertionAttempted&&uri==null)||
        (job.releaseStarted&&(!published||job.finalReceipt==null));
      if(!job.releaseStarted&&uri!=null){
        try{if(!deleteStillPending(uri))uncertain=true;}
        catch(Exception ignored){uncertain=true;}
      }
      synchronized(this){
        if(!published||job.finalReceipt==null){
          if(job.cancelRequested&&!uncertain&&!releaseAttempted){
            finishCancellation(job);
          }else{
            job.phase=uncertain?"outcome_unknown":"failed";
            job.failureCode=uncertain?
              (job.cancelRequested?"cancellation_pending_row_unverified":"publication_outcome_unknown"):failure;
            job.created=System.currentTimeMillis();
            persistOrClose(job);
          }
        }
        job.commitStarted=false;
      }
    }
  }

  synchronized JSONObject cancel(String id)throws Exception {
    Job job=jobs.get(id);
    if(job==null)return new JSONObject().put("cancelled",false);
    if(job.releaseStarted||"completed".equals(job.phase)||"outcome_unknown".equals(job.phase))
      return new JSONObject().put("cancelled",false)
        .put("id",id).put("reason",job.releaseStarted||"completed".equals(job.phase)?
          "publication_release_may_have_started":"transfer_outcome_requires_reconciliation");
    if("cancelled".equals(job.phase))return new JSONObject().put("cancelled",true).put("id",id);
    if(job.appendActive||job.commitStarted||"verifying".equals(job.phase)||"publishing".equals(job.phase)){
      if(!job.cancelRequested){
        try{persist(job,true);}catch(Exception failure){journalHealthy=false;throw failure;}
        job.cancelRequested=true;
      }
      return new JSONObject().put("id",id).put("cancelled",false).put("cancellation_requested",true);
    }
    // Persist cancellation before deleting staging. A lost cancel reply or
    // restart must not turn a client-selected identity into a new receive.
    String previousPhase=job.phase;
    long previousCreated=job.created;
    job.phase="cancelled";job.created=System.currentTimeMillis();
    try{persist(job);}catch(Exception failure){
      job.phase=previousPhase;job.created=previousCreated;journalHealthy=false;throw failure;
    }
    boolean removed=job.path==null||!job.path.exists()||job.path.delete();
    return new JSONObject().put("cancelled",true).put("id",id).put("staging_removed",removed);
  }
}
