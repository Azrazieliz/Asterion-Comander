"""Private document chooser against temporary Linux files, not a live Android application.

Only the test's own three read-only descriptors are passed to Java. Android stat
and descriptor wrappers are doubles over the real temporary file metadata. The
dialog's SDK requests use the same inert typed sample as the foreground checks.
The separate C ABI test reopens an actual generated WP09 v2 file via descriptors.
"""
import contextlib
import os
from pathlib import Path
import subprocess
import sys

import pytest

from test_control_files_run_dialog import FILES, UI, compile_dialog

WORKING = FILES.parents[3] / "org/asterion/runtime/ControlWorkingDocument.java"


@pytest.mark.skipif(sys.platform != "linux", reason="Uses only temporary Linux descriptor projections")
def test_private_chooser(tmp_path):
    runner = compile_dialog(tmp_path / "host", BOUNDARY, [WORKING])
    root = tmp_path / "private"
    folder = root / "asterion-documents"
    folder.mkdir(parents=True)
    file = folder / "Estimate.astk"
    original = b"private sample, inert document boundary"
    file.write_bytes(original)
    nested = folder / "nested"
    nested.mkdir()
    (nested / "deep.astk").write_bytes(original)
    (folder / "Empty.astk").touch()
    (folder / "Excluded.astmodel").write_bytes(original)
    (folder / "ordinary.txt").write_bytes(original)
    (folder / "Link.astk").symlink_to(file)
    outside = tmp_path / "outside.asterion"
    outside.write_bytes(b"not in workspace")
    (folder / "External.asterion").symlink_to(outside)
    (folder / "Alias.astk").hardlink_to(outside)
    (folder / "directory.asterion").mkdir()
    os.mkfifo(folder / "pipe.astk")
    with contextlib.ExitStack() as stack:
        fds = []
        for path in (root, folder, file):
            fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
            stack.callback(os.close, fd)
            fds.append(fd)
        subprocess.run([*runner, f"-Dworkspace={root}", f"-Downer={os.getuid()}",
                        f"-Dparent={fds[0]}", f"-Dfolder={fds[1]}", f"-Ddocument={fds[2]}",
                        "com.asterion.control.WorkingTest"], pass_fds=fds, check=True, timeout=20)
    assert file.read_bytes() == original and outside.read_bytes() == b"not in workspace"
    assert set(root.iterdir()) == {folder}
    assert sorted(p.name for p in folder.iterdir()) == sorted((
        "Estimate.astk", "nested", "Empty.astk", "Excluded.astmodel", "ordinary.txt",
        "Link.astk", "External.asterion", "Alias.astk", "directory.asterion", "pipe.astk"))


