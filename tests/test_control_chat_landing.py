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
    bindings = chat[start:end].replace("android.graphics.Bitmap", "Object")
    base = "class Base { protected void onStart(){} protected void onStop(){} }\n"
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
    static final class ElysiumCharacter { record Selected(String displayName) {} }
    static final class Picker {
        ElysiumCharacter.Selected selected; Object image; boolean busy,started;
        ElysiumCharacter.Selected selected(){return selected;}
        Object image(){return image;}
        boolean busy(){return busy;}
        void start(){started=true;}
        void stop(){started=false;selected=null;image=null;busy=false;}
    }
    final Picker landingCharacter=new Picker();
    final Element landingCharacterImage=new Element(),landingCharacterInfo=new Element(),
        landingCharacterChoose=new Element(),landingCharacterClear=new Element();
    String landingCharacterIssue="";
""" + bindings + r"""
    public static void main(String[] args) {
        ChatHost host=new ChatHost();host.onStart();host.bindLandingCharacter();
        if(!host.landingCharacter.started||host.landingCharacterImage.image!=null||
            host.landingCharacterImage.visibility!=View.GONE||!host.landingCharacterChoose.enabled)
            throw new AssertionError("Opening chat created or hid a selection action");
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
    }
}""")
    subprocess.run([javac, "-d", str(tmp_path), str(source)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "ChatHost"], check=True)
