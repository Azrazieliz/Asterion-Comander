package com.asterion.control;

import android.app.Activity;
import android.graphics.Color;
import android.os.Build;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.webkit.WebChromeClient;
import android.widget.FrameLayout;

/** Native WebView fullscreen custom surfaces, scoped to a single live tab.
 * Normal Browser chrome remains mounted beneath the media overlay. */
final class BrowserFullscreenMedia {
    private final Activity activity;
    private Session session;

    private static final class Session {
        final Object owner;
        final View chrome,custom,decor;
        final FrameLayout overlay;
        final WebChromeClient.CustomViewCallback callback;
        final int accessibility,legacyFlags;
        WindowInsetsController controller;
        int barsBehavior;
        boolean statusVisible=true,navigationVisible=true,legacy;
        Session(Object owner,View chrome,View custom,View decor,FrameLayout overlay,WebChromeClient.CustomViewCallback callback){
            this.owner=owner;this.chrome=chrome;this.custom=custom;this.decor=decor;this.overlay=overlay;this.callback=callback;
            accessibility=chrome.getImportantForAccessibility();legacyFlags=decor.getSystemUiVisibility();
        }
    }

    BrowserFullscreenMedia(Activity activity){this.activity=activity;}

    void show(Object owner,View chrome,View custom,WebChromeClient.CustomViewCallback callback,boolean admitted){
        if(session!=null){
            // A repeated callback for the exact attached surface is benign.
            if(session.owner==owner&&session.custom==custom&&session.callback==callback)return;
            notifyHidden(callback);return;
        }
        if(!admitted||owner==null||chrome==null||custom==null||callback==null||custom.getParent()!=null||
            activity.isFinishing()||activity.isDestroyed()){
            notifyHidden(callback);return;
        }
        View content=activity.findViewById(android.R.id.content);
        if(!(content instanceof ViewGroup host)){notifyHidden(callback);return;}
        FrameLayout overlay=new FrameLayout(activity);
        overlay.setBackgroundColor(Color.BLACK);
        overlay.setClickable(true);overlay.setFocusableInTouchMode(true);
        View decor=activity.getWindow().getDecorView();
        Session next=new Session(owner,chrome,custom,decor,overlay,callback);
        // Publish ownership first so every failure follows the same teardown
        // (including restoring chrome and invoking the callback exactly once).
        session=next;
        try{
            overlay.addView(custom,new FrameLayout.LayoutParams(-1,-1));
            // An always-available native exit works even on Android gesture
            // navigation or when a page omits its own fullscreen controls.
            android.widget.Button exit=new android.widget.Button(activity);
            exit.setText("Exit");exit.setAllCaps(false);exit.setTextColor(Color.WHITE);
            exit.setContentDescription("Exit full screen");exit.setBackgroundColor(0xAA000000);
            exit.setOnClickListener(v->end(owner));
            overlay.addView(exit,new FrameLayout.LayoutParams(-2,-2,android.view.Gravity.TOP|android.view.Gravity.END));
            host.addView(overlay,new ViewGroup.LayoutParams(-1,-1));
            chrome.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
            hideSystemBars(next);
            overlay.requestFocus();
        }catch(RuntimeException unavailable){end();}
    }

    private void hideSystemBars(Session state){
        if(Build.VERSION.SDK_INT>=30){
            WindowInsetsController controller=activity.getWindow().getInsetsController();
            if(controller!=null){
                WindowInsets insets=state.decor.getRootWindowInsets();
                if(insets!=null){
                    state.statusVisible=insets.isVisible(WindowInsets.Type.statusBars());
                    state.navigationVisible=insets.isVisible(WindowInsets.Type.navigationBars());
                }
                state.barsBehavior=controller.getSystemBarsBehavior();
                state.controller=controller;
                controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsets.Type.statusBars()|WindowInsets.Type.navigationBars());
                return;
            }
        }
        state.legacy=true;
        state.decor.setSystemUiVisibility(state.legacyFlags|View.SYSTEM_UI_FLAG_FULLSCREEN|
            View.SYSTEM_UI_FLAG_HIDE_NAVIGATION|View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
    }
    private void restoreSystemBars(Session state){
        if(Build.VERSION.SDK_INT>=30&&state.controller!=null){
            state.controller.setSystemBarsBehavior(state.barsBehavior);
            if(state.statusVisible)state.controller.show(WindowInsets.Type.statusBars());
            else state.controller.hide(WindowInsets.Type.statusBars());
            if(state.navigationVisible)state.controller.show(WindowInsets.Type.navigationBars());
            else state.controller.hide(WindowInsets.Type.navigationBars());
        }else if(state.legacy)state.decor.setSystemUiVisibility(state.legacyFlags);
    }

    boolean end(Object owner){
        if(session==null||session.owner!=owner)return false;
        return end();
    }
    boolean end(){
        Session previous=session;
        if(previous==null)return false;
        // Clear ownership before the platform callback; WebView can call
        // onHideCustomView synchronously while that callback is being handled.
        session=null;
        try{
            if(previous.overlay.getParent() instanceof ViewGroup host)host.removeView(previous.overlay);
            if(previous.custom.getParent()==previous.overlay)previous.overlay.removeView(previous.custom);
        }catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Fullscreen overlay removal unavailable");}
        try{
            previous.chrome.setImportantForAccessibility(previous.accessibility);
            restoreSystemBars(previous);
            previous.chrome.requestApplyInsets();previous.chrome.requestFocus();
        }catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Fullscreen chrome restoration unavailable");}
        notifyHidden(previous.callback);
        return true;
    }
    private static void notifyHidden(WebChromeClient.CustomViewCallback callback){
        if(callback!=null)try{callback.onCustomViewHidden();}
        catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Fullscreen callback unavailable");}
    }
}
