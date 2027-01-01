"""Owner edits must not mutate or masquerade as the original model artifact."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_owner_edited_artifact_copy_and_exact_export_binding(tmp_path):
    java, javac = shutil.which("java"), shutil.which("javac")
    if not java or not javac:
        pytest.skip("JDK required")
    json = tmp_path / "org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("package org.json; public class JSONObject {}")
    host = tmp_path/"ArtifactEditHost.java"
    host.write_text(r'''
package com.asterion.control;
import java.nio.charset.StandardCharsets;
import java.util.*;
import org.json.JSONObject;
final class AssistantNativeDocx{static final String MIME="application/vnd.openxmlformats-officedocument.wordprocessingml.document";}
final class AssistantConversation{
    final String id="conversation";
    String project="Control";
    final List<Message> messages=new ArrayList<>();
    static class Message{
        String role="assistant",state="completed",text="Original generated artifact";
        JSONObject nativeVisual,nativePublication;
    }
}
final class AssistantNativeOfficePublication{static boolean supports(JSONObject p){return false;}}
final class AssistantNativeVisualDocumentPublication{static boolean supports(JSONObject p){return false;}}
final class AssistantNativeSkillPublication{static boolean supports(JSONObject p){return false;}}
final class AssistantNativePublication{
    record Choice(String filename,String mime,String sha256,String receiptDigest){}
    static List<Choice> choices(AssistantConversation.Message source){return List.of();}
    static boolean exactCurrentArtifact(AssistantConversation.Message source,AssistantArtifact artifact){return true;}
}
class ArtifactEditHost{
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    static void denied(Runnable fn){try{fn.run();throw new AssertionError("Invalid edit admitted");}catch(IllegalArgumentException|IllegalStateException|SecurityException expected){}}
    public static void main(String[] args){
        AssistantConversation owner=new AssistantConversation();
        AssistantConversation.Message source=new AssistantConversation.Message();
        owner.messages.add(source);
        AssistantArtifact original=AssistantArtifact.create("python","print('é')\n");
        require(!original.ownerEdited);
        AssistantArtifactEdit edit=new AssistantArtifactEdit(owner,source,original);
        require(!edit.unsaved()&&edit.text().equals("print('é')\n"));
        String authored="  print('😀')\n\n";
        edit.replace(authored);AssistantArtifact copy=edit.copy();
        require(edit.unsaved()&&copy.ownerEdited&&copy.filename.equals("asterion-edited.py")&&copy.mime.equals(original.mime));
        require(Arrays.equals(copy.data(),authored.getBytes(StandardCharsets.UTF_8)));
        require(Arrays.equals(original.data(),"print('é')\n".getBytes(StandardCharsets.UTF_8)));
        byte[] incidental=copy.data();incidental[0]=42;require(copy.verified(authored.getBytes(StandardCharsets.UTF_8)));
        String draft=edit.appendTo("My existing draft",copy);
        require(draft.startsWith("My existing draft\n\nOwner-edited")&&draft.endsWith(authored)&&draft.contains(copy.digest()));
        require(source.text.equals("Original generated artifact"));
        edit.replace("Different later draft");edit.markPreserved(copy);require(edit.unsaved());
        denied(()->edit.appendTo("",copy));
        edit.replace(authored);edit.markPreserved(copy);require(!edit.unsaved());
        AssistantArtifactExport export=new AssistantArtifactExport();
        denied(()->export.open(owner,source,copy,true)); // edited bytes are never a native publication
        var attempt=export.open(owner,source,copy);
        require(attempt.belongsTo(owner)&&export.receiptFor(owner).contains("edited copy"));
        require(!export.confirmOutcome(attempt,AssistantArtifactExport.Outcome.VERIFIED));
        require(export.selectDestination(attempt,owner,true));
        require(export.confirmOutcome(attempt,AssistantArtifactExport.Outcome.VERIFIED));
        require(export.receiptFor(owner).contains("Owner-edited copy saved")&&export.receiptFor(owner).contains("Original answer unchanged"));
        var stale=export.open(owner,source,copy);owner.project="Other";
        require(!edit.current(owner)&&!stale.belongsTo(owner)&&!export.selectDestination(stale,owner,true));
        owner.project="Control";source.text="Revised answer";
        require(!edit.current(owner));owner.messages.clear();require(!edit.current(owner));
        edit.replace("");require(edit.copy().size()==0);
        edit.replace("\ud800");denied(edit::copy);
        edit.replace("x".repeat(262145));denied(edit::copy);
        System.out.println("Owner edited bytes, preserved original, draft continuation and stale/qualified export separation passed");
    }
}
''', encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(json/"JSONObject.java"),str(host),
        *(str(ROOT/name) for name in ("AssistantArtifact.java","AssistantArtifactEdit.java","AssistantArtifactExport.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ArtifactEditHost"],check=True)


def test_editor_uses_current_unsent_composer_and_original_export_owner():
    markdown=(ROOT/"AssistantMarkdown.java").read_text()
    activity=(ROOT/"AssistantActivity.java").read_text()
    assert 'revise.setOnClickListener(v->edit.accept(artifact))' in markdown
    assert 'artifact->editArtifact(c,m,artifact)' in activity
    editor=activity[activity.index("private void showArtifactEditor("):activity.index("private void exportArtifact(")]
    assert "composer.setText(next)" in editor and "edit.appendTo(previous,copy)" in editor
    assert "session.send" not in editor and "submit()" not in editor
    assert "exportArtifact(edit.owner,edit.source,copy,false)" in editor
    assert 'field.setSaveEnabled(false)' in editor and "IMPORTANT_FOR_AUTOFILL_NO" in editor


def test_source_authored_native_office_deliverables_reach_canonical_chat():
    native=Path(__file__).resolve().parents[2]/"native/control-intelligence/src/cognition/workspace/source_document_authoring.rs"
    native=native.read_text()
    delivery=(ROOT/"AssistantNativeOfficePublication.java").read_text()
    publication=(ROOT/"AssistantNativePublication.java").read_text()
    session=(ROOT/"AssistantSession.java").read_text()
    activity=(ROOT/"AssistantActivity.java").read_text()
    assert '"composition":"original-source-document-composition/1"' in native and '"generatedArtifacts":artifacts' in native
    assert 'AssistantNativeOfficePublication.fromResult(r,exactQuestion)' in publication
    assert 'AssistantNativePublication.bindToMessage(nativePublication,response)' in session
    assert 'AssistantNativeOfficePublication.selected(safe,selected)' in publication
    assert 'root.equals(grounding.opt("utteranceSource"))' in delivery
    assert 'digest.equals(NexusLibraryProtocol.hash(raw))' in delivery
    assert 'AssistantNativeDocx.exactSourceDocument(row,expected)' in delivery
    assert 'checkOfficePackage(raw,mime)' in delivery
    assert 'attempt.localOffice||attempt.localVisual||attempt.localSkill)intent.putExtra(Intent.EXTRA_LOCAL_ONLY,true)' in activity
    assert 'attempt.localOffice||attempt.localVisual||attempt.localSkill)valid=valid&&ControlPrivateLabSkill.portableLocalDestination' in activity
    assert 'attempt.artifact.verified(readback)' in activity
