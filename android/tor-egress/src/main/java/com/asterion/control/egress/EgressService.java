package com.asterion.control.egress;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.Service;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.torproject.jni.TorService;

/** Separate signed UID only for the daemon's necessary relay sockets. This is
 * not a second user-facing app, account or manual connection profile. Access
 * is restricted to the same signing identity; no exposed Tor control port. */
public final class EgressService extends Service {
    public static final int STATUS=1,ROTATE=2,STOP=3;
    private static final String CHANNEL="asterion_egress";
    private final ExecutorService io=Executors.newSingleThreadExecutor();
    private volatile TorService tor;
    private boolean bound,closed;
    private final ServiceConnection connection=new ServiceConnection(){
        @Override public void onServiceConnected(ComponentName name,IBinder binder){if(binder instanceof TorService.LocalBinder b)tor=b.getService();}
        @Override public void onServiceDisconnected(ComponentName name){tor=null;}
        @Override public void onBindingDied(ComponentName name){tor=null;}
    };
    private final Messenger inbound=new Messenger(new Handler(Looper.getMainLooper(),this::receive));
    @Override public void onCreate(){super.onCreate();NotificationManager nm=getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(CHANNEL,"Asterion network transport",NotificationManager.IMPORTANCE_LOW));
        startForeground(7811,new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock)
            .setContentTitle("Asterion protection transport").setContentText("Account-free Tor relay connection").setOngoing(true).build());
        bound=bindService(new Intent(this,TorService.class),connection,Context.BIND_AUTO_CREATE);
    }
    private boolean authorized(Message msg){
        if(msg.sendingUid<0)return false;
        return getPackageManager().checkSignatures(android.os.Process.myUid(),msg.sendingUid)==PackageManager.SIGNATURE_MATCH;
    }
    private boolean receive(Message msg){
        if(closed||!authorized(msg))return true;
        if(msg.what==STOP){stopSelf();return true;}
        if(msg.replyTo==null)return true;
        final Messenger reply=msg.replyTo;final int what=msg.what;
        io.execute(()->{
            Bundle result=new Bundle();TorService service=tor;int port=service==null?-1:service.getSocksPort();
            result.putInt("socks_port",port);result.putInt("http_port",service==null?-1:service.getHttpTunnelPort());result.putBoolean("daemon_bound",service!=null);
            if(what==ROTATE&&service!=null&&service.getTorControlConnection()!=null){
                try{service.getTorControlConnection().signal("NEWNYM");result.putBoolean("rotation_requested",true);}
                catch(Exception unavailable){result.putBoolean("rotation_requested",false);}
            }
            // Port availability is not a proof of a functioning Tor exit.
            Message response=Message.obtain(null,what);response.setData(result);try{reply.send(response);}catch(Exception gone){}
        });return true;
    }
    @Override public IBinder onBind(Intent intent){return inbound.getBinder();}
    @Override public int onStartCommand(Intent intent,int flags,int startId){return START_NOT_STICKY;}
    @Override public void onDestroy(){closed=true;tor=null;if(bound){try{unbindService(connection);}catch(Exception ignored){}}io.shutdownNow();stopForeground(STOP_FOREGROUND_REMOVE);super.onDestroy();}
}
