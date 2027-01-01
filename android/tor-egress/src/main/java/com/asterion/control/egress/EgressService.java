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
import android.os.ParcelFileDescriptor;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import hev.htproxy.TProxyService;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import org.torproject.jni.TorService;

/** Separate signed UID only for the daemon's necessary relay sockets. This is
 * not a second user-facing app, account or manual connection profile. Access
 * is restricted to the same signing identity; no exposed Tor control port. */
public final class EgressService extends Service {
    public static final int STATUS=1,ROTATE=2,STOP=3,START_TUN=4;
    private ParcelFileDescriptor protectedTun;
    private String protectedAttachment="";
    private final Handler main=new Handler(Looper.getMainLooper());
    private static final String CHANNEL="asterion_egress";
    private final ExecutorService io=Executors.newSingleThreadExecutor();
    private volatile TorService tor;
    private boolean bound;private volatile boolean closed;
    private final ServiceConnection connection=new ServiceConnection(){
        @Override public void onServiceConnected(ComponentName name,IBinder binder){if(binder instanceof TorService.LocalBinder b)tor=b.getService();}
        @Override public void onServiceDisconnected(ComponentName name){tor=null;}
        @Override public void onBindingDied(ComponentName name){
            tor=null;
            if(bound){try{unbindService(this);}catch(Exception ignored){}bound=false;}
            if(!closed)main.postDelayed(EgressService.this::bindTor,4000);
        }
        @Override public void onNullBinding(ComponentName name){onBindingDied(name);}
    };
    private final Messenger inbound=new Messenger(new Handler(Looper.getMainLooper(),this::receive));
    @Override public void onCreate(){super.onCreate();NotificationManager nm=getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel(CHANNEL,"Asterion network transport",NotificationManager.IMPORTANCE_LOW));
        startForeground(7811,new Notification.Builder(this,CHANNEL).setSmallIcon(android.R.drawable.ic_lock_lock)
            .setContentTitle("Asterion protection transport").setContentText("Account-free Tor relay connection").setOngoing(true).build());
        bindTor();
    }
    private void bindTor(){
        if(closed||bound)return;
        try{bound=bindService(new Intent(this,TorService.class),connection,Context.BIND_AUTO_CREATE);}
        catch(RuntimeException unavailable){bound=false;}
        if(!bound)main.postDelayed(this::bindTor,10000);
    }
    private boolean authorized(Message msg){
        if(msg.sendingUid<0)return false;
        try{
            return msg.sendingUid==getPackageManager().getPackageUid("com.asterion.control",0)&&
                getPackageManager().checkSignatures(android.os.Process.myUid(),msg.sendingUid)==PackageManager.SIGNATURE_MATCH;
        }catch(Exception invalid){return false;}
    }
    private boolean receive(Message msg){
        if(closed||!authorized(msg))return true;
        if(msg.what==STOP){stopSelf();return true;}
        if(msg.replyTo==null)return true;
        final Messenger reply=msg.replyTo;final int what=msg.what;final long probe=msg.getData().getLong("status_probe",-1);
        final ParcelFileDescriptor proposed=what==START_TUN?msg.getData().getParcelable("tun"):null;
        final String attachment=msg.getData().getString("tun_attachment","");
        io.execute(()->{
            Bundle result=new Bundle();TorService service=tor;int port=service==null?-1:service.getSocksPort();
            if(what==START_TUN){
                result.putString("tun_attachment",attachment);
                try{
                    if(closed||proposed==null||port<=0)throw new IllegalStateException("invalid system route handoff");
                    if(protectedTun!=null){
                        if(TProxyService.TProxyIsRunning()){
                            if(!attachment.isEmpty()&&attachment.equals(protectedAttachment)){
                                // Exact retry after an interrupted Binder reply:
                                // preserve the existing live tunnel/streams.
                                proposed.close();result.putBoolean("tunnel_running",true);
                                Message response=Message.obtain(null,what);response.setData(result);try{reply.send(response);}catch(Exception gone){}return;
                            }
                            // A new owner-authorized TUN after process restart
                            // must retire the stale native engine before use.
                            // If shutdown cannot be verified, hold traffic.
                            TProxyService.TProxyStopService();
                            if(TProxyService.TProxyIsRunning())throw new IllegalStateException("previous protected path still running");
                        }
                        protectedTun.close();protectedTun=null;protectedAttachment="";
                    }
                    // The TUN engine and Tor daemon run in the same explicitly
                    // excluded, signature-bound UID. No routed app's sockets
                    // are used to reach the relay. The descriptor grants access
                    // to the already owner-authorized system tunnel only.
                    String config="misc:\n  log-level: warn\n  connect-timeout: 15000\ntunnel:\n  name: tun0\n  ipv4: 198.18.0.1\n  ipv6: 'fd71:6173:7465:7269::1'\n  mtu: 1500\nsocks5:\n  address: 127.0.0.1\n  port: "+port+"\n  udp: 'udp'\nmapdns:\n  address: 198.18.0.2\n  port: 53\n  network: 240.0.0.0\n  netmask: 240.0.0.0\n  cache-size: 10000\n";
                    java.io.File file=new java.io.File(getFilesDir(),"account-free-route.yml");
                    try(FileOutputStream stream=new FileOutputStream(file)){stream.write(config.getBytes(StandardCharsets.UTF_8));stream.getFD().sync();}
                    if(!TProxyService.TProxyStartService(file.getAbsolutePath(),proposed.getFd()))throw new IllegalStateException("native route did not start");
                    protectedTun=proposed;protectedAttachment=attachment;result.putBoolean("tunnel_running",TProxyService.TProxyIsRunning());
                }catch(Exception|LinkageError failure){
                    android.util.Log.w("AsterionEgress","Native path start failed",failure);
                    if(proposed!=null&&proposed!=protectedTun)try{proposed.close();}catch(Exception ignored){}
                    result.putBoolean("tunnel_running",false);
                }
            }
            if(what==STATUS){
                boolean running=false;
                try{running=!closed&&service!=null&&protectedTun!=null&&TProxyService.TProxyIsRunning();}
                catch(Exception|LinkageError unavailable){}
                result.putBoolean("tunnel_running",running);
                result.putLong("status_probe",probe);
                result.putLong("observed_elapsed",android.os.SystemClock.elapsedRealtime());
            }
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
    @Override public void onDestroy(){closed=true;tor=null;main.removeCallbacksAndMessages(null);
        if(protectedTun!=null){try{if(TProxyService.TProxyIsRunning())TProxyService.TProxyStopService();}catch(Exception|LinkageError ignored){}try{protectedTun.close();}catch(Exception ignored){}protectedTun=null;}
        if(bound){try{unbindService(connection);}catch(Exception ignored){}}io.shutdownNow();stopForeground(STOP_FOREGROUND_REMOVE);super.onDestroy();}
}
