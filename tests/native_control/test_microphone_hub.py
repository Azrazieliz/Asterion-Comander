"""Host the production permission hub, pause and result handlers on inert UI/OS borders."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


@pytest.fixture(scope="module")
def permission_hub(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not java or not javac or not all(Path(x).is_file() for x in (java, javac, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for permission hub host tests")
    source = (Path(__file__).resolve().parents[2] /
              "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text(encoding="utf-8")
    hub = source[source.index("  private static String permissionState("):
                 source.index("  private void openPermissionStep(")]
    result = source[source.index("    if(request==HUB_MICROPHONE_REQUEST||"):
                    source.index("    if(request==MANUAL_TALK_PERMISSION_REQUEST)")]
    pause = source[source.index("  @Override protected void onPause()"):
                   source.index("  @Override protected void onDestroy()")]
    temp = tmp_path_factory.mktemp("permissions-hub")
    file = temp / "MainActivity.java"
    file.write_text(BORDERS + hub + pause + """
    void result(int request,int[] results){
    """ + result + """
    }
    """ + CASES, encoding="utf-8")
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    return [java, "-cp", str(temp) + os.pathsep + jar, "MainActivity"]


@pytest.mark.parametrize("event", [
    "granted_idle", "granted_service", "denied_service", "denied", "muted", "unknown", "mute_error",
    "mute_missing", "revoked", "lost_status", "became_muted", "pause", "dismiss", "reopen",
    "grant_result_revoked", "denial_result_granted", "grant_unknown", "notifications",
    "tap_settings", "denied_tap_allow", "tap_unknown", "tap_revoked", "denied_tap_granted",
    "tap_dismissed", "tap_replaced", "destroyed",
])
def test_permission_hub(permission_hub, event):
    result = subprocess.run([*permission_hub, event], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


BORDERS = r'''
import org.json.JSONObject;
class Base {protected void onPause(){}}
public class MainActivity extends Base {
    static int HUB_MICROPHONE_REQUEST=120,HUB_NOTIFICATION_REQUEST=121,HUB_SETTINGS_REQUEST=124;
    static class Manifest {static class permission {static String RECORD_AUDIO="synthetic";}}
    static class PackageManager {static int PERMISSION_GRANTED=0;}
    static class Settings {static String ACTION_APPLICATION_DETAILS_SETTINGS="fake";}
    static class Uri {static String parse(String s){return s;}}
    static class Intent {Intent(String action,String uri){throw new AssertionError("Unexpected action");}}
    static class CaptureService {static long activeSession(){return 0;}}
    static class DesignSystem {
        static int MUTED=1,TEAL=2,SURFACE=3,TEXT=4,PURPLE=5;
        static void clickable(Object row,Object context,int color,int edge,int radius){}
    }
    static class Gravity {static int CENTER;}
    static class TextView {
        void setGravity(int n){}void setMinWidth(int n){}
    }
    static class LinearLayout {
        String description="";
        java.util.function.Consumer<Object> click;
        static class LayoutParams {LayoutParams(int...args){}}
        void setPadding(int...p){}void setMinimumHeight(int n){}void addView(Object...args){}
        void setContentDescription(String d){description=d;}void setFocusable(boolean b){}
        void setOnClickListener(java.util.function.Consumer<Object> listener){click=listener;}
    }
    LinearLayout h(){return new LinearLayout();}LinearLayout v(){return new LinearLayout();}
    TextView t(String s,int size,int color,boolean bold){return new TextView();}
    int dp(int n){return n;}Object icon(String name,int color,int size){return new Object();}
    void margin(Object...args){}void wide(Object...args){}
    static class android {static class media {static class AudioManager {
        boolean muted,unavailable;
        boolean isMicrophoneMute(){
            if(unavailable)throw new IllegalStateException("private audio detail");return muted;
        }
    }}}
    static class ControlPermissionMatrix {
        static JSONObject status(MainActivity a)throws Exception {
            return new JSONObject().put("observed_at_ms",1).put("voice_service_running",a.service)
                    .put("microphone_granted",a.unknown?JSONObject.NULL:a.granted);
        }
    }
    static class Dialog {
        boolean showing;
        interface OnDismiss {void done(Object d);}
        OnDismiss onDismiss;
        void setOnDismissListener(OnDismiss value){onDismiss=value;}
        boolean isShowing(){return showing;}
        void dismiss(){if(!showing)return;showing=false;if(onDismiss!=null)onDismiss.done(this);}
    }
    static class OwnerWorkspace {
        final Dialog dialog=new Dialog();final Object body=new Object();
        final MainActivity owner;
        OwnerWorkspace(MainActivity a,String title){owner=a;a.page=this;}
        void show(){dialog.showing=true;}
        void heading(String s){} void topAction(String title,Runnable r){} void gap(int x){}
        void add(Object body,Object view){
            if(view instanceof LinearLayout row&&row.description.startsWith("Microphone, ")){
                owner.shown=row.description.split(", ")[1];
                owner.action=row.description.split(", ")[2];owner.tap=()->row.click.accept(row);
            }
        }
        String text(String s,int n,int color,boolean bold){return s;}
    }
    static class Handler {
        Runnable pending;
        void post(Runnable action){action.run();}
        boolean postDelayed(Runnable action,long ms){
            require(ms>0&&pending==null,"Duplicate or spinning permission watcher");pending=action;return true;
        }
        void removeCallbacks(Runnable r){if(pending==r)pending=null;}
        void tick(){Runnable r=pending;pending=null;if(r!=null)r.run();}
    }
    static java.lang.ref.WeakReference<MainActivity> visibleActivity=new java.lang.ref.WeakReference<>(null);
    boolean remoteHostResumed=true,destroyed,unknown,granted=true,service;
    String shown="",toast="",action="";
    Runnable tap;int opened=-1;
    final Handler handler=new Handler();OwnerWorkspace page;
    android.media.AudioManager audio=new android.media.AudioManager();
    <T>T getSystemService(Class<T> type){return type.cast(audio);}
    int checkSelfPermission(String permission){
        if(unknown)throw new IllegalStateException("private permission detail");return granted?0:-1;
    }
    boolean isFinishing(){return false;} boolean isDestroyed(){return destroyed;}
    void updateEmbeddedScreenVisibility(){}void toast(String message){toast=message;}
    String getPackageName(){return "fixture";}
    void startActivityForResult(Intent i,int code){throw new AssertionError("Unexpected settings launch");}
    void openPermissionStep(int index,long session){opened=index;}
    static void require(boolean ok,String message){if(!ok)throw new AssertionError(message);}
'''


CASES = r'''
    void exercise(String mode){
        service=mode.endsWith("service");
        granted=!mode.startsWith("denied")&&!mode.equals("grant_result_revoked");
        unknown=mode.equals("unknown")||mode.equals("grant_unknown")||mode.equals("tap_unknown");
        audio.muted=mode.equals("muted");audio.unavailable=mode.equals("mute_error");
        if(mode.equals("mute_missing"))audio=null;
        if(mode.equals("notifications"))result(HUB_NOTIFICATION_REQUEST,new int[]{0});
        else if(mode.contains("result")||mode.equals("grant_unknown"))
            result(HUB_MICROPHONE_REQUEST,new int[]{mode.equals("denial_result_granted")?-1:0});
        else showPermissionsHub();
        require(page!=null&&page.dialog.isShowing(),"Missing hub");
        require(tap!=null,"Missing microphone row");
        if(mode.contains("tap_")){
            OwnerWorkspace previous=page;Runnable click=tap;
            boolean normal=mode.equals("tap_settings")||mode.equals("denied_tap_allow");
            if(mode.equals("tap_revoked"))granted=false;
            if(mode.equals("denied_tap_granted"))granted=true;
            if(mode.equals("tap_dismissed"))page.dialog.dismiss();
            if(mode.equals("tap_replaced"))showPermissionsHub();
            click.run();
            require(opened==(normal?3:-1),"Unexpected settings or permission request on "+mode);
            if(mode.equals("tap_replaced")||mode.equals("tap_unknown"))
                require(page!=previous&&page.dialog.isShowing(),"Fresh review needed for "+mode);
            else require(!page.dialog.isShowing(),"Obsolete row still visible on "+mode);
            return;
        }
        if(mode.equals("destroyed")){
            destroyed=true;handler.tick();
            require(!page.dialog.isShowing()&&handler.pending==null,"Hub survived destruction");return;
        }
        require(!shown.contains("Voice active")&&!shown.contains("private")
                &&!toast.contains("private"),"Service liveness was mistaken for input or leaked details: "+shown);
        if(mode.equals("notifications")){
            require(toast.equals("Notifications permission granted"),"Unrelated notification result changed");return;
        }
        if(mode.contains("result")||mode.equals("grant_unknown"))
            require(toast.contains(shown),"Stale grant callback contradicted current hub: "+toast+" / "+shown);
        if(mode.equals("dismiss")){page.dialog.dismiss();require(handler.pending==null,"Watcher outlived dismissal");return;}
        if(mode.equals("pause")){onPause();require(!page.dialog.isShowing()&&handler.pending==null,"Stale hub survived pause");return;}
        if(mode.equals("reopen")){
            OwnerWorkspace previous=page;Runnable old=handler.pending;showPermissionsHub();
            if(old!=null)old.run();
            require(!previous.dialog.isShowing()&&page.dialog.isShowing()&&handler.pending!=null,
                    "Old hub replaced or outlived fresh one");return;
        }
        if(mode.equals("revoked")||mode.equals("lost_status")||mode.equals("became_muted")){
            handler.tick();require(page.dialog.isShowing(),"Unchanged microphone closed the hub");
            granted=!mode.equals("revoked");unknown=mode.equals("lost_status");audio.muted=mode.equals("became_muted");
            handler.tick();
            require(!page.dialog.isShowing()&&handler.pending==null&&toast.contains(
                    unknown?"unavailable":granted?"muted":"Denied"),"Stale microphone availability survived "+mode);
            return;
        }
        require(action.equals(unknown?"Refresh":granted?"Settings":"Allow"),"Invalid permission action: "+action);
        String expected=unknown?"Permission status unavailable":!granted?"Denied":
                audio==null||audio.unavailable?"Mute status unavailable":audio.muted?"Microphone muted":"Unmuted";
        require(shown.contains(expected),"Expected "+expected+"; got "+shown);
    }
    public static void main(String[] args){new MainActivity().exercise(args[0]);}
}
'''
