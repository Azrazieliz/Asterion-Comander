"""Exercise the actual foreground K01 picker and state machine; Android calls are doubles only.

The Rust JNI integration test pipes a real signed fixture to this runner.
The "plate" case takes the signed unpainted-mesh input from
visual_only_revision_does_not_invent_mesh_materials, never an owner file.
For the optional host R8 replay set JAVA_HOME, CONTROL_CHARACTER_TEST_R8 to
the AGP builder JAR, and CONTROL_CHARACTER_TEST_R8_DEFAULTS to that plugin's
proguard-android-optimize.txt. Nothing is downloaded or deployed.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
HERE = Path(__file__).parent
DOUBLES = {
    "android/app/Activity.java": """package android.app;
import android.content.Intent;
import android.content.ContentResolver;
import android.net.Uri;
public class Activity {
    public static final int RESULT_OK=-1;
    public volatile boolean allowed=true;
    public final ContentResolver resolver=new ContentResolver();
    public final java.util.concurrent.LinkedBlockingQueue<Runnable> ui=new java.util.concurrent.LinkedBlockingQueue<>();
    public Intent last; public int launches;
    public int checkUriPermission(Uri uri,int pid,int uid,int flags){return flags==1&&allowed?0:-1;}
    public ContentResolver getContentResolver(){return resolver;}
    public void startActivityForResult(Intent in,int code){last=in;launches++;}
    public void runOnUiThread(Runnable task){ui.add(task);}
}""",
    "android/content/Intent.java": """package android.content;
import android.net.Uri;
public class Intent {
    public static final int FLAG_GRANT_READ_URI_PERMISSION=1;
    public static final String ACTION_OPEN_DOCUMENT="open", CATEGORY_OPENABLE="openable", EXTRA_LOCAL_ONLY="local";
    public final String action; public boolean localOnly,openable; private int flags; private Uri data;
    public Intent(String action){this.action=action;}
    public Intent setType(String type){return this;}
    public Intent addCategory(String cat){openable=CATEGORY_OPENABLE.equals(cat);return this;}
    public Intent putExtra(String name,boolean value){localOnly=EXTRA_LOCAL_ONLY.equals(name)&&value;return this;}
    public Intent addFlags(int mask){flags|=mask;return this;}
    public int getFlags(){return flags;}
    public Uri getData(){return data;}
    public Intent setData(Uri uri){data=uri;return this;}
    public static class Clip {public int getItemCount(){return 2;}public Clip getItemAt(int i){return this;}public Uri getUri(){return null;}}
    private Clip clip;
    public Intent multiple(){clip=new Clip();return this;}
    public Clip getClipData(){return clip;}
}""",
    "android/content/pm/PackageManager.java": """package android.content.pm; public class PackageManager {public static final int PERMISSION_GRANTED=0;}""",
    "android/provider/DocumentsContract.java": """package android.provider;
public class DocumentsContract {public static boolean isDocumentUri(android.app.Activity activity,android.net.Uri uri){return true;}}""",
    "android/content/ContentResolver.java": """package android.content;
public class ContentResolver {
    public static final String SCHEME_CONTENT="content";
    public volatile int opens,closed;public volatile String mode;public volatile boolean throwOnOpen,badDescriptor;
    public android.os.ParcelFileDescriptor openFileDescriptor(android.net.Uri uri,String mode,android.os.CancellationSignal signal)throws java.io.FileNotFoundException{
        this.mode=mode;opens++;
        if(throwOnOpen)throw new IllegalStateException("PRIVATE provider diagnostic");
        return new android.os.ParcelFileDescriptor(()->closed++,badDescriptor);
    }
}""",
    "android/net/Uri.java": """package android.net; public record Uri(String getScheme,String getAuthority){}""",
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal {
    private volatile boolean cancelled;
    private Runnable callback;
    public void setOnCancelListener(Runnable listener){callback=listener;}
    public boolean isCanceled(){return cancelled;}
    public void cancel(){cancelled=true;if(callback!=null)callback.run();}
}""",
    "android/os/ParcelFileDescriptor.java": """package android.os;
public class ParcelFileDescriptor implements AutoCloseable {
    final Runnable after;final boolean bad;
    public ParcelFileDescriptor(Runnable after,boolean bad){this.after=after;this.bad=bad;}
    public long getStatSize(){return 1024;}
    public int getFd(){if(bad)throw new IllegalStateException("PRIVATE descriptor diagnostic");return 0;}
    public void close(){after.run();}
}""",
    "android/os/Process.java": """package android.os; public class Process {public static int myPid(){return 1;} public static int myUid(){return 1;}}""",
    "android/view/accessibility/AccessibilityNodeInfo.java": """package android.view.accessibility;
public class AccessibilityNodeInfo {public static final int ACTION_ACCESSIBILITY_FOCUS=64;}""",
    "android/graphics/Bitmap.java": """package android.graphics;
public class Bitmap {
    public enum Config { ARGB_8888 }
    public int[] argb;
    public static Bitmap createBitmap(int[] pixels,int w,int h,Config config){
        if(pixels.length!=w*h||config!=Config.ARGB_8888)throw new AssertionError();
        Bitmap b=new Bitmap();b.argb=pixels;return b;
    }
}""",
    "com/asterion/control/NativeControlKernel.java": """package com.asterion.control; final class NativeControlKernel {static boolean available(){return true;}}""",
}


