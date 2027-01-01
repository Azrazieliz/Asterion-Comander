"""Verify the production cold-launch policy without launching an Android app."""
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
SOURCES = ROOT / "android/app/src/main/java/com/asterion/control"


def test_real_launcher_routing_preserves_non_launcher_and_restored_paths(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("Java is required for launcher routing verification")
    main = (SOURCES / "MainActivity.java").read_text()
    start = main.index("  static boolean opensLandingChat(")
    end = main.index("\n  }", start) + len("\n  }")
    source = tmp_path / "LandingHost.java"
    source.write_text(r"""import java.util.Set;
final class LandingHost {
  record Intent(String action, boolean launcher, Set<String> explicit) {
    static final String ACTION_MAIN="android.intent.action.MAIN";
    static final String CATEGORY_LAUNCHER="android.intent.category.LAUNCHER";
    String getAction(){return action;}
    boolean hasCategory(String category){return launcher&&CATEGORY_LAUNCHER.equals(category);}
    boolean getBooleanExtra(String key,boolean otherwise){return explicit.contains(key)||otherwise;}
  }
""" + main[start:end] + r"""
  public static void main(String[] args) {
    Intent launch = new Intent(Intent.ACTION_MAIN,true,Set.of());
    if(!opensLandingChat(launch,true,true))throw new AssertionError("Cold launcher does not open chat");
    if(opensLandingChat(launch,false,true)||opensLandingChat(launch,true,false))
      throw new AssertionError("restored or child dashboard reopened chat");
    for(Intent route : new Intent[]{null,new Intent(null,false,Set.of()),
        new Intent(Intent.ACTION_MAIN,false,Set.of()),new Intent("notification",true,Set.of()),
        new Intent(Intent.ACTION_MAIN,true,Set.of("assistant_settings")),
        new Intent(Intent.ACTION_MAIN,true,Set.of("open_schedules")),
        new Intent(Intent.ACTION_MAIN,true,Set.of("open_public_ip_settings"))})
      if(opensLandingChat(route,true,true))throw new AssertionError("Replaced a non-landing route: "+route);
  }
}""")
    subprocess.run([javac, "-d", str(tmp_path), str(source)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "LandingHost"], check=True)
    assert 'opensLandingChat(getIntent(),b==null,isTaskRoot())' in main
    assert 'new Intent(this,AssistantActivity.class)' in main


def test_chat_character_binding_does_not_invent_or_retain_a_preview(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("Java is required for character landing verification")
    chat = (SOURCES / "AssistantActivity.java").read_text()
    start = chat.index("    private void reportLandingCharacter(")
    end = chat.index("    private void restoreSavedConversation(", start)
    # Exercise the actual view/lifecycle callbacks. Signed partner polling
    # has its own Binder boundary gate and is not part of this fixture.
    before_startup=chat.index("    // Independent from session.work:",start,end)
    launch=chat.index("    @Override protected void onStart()",before_startup,end)
    before_watch=chat.index("    private final java.util.Set<String> watchingPartners=",launch,end)
    after_watch=chat.index("    @Override protected void onStop()",before_watch,end)
    bindings = (chat[start:before_startup]+chat[launch:before_watch]+chat[after_watch:end]).replace("android.graphics.Bitmap", "Object")
    base = "package com.asterion.control;\nclass Base { protected void onStart(){} protected void onStop(){} }\n"
    source = tmp_path / "ChatHost.java"
    source.write_text(base + r"""final class ChatHost extends Base {
    static class View {static final int VISIBLE=0,GONE=8;}
    static final class Element {
        int visibility; String name,text; Object image; boolean enabled;
        void setVisibility(int value){visibility=value;}
        void setContentDescription(String value){name=value;}
        void setText(String value){text=value;}
        void setEnabled(boolean value){enabled=value;}
        void setImageBitmap(Object value){image=value;}
    }
    static final class ControlCognitionRuntime {
        static final ControlCognitionRuntime singleton=new ControlCognitionRuntime();
        int attached,detached;
        void attach(){attached++;}
        void detach(){detached++;}
    }
    final AssistantChatStartup<ControlCognitionRuntime> chatStartup=new AssistantChatStartup<>(Runnable::run,Runnable::run,
        new AssistantChatStartup.Host<>() {
            public ControlCognitionRuntime open(){return ControlCognitionRuntime.singleton;}
            public boolean nativeLoaded(){return true;}
            public void attach(ControlCognitionRuntime runtime){runtime.attach();}
            public void detach(ControlCognitionRuntime runtime){runtime.detach();}
        },()->{});
    void closeSourceReview(){}
    static final class ElysiumCharacter { record Selected(String displayName) {} }
    static final class Picker {
        ElysiumCharacter.Selected selected; Object image; boolean busy,started;
        ElysiumCharacter.Selected selected(){return selected;}
        Object image(){return image;}
        boolean busy(){return busy;}
        void start(){started=true;}
        void stop(){started=false;selected=null;image=null;busy=false;}
    }
    static final class Conversation{final java.util.List<String> messages=new java.util.ArrayList<>();}
    static final class Session{final Conversation conversation=new Conversation();}
    final Session session=new Session();
    boolean alive=true,reopenArtifactEditor;
    static class AssistantArtifactEdit{boolean current(Conversation ignored){return true;}}
    AssistantArtifactEdit activeArtifactEdit;
    static class Ui{void post(Runnable action){action.run();}}
    final Ui audioUi=new Ui();
    void showArtifactEditor(AssistantArtifactEdit ignored){throw new AssertionError();}
    final Picker landingCharacter=new Picker();
    final Element landingCharacterRow=new Element();
    final Element landingCharacterImage=new Element(),landingCharacterInfo=new Element(),
        landingCharacterChoose=new Element(),landingCharacterClear=new Element();
    String landingCharacterIssue="";
""" + bindings + r"""
    public static void main(String[] args) {
        ChatHost host=new ChatHost();host.onStart();host.bindLandingCharacter();
        if(!host.landingCharacter.started||host.landingCharacterImage.image!=null||
            host.landingCharacterImage.visibility!=View.GONE||!host.landingCharacterChoose.enabled||
            host.landingCharacterRow.visibility!=View.VISIBLE)
            throw new AssertionError("Opening chat created a preview or hid its selection action");
        host.session.conversation.messages.add("First turn");host.bindLandingCharacter();
        if(host.landingCharacterRow.visibility!=View.GONE)
            throw new AssertionError("Unconfigured character row should not occupy active conversation space");
        host.landingCharacter.busy=true;host.bindLandingCharacter();
        if(host.landingCharacterChoose.enabled||host.landingCharacterClear.visibility!=View.VISIBLE)
            throw new AssertionError("Pending native rendering cannot be cleared");
        Object selectedPixels=new Object();
        host.landingCharacter.busy=false;
        host.landingCharacter.selected=new ElysiumCharacter.Selected("Fixture representation");
        host.landingCharacter.image=selectedPixels;host.bindLandingCharacter();
        if(host.landingCharacterImage.image!=selectedPixels||host.landingCharacterImage.visibility!=View.VISIBLE||
            !host.landingCharacterImage.name.contains("Fixture representation"))
            throw new AssertionError("Accepted native pixels were not presented");
        host.reportLandingCharacter("Pick a compatible Character file.");
        if(!host.landingCharacterInfo.text.equals("Pick a compatible Character file."))
            throw new AssertionError("An owner-visible selection failure was lost");
        host.onStop();
        if(host.landingCharacter.started||host.landingCharacterImage.image!=null||
            host.landingCharacterClear.visibility!=View.GONE||!host.landingCharacterIssue.isEmpty())
            throw new AssertionError("Stopped chat retained a private preview");
        if(ControlCognitionRuntime.singleton.attached!=1||ControlCognitionRuntime.singleton.detached!=1)
            throw new AssertionError("Chat did not release its runtime");
    }
}""")
    subprocess.run([javac, "-d", str(tmp_path), str(SOURCES / "AssistantChatStartup.java"), str(source)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.ChatHost"], check=True)


def test_deferred_chat_restore_survives_rotation_without_replacing_new_input(tmp_path):
    """Run the Activity's restore/save callbacks with real conversation state and queued host UI/IO."""
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("Java is required for chat rotation verification")
    chat = (SOURCES / "AssistantActivity.java").read_text()
    restore = chat[chat.index("    private void restoreSavedConversation("):
                   chat.index("    private void offerResearchDraft(")]
    save = chat[chat.index("    @Override protected void onSaveInstanceState("):
                chat.index("    private void persistDraftOnLeave(")]
    source = tmp_path / "HistoryHost.java"
    source.write_text(r"""package com.asterion.control;
import java.util.*;
class Bundle extends HashMap<String,Object>{
    String getString(String k,String fallback){return (String)getOrDefault(k,fallback);}
    void putString(String k,String v){put(k,v);}
    void putInt(String k,int v){put(k,v);}
    void putBoolean(String k,boolean v){put(k,v);}
}
class Activity {
    Object retained;
    Object getLastNonConfigurationInstance(){return retained;}
    public Object onRetainNonConfigurationInstance(){return null;}
    protected void onSaveInstanceState(Bundle state){}
}
final class HistoryHost extends Activity {
    static final int MODE_PRIVATE=0;
    static class Queue extends ArrayDeque<Runnable>{
        void execute(Runnable r){add(r);}
        void flush(){while(!isEmpty())remove().run();}
    }
    static class Session {
        final String processInstance=UUID.randomUUID().toString();
        final Queue work=new Queue(),ui=new Queue();
        final Stub artifactExport=new Stub();
        AssistantConversation conversation=new AssistantConversation();
        boolean busy,enabled=true;
        int published,failed;
        boolean busy(){return busy;}
    }
    static class Stub {
        static int requestFloor(){return 1;}
        boolean pending,active;
        boolean pending(){return pending;}
        boolean active(){return active;}
    }
    static final Stub AssistantTextAttachment=new Stub(),AssistantDictation=new Stub(),
        AssistantArtifactExport=new Stub(),AssistantSourceIntake=new Stub();
    static class ControlAssistantPreferences {
        static boolean saveHistory(HistoryHost host){return host.session.enabled;}
        static boolean saveHistory(Session app){return app.enabled;}
    }
    static class ControlAssistantMemory {
        static int reads;
        static AssistantConversation loadConversation(Object context,String id)throws Exception{
            reads++;
            if(id.equals("unavailable"))throw new java.io.IOException();
            AssistantConversation c=new AssistantConversation(id);c.restoreDraft("private synthetic draft");return c;
        }
    }
    final Bundle prefs=new Bundle();
    final Session session;
    final Stub textAttachment=new Stub();
    // This harness selects history, not a Character.
    static final class ElysiumCharacterPicker {
        static final class LocalPickerHandoff {}
        LocalPickerHandoff detachLocalPickerForRecreation(){return null;}
        void resumeLocalPickerAfterRecreation(LocalPickerHandoff handoff){
            if(handoff!=null)throw new AssertionError("An unopened Character picker was retained");
        }
    }
    final ElysiumCharacterPicker landingCharacter=new ElysiumCharacterPicker();
    boolean alive=true,artifactOutcomeLost,reopenArtifactEditor;
    static class AssistantArtifactEdit{boolean current(AssistantConversation ignored){return true;}}
    static class Editor{boolean isShowing(){return false;}}
    AssistantArtifactEdit activeArtifactEdit;Editor artifactEditor;
    HistoryHost(Session s){session=s;}
    Bundle getSharedPreferences(String name,int mode){return prefs;}
    Session getApplicationContext(){return session;}
    void persistDraftOnLeave(){}
    void runOnUiThread(Runnable r){session.ui.add(r);}
    void showConversation(AssistantConversation saved){
        if(!alive)throw new AssertionError("detached Activity received a conversation");
        session.published++;session.conversation=saved;
    }
    void notice(String text){if(!alive)throw new AssertionError("stale notice");session.failed++;}
""" + restore + save + r"""
    static HistoryHost start(String target){
        ControlAssistantMemory.reads=0;
        HistoryHost h=new HistoryHost(new Session());h.prefs.putString("assistant_last_conversation",target);
        h.restoreSavedConversation(null);return h;
    }
    HistoryHost recreate(boolean restart){
        Bundle saved=new Bundle();onSaveInstanceState(saved);
        if(saved.toString().contains("private synthetic draft"))throw new AssertionError("plaintext restore data in Bundle");
        HistoryHost next=new HistoryHost(restart?new Session():session);
        next.retained=restart?null:onRetainNonConfigurationInstance();
        alive=false;next.restoreSavedConversation(saved);return next;
    }
    void drain(){session.work.flush();session.ui.flush();}
    public static void main(String[] args) {
        for(boolean alreadyRead:new boolean[]{false,true}){
            HistoryHost first=start("reviewed");
            if(alreadyRead)first.session.work.flush();
            HistoryHost last=first.recreate(false).recreate(false);last.drain();
            if(!"reviewed".equals(last.session.conversation.id)||last.session.published!=1||ControlAssistantMemory.reads!=1)
                throw new AssertionError("rotation lost or repeated the pending history read");
            last.recreate(false).drain();
            if(last.session.published!=1||ControlAssistantMemory.reads!=1)throw new AssertionError("normal rotation replayed a completed read");
        }
        HistoryHost restarted=start("previous").recreate(true);restarted.drain();
        if(!"previous".equals(restarted.session.conversation.id))throw new AssertionError("process restart lost the target ID");
        for(String event:new String[]{"typed","cleared","switch","disabled","busy","attachment"}){
            HistoryHost h=start("previous").recreate(false);
            if(event.equals("typed")||event.equals("cleared"))h.session.conversation.replaceDraft("new input");
            if(event.equals("cleared"))h.session.conversation.replaceDraft("");
            if(event.equals("switch"))h.session.conversation=new AssistantConversation();
            if(event.equals("disabled"))h.session.enabled=false;
            if(event.equals("busy"))h.session.busy=true;
            if(event.equals("attachment"))h.textAttachment.pending=true;
            AssistantConversation current=h.session.conversation;
            h.drain();if(h.session.published!=0||h.session.failed!=0||h.session.conversation!=current)
                throw new AssertionError("stale restored history after "+event);
            if(event.equals("disabled")&&ControlAssistantMemory.reads!=0)
                throw new AssertionError("queued history lookup ran after history was disabled");
        }
        HistoryHost disabled=start("previous");disabled.session.work.flush();
        disabled=disabled.recreate(false);disabled.session.enabled=false;disabled.drain();
        if(disabled.session.published!=0)throw new AssertionError("already-read history surfaced after disable");
        HistoryHost failed=start("unavailable").recreate(false);failed.drain();
        if(failed.session.failed!=1||failed.session.published!=0)throw new AssertionError("missing or duplicate load failure");
    }
}""")
    deps = ("AssistantConversation", "AssistantActionRecord", "AssistantInterfaceState",
            "AssistantResearchSelection", "BrowserResearchText", "DocumentEvidence", "InferenceGate")
    subprocess.run([javac, "-encoding", "UTF-8", "-d", str(tmp_path), str(source),
                    *(str(SOURCES / (name + ".java")) for name in deps)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "com.asterion.control.HistoryHost"], check=True, timeout=30)
