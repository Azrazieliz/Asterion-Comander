"""Production Files dialog with deterministic, inert picker/UI/package boundaries.

This exercises confirmation, values, callbacks and cancellation. The operator
suite separately drives the native C ABI. No Android execution is claimed.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

from test_control_files_workspace import ACTIVITY, DOUBLES, FILES


def compile_dialog(tmp_path, boundary, host_sources=()):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    def binary(cmd):
        return str(Path(home) / "bin" / cmd) if home else shutil.which(cmd)
    java, javac = binary("java"), binary("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not all(item and Path(item).is_file() for item in (java, javac, jar)):
        pytest.skip("Set CONTROL_JSON_JAR and provide a JDK for operator host checks")
    classes = {**DOUBLES, **UI, ACTIVITY: FILES.read_text(), **boundary}
    del classes["com.asterion.control.ControlFilesRunDialog"]
    base = "org.asterion.runtime.DocumentWorkspaceActivity"
    classes[base] = classes[base].replace("class DocumentWorkspaceActivity {",
                                        "class DocumentWorkspaceActivity extends android.content.Context {")
    for package, text in classes.items():
        path = tmp_path / (package.replace(".", "/") + ".java")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    src = [*tmp_path.rglob("*.java"), *host_sources, FILES.with_name("ControlFilesOperator.java"),
           FILES.with_name("ControlFilesRunDialog.java"), Path(__file__).with_name("ControlFilesOperatorTest.java")]
    subprocess.run([javac, "-encoding", "UTF-8", "-d", str(tmp_path), "-cp", jar, *map(str, src)],
                   check=True, timeout=30)
    return [java, "-cp", os.pathsep.join((str(tmp_path), jar))]


def test_foreground_calculation(tmp_path):
    boundary = {
        "com.asterion.control.RunDialogTest": CASES,
        "org.asterion.runtime.ControlWorkingDocument": """package org.asterion.runtime;
            public class ControlWorkingDocument {
                public static java.util.List<ControlWorkingDocument> list(Object app,Object signal){throw new AssertionError();}
                public String name(){throw new AssertionError();}
                public interface Reader<T>{T read(NativePackage file)throws Exception;}
                public <T> T read(Object app,Object signal,Reader<T> action){throw new AssertionError();}
            }"""
    }
    subprocess.run([*compile_dialog(tmp_path, boundary), "com.asterion.control.RunDialogTest"],
                   check=True, timeout=20)


UI = {
    "android.content.Context": """package android.content;
        public class Context {
            public final java.util.concurrent.BlockingQueue<Runnable> replies=new java.util.concurrent.LinkedBlockingQueue<>();
            public Context getApplicationContext(){return this;}
            public void runOnUiThread(Runnable r){replies.add(r);}
            public Context getResources(){return this;}
            public Context getDisplayMetrics(){return this;}
            public float density=1;
        }""",
    "android.os.CancellationSignal": """package android.os;
        public class CancellationSignal {
            private volatile boolean cancelled;
            public void cancel(){cancelled=true;}
            public boolean isCanceled(){return cancelled;}
            public void throwIfCanceled(){if(cancelled)throw new java.util.concurrent.CancellationException();}
        }""",
    "android.text.InputType": """package android.text;
        public class InputType {
            public static int TYPE_CLASS_NUMBER=1,TYPE_NUMBER_FLAG_SIGNED=2,TYPE_CLASS_TEXT=4,
                TYPE_TEXT_FLAG_MULTI_LINE=8,TYPE_TEXT_FLAG_NO_SUGGESTIONS=16;
        }""",
    "android.widget.LinearLayout": """package android.widget;
        public class LinearLayout {
            public final java.util.List<TextView> children=new java.util.ArrayList<>();
            public static final int VERTICAL=1;
            public LinearLayout(Object c){}
            public void setOrientation(int n){}
            public void setPadding(int a,int b,int c,int d){}
            public void addView(TextView view){children.add(view);}
        }""",
    "android.widget.ScrollView": """package android.widget;
        public class ScrollView {
            public LinearLayout body; public ScrollView(Object c){}
            public void addView(LinearLayout view){body=view;}
        }""",
    "android.widget.TextView": """package android.widget;
        public class TextView {
            public String text="";
            public TextView(Object c){}
            public void setText(String s){text=s;}
            public void setTextIsSelectable(boolean yes){}
            public void setTextSize(int n){}
        }""",
    "android.widget.EditText": """package android.widget;
        public class EditText extends TextView {
            public String error;
            public EditText(Object c){super(c);}
            public void setContentDescription(String s){}
            public void setHint(String text){}
            public void setInputType(int kind){}
            public String getText(){return text;}
            public void setError(String s){error=s;}
            public void requestFocus(){}
        }""",
    "android.widget.CheckBox": """package android.widget;
        public class CheckBox extends TextView {
            boolean checked;
            public CheckBox(Object c){super(c);}
            public void setChecked(boolean value){checked=value;}
            public boolean isChecked(){return checked;}
        }""",
    "android.app.AlertDialog": """package android.app;
        import android.widget.*;
        public class AlertDialog {
            public static final int BUTTON_POSITIVE=-1;
            public static AlertDialog last;
            public String title,message;
            public ScrollView view;
            public boolean showing;
            public interface Click {void run(AlertDialog dialog,int which);}
            public interface Tap {void run(Object v);}
            private java.util.function.Consumer<AlertDialog> dismissed;
            private Click positive,neutral,selected;
            public String[] labels;
            public void choose(int i){selected.run(this,i);dismiss();}
            public final Button button=new Button();
            public static class Button {
                Tap tap;public void setOnClickListener(Tap listener){tap=listener;}
                public void click(){tap.run(this);}
            }
            public Button getButton(int ignored){return button;}
            public boolean isShowing(){return showing;}
            public void setOnDismissListener(java.util.function.Consumer<AlertDialog> fn){dismissed=fn;}
            public void show(){showing=true;last=this;}
            public void dismiss(){if(showing){showing=false;dismissed.accept(this);}}
            public void positive(){positive.run(this,-1);dismiss();}
            public void neutral(){neutral.run(this,-3);dismiss();}
            public TextView field(int n){return view.body.children.get(n);}
            public static class Builder {
                final AlertDialog dialog=new AlertDialog();
                public Builder(Object owner){}
                public Builder setTitle(String s){dialog.title=s;return this;}
                public Builder setMessage(String s){dialog.message=s;return this;}
                public Builder setView(ScrollView v){dialog.view=v;return this;}
                public Builder setItems(String[] labels,Click action){dialog.labels=labels;dialog.selected=action;return this;}
                public Builder setPositiveButton(String label,Click action){dialog.positive=action;return this;}
                public Builder setNegativeButton(String label,Click action){return this;}
                public Builder setNeutralButton(String label,Click action){dialog.neutral=action;return this;}
                public AlertDialog create(){return dialog;}
            }
        }""",
    "org.asterion.runtime.DocumentPackage": """package org.asterion.runtime;
        import com.asterion.control.RunDialogTest;
        public class DocumentPackage implements AutoCloseable {
            final NativePackage file=new NativePackage();
            public static DocumentPackage openBounded(android.content.Context c,android.net.Uri uri,
                    long max,android.os.CancellationSignal stop){
                if(!"report".equals(uri.id())||max!=(64L<<20)||stop.isCanceled())throw new AssertionError();
                RunDialogTest.opens.incrementAndGet();return new DocumentPackage();
            }
            public NativePackage runtime(){return file;}
            public void close(){
                RunDialogTest.closes.incrementAndGet();
                if(RunDialogTest.cancelled.getCount()==0)RunDialogTest.retired.countDown();
            }
        }""",
    "org.asterion.runtime.NativePackage": """package org.asterion.runtime;
        import com.asterion.control.RunDialogTest;
        public class NativePackage {
            public String request(String text)throws Exception{return RunDialogTest.request(text);}
            public void cancel(){RunDialogTest.cancelled.countDown();}
        }""",
}

CASES = r"""
package com.asterion.control;
import android.content.Intent;
import android.net.Uri;
import android.app.AlertDialog;
import android.widget.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicInteger;
import static com.asterion.control.ControlFilesOperatorTest.*;
public final class RunDialogTest {
    static Sample sample;
    public static final AtomicInteger opens=new AtomicInteger(),closes=new AtomicInteger();
    public static final CountDownLatch cancelled=new CountDownLatch(1),started=new CountDownLatch(1),retired=new CountDownLatch(1);
    static volatile boolean hold;
    public static String request(String text)throws Exception{
        if(hold){started.countDown();check(cancelled.await(4,TimeUnit.SECONDS));}
        return sample.request(text);
    }
    static ControlFilesActivity owner=new ControlFilesActivity();
    static AlertDialog delivery()throws Exception{
        Runnable callback=owner.replies.poll(4,TimeUnit.SECONDS);check(callback!=null);callback.run();
        check(opens.get()==closes.get());return AlertDialog.last;
    }
    static void choose(){
        owner.actions.get("Run a calculation").run();
        AlertDialog sources=AlertDialog.last;
        if(sources==null||!sources.title.equals("Run a calculation")
            ||!java.util.Arrays.equals(sources.labels,new String[]{"Working documents","Device storage"}))
            throw new AssertionError("Private Working documents require an export before calculation");
        sources.choose(1);
        owner.onActivityResult(owner.request,-1,new Intent().setData(new Uri("content","provider","report",1)));
        check(AlertDialog.last.title.equals("Find calculations"));
    }
    public static void main(String[] args)throws Exception{
        owner.onCreate(null);sample=new Sample();choose();
        AlertDialog form=delivery();check(sample.runs==0&&form.title.equals("cost"));
        CheckBox active=(CheckBox)form.field(2);EditText units=(EditText)form.field(3);
        active.setChecked(true);units.setText("0.5");form.button.click();
        check(form.isShowing()&&units.error!=null&&sample.runs==0);
        units.setText("7");form.button.click();form.button.click();
        AlertDialog output=delivery();
        check(!form.isShowing()&&sample.runs==1&&opens.get()==2&&output.field(2).text.equals("7"));
        check(output.field(4).text.equals("active: true")&&output.field(5).text.equals("units: 7"));
        output.neutral();AlertDialog source=AlertDialog.last;
        check(source.field(2).text.equals(REV)&&source.field(4).text.equals(HASH));
        source.positive();AlertDialog.last.positive();
        AlertDialog restored=AlertDialog.last;
        check(((CheckBox)restored.field(2)).isChecked()&&restored.field(3).text.equals("7"));
        sample.state.put("revision",HASH);restored.button.click();
        check(delivery().message.contains("changed")&&sample.runs==1);
        AlertDialog.last.dismiss();
        sample=new Sample();choose();AlertDialog stale=delivery();
        ((CheckBox)stale.field(2)).setChecked(true);stale.field(3).setText("7");stale.button.click();
        Runnable late=owner.replies.poll(4,TimeUnit.SECONDS);check(late!=null);
        owner.providerThrew=true;late.run();check(AlertDialog.last.message.contains("access ended"));
        owner.providerThrew=false;AlertDialog.last.dismiss();
        choose();AlertDialog noGrant=delivery();
        owner.providerThrew=true;noGrant.button.click();
        check(AlertDialog.last.message.contains("access ended")&&sample.runs==1);
        owner.providerThrew=false;AlertDialog.last.dismiss();
        choose();Runnable afterStop=owner.replies.poll(4,TimeUnit.SECONDS);check(afterStop!=null);
        owner.stopForTest();afterStop.run();check(!AlertDialog.last.isShowing());
        hold=true;choose();check(started.await(4,TimeUnit.SECONDS));owner.stopForTest();
        check(cancelled.getCount()==0&&!AlertDialog.last.isShowing()&&retired.await(4,TimeUnit.SECONDS));
        hold=false;choose();check(delivery().title.equals("cost"));
        check(sample.runs==1&&owner.replies.isEmpty());owner.changing=true;owner.stopForTest();
        check(owner.onRetainNonConfigurationInstance()==null); // never carry a provider grant or its form
    }
}
"""