def motion_dialog_source():
    # Replay production panel and dialog methods with deterministic widget events;
    # rendering, source clocks and revision checks remain the actual JNI path.
    activity = (SRC / "ControlCognitionActivity.java").read_text(encoding="utf-8")
    start = activity.index("    private void syncCharacterHero(")
    end = activity.index("    private void renderPresence(", start)
    select = activity[activity.index("    private void select(String selection)"):activity.index("    private void renderTabs(")]
    track = activity[activity.index("    private void track(AlertDialog dialog)"):activity.index("    private void export(String title,")]
    return """package com.asterion.control;
final class ElysiumCharacterSheetHost {
    private static final class DesignSystem {
        static final int TEXT=0,MUTED=1;
        static LinearLayout horizontal(Object owner){return new LinearLayout();}
    }
    private final boolean alive=true,started=true;
    private final ElysiumCharacterPicker characters;
    private final LinearLayout characterPanel=new LinearLayout();
    private final ImageView characterHero=new ImageView(this);
    private final View presence=new View();
    private final java.util.Map<String,Runnable> controls=new java.util.HashMap<>();
    private AlertDialog dialog;
    private AlertDialog characterTransform;
    private TextView keeper;
    private String tab="Presence";
    private static class WorkEvidence {}
    private final java.util.Map<AlertDialog,WorkEvidence> evidenceDialogs=new java.util.LinkedHashMap<>();
    private void renderTabs(){}
    private void renderBody(){}
    private SeekBar position;
    private Runnable next,previous,reset,resume,fresh;
    ElysiumCharacterSheetHost(ElysiumCharacterPicker picker){characters=picker;}
    private static class LinearLayout {
        final java.util.List<Object> children=new java.util.ArrayList<>();
        static class LayoutParams {LayoutParams(int w,int h,float weight){}}
        void addView(Object v,Object... layout){children.add(v);}
        void removeAllViews(){
            // Android drops input and accessibility focus from a removed Keep button.
            for(Object child:children)if(child instanceof View gone){
                gone.attached=false;gone.key=false;gone.reader=false;
            }
            children.clear();
        }
        void images(java.util.List<ImageView> out){
            for(Object v:children)if(v instanceof LinearLayout child)child.images(out);
                else if(v instanceof ImageView image)out.add(image);
        }
    }
    private static class View {
        interface OnClickListener {void onClick(View view);}
        static final int VISIBLE=0,GONE=8;
        boolean attached=true,key,reader,touch;
        boolean isShown(){return attached&&visibility==VISIBLE;}
        boolean hasFocus(){return key;}
        boolean isInTouchMode(){return touch;}
        boolean isAccessibilityFocused(){return reader;}
        boolean requestFocus(){if(!isShown())throw new AssertionError();return key=true;}
        boolean performAccessibilityAction(int action,Object args){
            if(!isShown()||action!=64)throw new AssertionError();
            return reader=true;
        }
        int visibility;
        void setVisibility(int value){visibility=value;}
        String getContentDescription(){return "Elysium, quiet, working. Tap to open Presence.";}
    }
    private static class ImageView extends View {
        enum ScaleType{FIT_CENTER}
        android.graphics.Bitmap image;
        String label;
        boolean save=true;
        ImageView(Object owner){}
        void setImageBitmap(android.graphics.Bitmap bitmap){image=bitmap;}
        void setScaleType(ScaleType type){}
        void setContentDescription(String title){label=title;}
        void setSaveEnabled(boolean enabled){save=enabled;}
    }
    private int dp(int size){return size;}
    private static class ScrollView extends LinearLayout {ScrollView(Object owner){}}
    private static class TextView extends View {void setText(String title){}}
    private LinearLayout form(){return new LinearLayout();}
    private final java.util.List<String> labels=new java.util.ArrayList<>();
    private TextView text(String s,int size,int color,boolean bold){labels.add(s);return new TextView();}
    private Object lp(int w,int h){return null;}
    private void gap(LinearLayout panel,int size){}
    private TextView button(String title,Runnable run){return actionButton(title,v->run.run());}
    private TextView actionButton(String title,View.OnClickListener action){
        TextView target=new TextView();
        if(title.startsWith("Keep "))keeper=target;
        Runnable run=()->action.onClick(target);
        controls.put(title,run);
        if(title.equals("Resume model pose"))resume=run;
        if(title.equals("View 3D model"))fresh=run;
        if(title.equals("Next key"))next=run;
        if(title.equals("Reset to 0°"))reset=run;
        if(title.equals("Previous key"))previous=run;
        return target;
    }
    Runnable action(String title){
        controls.clear();bindCharacterPanel();
        if(!controls.containsKey(title))throw new AssertionError("Missing Character action: "+title);
        return controls.get(title);
    }
    void changed(){characterChanged();}
    void stopped(){syncCharacterHero();}
    void drawing(boolean model){
        labels.clear();controls.clear();changed();
        String label=model?"Canonical 2D drawing":"Canonical 2D view · 3D unavailable here";
        var images=new java.util.ArrayList<ImageView>();characterPanel.images(images);
        if(!labels.contains(label)||!hero().endsWith(label+".")||images.size()!=1||!images.get(0).label.endsWith(label)
                ||controls.containsKey("View 3D model")!=model)
            throw new AssertionError("drawing does not explain the available views: "+hero());
    }
    String hero(){
        if(characters.selected()==null){
            if(characterHero.visibility!=View.GONE||presence.visibility!=View.VISIBLE
                    ||characterHero.image!=null||characterHero.label!=null)
                throw new AssertionError("retired Character still accessible in header");
            return "";
        }
        if(characterHero.visibility!=View.VISIBLE||presence.visibility!=View.GONE
                ||characterHero.image!=characters.image()||characterHero.label==null
                ||!characterHero.label.startsWith(presence.getContentDescription())
                ||!characterHero.label.contains(characters.selected().displayName())
                ||characterHero.label.contains(characters.selected().revision()))
            throw new AssertionError("Character header displaced presence status, image or display name");
        return characterHero.label;
    }
    void views(android.graphics.Bitmap a,android.graphics.Bitmap b,String focus){
        controls.clear();bindCharacterPanel();
        var images=new java.util.ArrayList<ImageView>();characterPanel.images(images);
        if(images.size()!=(b!=null?2:a!=null?1:0))throw new AssertionError("unexpected visible panel count");
        for(int i=0;i<images.size();i++){
            ImageView image=images.get(i);
            if(image.save||image.image!=(i==0?a:b)||image.label==null||image.label.isBlank()
                    ||b!=null&&!image.label.contains(i==0?"View A":"View B"))
                throw new AssertionError("wrong, retained, or unlabelled viewpoint");
        }
        if(b!=null&&!characters.busy()&&(!controls.containsKey("Keep "+focus+" only")
                ||!controls.containsKey("Edit "+(focus.equals("A")?"B":"A"))
                ||controls.containsKey("Compare another angle")))
            throw new AssertionError("wrong comparison actions");
    }
    Runnable compare(int turn){
        action("Compare another angle").run();
        if(dialog==null||position==null||position.getMax()!=23||characters.busy())
            throw new AssertionError("second angle not selected by an explicit owner gesture");
        int current=Math.floorMod(characters.selected().turn(),24);
        if(position.getProgress()==current||!dialog.confirm.enabled)
            throw new AssertionError("comparison did not offer a distinct angle initially");
        position.setProgress(current);
        if(dialog.confirm.enabled||!position.label.contains("Same as A")||characters.busy())
            throw new AssertionError("Add view B remained available or unlabelled at A's angle: "+position.label);
        Runnable distinct=controls.get("Reset to "+(current==0?45:0)+"°");
        if(distinct==null)throw new AssertionError("Compare reset offers only A's angle");
        distinct.run();
        if(!dialog.confirm.enabled||position.getProgress()==current||position.label.contains("Same as A"))
            throw new AssertionError("reset left the comparison disabled or stale");
        position.setProgress(turn);
        if(!position.label.startsWith("View B angle: "+turn*15+"°")||dialog.confirm.enabled!=(turn!=current)
                ||position.label.contains("Same as A")!=(turn==current)||characters.busy())
            throw new AssertionError("stale comparison feedback or premature provider read");
        AlertDialog requested=dialog;
        return ()->{if(requested.confirm.enabled)requested.positive.onClick(requested,0);};
    }
    Runnable compareAfterNavigation(int turn){
        ElysiumCharacter.Selected original=characters.selected();
        Runnable late=compare(turn);
        AlertDialog old=dialog;
        // A delayed submit callback can navigate while Android still owns the modal.
        select("Work");
        late.run();
        if(old.isShowing()||characters.busy()||characters.selected()!=original)
            throw new AssertionError("Compare survived leaving Presence: visible="+old.isShowing()+", projection="+characters.busy());
        select("Presence");
        Runnable current=compare(turn);
        old.deliverDismiss();
        late.run();
        select("Presence");
        if(!dialog.isShowing()||characters.busy()||characters.selected()!=original)
            throw new AssertionError("retired comparison displaced the new one or changed current focus");
        return current;
    }
    void abandonTransform(String title,int target){
        var original=characters.selected();
        Runnable open=action(title);
        open.run();
        AlertDialog old=dialog;
        if(old==null||!old.isShowing()||characters.busy())throw new AssertionError("missing "+title);
        position.setProgress(target);
        select("Work");
        old.positive.onClick(old,0);
        if(old.isShowing()||characters.busy()||characters.selected()!=original)
            throw new AssertionError(title+" survived leaving Presence");
        open.run();
        if(dialog!=old)throw new AssertionError("reopened "+title+" outside Presence");
        select("Presence");
        action(title).run();
        AlertDialog current=dialog;
        old.deliverDismiss();
        old.positive.onClick(old,0);
        if(current==old||current!=characterTransform||!current.isShowing()||characters.busy())
            throw new AssertionError("stale confirmation displaced "+title);
        position.setProgress(target);
        current.dismiss();
        current.positive.onClick(current,0);
        current.deliverDismiss();
        if(!evidenceDialogs.isEmpty()||characterTransform!=null||characters.busy()||characters.selected()!=original)
            throw new AssertionError("cancelled "+title+" changed the view");
    }
    void keep(String side,boolean keyboard,boolean reader,boolean touch){
        Runnable click=action("Keep "+side+" only");
        TextView old=keeper;
        characterHero.key=characterHero.reader=false;
        old.key=keyboard;old.reader=reader;old.touch=touch;
        dialog.dismiss();
        click.run();
        dialog.deliverDismiss();
        if(old.isShown()||!evidenceDialogs.isEmpty()||characterTransform!=null
                ||hero().contains("View ")||characterHero.key!=(keyboard&&!touch)||characterHero.reader!=reader)
            throw new AssertionError("wrong focus or stale comparison after keeping "+side);
        characterHero.key=characterHero.reader=false;
        click.run();
        if(characterHero.key||characterHero.reader)throw new AssertionError("retired button stole focus");
    }
    private static class SeekBar {
        interface OnSeekBarChangeListener{
            void onProgressChanged(SeekBar s,int value,boolean user);
            void onStartTrackingTouch(SeekBar s); void onStopTrackingTouch(SeekBar s);
        }
        final ElysiumCharacterSheetHost host;
        int progress,max; String label; OnSeekBarChangeListener change;
        SeekBar(ElysiumCharacterSheetHost host){this.host=host;}
        void setMax(int max){this.max=max;host.position=this;}
        int getMax(){return max;}
        void setKeyProgressIncrement(int step){if(step!=1)throw new AssertionError("not a single-key increment");}
        void setSaveEnabled(boolean enabled){if(enabled)throw new AssertionError();}
        void setProgress(int n){
            if(n<0||n>max)throw new AssertionError("position out of range");
            progress=n;if(change!=null)change.onProgressChanged(this,n,true);
        }
        int getProgress(){return progress;}
        void setContentDescription(String title){label=title;}
        void setOnSeekBarChangeListener(OnSeekBarChangeListener change){this.change=change;}
    }
    private static class AlertDialog {
        interface Click {void onClick(Object dialog,int which);}
        static final int BUTTON_POSITIVE=-1;
        static class Confirm {boolean enabled=true;void setEnabled(boolean value){enabled=value;}}
        final Confirm confirm=new Confirm();
        boolean shown;
        java.util.function.Consumer<AlertDialog> dismissed;
        void show(){shown=true;}
        boolean isShowing(){return shown;}
        void dismiss(){shown=false;}
        void setOnDismissListener(java.util.function.Consumer<AlertDialog> action){dismissed=action;}
        void deliverDismiss(){if(shown||dismissed==null)throw new AssertionError();dismissed.accept(this);}
        Confirm getButton(int which){
            if(which!=BUTTON_POSITIVE||!shown)throw new AssertionError("unexpected button or premature lookup");
            return confirm;
        }
        Click positive;
        static class Builder {
            final AlertDialog result=new AlertDialog();
            Builder(Object context){((ElysiumCharacterSheetHost)context).dialog=result;}
            Builder setTitle(String text){return this;}
            Builder setView(ScrollView scroll){return this;}
            Builder setNegativeButton(String text,Click action){return this;}
            Builder setPositiveButton(String text,Click action){result.positive=action;return this;}
            AlertDialog create(){return result;}
        }
    }
    Runnable modelAction(ElysiumCharacter.Selected drawing,boolean expectResume,boolean restore){
        bindCharacterAlternatives(form(),drawing);
        if(fresh==null||(resume!=null)!=expectResume||characters.busy())
            throw new AssertionError("incorrect model actions or premature projection");
        return restore?resume:fresh;
    }
    Runnable angle(ElysiumCharacter.Selected expected,int turn){
        chooseCharacterAngle(expected);
        if(dialog==null||position==null||position.getMax()!=23||reset==null
                ||position.getProgress()!=Math.floorMod(expected.turn(),24))
            throw new AssertionError("angle dialog did not open at the current orientation");
        reset.run();
        if(position.getProgress()!=0)throw new AssertionError("reset failed");
        position.setProgress(turn);
        if(!position.label.equals("View angle: "+turn*15+"°")||characters.busy())
            throw new AssertionError("selection opened early or failed to describe angle");
        return ()->dialog.positive.onClick(dialog,0);
    }
    void selectKey(ElysiumCharacter.Selected expected){
        chooseCharacterSample(expected,true);
        if(dialog==null||position==null||position.getMax()!=2||next==null||previous==null
                ||position.getProgress()!=Math.max(0,expected.timeline().key()))
            throw new AssertionError("source-key dialog did not open at the current key");
        previous.run();previous.run();
        if(position.getProgress()!=0)throw new AssertionError("first key not reachable");
        next.run();next.run();next.run();
        if(position.getProgress()!=2)throw new AssertionError("last key not reachable");
        previous.run();
        if(!position.label.contains("key 2 of 3")||characters.busy())throw new AssertionError("wrong key or premature open");
        dialog.positive.onClick(dialog,0);
    }
    void noRationalKeys(ElysiumCharacter.Selected expected){
        chooseCharacterSample(expected,true);
        if(dialog!=null||characters.busy())throw new AssertionError("imported FLOAT clip offered exact rational keys");
    }
    void sample(ElysiumCharacter.Selected expected,int phase){sample(expected,phase,"1.5 s");}
    void sample(ElysiumCharacter.Selected expected,int phase,String seconds){
        chooseCharacterSample(expected);
        if(dialog==null||position==null||position.getProgress()!=expected.timeline().nearestPhase())
            throw new AssertionError("motion dialog did not open at the current phase");
        position.setProgress(phase);
        if(!position.label.contains(seconds)||characters.busy())throw new AssertionError("phase not labelled or loaded too early");
        dialog.positive.onClick(dialog,0);
    }
""" + select + track + activity[start:end] + "}"


