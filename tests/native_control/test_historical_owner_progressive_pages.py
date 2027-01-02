"""Bounded working sets must not impose a recency ceiling on exact owner recall."""
from pathlib import Path
import re
import shutil
import sqlite3
import subprocess
import pytest


def test_exact_history_keyset_and_rank_working_set(tmp_path):
    root = Path(__file__).resolve().parents[2]
    src = root/'android/app/src/main/java/com/asterion/control'
    memory = (src/'ControlAssistantMemory.java').read_text()
    start = memory.index('    static HistoricalOwnerSearch historicalOwnerEvidence(Context c,String project,String currentConversation,String query,InferenceGate.Request request,java.util.Set')
    body = memory[start:memory.index('    static boolean deleteConversation', start)]
    # Execute the real production keyset SQL on the SQLite engine, including
    # timestamps tied across page boundaries, empty final page and a result
    # much older than any traditional latest-256 window.
    projection, order = re.search(r'db.rawQuery\("(SELECT c.id,c.nonce,.*?LEFT JOIN historical_owner_search_index i ON i.id=c.id)"\+where\+"( ORDER BY.*?)",args\)', body).groups()
    where = re.search(r'String where=after==null\?"":"(.*?)";', body).group(1)
    conn = sqlite3.connect(':memory:')
    conn.executescript('CREATE TABLE conversation(id TEXT PRIMARY KEY,nonce BLOB,updated_ms INTEGER,payload BLOB); CREATE TABLE historical_owner_search_index(id TEXT PRIMARY KEY,row_pin TEXT,nonce BLOB,payload BLOB);')
    conn.executemany('INSERT INTO conversation VALUES (?, ?, ?, ?)', ((f'id{i:04}',b'0'*12,800-i//41,b'data') for i in range(1152)))
    expected = conn.execute('SELECT id,updated_ms FROM conversation ORDER BY updated_ms DESC,id').fetchall()
    actual=[]; after=None
    while True:
        args=() if after is None else (str(after[1]),str(after[1]),after[0])
        rows=conn.execute(projection+('' if after is None else where)+order,args).fetchall()
        actual.extend((r[0],r[2]) for r in rows)
        if len(rows)<32:break
        after=(rows[-1][0],rows[-1][2])
    assert actual==expected and len(actual)==1152
    assert 'while(more)' in body and 'after=new HistoryCursor(updated,id);pageRows++;' in body
    assert 'currentConversation.equals(id)||excludedConversations.contains(id)' in body
    assert 'scanConsentEpoch!=historicalOwnerConsentEpoch' in body and 'partial|=scanRowsEpoch!=historicalOwnerRowsEpoch' in body
    assert 'reopenHistoricalSelections(c,project,requested,sourceCharacterBudget,request)' in body
    assert 'deadline' not in body and 'sourceScanWorkBytes' not in body
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    harness=tmp_path/'OldOwnerRank.java'
    harness.write_text('''
package com.asterion.control;
import java.util.*;
class OldOwnerRank {
    public static void main(String[] args){
        AssistantMemorySearch search=new AssistantMemorySearch("calibration thermistor bridge",720,4000);
        Map<String,Integer> pins=new HashMap<>();
        for(int i=0;i<1152;i++){
            String id="owner"+i;
            String text=i==1151?"The calibration thermistor bridge uses two independent leads.":i%3==0?"Calibration work in progress.":"Unrelated conversation about lunch.";
            search.add(id,"original-project","",text,4000L-i,true);
            Set<String> retained=search.retainedIdentities();if(retained.contains(id))pins.put(id,i);
            pins.keySet().retainAll(retained);
            if(!pins.keySet().equals(search.retainedIdentities())||pins.size()>2)throw new AssertionError("metadata escaped retained working set");
        }
        var hits=search.selectedHits();
        if(hits.isEmpty()||!hits.get(0).id.equals("owner1151")||hits.get(0).score!=13||!pins.containsKey("owner1151"))throw new AssertionError("older decisive original was starved by recency");
        if(!search.deferred())throw new AssertionError("bounded retained scope must remain disclosed");
    }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(harness),*[str(src/(n+'.java')) for n in ('AssistantMemorySearch','ProjectSourceIndex','ProjectSourceText')]],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.OldOwnerRank'],check=True)
