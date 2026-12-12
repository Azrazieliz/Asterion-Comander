"""Offline owner input and correction flow. No captured source or Android service is opened."""
from pathlib import Path
import shutil
import subprocess

import pytest


def test_research_comparison_keeps_checks_and_term_until_valid(tmp_path):
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime:
        pytest.skip("JDK required")
    java = Path(__file__).resolve().parents[1] / "android/app/src/main/java/com/asterion/control"
    source = (java / "BrowserResearchActivity.java").read_text(encoding="utf-8")
    # Compile through the real validation boundary. Replace source I/O with an identity receipt.
    dialogs = source[source.index("private void compare(){"):source.index('status.setText("Reading exact captured evidence')]
    program = r"""
import java.util.*;
class ResearchInput {
    record JSONObject(int slot){ String optString(String k){return "Sample "+slot;} }
    static class JSONArray {
        final List<JSONObject> rows=new ArrayList<>();
        int length(){return rows.size();}
        JSONObject optJSONObject(int i){return rows.get(i);}
    }
    static class EditText {
        String text="",error;
        boolean saved=true;
        EditText(ResearchInput app){}
        void setSingleLine(boolean b){}
        void setHint(String h){}
        void setSaveEnabled(boolean b){saved=b;}
        String getText(){return text;}
        void setError(String e){error=e;}
        void requestFocus(){}
    }
    interface Click {void run(AlertDialog d,int which);}
    interface Choice {void run(AlertDialog d,int index,boolean checked);}
    static class AlertDialog {
        static final int BUTTON_POSITIVE=-1;
        boolean visible=true;
        String title;
        Click positive;
        Choice check;
        EditText term;
        java.util.function.Consumer<Object> custom;
        boolean isShowing(){return visible;}
        void dismiss(){visible=false;}
        void setTitle(String s){title=s;}
        AlertDialog getButton(int ignored){return this;}
        void setOnClickListener(java.util.function.Consumer<Object> listener){custom=listener;}
        void press(){
            if(!visible)throw new AssertionError("Dialog already closed");
            // Builder's standard button closes after the listener, even if it returned early.
            if(custom!=null)custom.accept(this);
            else {if(positive!=null)positive.run(this,BUTTON_POSITIVE);dismiss();}
        }
        static class Builder {
            ResearchInput app;AlertDialog next=new AlertDialog();
            Builder(ResearchInput app){this.app=app;}
            Builder setTitle(String s){next.title=s;return this;}
            Builder setMultiChoiceItems(String[] labels,boolean[] checked,Choice listener){next.check=listener;return this;}
            Builder setPositiveButton(String label,Click listener){next.positive=listener;return this;}
            Builder setNegativeButton(String label,Click listener){return this;}
            Builder setView(EditText term){next.term=term;return this;}
            AlertDialog show(){app.current=next;return next;}
        }
    }
    static final List<String> failed=new ArrayList<>();
    AlertDialog current;
    ResearchInput status=this;
    JSONArray sources=new JSONArray();
    boolean alive=true;
    boolean isFinishing(){return !alive;}
    void setText(String message){}
    String receipt;
""" + dialogs + r"""
        if(receipt!=null)throw new AssertionError("Duplicate comparison");
        for(int i=0;i<selected.size();i++)if(!citations.get(i).equals("S"+selected.get(i).slot()))
            throw new AssertionError("Selection order changed");
        receipt=String.join(",",citations)+":"+term;
    }
    void check(String mode){
        for(int i=1;i<=5;i++)sources.rows.add(new JSONObject(i));
        compare();AlertDialog picker=current;
        picker.check.run(picker,1,true);
        if(mode.equals("one")||mode.equals("five")){
            if(mode.equals("five"))for(int i=0;i<5;i++)picker.check.run(picker,i,true);
            picker.press();
            if(!picker.visible||picker!=current||receipt!=null){failed.add(mode+" lost selection");return;}
            if(mode.equals("five"))for(int i:new int[]{0,2,4})picker.check.run(picker,i,false);
        }
        picker.check.run(picker,3,true);
        if(mode.equals("four"))for(int i:new int[]{0,4})picker.check.run(picker,i,true);
        picker.press();AlertDialog editor=current;
        if(picker.visible||editor==picker||editor.term.saved||receipt!=null)throw new AssertionError(mode+" handoff");
        String invalid=switch(mode){
            case "blank"->"   ";
            case "long"->"a".repeat(121);
            case "control"->"two\twords";
            default->null;
        };
        if(invalid!=null){
            editor.term.text=invalid;editor.press();
            if(!editor.visible||editor!=current||!invalid.equals(editor.term.text)||editor.term.error==null||receipt!=null){
                failed.add(mode+" lost comparison");return;
            }
        }
        if(mode.equals("cancel")){editor.dismiss();if(receipt!=null)throw new AssertionError(mode);return;}
        String value=mode.equals("limit")?"b".repeat(120):"reader";
        editor.term.text="  "+value+"  ";editor.press();
        String expected=(mode.equals("four")?"S1,S2,S4,S5":"S2,S4")+":"+value;
        if(editor.visible||!expected.equals(receipt))throw new AssertionError(mode+" "+receipt);
    }
    public static void main(String[] args){
        for(String mode:List.of("one","five","blank","long","control","limit","four","cancel","plain"))
            new ResearchInput().check(mode);
        if(!failed.isEmpty())throw new AssertionError(failed);
    }
}
"""
    fixture = tmp_path / "ResearchInput.java"
    fixture.write_text(program, encoding="utf-8")
    subprocess.run([compiler, "-encoding", "UTF-8", "-d", tmp_path, fixture], check=True, timeout=30)
    subprocess.run([runtime, "-cp", tmp_path, "ResearchInput"], check=True, timeout=15)
