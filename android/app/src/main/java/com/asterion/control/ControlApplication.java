package com.asterion.control;

import android.app.Application;

/** Asterion process-wide, owner-private Java crash evidence installer. */
public final class ControlApplication extends Application {
    @Override public void onCreate(){
        super.onCreate();
        ControlCrashRecorder.install(this);
        if(android.os.Build.VERSION.SDK_INT>=28&&getPackageName().equals(Application.getProcessName()))
        {
            NativeVoiceHostProvisioner.configure(this);
            ControlPrivateVpn.registerAndroidAlwaysOn(this);
            ControlNexusRoutePublisher.install(this);
        }
    }
}