BOUNDARY = {
    "android.content.Context": UI["android.content.Context"].replace("public float density=1;",
        'public float density=1;public java.io.File getFilesDir(){return new java.io.File(System.getProperty("workspace"));}'),
    "android.os.Process": """package android.os;
        public class Process {
            public static int myPid(){return 42;}
            public static int myUid(){return Integer.getInteger("owner");}
        }""",
    "android.system.OsConstants": """package android.system;
        public class OsConstants {
            public static final int O_RDONLY=1,O_CLOEXEC=2,O_NOFOLLOW=4,O_NONBLOCK=8,ENOENT=2;
            public static boolean S_ISDIR(int mode){return (mode&0170000)==0040000;}
            public static boolean S_ISREG(int mode){return (mode&0170000)==0100000;}
        }""",
    "android.system.ErrnoException": """package android.system;
        public class ErrnoException extends Exception {
            public final int errno;ErrnoException(int n){errno=n;}
        }""",
    "android.system.StructStat": """package android.system;
        import java.nio.file.*;
        public class StructStat {
            public static class Times {
                public long tv_sec,tv_nsec;
                Times(Object time){
                    var stamp=((java.nio.file.attribute.FileTime)time).toInstant();
                    tv_sec=stamp.getEpochSecond();tv_nsec=stamp.getNano();
                }
            }
            public int st_mode,st_uid;public long st_size,st_dev,st_ino,st_nlink;
            public Times st_mtim,st_ctim;
            StructStat(Path path,LinkOption... options)throws ErrnoException{
                try{
                    var x=Files.readAttributes(path,"unix:dev,ino,size,nlink,mode,uid,lastModifiedTime,ctime",options);
                    st_dev=(long)x.get("dev");st_ino=(long)x.get("ino");st_size=(long)x.get("size");
                    st_nlink=(int)x.get("nlink");st_mode=(int)x.get("mode");st_uid=(int)x.get("uid");
                    st_mtim=new Times(x.get("lastModifiedTime"));st_ctim=new Times(x.get("ctime"));
                }catch(NoSuchFileException absent){throw new ErrnoException(2);}
                catch(java.io.IOException failure){throw new AssertionError(failure);}
            }
        }""",
    "android.system.Os": """package android.system;
        import java.io.*;
        import java.nio.file.*;
        public class Os {
            public static final java.util.Map<FileDescriptor,Integer> active=new java.util.concurrent.ConcurrentHashMap<>();
            public static StructStat lstat(String path)throws ErrnoException{
                return new StructStat(Path.of(path),LinkOption.NOFOLLOW_LINKS);
            }
            public static StructStat fstat(FileDescriptor fd)throws ErrnoException{
                return new StructStat(Path.of("/proc/self/fd/"+active.get(fd)));
            }
            public static FileDescriptor open(String path,int flags,int mode)throws ErrnoException{
                if(flags!=15||mode!=0||Files.isSymbolicLink(Path.of(path)))throw new AssertionError("Unpinned input");
                int parent=Integer.getInteger("parent"),folder=Integer.getInteger("folder");
                int actual=path.equals(System.getProperty("workspace"))?parent:
                    path.equals("/proc/self/fd/"+parent+"/asterion-documents")?folder:
                    path.equals("/proc/self/fd/"+folder+"/Estimate.astk")?Integer.getInteger("document"):-1;
                if(actual<0)throw new AssertionError("Opened an unselected file");
                FileDescriptor fd=new FileDescriptor();active.put(fd,actual);return fd;
            }
            public static void close(FileDescriptor fd){
                if(active.remove(fd)==null)throw new AssertionError();
                if(active.isEmpty())com.asterion.control.WorkingTest.drained();
            }
        }""",
    "android.os.ParcelFileDescriptor": """package android.os;
        import android.system.Os;
        import java.io.*;
        public class ParcelFileDescriptor implements Closeable {
            final FileDescriptor copy=new FileDescriptor();
            public int getFd(){return Os.active.get(copy);}
            public FileDescriptor getFileDescriptor(){return copy;}
            public static ParcelFileDescriptor dup(FileDescriptor fd){
                var held=new ParcelFileDescriptor();Os.active.put(held.copy,Os.active.get(fd));return held;
            }
            public void close(){Os.close(copy);}
        }""",
    "org.asterion.runtime.DocumentPackage": """package org.asterion.runtime;
        public class DocumentPackage implements AutoCloseable {
            public static DocumentPackage openBounded(Object context,Object uri,long max,Object stop){throw new AssertionError();}
            public NativePackage runtime(){throw new AssertionError();}
            public void close(){throw new AssertionError();}
        }""",
    "org.asterion.runtime.NativePackage": r"""package org.asterion.runtime;
        import com.asterion.control.WorkingTest;
        public class NativePackage implements AutoCloseable {
            static NativePackage openDescriptor(int fd,String options){
                if(fd!=Integer.getInteger("document")||!options.equals("{\"presentation\":false}"))
                    throw new AssertionError("Wrong descriptor or grants");
                WorkingTest.opens++;return new NativePackage();
            }
            public String request(String text)throws Exception{return WorkingTest.request(text);}
            public void cancel(){WorkingTest.cancelled.countDown();}
            public void close(){WorkingTest.closes++;}
        }""",
    "com.asterion.control.WorkingTest": r"""
package com.asterion.control;
import android.app.AlertDialog;
import android.widget.CheckBox;
import android.system.Os;
import java.nio.file.*;
import java.util.concurrent.*;
import static com.asterion.control.ControlFilesOperatorTest.*;
public final class WorkingTest {
    static Sample sample;
    public static volatile int opens,closes;
    static ControlFilesActivity owner=new ControlFilesActivity();
    static final Path folder=Path.of(System.getProperty("workspace"),"asterion-documents");
    static final Path source=folder.resolve("Estimate.astk"),hold=folder.resolveSibling("held");
    static volatile boolean replaceDuringRun,holdRun;
    public static final CountDownLatch cancelled=new CountDownLatch(1);
    static final CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1),closed=new CountDownLatch(1);
    public static void drained(){if(holdRun&&entered.getCount()==0)closed.countDown();}
    public static String request(String q)throws Exception{
        String answer=sample.request(q);
        if(holdRun&&new org.json.JSONObject(q).getString("method").equals("run")){
            entered.countDown();check(release.await(4,TimeUnit.SECONDS));
        }
        if(replaceDuringRun&&new org.json.JSONObject(q).getString("method").equals("run")){
            Files.move(source,hold);Files.createSymbolicLink(source,hold);
        }
        return answer;
    }
    static AlertDialog next()throws Exception{
        Runnable callback=owner.replies.poll(4,TimeUnit.SECONDS);check(callback!=null);callback.run();
        check(opens==closes&&Os.active.isEmpty()&&owner.launches==0);return AlertDialog.last;
    }
    static AlertDialog choose()throws Exception{
        owner.actions.get("Run a calculation").run();
        AlertDialog locations=AlertDialog.last;
        locations.choose(0);locations.choose(1);
        return next();
    }
    static AlertDialog form()throws Exception{
        AlertDialog choices=choose();check(choices.labels.length==1&&choices.labels[0].equals("Estimate.astk"));
        choices.choose(0);choices.choose(0);
        AlertDialog form=next();
        check(form.title.equals("cost")&&form.field(0).text.contains("Estimate.astk"));
        ((CheckBox)form.field(2)).setChecked(true);form.field(3).setText("7");return form;
    }
    static final android.os.Bundle state=new android.os.Bundle();
    static Object stopForRotation(){
        owner.changing=true;owner.onSaveInstanceState(state);owner.stopForTest();
        check(state.keySet().equals(java.util.Set.of("control.files.nextPicker")));
        Object held=owner.onRetainNonConfigurationInstance();owner.destroyed=true;
        check(owner.onRetainNonConfigurationInstance()==null);
        return held;
    }
    static void restart(Object previous){
        owner=new ControlFilesActivity();owner.previous=previous;owner.onCreate(state);
    }
    static void rotation()throws Exception{
        sample=new Sample();
        AlertDialog first=form();first.field(3).setText("-");
        Object held=stopForRotation();
        if(held==null)throw new AssertionError("Rotation discarded the private working form before Run");
        restart(held);first.button.click();
        AlertDialog resumed=next();
        check(resumed.title.equals("cost")&&resumed.field(3).text.equals("-"));
        check(((CheckBox)resumed.field(2)).isChecked()&&sample.runs==0);
        resumed.field(3).setText("7");resumed.button.click();check(next().field(2).text.equals("7"));
        check(sample.runs==1&&stopForRotation()==null);
        restart(held);check(!AlertDialog.last.isShowing()&&owner.replies.isEmpty());

        // Two rapid rotations while the verification callback is still queued.
        sample=new Sample();form();restart(stopForRotation());
        Runnable stale=owner.replies.poll(4,TimeUnit.SECONDS);check(stale!=null);
        Object again=stopForRotation();check(again!=null);restart(again);stale.run();
        AlertDialog fresh=next();check(fresh.field(3).text.equals("7")&&sample.runs==0);
        fresh.button.click();Runnable late=owner.replies.poll(4,TimeUnit.SECONDS);check(late!=null);
        check(stopForRotation()==null);restart(null);late.run();
        check(sample.runs==1&&!AlertDialog.last.isShowing()&&owner.replies.isEmpty());

        sample=new Sample();AlertDialog busy=form();holdRun=true;busy.button.click();
        check(entered.await(4,TimeUnit.SECONDS)&&stopForRotation()==null&&cancelled.getCount()==0);
        restart(null);release.countDown();check(closed.await(4,TimeUnit.SECONDS));holdRun=false;
        check(sample.runs==1&&owner.replies.isEmpty()&&!AlertDialog.last.isShowing());

        sample=new Sample();
        var op=sample.object.getJSONObject("value");
        op.getJSONObject("inputs").put("units","string");
        var body=op.getJSONObject("body");
        body.put("then",new org.json.JSONObject().put("op","length")
            .put("args",new org.json.JSONArray().put(body.getJSONObject("then"))));
        String text="  Août 🐈\n測定  ";
        AlertDialog raw=form();raw.field(3).setText(text);restart(stopForRotation());
        check(next().field(3).text.equals(text)&&sample.runs==0);AlertDialog.last.dismiss();

        sample=new Sample();form();Object prior=stopForRotation();
        sample.grants.getJSONObject("grants").put("edit",true);restart(prior);
        check(next().message.contains("read-only")&&sample.runs==0);AlertDialog.last.dismiss();
        sample=new Sample();form();prior=stopForRotation();
        sample.state.put("revision",HASH);restart(prior);
        check(next().message.contains("changed")&&sample.runs==0);AlertDialog.last.dismiss();
        sample=new Sample();form();prior=stopForRotation();
        Files.move(source,hold);Files.createSymbolicLink(source,hold);restart(prior);
        check(next().message.contains("changed")&&sample.runs==0);AlertDialog.last.dismiss();
        Files.delete(source);Files.move(hold,source);
        sample=new Sample();form();owner.stopForTest();check(owner.onRetainNonConfigurationInstance()==null);
    }
    public static void main(String[] args)throws Exception{
        owner.onCreate(null);sample=new Sample();
        AlertDialog first=form();check(opens==1);first.button.click();first.button.click();
        AlertDialog output=next();check(opens==2&&sample.runs==1&&output.field(2).text.equals("7"));
        output.neutral();check(AlertDialog.last.field(0).text.contains("Estimate.astk"));AlertDialog.last.dismiss();
        AlertDialog changed=form();
        Files.move(source,hold);Files.createSymbolicLink(source,hold);
        changed.button.click();check(next().message.contains("changed")&&opens==3&&sample.runs==1);
        AlertDialog.last.dismiss();Files.delete(source);Files.move(hold,source);
        AlertDialog during=form();replaceDuringRun=true;during.button.click();
        check(next().message.contains("changed")&&opens==5&&sample.runs==2);
        AlertDialog.last.dismiss();Files.delete(source);Files.move(hold,source);replaceDuringRun=false;
        Files.move(folder,hold);
        check(choose().message.contains("No saved")&&!Files.exists(folder));AlertDialog.last.dismiss();
        Files.createSymbolicLink(folder,hold);
        check(choose().message.contains("unavailable")&&opens==5);AlertDialog.last.dismiss();
        Files.delete(folder);Files.move(hold,folder);
        check(owner.replies.isEmpty()&&owner.launches==0&&Os.active.isEmpty());
        rotation();check(owner.replies.isEmpty()&&owner.launches==0&&Os.active.isEmpty());
    }
}"""
}
