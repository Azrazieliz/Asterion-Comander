"""Exercise the actual memory detail binding against an encrypted synthetic store."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_original_evidence_keeps_exact_selected_passages(tmp_path):
    java, javac = shutil.which("java"), shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not javac or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    code = (SRC / "ControlCognitionActivity.java").read_text()
    details = code[code.index("    private void memoryDetails("):code.index("    private void searchMemory(")]
    preview = code[code.index("    static String memoryPreview("):code.index("    static final class MemoryPage {")]
    presentation = code[code.index("    private static String trim("):
                        code.index("\n", code.index("    private static String human(")) + 1]
    disclosed = code[code.index("        private static boolean disclosed("):
                     code.index("        private static boolean current(JSONObject row)")]
    host = tmp_path / "DetailsHost.java"
    host.write_text(r"""package com.asterion.control;
import java.io.File;
import java.util.*;
import javax.crypto.KeyGenerator;
import org.json.*;

final class DetailsHost {
    JSONObject state;
    final ArrayList<String> labels=new ArrayList<>();
    static class DesignSystem {static final int TEXT=1,MUTED=2;}
    static class TextView {void setTextIsSelectable(boolean yes){}}
    static class LinearLayout {void addView(Object view){}}
    static class ScrollView extends LinearLayout {ScrollView(Object owner){}}
    static class AlertDialog {
        void dismiss(){}
        static class Builder {
            Builder(Object owner){}
            Builder setTitle(String s){return this;}
            Builder setView(Object v){return this;}
            Builder setMessage(String s){return this;}
            Builder setNegativeButton(String s,Object action){return this;}
            Builder setPositiveButton(String s,java.util.function.BiConsumer<Object,Integer> action){return this;}
            AlertDialog create(){return new AlertDialog();}
            void show(){throw new AssertionError();}
        }
    }
    LinearLayout form(){return new LinearLayout();}
    void gap(Object parent,int size){}
    static String summary(Object o,int n){
        String rendered=ControlCognitivePresentation.render(o,n);
        if(rendered==null)throw new AssertionError("unexpected untyped summary");
        return trim(rendered,n);
    }
    TextView text(String s,int size,int style,boolean bold){labels.add(s);return new TextView();}
    Object button(String s,Runnable action){labels.add(s);return null;}
    void track(AlertDialog dialog){}
    void showEvidence(String t,Object row){throw new AssertionError();}
    final Map<AlertDialog,Object> evidenceDialogs=Map.of();
    JSONArray memoryMatches;
    void toast(String message){throw new AssertionError();}
    void refresh(){throw new AssertionError();}
    final DetailsHost runtime=this;
    JSONObject execute(JSONObject request){throw new AssertionError();}
    void perform(java.util.concurrent.Callable<JSONObject> f,java.util.function.Consumer<JSONObject> g){throw new AssertionError();}
    static class MemoryLinks {
""" + disclosed + "    }\n" + presentation + preview + details + r"""
    static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    String render(JSONObject state,JSONObject row)throws Exception{
        this.state=state;labels.clear();
        String before=state.toString(),receipt=row.toString();
        memoryDetails("Fixture",row);
        check(before.equals(state.toString())&&receipt.equals(row.toString()),"mutated state or export receipt");
        check(labels.contains("Project · "+row.getString("project")),"detail view lost project identity");
        check(labels.contains("Original evidence")&&labels.contains("Exact provenance evidence"),"missing evidence");
        return String.join("\n",labels.subList(labels.indexOf("Original evidence")+1,labels.size()));
    }
    static final String A="🙂 first cited passage",B="第二の抜粋";
    static JSONObject span(String id,int start,int length)throws Exception{
        return new JSONObject().put("id",id).put("project","Synthetic").put("sourceSpan",
            new JSONObject().put("source_id","doc").put("start",start).put("end",start+length));
    }
    static JSONObject recall(ControlCognitiveStore store,String query)throws Exception{
        return store.recall(query,"Synthetic",1).getJSONObject(0);
    }
    public static void main(String[] args)throws Exception{
        var key=KeyGenerator.getInstance("AES").generateKey();
        var store=new ControlCognitiveStore(new File(args[0]),key);
        String scope="project:Synthetic",original="unrelated ".repeat(1638)+"xx"+A+" unsourced middle "+B;
        store.apply("source.put",new JSONObject().put("id","doc").put("project","Synthetic")
            .put("kind","project").put("text",original).put("title","Book").put("revision","R2"),scope);
        store.apply("memory.put",span("a",original.indexOf(A),A.length()),scope);
        store.apply("memory.put",span("b",original.indexOf(B),B.length()),scope);
        JSONObject broad=new JSONObject().put("source_ids",new JSONArray().put("doc"));
        JSONObject narrow=new JSONObject().put("record_ids",new JSONArray().put("a").put("b"));
        for(String mode:new String[]{"broad","before","after","indirect"}){
            JSONArray paths=new JSONArray();
            if(mode.equals("before"))paths.put(narrow);
            if(!mode.equals("indirect"))paths.put(broad);
            if(mode.equals("after")||mode.equals("indirect"))paths.put(narrow);
            store.apply("memory.put",new JSONObject().put("id",mode).put("project","Synthetic")
                .put("text",mode).put("supports",paths),scope);
        }
        store=new ControlCognitiveStore(new File(args[0]),key);
        DetailsHost host=new DetailsHost();
        JSONObject snapshot=store.snapshot();
        JSONObject directRow=recall(store,"cited"),note=recall(store,"broad");
        check(directRow.getString("subject").startsWith("source:doc:")&&note.getString("subject").startsWith("note:"),
            "expected original generated subjects");
        check(MemoryHeading.from(directRow).title().equals("Cited passage")
            &&MemoryHeading.from(note).title().equals("Retained note"),"storage identity used as heading");
        for(String project:new String[]{"General","Other"}){
            store.apply("source.put",new JSONObject().put("id",project).put("project",project)
                .put("kind","project").put("text","equal observation"),"project:"+project);
            store.apply("world.observe",new JSONObject().put("project",project).put("text","equal observation")
                .put("source_ids",new JSONArray().put(project)),"project:"+project);
        }
        JSONArray found=store.recall("observation","Other",10);
        check(found.length()==2,"missing same-content project pair");
        MemoryHeading one=MemoryHeading.from(found.getJSONObject(0)),two=MemoryHeading.from(found.getJSONObject(1));
        check(one.title().equals("World knowledge")&&two.title().equals(one.title())
            &&Set.of(one.project(),two.project()).equals(Set.of("Project · General","Project · Other")),
            "indistinguishable records in project scope");
        check(one.forgetMessage().startsWith(one.project()+"\n\n")
            &&!one.forgetMessage().equals(two.forgetMessage()),"ambiguous project confirmation");
        JSONObject owner=new JSONObject(note.toString()).put("title","source: my project");
        check(MemoryHeading.from(owner).title().equals("source: my project"),"overwrote authored title");
        owner.remove("title");
        for(String subject:new String[]{"source: my project","note: experiment","December plan"}){
            owner.put("subject",subject).put("predicate","delivery_method");
            check(MemoryHeading.from(owner).title().equals(subject+" · Delivery method"),"lost authored subject");
        }
        check(MemoryHeading.from(new JSONObject(directRow.toString()).put("subject","source:doc:0:1"))
            .title().equals("source:doc:0:1"),"guessed source identity from the prefix alone");
        for(String mode:new String[]{"before","after","indirect"}){
            JSONObject row=recall(store,mode);
            check(row.getJSONObject("evidence").getJSONObject("doc").getJSONArray("passages").length()==2,
                "store did not return both excerpts");
            String text=host.render(snapshot,row);
            check(!text.contains("unrelated")&&!text.contains("unsourced middle"),"expanded the original instead of "+mode+" excerpts");
            check(text.indexOf(A)>=0&&text.indexOf(B)>text.indexOf(A)&&text.lastIndexOf(A)==text.indexOf(A),
                "lost or duplicated distinct excerpts: "+mode);
            check(text.contains("Book")&&text.contains("Revision: R2")
                &&text.contains("Delete source & dependent knowledge"),"lost existing metadata or controls");
        }
        String broadText=host.render(snapshot,recall(store,"broad"));
        check(broadText.contains("unrelated")&&broadText.length()<8500,"changed uncited whole-source preview");
        for(JSONObject direct:new JSONObject[]{snapshot.getJSONArray("memory").getJSONObject(0),recall(store,"cited")}){
            String text=host.render(snapshot,direct);
            check(text.contains(A)&&!text.contains("unrelated")&&!text.contains(B),"lost a directly cited passage");
        }
        for(String field:new String[]{"content_identity","source_sha256","text","start","revoked","absent","marker","parts"}){
            JSONObject changed=new JSONObject(snapshot.toString()),row=recall(store,"after");
            JSONObject receipt=row.getJSONObject("evidence").getJSONObject("doc");
            JSONObject part=receipt.getJSONArray("passages").getJSONObject(1);
            switch(field){
                case "content_identity" -> receipt.put(field,"other");
                case "marker" -> receipt.remove("text_is_passage");
                case "parts" -> receipt.put("passages",new JSONArray());
                case "text" -> part.put(field,"unverified");
                case "start","source_sha256" -> part.getJSONObject("sourceSpan").put(field,"bad");
                case "revoked" -> changed.getJSONObject("sources").getJSONObject("doc").put(field,true);
                case "absent" -> changed.getJSONObject("sources").remove("doc");
            }
            String text=host.render(changed,row);
            check(!text.contains("unrelated")&&!text.contains("unverified")&&!text.contains(B)
                &&text.contains("unavailable"),"expanded or mislabeled unverified excerpt: "+field);
        }
        String prefix="clip"+"x".repeat(8000-"Cited passage\n".length()-5);
        String longText=prefix+"🙂end";
        store.apply("source.put",new JSONObject().put("id","long-doc").put("project","Synthetic")
            .put("kind","project").put("text",longText),scope);
        JSONObject large=span("long",0,longText.length());
        large.getJSONObject("sourceSpan").put("source_id","long-doc");
        store.apply("memory.put",large,scope);
        String clipped=host.render(store.snapshot(),recall(store,prefix));
        check(clipped.contains(prefix+"\n…")&&!clipped.contains("\ud83d")&&clipped.length()<8500,
            "split a supplementary character at the preview boundary or omitted the truncation notice");

        JSONObject rejected=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
            .put("reason","reasoning_checkpoint_invalid").put("objectiveComplete",false).put("answer","not_verified");
        JSONObject typed=new JSONObject().put("schema","asterion.control.exact-linear-result/1").put("status","unique")
            .put("names",new JSONArray().put("x")).put("particular",new JSONArray().put("7/9"));
        for(JSONObject value:new JSONObject[]{rejected,typed}){
            String id=value==rejected?"rejected":"exact";
            store.apply("memory.put",new JSONObject().put("id",id).put("project","Synthetic").put("value",value)
                .put("subject",id).put("source_ids",new JSONArray().put("doc")),scope);
            JSONObject row=recall(store,id);
            check(row.getBoolean("textGeneratedFromValue")&&row.getString("text").startsWith("{"),"not a generated fixture");
            host.render(store.snapshot(),row);
            check(host.labels.get(0).equals(ControlCognitivePresentation.render(value,12000))
                &&!host.labels.get(0).contains("not_verified"),"details bypassed typed result qualification: "+id);
            row.remove("textGeneratedFromValue");
            host.render(store.snapshot(),row);
            check(host.labels.get(0).equals(row.getString("text")),"guessed an explicit JSON value was generated");
        }
        store.apply("memory.put",new JSONObject().put("id","derived").put("project","Synthetic")
            .put("text","derived").put("record_ids",new JSONArray().put("rejected")),scope);
        String indirect=host.render(store.snapshot(),recall(store,"derived"));
        check(!indirect.contains("not_verified")&&indirect.contains("Reasoning result rejected"),
            "supporting record exposed a rejected verdict");

        String largeText="a".repeat(999)+"🙂"+"b".repeat(6998)+"🙂"+"c".repeat(3998)+"🙂"+"z".repeat(54535);
        store.apply("source.put",new JSONObject().put("id","large-doc").put("project","Synthetic")
            .put("kind","project").put("text",largeText),scope);
        JSONObject longRow=span("large-row",0,largeText.length()).put("subject","lengthcheck");
        longRow.getJSONObject("sourceSpan").put("source_id","large-doc");
        store.apply("memory.put",longRow,scope);
        JSONObject selected=recall(store,"lengthcheck");
        host.render(store.snapshot(),selected);
        String body=host.labels.get(0),card=memoryPreview(selected);
        check(card.startsWith(largeText.substring(0,999)+"\n…")&&body.startsWith(largeText.substring(0,11999)+"\n…")
            &&body.length()<12100&&selected.getString("text").equals(largeText),
            "unbounded detail body, split surrogate, or lost full receipt");
        store.apply("memory.put",new JSONObject().put("id","whole").put("project","Synthetic")
            .put("text","whole").put("source_ids",new JSONArray().put("large-doc")),scope);
        check(host.render(store.snapshot(),recall(store,"whole")).contains(largeText.substring(0,7999)+"\n…"),
            "whole-source preview split a surrogate");
    }
}
""", encoding="utf-8")
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", str(tmp_path),
                    str(SRC / "ControlCognitiveStore.java"), str(SRC / "ControlAcceptedMechanisms.java"), str(SRC / "ControlAffect.java"),
                    str(SRC / "ControlCognitivePresentation.java"), str(host)], check=True, timeout=60)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.DetailsHost",
                    str(tmp_path / "synthetic")], check=True, timeout=60)
