"""Run the shipping fullscreen owner lifecycle against minimal Android-view doubles."""
from pathlib import Path
import tempfile,shutil,subprocess,unittest

SRC=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

DOUBLES={
"android/R.java":'''package android;
public final class R{public static final class id{public static int content=1;}}''',
"android/os/Build.java":'''package android.os;
public final class Build{public static class VERSION{public static int SDK_INT=30;}}''',
"android/graphics/Color.java":'''package android.graphics;public class Color{public static final int BLACK=0,WHITE=-1;}''',
"android/util/Log.java":'''package android.util;public class Log{public static void w(String a,String b){}}''',
"android/view/View.java":'''package android.view;
public class View {
 public static final int IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS=4, SYSTEM_UI_FLAG_FULLSCREEN=4,
 SYSTEM_UI_FLAG_HIDE_NAVIGATION=2,SYSTEM_UI_FLAG_IMMERSIVE_STICKY=4096;
 public int accessibility=1,flags=64;public ViewGroup parent;
 public WindowInsets insets=new WindowInsets();
 public ViewGroup getParent(){return parent;}
 public int getImportantForAccessibility(){return accessibility;}
 public void setImportantForAccessibility(int v){accessibility=v;}
 public void setSystemUiVisibility(int v){flags=v;}
 public int getSystemUiVisibility(){return flags;}
 public WindowInsets getRootWindowInsets(){return insets;}
 public void requestFocus(){}public void requestApplyInsets(){}
 public void setClickable(boolean v){} public void setFocusableInTouchMode(boolean v){}
}''',
"android/view/ViewGroup.java":'''package android.view;
public class ViewGroup extends View{
 public static class LayoutParams{public LayoutParams(int w,int h){}}
 public int count;public boolean fail;
 public void addView(View v,LayoutParams p){if(fail||v.parent!=null)throw new IllegalStateException();v.parent=this;count++;}
 public void removeView(View v){if(v.parent==this){v.parent=null;count--;}}
}''',
"android/view/WindowInsets.java":'''package android.view;public class WindowInsets{
 public static class Type{public static int statusBars(){return 1;}public static int navigationBars(){return 2;}}
 public int visible=1;public boolean isVisible(int type){return (visible&type)!=0;}}''',
"android/view/WindowInsetsController.java":'''package android.view;public class WindowInsetsController{
 public static final int BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE=2;
 public int behavior=0,visible=1;
 public int getSystemBarsBehavior(){return behavior;}
 public void setSystemBarsBehavior(int b){behavior=b;}
 public void hide(int type){visible&=~type;}
 public void show(int type){visible|=type;}}''',
"android/view/Window.java":'''package android.view;
public class Window{public View decor=new View();public WindowInsetsController controller=new WindowInsetsController();
 public View getDecorView(){return decor;}public WindowInsetsController getInsetsController(){return controller;}}''',
"android/widget/FrameLayout.java":'''package android.widget;import android.view.*;import android.app.Activity;
public class FrameLayout extends ViewGroup{public FrameLayout(Activity a){}public void setBackgroundColor(int v){}
 public static class LayoutParams extends ViewGroup.LayoutParams{public LayoutParams(int w,int h){super(w,h);}
 public LayoutParams(int w,int h,int g){super(w,h);}}}''',
 "android/view/Gravity.java":'''package android.view;public class Gravity{public static final int TOP=1,END=2;}''',
"android/widget/Button.java":'''package android.widget;import android.app.Activity;import android.view.View;
public class Button extends View {
 public static Button last;Listener click;public Button(Activity a){last=this;}
 public interface Listener{void click(View v);}public void setOnClickListener(Listener l){click=l;}
 public void press(){click.click(this);}
 public void setText(String s){}public void setAllCaps(boolean v){}public void setTextColor(int c){}
 public void setContentDescription(String s){}public void setBackgroundColor(int c){}
}''',
"android/app/Activity.java":'''package android.app;import android.view.*;
public class Activity{public ViewGroup content=new ViewGroup();public Window window=new Window();
 public boolean isDestroyed(){return false;}public boolean isFinishing(){return false;}
 public View findViewById(int id){return content;}public Window getWindow(){return window;}}''',
"android/webkit/WebChromeClient.java":'''package android.webkit;public class WebChromeClient{
 public interface CustomViewCallback{void onCustomViewHidden();}}''',
}
# The fake parent accessor uses View (the platform returns ViewParent);
# this enables the production instanceof check without type narrowing.
DOUBLES["android/view/View.java"]=DOUBLES["android/view/View.java"].replace("public ViewGroup getParent()", "public View getParent()")

