package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;

/** Synthetic lifecycle only: no image is ever acquired and no Android device is accessed. */
public final class CaptureTrackingLifecycleTest {
    private static final CaptureService service=new CaptureService();
    private static void require(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    private static void send(Intent intent){service.onStartCommand(intent,0,1);}
    private static Intent action(int index){return service.notices.posted.actions[index].actionIntent.intent;}
    private static void grant(){
        send(new Intent(service,CaptureService.class).putExtra("data",new Intent(service,CaptureService.class)).putExtra("result",1));
        require(CaptureService.activeSession()!=0&&CaptureService.active,"Synthetic projection not active");
        require(!session().tracking(),"MediaProjection by itself enabled tracking");
        require(service.notices.posted.actions[1].requireAuth,"Missing lock screen start protection");
    }
    private static ControlScreenContext.Session session(){
        long generation=CaptureService.metrics().generation;
        return CaptureService.observationSession(new CaptureService.Frame(new byte[]{1},0,SystemClock.now,1,1,1,1,generation));
    }
    private static void start(){
        send(action(1));
        require(!session().tracking(),"Started before updated notice was reported visible");
        Handler.tick(250);require(session().tracking(),"Visible consent not recognized");
    }
    public static void main(String[] args){
        grant();Intent oldStart=action(1),oldStop=action(0);
        start();Handler.tick(1000);require(session().tracking(),"Heartbeat lost authorized session");
        send(action(1));require(!session().tracking()&&CaptureService.active,"Stop tracking ended sharing or retained observation");
        send(oldStart);Handler.tick(1000);
        require(!session().tracking()&&Handler.scheduled.isEmpty(),"Stale start or heartbeat reopened tracking");
        start();send(service.notices.posted.deleteIntent.intent);Handler.tick(1000);
        require(!session().tracking(),"Dismissing the notification failed to cancel tracking");

        for(int mode=0;mode<7;mode++){
            start();
            switch(mode){
                case 0:service.notices.visible=false;break;
                case 1:service.notices.enabled=false;break;
                case 2:service.notices.channel.importance=0;break;
                case 3:service.keyguard.locked=true;break;
                case 4:service.notices.posted.extras.putLong("capture_change_action",0);break;
                case 5:service.notices.posted.actions=null;break;
                case 6:service.notices.posted.deleteIntent=null;break;
            }
            Handler.tick(1000);require(!session().tracking()&&CaptureService.active,"Missing notification proof, mode "+mode);
            service.notices.visible=true;service.notices.enabled=true;
            service.notices.channel.importance=2;service.keyguard.locked=false;
        }
        start();Handler.tick(1500);require(!session().tracking(),"Delayed heartbeat revived expired consent");
        service.notices.reject=true;send(action(1));service.notices.reject=false;
        require(!session().tracking()&&CaptureService.active,"Posting failure changed sharing");
        grant();send(oldStop);send(oldStart);
        require(CaptureService.active&&!session().tracking()&&Handler.scheduled.isEmpty(),"Old session actions affected successor");

        start();ControlScreenContext.Session before=session();
        service.grants.current.events.onCapturedContentResize(1024,512);Handler.tick(1000);
        require(!before.tracking()&&before!=session()&&!session().tracking(),"Resize leaked tracking");
        start();ControlScreenContext.Session visible=session();
        service.grants.current.events.onCapturedContentVisibilityChanged(false);Handler.tick(1000);
        require(!visible.tracking()&&CaptureService.active&&session()==null&&service.notices.posted.actions.length==1,
            "Hidden projected content still permitted observation");
        service.grants.current.events.onCapturedContentResize(800,600);
        require(session()==null,"Resize re-enabled a hidden surface");
        service.grants.current.events.onCapturedContentVisibilityChanged(true);
        require(session()==null,"Old raster allowed immediately after surface reappeared");
        SystemClock.now++;
        require(session()!=null&&!session().tracking(),"Visibility restoration silently re-enabled tracking");
        start();ControlScreenContext.Session ending=session();
        android.media.projection.MediaProjection previous=service.grants.current;
        previous.events.onStop();Handler.tick(1000);
        require(!CaptureService.active&&!ending.tracking()&&session()==null,"OS projection revoke retained tracking");
        grant();previous.events.onCapturedContentVisibilityChanged(false);previous.events.onStop();
        require(CaptureService.active&&session()!=null,"Old projection revoked successor");
        start();send(action(0));Handler.tick(1000);
        require(!CaptureService.active&&session()==null,"Stop sharing did not revoke observation");
        service.onDestroy();
    }
}
