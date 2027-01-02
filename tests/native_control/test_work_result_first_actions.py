'''Actual Work result action projection, independent of Android rendering.'''
from pathlib import Path
import shutil
import subprocess
import pytest


def test_work_result_first_actions(tmp_path):
    base = Path(__file__).resolve().parents[2]
    source = (base / 'android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java').read_text()
    start = source.index('    private record WorkChoice(')
    end = source.index('    private void addAction(WorkActions', start)
    action_class = source[start:end]
    result = source[source.index('    private void showResult(String title,Object value,WorkEvidence work,String preview,java.util.function.Consumer<AlertDialog> displayed)'):source.index('    record EvidencePreview')]
    assert 'row.evidence("Exact evidence"' in result
    assert 'row.evidence("Export result (JSON)"' in result
    assert 'row.bindResultOutput(outputs,dialog,sheet)' in result
    assert 'row.showResultDetails(dialog,sheet)' in result
    assert 'content.addView(row.view())' not in result
    assert result.index('content.addView(outputs)') < result.index('content.addView(result)')
    assert 'if(displayed!=null)displayed.accept(dialog)' in result
    assert 'actions.more("Task & request evidence",taskEvidence)' in source
    assert 'else actions.primary("Evidence",taskEvidence)' in source

    javac, java = shutil.which('javac'), shutil.which('java')
    if not javac or not java:
        pytest.skip('JDK unavailable')
    harness = r'''
import java.util.*;
import java.util.function.*;
class ControlCognitionActivity {
    boolean alive=true,started=true;
    final Map<AlertDialog,WorkEvidence> evidenceDialogs=new LinkedHashMap<>();
    AlertDialog latest;
    int notices, calls;
    static class WorkEvidence {}
    static class View {
        static final int GONE=8,VISIBLE=0;
        int visibility;
        void setVisibility(int v){visibility=v;}
        int getVisibility(){return visibility;}
    }
    static class TextView extends View {
        String label;
        Consumer<View> click;
        TextView(String label,Runnable action){this.label=label;click=v->action.run();}
        void setOnClickListener(Consumer<View> c){click=c;}
        void setText(String s){label=s;}
        String getText(){return label;}
        void setContentDescription(CharSequence s){}
        void click(){click.accept(this);}
    }
    static class LinearLayout extends View {
        static class LayoutParams {int topMargin;}
        List<View> children=new ArrayList<>();
        void addView(View v){children.add(v);}
        void addView(View v,LayoutParams p){addView(v);}
        int getChildCount(){return children.size();}
    }
    static class DesignSystem {
        static LinearLayout vertical(ControlCognitionActivity a){return new LinearLayout();}
    }
    static class AlertDialog {
        interface Choice {void select(AlertDialog d,int i);}
        boolean showing=true;
        String[] labels;
        Choice choice;
        boolean isShowing(){return showing;}
        static class Builder {
            AlertDialog result=new AlertDialog();
            Builder(ControlCognitionActivity a){}
            Builder setTitle(String s){return this;}
            Builder setItems(String[] labels,Choice choice){result.labels=labels;result.choice=choice;return this;}
            Builder setNegativeButton(String s,Choice c){return this;}
            AlertDialog create(){return result;}
        }
        void select(int i){choice.select(this,i);}
    }
    TextView button(String s,Runnable action){return new TextView(s,action);}
    int dp(int x){return x;}
    LinearLayout.LayoutParams lp(int a,int b){return new LinearLayout.LayoutParams();}
    void gap(LinearLayout container,int n){container.addView(new View());}
    void showNotice(String message){notices++;}
    void track(AlertDialog d,WorkEvidence sheet){evidenceDialogs.put(d,sheet);latest=d;}
''' + action_class + r'''
    void expect(boolean v){if(!v)throw new AssertionError();}
    void run(){
        WorkEvidence sheet=new WorkEvidence();
        AlertDialog parent=new AlertDialog();track(parent,sheet);
        boolean[] current={true};
        WorkActions row=new WorkActions(()->current[0]);
        LinearLayout outputs=new LinearLayout();
        row.evidence("Exact evidence",()->calls+=100);
        row.evidence("Export result (JSON)",()->calls+=200);
        row.more("Continue",()->calls+=300);
        row.bindResultOutput(outputs,parent,sheet);
        expect(outputs.getChildCount()==0);
        row.showResultDetails(parent,sheet);
        expect(Arrays.equals(latest.labels,new String[]{"Exact evidence","Export result (JSON)","Continue"}));
        expect(parent.showing);
        latest.select(2); expect(calls==300);
        WorkActions single=new WorkActions(()->current[0]);
        single.primary("Open artifact",()->calls+=1);
        outputs=new LinearLayout();single.bindResultOutput(outputs,parent,sheet);
        expect(outputs.getChildCount()==2);
        TextView open=(TextView)outputs.children.get(0);
        expect(open.label.equals("Open artifact"));open.click();expect(calls==301);
        WorkActions multi=new WorkActions(()->current[0]);
        multi.primary("Browse source",()->calls+=10);
        multi.primary("Export ZIP",()->calls+=20);
        multi.evidence("Exact evidence",()->calls+=100);
        outputs=new LinearLayout();multi.bindResultOutput(outputs,parent,sheet);
        expect(outputs.getChildCount()==2);
        TextView chooser=(TextView)outputs.children.get(0);
        expect(chooser.label.equals("Open or export output (2)"));chooser.click();
        expect(Arrays.equals(latest.labels,new String[]{"Browse source","Export ZIP"}));latest.select(1);expect(calls==321);
        multi.showResultDetails(parent,sheet);expect(Arrays.equals(latest.labels,new String[]{"Exact evidence"}));
        current[0]=false;latest.select(0);expect(calls==321&&notices==1);
        current[0]=true;multi.showResultDetails(parent,sheet);
        evidenceDialogs.remove(parent);latest.select(0);expect(calls==321&&notices==2);
        track(parent,sheet);parent.showing=false;open.click();expect(calls==321&&notices==3);
        parent.showing=true;started=false;open.click();expect(calls==321&&notices==4);
        System.out.println("actual Work result choice routing passed");
    }
    public static void main(String[] args){new ControlCognitionActivity().run();}
}
'''
    file = tmp_path / 'ControlCognitionActivity.java'
    file.write_text(harness)
    subprocess.run([javac,'-source','17','-target','17',str(file)],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'ControlCognitionActivity'],check=True)
