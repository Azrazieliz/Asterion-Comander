"""Run the real Control signed partner code with an offline Android boundary.

Set CONTROL_JSON_JAR to an Android-compatible org.json jar. No APK, phone,
inter-app permission or actual Nexus provider is exercised by these fixtures.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "android/app/src/main/java/com/asterion/control"
TEST = ROOT / "tests/java/com/asterion/control"

# Only OS interfaces and irrelevant Control host dependencies are doubled.
# There is deliberately no resolver API for querying/opening a private URI.
DOUBLES = {
    "android.net.Uri": """
        public record Uri(String value) {
            public static Uri parse(String v) { return new Uri(v); }
            public String getHost(){return java.net.URI.create(value).getHost();}
        }""",
    "android.os.Bundle": """
        public class Bundle {
            private final java.util.Map<String,String> values=new java.util.HashMap<>();
            public void putString(String k,String v){values.put(k,v);}
            public String getString(String k,String d){return values.getOrDefault(k,d);}
            public void putInt(String k,int v){putString(k,String.valueOf(v));}
            public int getInt(String k,int d){return Integer.parseInt(getString(k,String.valueOf(d)));}
        }""",
    "android.os.Build": "public class Build {public static class VERSION {public static int SDK_INT=35;}}",
    "android.os.SystemClock": "public class SystemClock {public static long elapsedRealtime(){return System.nanoTime()/1000000;}}",
    "android.os.Looper": "public class Looper {public static Looper myLooper(){return null;} public static Looper getMainLooper(){return null;}}",
    "android.os.Binder": "public class Binder {public static int getCallingUid(){return 123;}}",
    "android.os.Process": "public class Process {public static int myUid(){return 123;}}",
    "android.content.pm.ProviderInfo": """
        public class ProviderInfo {public String packageName="com.asterion.nexus"; public boolean exported=true;}""",
    "android.content.pm.Signature": """
        public class Signature {public byte[] toByteArray(){return new byte[]{1,2,3};}}""",
    "android.content.pm.SigningInfo": """
        public class SigningInfo {public Signature[] getApkContentsSigners(){return new Signature[]{new Signature()};}}""",
    "android.content.pm.PackageInfo": """
        public class PackageInfo {
            public SigningInfo signingInfo=new SigningInfo(); public Signature[] signatures;
            public String versionName="fixture"; public long lastUpdateTime=99;
            public long getLongVersionCode(){return 7;}
        }""",
    "android.content.pm.PackageManager": """
        public class PackageManager {
            public static final int GET_SIGNING_CERTIFICATES=1,GET_SIGNATURES=2;
            public final PackageInfo installed=new PackageInfo();
            public boolean visible=true;
            public Object getApplicationIcon(String pkg){return null;}
            public Object getDefaultActivityIcon(){return null;}
            public PackageInfo getPackageInfo(String p,int flags){return installed;}
            public ProviderInfo resolveContentProvider(String name,int flags){
                if(!"com.asterion.nexus.asterion.bridge".equals(name))throw new AssertionError(name);
                return visible?new ProviderInfo():null;
            }
        }""",
    "android.content.SharedPreferences": """
        public class SharedPreferences {
            private final java.util.Map<String,Object> data=new java.util.concurrent.ConcurrentHashMap<>();
            public String getString(String k,String d){return (String)data.getOrDefault(k,d);}
            public long getLong(String k,long d){return (long)data.getOrDefault(k,d);}
            public SharedPreferences edit(){return this;}
            public SharedPreferences putString(String k,String v){data.put(k,v);return this;}
            public SharedPreferences putLong(String k,long v){data.put(k,v);return this;}
            public boolean commit(){return true;}
        }""",
    "android.content.ContentResolver": """
        public interface ContentResolver {
            android.os.Bundle call(android.net.Uri uri,String method,String arg,android.os.Bundle extras);
        }""",
    "android.content.Context": """
        public class Context {
            public static final int MODE_PRIVATE=0;
            private final SharedPreferences preferences=new SharedPreferences();
            private final android.content.pm.PackageManager pm=new android.content.pm.PackageManager();
            public ContentResolver resolver;
            public Context getApplicationContext(){return this;}
            public ContentResolver getContentResolver(){return resolver;}
            public String getPackageName(){return "com.asterion.control";}
            public android.content.pm.PackageManager getPackageManager(){return pm;}
            public SharedPreferences getSharedPreferences(String name,int mode){return preferences;}
        }""",
    "android.database.Cursor": "public interface Cursor {}",
    "android.content.ContentValues": "public class ContentValues {}",
    "android.content.ContentProvider": """
        import android.net.Uri;
        public abstract class ContentProvider {
            public Context context;
            public Context getContext(){return context;}
            public abstract boolean onCreate();
            public abstract android.os.Bundle call(String method,String arg,android.os.Bundle extras);
            public abstract android.database.Cursor query(Uri u,String[] p,String s,String[] a,String sort);
            public abstract String getType(Uri u);
            public abstract Uri insert(Uri u,ContentValues v);
            public abstract int delete(Uri u,String s,String[] a);
            public abstract int update(Uri u,ContentValues v,String s,String[] a);
        }""",
    "android.app.Activity": """
        import java.util.concurrent.LinkedBlockingQueue;
        public class Activity extends android.content.Context {
            public final LinkedBlockingQueue<AlertDialog> dialogs=new LinkedBlockingQueue<>();
            public final LinkedBlockingQueue<String> notices=new LinkedBlockingQueue<>();
            public final java.util.List<String> labels=new java.util.ArrayList<>();
            public final java.util.Map<String,android.widget.TextView> buttons=new java.util.HashMap<>();
            public void runOnUiThread(Runnable action){action.run();}
            public boolean isFinishing(){return false;}
            public boolean isDestroyed(){return false;}
        }""",
    "android.app.AlertDialog": """
        public class AlertDialog {
            public interface Select {void select(AlertDialog dialog,int index);}
            public Activity owner;
            public String message="",title="";
            public String[] items=new String[0];
            public Select select,positive;
            public java.util.function.Consumer<AlertDialog> onDismiss;
            public void show(){owner.dialogs.add(this);}
            public void dismiss(){if(onDismiss!=null)onDismiss.accept(this);}
            public boolean isShowing(){return true;}
            public static class Builder {
                final AlertDialog dialog=new AlertDialog();
                public Builder(Activity a){dialog.owner=a;}
                public Builder setTitle(String s){dialog.title=s;return this;}
                public Builder setMessage(String s){dialog.message=s;return this;}
                public Builder setItems(String[] items,Select handler){dialog.items=items;dialog.select=handler;return this;}
                public Builder setPositiveButton(String label,Select handler){dialog.positive=handler;return this;}
                public Builder setNegativeButton(String label,Select handler){return this;}
                public Builder setNeutralButton(String label,Select handler){return this;}
                public Builder setView(android.view.View view){return this;}
                public Builder setOnDismissListener(java.util.function.Consumer<AlertDialog> cb){dialog.onDismiss=cb;return this;}
                public AlertDialog create(){return dialog;}
                public AlertDialog show(){dialog.show();return dialog;}
            }
        }""",
    "android.view.View": """
        public class View {
            public void setPadding(int l,int t,int r,int b){}
            private java.util.function.Consumer<View> click;
            public void setOnClickListener(java.util.function.Consumer<View> action){click=action;}
            public void performClick(){click.accept(this);}
        }""",
    "android.view.Gravity": "public class Gravity {public static final int CENTER=17;}",
    "android.widget.TextView": """
        public class TextView extends android.view.View {
            public void setGravity(int v){}
            public void setMinHeight(int v){}
        }""",
    "android.widget.ImageView": """
        public class ImageView extends android.view.View {
            public ImageView(android.app.Activity owner){}
            public void setImageDrawable(Object icon){}
        }""",
    "android.widget.LinearLayout": """
        public class LinearLayout extends android.view.View {
            public record LayoutParams(int width,int height,int weight) {
                public LayoutParams(int width,int height){this(width,height,0);}
            }
            public void addView(android.view.View view){}
            public void addView(android.view.View view,LayoutParams params){}
        }""",
    "android.widget.ScrollView": """
        public class ScrollView extends LinearLayout {public ScrollView(android.app.Activity owner){}}""",
    "android.widget.Toast": """
        public record Toast(android.app.Activity owner,String text) {
            public static final int LENGTH_SHORT=0;
            public static Toast makeText(android.app.Activity a,String s,int duration){return new Toast(a,s);}
            public void show(){owner.notices.add(text);}
        }""",
    "com.asterion.control.Host": """
        import android.content.Context;
        class AppCatalog {
            static java.util.Map<String,String> launchable(Context c){
                return c instanceof OwnerPanel panel?panel.installed:java.util.Map.of("com.asterion.nexus","Nexus");
            }
            static org.json.JSONObject requestLaunch(Context c,String pkg){throw new AssertionError(pkg);}
        }
        class AgentService extends Context {boolean authenticatedSessionActive(String s){return false;}long remoteAuthorityRevision(){return 0;}}
        class ControlSecurityPolicy {static boolean canTool(Context c,String name){return false;}}
        class MainActivity {static MainActivity foregroundActivity(){return null;}}
        class DesignSystem {
            static final int TEXT=1,MUTED=2,SURFACE2=3,EDGE=4,TEAL=5,WARNING=6;
            static android.widget.TextView text(android.app.Activity a,String label,int size,int color,boolean bold){
                a.labels.add(label);
                android.widget.TextView control=new android.widget.TextView();
                a.buttons.put(label,control);return control;
            }
            static void clickable(android.view.View v,Context c,int a,int b,int r){}
            static int dp(Context c,int v){return v;}
            static android.widget.LinearLayout horizontal(Context c){return new android.widget.LinearLayout();}
            static android.widget.LinearLayout vertical(Context c){return new android.widget.LinearLayout();}
        }
        class OnDeviceLlm {static org.json.JSONObject status(Context c){throw new UnsupportedOperationException();}}""",
}


def owner_panel():
    # Run the actual installed-app choices, confirmation and signed registry.
    # Only unrelated Android rendering, launch, threading and navigation are inert.
    source = (JAVA / "MainActivity.java").read_text(encoding="utf-8")
    panel = source[source.index("private void showAppIntegrationActions("):
                   source.index("private void showPartnerEvidence(")]
    assert "showPhoneAiChat(){startActivity(AssistantActivity.conversationIntent(this));}" in source
    assert "showPhoneAiWork(){startActivity(ControlCognitionActivity.overviewIntent(this));}" in source
    assert "dialog.dismiss();showPhoneAiWork();" in panel
    tools = source[source.index("private View scrollTools()"):source.index("return scroll(toolsBody);")]
    assert 'sectionTitle(toolsBody,"Tools"' in tools
    assert any('"Manage applications"' in line and "this::showAppBridgeApprovals" in line
               for line in tools.splitlines())
    workspace = (JAVA / "ControlCognitionActivity.java").read_text(encoding="utf-8")
    for item in ("+ New work", "Import a text source", "Export result", "Intent.ACTION_OPEN_DOCUMENT",
                 "Intent.ACTION_CREATE_DOCUMENT", "8*1024*1024", "application/json"):
        assert item in workspace
    return """
        import android.app.AlertDialog;
        import android.widget.*;
        import android.net.Uri;
        import org.json.*;
        class OwnerPanel extends PartnerAuthorityTest.Host {
            final java.util.Map<String,String> installed=java.util.Map.of("com.asterion.nexus","Nexus","com.example.other","Other");
            final java.util.Map<String,Runnable> rows=new java.util.HashMap<>();
            final java.util.concurrent.Executor io=Runnable::run;
            boolean destroyed;
            int localOpens;
            OwnerPanel(String pkg,boolean bridge,boolean approved) throws Exception {
                if(!approved)getSharedPreferences("app_bridge_v1",0).edit().putString("approved:"+pkg,"").commit();
                showAppIntegrationActions(pkg,installed.get(pkg),bridge,approved);
            }
            void settingRow(LinearLayout p,String kind,String title,String detail,Runnable click){
                labels.add(title);labels.add(detail);rows.put(title,click);
            }
            TextView t(String label,int size,int color,boolean bold){labels.add(label);return new TextView();}
            LinearLayout h(){return new LinearLayout();}
            LinearLayout v(){return new LinearLayout();}
            int dp(int size){return size;}
            void pad(LinearLayout p,int x,int y){}
            void gap(LinearLayout p,int y){}
            void wide(LinearLayout p,android.view.View item){}
            void margin(LinearLayout p,android.view.View item,int y){}
            void fitWorkspace(AlertDialog dialog,int height){}
            String observedNotice(JSONObject report){return nexusLibraryNotice(BrowserDownloadContract.NEXUS,report);}
            void showPhoneAiWork(){localOpens++;}
            java.util.Set<String> trackedApps(){return java.util.Set.of();}
            boolean markTrackedApp(String pkg,boolean flag){throw new AssertionError(pkg);}
            void toast(String text){throw new AssertionError(text);}
            void showAppBridgeApprovals(){throw new AssertionError();}
            void showPartnerEvidence(String pkg,String label,String action){throw new AssertionError(action);}
            static class Settings {static final String ACTION_APPLICATION_DETAILS_SETTINGS="settings";}
            record Intent(String action,Uri uri){}
            void startActivity(Intent intent){throw new AssertionError(intent);}
    """ + panel + "}"


def chat_panel():
    # Execute Chat's actual cancellation confirmation, admission, and receipt
    # observation against the signed bridge; UI layout and task persistence
    # are not claimed as exercised by this host fixture.
    activity = (JAVA / "AssistantActivity.java").read_text(encoding="utf-8")
    session = (JAVA / "AssistantSession.java").read_text(encoding="utf-8")
    assert 'new TurnAction("Cancel app action",()->reviewPartnerCancellation(c,m))' in activity
    confirm = activity[activity.index("private void reviewPartnerCancellation("):activity.index("private void reviewAction(")]
    admissible = session[session.index("private boolean canOperate("):session.index("void authorize(")]
    cancel = session[session.index("void cancelPartner("):session.index("private static boolean publishObservation(")]
    return """
        import android.app.AlertDialog;
        import android.content.Context;
        import org.json.JSONObject;
        class ChatPanel extends PartnerAuthorityTest.Host {
          ChatPanel() throws Exception {}
          final Session session=new Session();
          boolean idle(){return !session.actionBusy;}
          static AssistantActionRecord status(AssistantActionRecord prior,JSONObject envelope)throws Exception{
            return Session.observation(prior,envelope);
          }
          void click(AssistantConversation owner,AssistantConversation.Message m){reviewPartnerCancellation(owner,m);}
          static final class AssistantConversation {
            java.util.List<Message> messages=new java.util.ArrayList<>();
            static class Message {
              AssistantActionRecord actionRecord; String role="assistant",state="completed",sourceId=""; boolean visual;
            }
          }
        """ + confirm + """
          static final class Session {
            final java.util.concurrent.Executor work=Runnable::run;
            AssistantConversation conversation=new AssistantConversation();
            boolean actionBusy;
            String status;
            boolean busy(){return actionBusy;}
            void changed(){}
            void finishAction(Context app,AssistantConversation c,AssistantConversation.Message m,
                             AssistantActionRecord record,String notice){
              m.actionRecord=record;actionBusy=false;status=notice;
            }
        """ + admissible + cancel + "}}"


def receipt_view():
    # Normal Chat's bounded, retained receipt presentation; not a synthetic
    # reimplementation of the version comparison.
    src = (JAVA / "ControlNativeActions.java").read_text(encoding="utf-8")
    view = src[src.index("private static void registerPartnerReceipt("):src.index("private static void appendObservations(")]
    return """
        import org.json.*;
        final class PartnerReceiptView {
          static AssistantActionRecord recovered(AssistantActionRecord old,AssistantActionRecord newer)throws Exception{
            var map=new java.util.LinkedHashMap<String,AssistantActionRecord>();
            var conflicts=new java.util.HashSet<String>();
            registerPartnerReceipt(map,conflicts,old);
            registerPartnerReceipt(map,conflicts,newer);
            return withLastObservation(map.get(old.requestId),partnerObservation(newer));
          }
          static boolean fresh(AssistantActionRecord prior,JSONObject envelope){return freshReceipt(prior,envelope);}
          static JSONObject read(AssistantActionRecord record, boolean revoked)throws Exception{
            return presentedReceipt(record,true,revoked);
          }
        """ + view + "}"


def durable_panel():
    # Keep the actual durable execution loop, signed bridge and bounded output
    # projector. Only scheduler persistence and Android IPC are fixtures here.
    src = (JAVA / "ControlCognitionRuntime.java").read_text(encoding="utf-8")
    run = src[src.index("private JSONObject executePartnerTask("):src.index("private JSONObject acquireSource(")]
    return """
        import org.json.*;
        class DurablePartnerHost extends PartnerAuthorityTest.Host {
          DurablePartnerHost() throws Exception {}
          final android.content.Context app=this;
          static class ControlCognitiveTasks {
            static class Execution {
              JSONObject saved=new JSONObject();
              JSONObject checkpoint() throws Exception{return new JSONObject(saved.toString());}
              void checkpoint(JSONObject value) throws Exception{saved=new JSONObject(value.toString());}
              String taskId(){return "host-partner-task";}
              void checkCancelled(){}
            }
          }
          JSONObject execute(JSONObject request)throws Exception{return AppBridge.invoke(app,request.getJSONObject("proposal"));}
          JSONObject run(JSONObject proposal,ControlCognitiveTasks.Execution state)throws Exception{
            return executePartnerTask(new JSONObject().put("proposal",proposal),state);
          }
        """ + run + "}"


def test_control_partner_scope(tmp_path):
    jar = os.environ.get("CONTROL_JSON_JAR")
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    sources = []
    for path, body in {**DOUBLES, "com.asterion.control.OwnerPanel": owner_panel(),
                       "com.asterion.control.ChatPanel": chat_panel(),
                       "com.asterion.control.DurablePartnerHost": durable_panel(),
                       "com.asterion.control.PartnerReceiptView": receipt_view()}.items():
        package, _, name = path.rpartition(".")
        stub = tmp_path / (name + ".java")
        stub.write_text(f"package {package};\n{body}\n", encoding="utf-8")
        sources.append(stub)
    sources.extend(JAVA / (name + ".java") for name in (
        "AppBridge", "AppIntentFastPath", "PartnerDispatchPolicy", "PartnerRemoteAuthority", "AssistantCapabilities",
        "AssistantStructured", "BrowserDownloadPanel", "BrowserDownloadProvider", "BrowserDownloadContract",
        "BrowserNavigationPolicy", "TorAddressPolicy", "TorRoutePolicy",
        "AssistantPartnerEvidence", "AssistantActionRecord",
    ))
    sources.append(TEST / "PartnerAuthorityTest.java")
    subprocess.run([compiler, "-source", "17", "-target", "17", "-encoding", "UTF-8", "-d", tmp_path,
                    "-cp", jar, *sources], check=True, timeout=60)
    result = subprocess.run([runtime, "-cp", os.pathsep.join([str(tmp_path), jar]),
                             "com.asterion.control.PartnerAuthorityTest"],
                            check=True, text=True, stdout=subprocess.PIPE, timeout=30)
    assert "Partner authority checks passed" in result.stdout
    print(result.stdout.strip())
