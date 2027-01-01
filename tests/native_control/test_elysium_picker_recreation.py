"""Exercise Chat and Presence lifecycle routing with local picker boundary doubles."""
from pathlib import Path
import re
import shutil
import subprocess

import pytest

from test_elysium_character import DOUBLES, SRC


def recreation_host():
    chat = (SRC / "AssistantActivity.java").read_text(encoding="utf-8")
    workspace = (SRC / "ControlCognitionActivity.java").read_text(encoding="utf-8")

    def between(source, first, last):
        begin = source.index(first)
        return source[begin:source.index(last, begin)]

    def retention(source):
        # If an Activity has not implemented retention, run the base null handoff.
        found = re.search(r"    @Override public Object onRetainNonConfigurationInstance\(\)\{.*?\n    \}", source, re.S)
        return "" if found is None else found[0]

    chat_startup = between(chat, "    private void restoreSavedConversation(", "        if(!ControlAssistantPreferences.saveHistory(this))")
    chat_handoff = between(chat, "    private static final class HistoryHandoff {", "    private DeferredHistory pendingHistory;")
    chat_result = between(chat, "    @Override protected void onActivityResult(", "        if(AssistantTextAttachment.isPickerRequest")
    workspace_startup = between(workspace, "        characters.resumeLocalPickerAfterRecreation(", "        renderTabs();")
    workspace_result = between(workspace, "    @Override protected void onActivityResult(", "        if(requestCode>=IMPORT_SOURCE")
    return r"""package com.asterion.control;
import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import java.util.function.Supplier;

public final class ElysiumPickerRecreationHost {
    static final class Bundle {}
    static final class DeferredHistory {}
    static abstract class Owner extends Activity implements AutoCloseable {
        String notice="";
        Object retained;
        final ElysiumCharacterPicker picker=new ElysiumCharacterPicker(this,()->{},message->notice=message);
        Object getLastNonConfigurationInstance(){return retained;}
        public Object onRetainNonConfigurationInstance(){return null;}
        protected void onActivityResult(int request,int result,Intent data){}
        abstract void restore();
        void attach(Object previous){retained=previous;restore();retained=null;}
        void deliver(int result,Intent data){onActivityResult(ElysiumCharacterPicker.REQUEST,result,data);}
        public void close(){picker.destroy();}
    }
    static final class Chat extends Owner {
        private final ElysiumCharacterPicker landingCharacter=picker;
        private DeferredHistory pendingHistory;
        static class Session{final Object conversation=new Object();}
        static class AssistantArtifactEdit{boolean current(Object ignored){return true;}}
        static class Editor{boolean isShowing(){return false;}}
        final Session session=new Session();
        AssistantArtifactEdit activeArtifactEdit;Editor artifactEditor;boolean reopenArtifactEditor;
        boolean canRestore(DeferredHistory history){return false;}
        void observeHistory(DeferredHistory history){throw new AssertionError();}
        void restore(){restoreSavedConversation(new Bundle());}
""" + chat_startup + "}\n" + chat_handoff + retention(chat) + chat_result + r"""}
    }
    static final class Presence extends Owner {
        private final ElysiumCharacterPicker characters=picker;
        void restore(){
""" + workspace_startup + "}\n" + retention(workspace) + workspace_result + r"""}
    }
    private static void require(boolean passed,String failure){if(!passed)throw new AssertionError(failure);}
    private static void exercise(Supplier<Owner> factory,String name,boolean early){
        Intent pick=new Intent("synthetic result").setData(new Uri("content","local.documents"))
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        Object crossing;
        try(Owner previous=factory.get()){
            previous.attach(null);previous.picker.start();previous.picker.choose();
            require(previous.launches==1,name+": owner launch missing");
            previous.picker.stop();
            crossing=previous.onRetainNonConfigurationInstance();
        }
        try(Owner intermediate=factory.get()){
            intermediate.attach(crossing);intermediate.picker.start();intermediate.picker.stop();
            crossing=intermediate.onRetainNonConfigurationInstance();
        }
        try(Owner next=factory.get()){
            next.attach(crossing);next.allowed=false;
            if(!early)next.picker.start();
            next.deliver(Activity.RESULT_OK,pick);next.deliver(0,null);
            if(early)require(next.permissionChecks==0&&next.resolver.opens==0&&next.notice.isEmpty(),
                name+": background result triggered access");
            if(early)next.picker.start();
            require(next.permissionChecks==1&&!next.notice.isEmpty(),
                name+": replacement Activity dropped the selected document instead of checking its current grant");
            require(next.launches==0&&next.resolver.opens==0&&!next.picker.busy(),
                name+": revoked file crossed the grant boundary or the picker reopened");
            next.deliver(Activity.RESULT_OK,pick);
            require(next.permissionChecks==1,name+": callback was accepted twice");
            next.picker.choose();
            require(next.launches==1,name+": completed picker prevented another selection");
        }
        for(Object stale:new Object[]{null,crossing})try(Owner unarmed=factory.get()){
            unarmed.attach(stale);unarmed.picker.start();unarmed.deliver(Activity.RESULT_OK,pick);
            require(unarmed.permissionChecks==0&&unarmed.resolver.opens==0,
                name+": cold launch or re-used handoff accepted an unsolicited selection");
        }
    }
    public static void main(String[] args){
        boolean early=args[1].equals("before-start");
        switch(args[0]){
            case "Chat" -> exercise(Chat::new,"Chat",early);
            case "Presence" -> exercise(Presence::new,"Presence",early);
            default -> throw new AssertionError(args[0]);
        }
    }
}
"""


@pytest.fixture(scope="module")
def recreation_command(tmp_path_factory):
    java, javac = shutil.which("java"), shutil.which("javac")
    if not java or not javac:
        pytest.skip("JDK 17+ required")
    tmp_path: Path = tmp_path_factory.mktemp("elysium-recreation")
    doubles = dict(DOUBLES)
    doubles["android/app/Activity.java"] = doubles["android/app/Activity.java"].replace(
        "public int checkUriPermission", "public int permissionChecks; public int checkUriPermission"
    ).replace("return flags==1", "permissionChecks++;return flags==1")
    doubles["com/asterion/control/ElysiumPickerRecreationHost.java"] = recreation_host()
    files = []
    for relative, source in doubles.items():
        file = tmp_path / relative
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(source, encoding="utf-8")
        files.append(file)
    files.extend(SRC / f"{name}.java" for name in (
        "ElysiumCharacter", "ElysiumCharacterPicker",
    ))
    subprocess.run([javac, "--release", "17", "-d", tmp_path, *files], check=True, timeout=30)
    return [java, "-cp", tmp_path, "com.asterion.control.ElysiumPickerRecreationHost"]


@pytest.mark.parametrize("surface", ["Chat", "Presence"])
@pytest.mark.parametrize("delivery", ["before-start", "after-start"])
def test_in_flight_local_character_selection_returns_to_recreated_screen(recreation_command, surface, delivery):
    subprocess.run([*recreation_command, surface, delivery], check=True, timeout=10)