CASE='''package com.asterion.control;
import android.app.Activity;import android.view.View;import android.os.Build;
import android.webkit.WebChromeClient.CustomViewCallback;
class FullscreenProof {
 static void check(boolean b){if(!b)throw new AssertionError();}
 static class Counter implements CustomViewCallback{int calls;Runnable reentrant;public void onCustomViewHidden(){calls++;if(reentrant!=null)reentrant.run();}}
 public static void main(String[] args){
  Activity activity=new Activity();BrowserFullscreenMedia media=new BrowserFullscreenMedia(activity);
  View chrome=new View(),video=new View(),otherVideo=new View();Object a=new Object(),b=new Object();
  Counter first=new Counter(),hidden=new Counter(),competing=new Counter();
  media.show(b,chrome,otherVideo,hidden,false);check(hidden.calls==1&&activity.content.count==0);
  media.show(a,chrome,video,first,true);
  check(activity.content.count==1&&video.parent!=null&&chrome.accessibility==4&&activity.window.controller.visible==0);
  media.show(a,chrome,video,first,true);check(first.calls==0&&activity.content.count==1);
  media.show(b,chrome,otherVideo,competing,true);check(competing.calls==1&&!media.end(b)&&first.calls==0);
  first.reentrant=()->check(!media.end(a));
  check(media.end(a)&&first.calls==1&&video.parent==null&&activity.content.count==0&&chrome.accessibility==1);
  check(activity.window.controller.visible==1&&activity.window.controller.behavior==0&&!media.end());
  Build.VERSION.SDK_INT=29;Counter legacy=new Counter();
  media.show(b,chrome,otherVideo,legacy,true);check(activity.window.decor.flags!=64);
  android.widget.Button.last.press();check(legacy.calls==1&&activity.window.decor.flags==64&&!media.end());
  activity.content.fail=true;Counter fail=new Counter();
  media.show(a,chrome,video,fail,true);check(fail.calls==1&&video.parent==null&&!media.end());
 }
}
'''

class FullscreenMediaTest(unittest.TestCase):
    def test_native_overlay_ownership_restoration_and_callback(self):
        java,javac=shutil.which("java"),shutil.which("javac")
        if not java or not javac:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as work:
            root=Path(work);files=[]
            for name,data in DOUBLES.items():
                target=root/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_text(data);files.append(target)
            fixture=root/"FullscreenProof.java";fixture.write_text(CASE)
            subprocess.run([javac,"-d",work,*files,SRC/"BrowserFullscreenMedia.java",fixture],check=True,timeout=30)
            subprocess.run([java,"-cp",work,"com.asterion.control.FullscreenProof"],check=True,timeout=15)

    def test_browser_actual_custom_view_and_retirement_hooks(self):
        s=(SRC/"BrowserActivity.java").read_text()
        self.assertIn("public void onShowCustomView(View media,WebChromeClient.CustomViewCallback callback)",s)
        self.assertIn("current()==tab&&activeBrowser==BrowserActivity.this&&tabs.contains(tab)",s)
        self.assertIn("tab.web.getParent()==viewport&&currentCommittedPageLink()!=null",s)
        self.assertIn("public void onHideCustomView(){fullscreenMedia.end(tab);}",s)
        self.assertIn("if(fullscreenMedia.end())return;",s)
        self.assertIn("fullscreenMedia.end(before);",s)
        self.assertIn("fullscreenMedia.end(removed);",s)
        self.assertIn("fullscreenMedia.end(tab);",s[s.index("private boolean retireFailedRenderer("):])
        self.assertIn("fullscreenMedia.end();",s[s.index("protected void onStop() {"):s.index("protected void onResume()")])
        self.assertIn("fullscreenMedia.end();",s[s.index("protected void onDestroy() {"):])

if __name__=="__main__":unittest.main()
