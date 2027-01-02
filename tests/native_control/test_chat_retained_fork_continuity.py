'''Actual exact fork projection and retained source admission routing.'''
from pathlib import Path
import shutil
import subprocess
import pytest


def test_exact_retained_fork_prefix(tmp_path):
    base=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    session=(base/'AssistantSession.java').read_text()
    memory=(base/'ControlAssistantMemory.java').read_text()
    conversation=(base/'AssistantConversation.java').read_text()
    assert 'copy.forkOrigin=ControlForkContinuity.fork(project,id,copy.id,forkOrigin,copy.forkRows())' in conversation
    assert conversation.count('forkOrigin=ControlForkContinuity.truncate(forkOrigin,id,project,forkRows())')==2
    assert 'record.put("fork_origin"' in memory and 'out.forkOrigin=fork' in memory
    assert 'fork.current(out.id,out.project,out.forkRows(fork.prefixCount()))' in memory
    assert 'fork.current(conversation.id,conversation.project,conversation.forkRows(fork.prefixCount()))' in memory
    before=memory[memory.index('    static HistoricalOwnerSearch retainedForkOwnerEvidence('):memory.index('    static HistoricalOwnerSearch historicalOwnerEvidence(',memory.index('    static HistoricalOwnerSearch retainedForkOwnerEvidence('))]
    assert 'new String[]{fork.parent()}' in before and 'i<fork.prefixCount()' in before
    assert 'ControlForkContinuity.select(fork,child,project,prefix,remaining' in before
    assert 'i->eligibleHistoricalOwner(messages,i)' in before
    assert 'new HistoricalOwnerPassage(project,fork.parent()+"/"+part.message()' in before
    assert 'currentConversation.equals(id)||excludedConversations.contains(id)' in memory
    assert 'ControlForkContinuity.settledOwnerNeighbor(middle.optString("state")' in memory
    assert 'recallForkPrefix=retain&&automaticRetrieval&&fork!=null' in session
    assert 'request,forkAncestors)' in session
    assert 'ControlAssistantMemory.retainedForkOwnerEvidence(app,project,target.id,fork,request)' in session
    assert 'historicalOwner=new ControlAssistantMemory.HistoricalOwnerSearch(joined' in session
    assert 'if(hasHistoricalOwner)evidence.historicalOwnerPassages(project,historicalOriginalOwner,request::isCancelled)' in session
    assert 'owner.forkOrigin=null;' in session and 'owner.forkOrigin=previousFork;' in session
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    harness=tmp_path/'ForkHost.java'
    harness.write_text('''
package com.asterion.control;
import java.util.*;
class ForkHost {
    static ControlForkContinuity.Row row(String id,String role,String text,String state){return new ControlForkContinuity.Row(id,role,text,state);}
    static void expect(boolean v){if(!v)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        List<ControlForkContinuity.Row> parent=List.of(
            row("u1","user","Our design uses three blue sensors.", "completed"),
            row("a1","assistant","Unresolved previous answer.","unresolved"),
            row("u2","user","Non, ce sont quatre capteurs bleus.", "completed"),
            row("a2","assistant","Incomplete prior answer.","failed"),
            row("u3","user","Abandoned branch tail and later objective.", "completed"),
            row("a3","assistant","A result from the abandoned tail.","completed"));
        var initial=ControlForkContinuity.fork("Project","parent","child",null,parent);
        var fork=ControlForkContinuity.truncate(initial,"child","Project",parent.subList(0,4));
        expect(fork.prefixCount()==4&&fork.ancestors().equals(List.of("parent"))&&fork.current("child","Project",parent));
        var exact=ControlForkContinuity.select(fork,"child","Project",parent,10000,i->true,()->true,()->false);
        expect(!exact.partial()&&exact.passages().size()==2&&exact.passages().get(0).text().equals(parent.get(0).text())&&exact.passages().get(1).text().equals(parent.get(2).text()));
        expect(exact.passages().stream().allMatch(x->x.index()<4&&x.complete()&&!x.message().startsWith("a")));
        var later=new ArrayList<>(parent);later.set(4,row("u3","user","Changed abandoned tail.","completed"));
        expect(fork.current("child","Project",later));
        expect(ControlForkContinuity.select(fork,"child","Project",later,10000,i->true,()->true,()->false).passages().equals(exact.passages()));
        later.set(2,row("u2","user","Non, trois.", "completed"));
        expect(!fork.current("child","Project",later));
        expect(!fork.current("child","Other project",parent)&&!fork.current("parent","Project",parent));
        boolean refused=false;try{ControlForkContinuity.select(fork,"child","Project",later,10000,i->true,()->true,()->false);}catch(SecurityException expected){refused=true;}expect(refused);
        refused=false;try{ControlForkContinuity.select(fork,"child","Project",parent,10000,i->true,()->false,()->false);}catch(SecurityException expected){refused=true;}expect(refused);
        refused=false;try{ControlForkContinuity.select(fork,"child","Project",parent,10000,i->true,()->true,()->true);}catch(InterruptedException expected){refused=true;}expect(refused);
        var eligibleOnly=ControlForkContinuity.select(fork,"child","Project",parent,10000,i->i==2,()->true,()->false);
        expect(eligibleOnly.partial()&&eligibleOnly.passages().size()==1&&eligibleOnly.passages().get(0).message().equals("u2"));
        List<ControlForkContinuity.Row> unicode=List.of(row("u","user","A🙂B","completed"),row("a","assistant","answer","completed"));
        var up=ControlForkContinuity.fork("Project","source","unicode",null,unicode);
        var partial=ControlForkContinuity.select(up,"unicode","Project",unicode,2,i->true,()->true,()->false);
        expect(partial.partial()&&partial.passages().size()==1&&partial.passages().get(0).text().equals("B")&&!partial.passages().get(0).complete());
        var next=new ArrayList<>(parent.subList(0,4));next.add(row("u4","user","Current revised branch.","completed"));next.add(row("a4","assistant","Result.","unresolved"));
        var nested=ControlForkContinuity.fork("Project","child","grandchild",fork,next);
        expect(nested.ancestors().equals(List.of("parent","child"))&&nested.parent().equals("child")&&!nested.current("parent","Project",next));
        expect(ControlForkContinuity.settledOwnerNeighbor("unresolved",true,false,false,false));
        expect(ControlForkContinuity.settledOwnerNeighbor("failed",true,false,false,false));
        expect(ControlForkContinuity.settledOwnerNeighbor("interrupted",true,false,false,false));
        expect(!ControlForkContinuity.settledOwnerNeighbor("running",true,false,false,false));
        expect(!ControlForkContinuity.settledOwnerNeighbor("suspended",true,false,false,false));
        expect(!ControlForkContinuity.settledOwnerNeighbor("completed",true,true,false,false));
        expect(!ControlForkContinuity.settledOwnerNeighbor("completed",true,false,true,false));
        expect(!ControlForkContinuity.settledOwnerNeighbor("failed",true,false,false,true));
        expect(!ControlForkContinuity.settledOwnerNeighbor("completed",false,false,false,false));
        System.out.println("Exact retained prefix excludes abandoned tail, preserves owner correction, validates lineage, scope and resource/cancellation");
    }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(harness),str(base/'ControlForkContinuity.java')],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.ForkHost'],check=True)