def run_shrunk(out, library, r8, defaults, *options):
    # Optional integration proof, not an APK or a replacement for Android QA.
    # Include the real production class tree, but NOT the normal test classes:
    # their explicit Frame constructor calls would hide a missing JNI keep rule.
    java_home = os.environ.get("JAVA_HOME")
    if not java_home or not defaults:
        raise RuntimeError("Set JAVA_HOME and CONTROL_CHARACTER_TEST_R8_DEFAULTS for the R8 check")
    source = out / "character-input.jar"
    shrunk = out / "character-shrunk.jar"
    package = out / "com/asterion/control"
    with zipfile.ZipFile(source, "w") as archive:
        for cls in [package / "ElysiumCharacter.class", *package.glob("ElysiumCharacter$*.class"),
                    package / "ElysiumCharacterShrinkHost.class"]:
            archive.write(cls, cls.relative_to(out))
    harness = out / "harness.pro"
    harness.write_text(
        "-keep class com.asterion.control.ElysiumCharacterShrinkHost { public static void main(java.lang.String[]); }\n",
        encoding="utf-8")
    subprocess.run(["java", "-Xmx512m", "-cp", r8, "com.android.tools.r8.R8", "--release", "--classfile",
                    "--lib", java_home, "--pg-conf", defaults, "--pg-conf", ROOT / "android/app/proguard-rules.pro",
                    "--pg-conf", harness, "--output", shrunk, source],
                   stdin=subprocess.DEVNULL, check=True, timeout=90)
    subprocess.run(["java", "-cp", shrunk, "com.asterion.control.ElysiumCharacterShrinkHost", library, *options],
                   check=True, timeout=60)


