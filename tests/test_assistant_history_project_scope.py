"""Execute the actual transient project selection and exact row filter."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[1]
JAVA=ROOT/'android/app/src/main/java/com/asterion/control'


def test_exact_history_project_scope(tmp_path):
    javac=shutil.which('javac')
    java=shutil.which('java')
    if not javac or not java:
        pytest.skip('JDK unavailable')
    harness=tmp_path/'HistoryScopeFixture.java'
    harness.write_text('''package com.asterion.control;
public class HistoryScopeFixture {
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        var all=AssistantHistoryScope.all();
        var alpha=AssistantHistoryScope.exact("Alpha");
        check(all.matches("Alpha Plus","Alpha", "alpha"));
        check(!alpha.matches("Alpha Plus","Alpha", "alpha"));
        check(!alpha.matches("alpha","Alpha", ""));
        check(!alpha.matches("Beta","Alpha", ""));
        check(alpha.matches("Alpha","Undelivered work", "undelivered"));
        check(!alpha.matches("Alpha","Ordinary chat", "undelivered"));
        check(alpha.newProject().equals("Alpha"));
        check(all.newProject().equals("General"));
        check(all.includes("Beta")&&alpha.includes("Alpha")&&!alpha.includes("Beta"));
        check(AssistantHistoryScope.initial("Alpha").equals(alpha));
        check(AssistantHistoryScope.initial("General").equals(all));
        check(AssistantHistoryScope.initial("*").equals(all));
        for(String invalid:new String[]{""," ","*","Alpha\\nBeta","a".repeat(81)}){
            try{AssistantHistoryScope.exact(invalid);throw new AssertionError("accepted invalid project");}
            catch(IllegalArgumentException expected){}
        }
        check(AssistantHistoryScope.exact("All projects").exact());
        check(!AssistantHistoryScope.exact("All projects").equals(all));
        System.out.println("Exact project filter, ordinary creation scope, and invalid scope rejection passed");
    }
}
''',encoding='utf-8')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(JAVA/'AssistantHistoryScope.java'),str(harness)],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.HistoryScopeFixture'],check=True)
    memory=(JAVA/'ControlAssistantMemory.java').read_text(encoding='utf-8')
    activity=(JAVA/'AssistantActivity.java').read_text(encoding='utf-8')
    assert 'if(scope.matches(project,title,term))' in memory
    assert memory.index('String title=saved.getString("title"),project=saved.getString("project");') < memory.index('if(scope.matches(project,title,term))')
    assert 'ControlAssistantMemory.searchHistory(this,query,after,scope)' in activity
    assert 'historyPage(query,previous.get(last),previous.subList(0,last),scope)' in activity
    assert 'java.util.Collections.unmodifiableList(visited),scope)' in activity
    assert 'historyPage(query,null,java.util.List.of(),nextScope)' in activity
    assert 'newConversation(scope,viewOwner)' in activity
    block=activity.split('private void newConversation(AssistantHistoryScope scope,',1)[1].split('private boolean managementCurrent(',1)[0]
    assert 'if(!managementCurrent(current)||!preserveBeforeSwitch())return;' in block
    assert 'new AssistantConversation();fresh.project=selected;' in block
    assert 'ControlAssistantPreferences.saveHistory(this)' in block
    assert block.index('ControlAssistantMemory.saveConversation(this,fresh)') < block.index('showConversation(fresh)')
    assert 'selected.project' in activity and '!scope.includes(selected.project)' in activity
    assert 'owner.pending' not in block and 'fork()' not in block and 'submit(' not in block
