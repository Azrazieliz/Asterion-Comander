// Reusable Android platform lowering of a typed background effect graph.
package __PACKAGE__;
import android.app.*;
import android.content.*;
import android.os.*;
import java.io.File;
import java.net.URI;
import java.util.concurrent.*;
import org.json.*;

public final class ResourceService extends Service {
    private static final String CHANNEL="original_resource_work", TITLE=__TITLE__;
    private final ExecutorService commands=Executors.newSingleThreadExecutor();
    private final Handler main=new Handler(Looper.getMainLooper());
    private final IBinder binder=new Local();
    private __PIPELINE__ worker;
    private int inFlight;
    private boolean foreground;
    private volatile String issue="";
    public final class Local extends Binder {
        public void snapshot(java.util.function.Consumer<JSONObject> consume){
            commands.execute(()->{
                try{
                    JSONObject value=worker().snapshot().join();
                    JSONObject result=new JSONObject().put("snapshot",value==null?JSONObject.NULL:value).put("issue",issue);
                    main.post(()->consume.accept(result));
                }catch(Exception e){main.post(()->consume.accept(error(e)));}
            });
        }
    }
    private JSONObject error(Exception e){try{return new JSONObject().put("issue",String.valueOf(e.getMessage()));}catch(JSONException impossible){return new JSONObject();}}
    private __PIPELINE__ worker()throws Exception{
        if(worker==null){
            File root=new File(getFilesDir(),"original-work");if(!root.isDirectory()&&!root.mkdirs())throw new IllegalStateException("Local work directory unavailable");
            int slots=Math.max(1,Runtime.getRuntime().availableProcessors());
            worker=new __PIPELINE__(new File(root,"event-journal.json").toPath(),slots,30000);
        }
        return worker;
    }
    @Override public void onCreate(){
        super.onCreate();
        NotificationManager m=getSystemService(NotificationManager.class);
        m.createNotificationChannel(new NotificationChannel(CHANNEL,TITLE,NotificationManager.IMPORTANCE_LOW));
    }
    @Override public IBinder onBind(Intent intent){return binder;}
    private Notification notice(){
        Intent open=new Intent(this,MainActivity.class);
        PendingIntent pending=PendingIntent.getActivity(this,0,open,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
        return new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.stat_sys_download)
          .setContentTitle(TITLE).setContentText("Processing requested background work")
          .setContentIntent(pending).setOngoing(true).setOnlyAlertOnce(true).build();
    }
    @Override public int onStartCommand(Intent intent,int flags,int startId){
        if(intent==null){stopSelf(startId);return START_NOT_STICKY;}
        startForeground(1,notice());foreground=true;
        final String action=intent.getStringExtra("action"),key=intent.getStringExtra("key"),address=intent.getStringExtra("address");
        inFlight++;
        commands.execute(()->{
            try{
                __PIPELINE__ p=worker();
                switch(action==null?"":action){
                    case "enqueue":
                        if(key==null||key.isBlank()||key.equals(".")||key.equals("..")||key.indexOf('/')>=0||key.indexOf('\\')>=0||key.indexOf('\0')>=0)throw new IllegalArgumentException("Enter a file name, not a path");
                        URI uri=URI.create(address==null?"":address);
                        if(uri.getHost()==null||!("http".equalsIgnoreCase(uri.getScheme())||"https".equalsIgnoreCase(uri.getScheme())))throw new IllegalArgumentException("Enter an HTTP or HTTPS address");
                        File results=new File(getFilesDir(),"resources");if(!results.isDirectory()&&!results.mkdirs())throw new IllegalStateException("Local result directory unavailable");
                        track(p.enqueue(key,address,new File(results,key).getCanonicalPath()));
                        break;
                    case "retry":track(p.retry(key));break;
                    case "cancel":track(p.cancel(key));break;
                    case "recover":for(CompletableFuture<JSONObject> f:p.recoverQueued())track(f);break;
                    default:throw new IllegalArgumentException("Unknown explicit operation");
                }
                issue="";
            }catch(Exception e){issue=String.valueOf(e.getMessage());}
            finally{main.post(this::finished);}
        });
        return START_NOT_STICKY;
    }
    private void track(CompletableFuture<JSONObject> f){
        main.post(()->inFlight++);
        f.whenComplete((v,e)->{if(e!=null)issue=String.valueOf(e.getMessage());main.post(this::finished);});
    }
    private void finished(){
        inFlight=Math.max(0,inFlight-1);
        if(inFlight==0&&foreground){foreground=false;stopForeground(STOP_FOREGROUND_REMOVE);stopSelf();}
    }
    @Override public void onDestroy(){
        commands.execute(()->{try{if(worker!=null)worker.close();}catch(Exception ignored){}});
        commands.shutdown();super.onDestroy();
    }
}