def run_host(out, library=None, *options):
    if options and (options not in (("resources",), ("glb-channels",), ("multipart",), ("plate",)) or not library):
        raise ValueError("Unexpected K01 fixture")
    fixture = None
    if library:
        # Native JNI reads this already-open file through /proc/self/fd/0. Keep
        # its bytes independently of Rust's temporary fixture lifetime, without
        # altering the borrowed descriptor offset or manufacturing an owner asset.
        fixture = Path("/proc/self/fd/0").read_bytes()
        archive = os.environ.get("CONTROL_CHARACTER_FIXTURE_ARCHIVE")
        if archive:
            target = Path(archive)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(fixture)
        print(json.dumps({
            "schema": "asterion.control.character-jni-fixture/1",
            "fixtureSha256": hashlib.sha256(fixture).hexdigest(),
            "fixtureBytes": len(fixture),
            "librarySha256": hashlib.sha256(Path(library).read_bytes()).hexdigest(),
            "fixtureOptions": list(options),
            "provenance": "WP09 signed constructor, test-authored synthetic geometry; no Elysium Character or voice evidence",
        }), flush=True)
    files = []
    doubles = dict(DOUBLES)
    doubles["com/asterion/control/ElysiumCharacterSheetHost.java"] = motion_dialog_source()
    for name, contents in doubles.items():
        path = out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(contents, encoding="utf-8")
        files.append(path)
    compiler = ["javac"] if shutil.which("javac") else ["java", "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    language = ["--release", "17"] if shutil.which("javac") else ["-source", "17", "-target", "17"]
    subprocess.run([*compiler, *language, "-d", str(out), *files,
                    SRC / "ElysiumCharacter.java", SRC / "ElysiumCharacterPicker.java", SRC / "ElysiumCharacterMotion.java", SRC / "ElysiumPlaybackClock.java",
                    HERE / "ElysiumCharacterHost.java", HERE / "ElysiumCharacterPickerHost.java",
                    HERE / "ElysiumCharacterShrinkHost.java", HERE / "ElysiumCharacterComparisonHost.java",
                    HERE / "ElysiumCharacterMotionHost.java", HERE / "ElysiumCharacterAuthorityHost.java"],
                   check=True, stdin=subprocess.DEVNULL)
    primary = "ElysiumCharacterShrinkHost" if options else "ElysiumCharacterHost"
    classes = [primary, "ElysiumCharacterPickerHost", "ElysiumCharacterAuthorityHost"]
    if not library or options == ("glb-channels",):
        classes.append("ElysiumCharacterMotionHost")
    if options == ("multipart",):
        classes.append("ElysiumCharacterComparisonHost")
    for cls in classes:
        command = ["java", "-cp", str(out), "com.asterion.control." + cls]
        if library:
            command.extend([library, *options])
        subprocess.run(command, check=True, timeout=60)
    if library and (r8 := os.environ.get("CONTROL_CHARACTER_TEST_R8")):
        run_shrunk(out, library, r8, os.environ.get("CONTROL_CHARACTER_TEST_R8_DEFAULTS"), *options)
    if fixture is not None and Path("/proc/self/fd/0").read_bytes() != fixture:
        raise AssertionError("Read-only Character JNI changed the selected fixture")


def test_k01_selection_and_picker(tmp_path):
    if not shutil.which("java"):
        import pytest
        pytest.skip("JDK 17+ required")
    run_host(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        run_host(Path(work), *sys.argv[1:])
