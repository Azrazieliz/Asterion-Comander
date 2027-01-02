"""Exact explicit memory source and correction, not conversational quality."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_original_owner_saved_memory_is_native_reviewed_and_revocable(tmp_path):
    root=Path(__file__).resolve().parents[2]
    src=root/'android/app/src/main/java/com/asterion/control'
    memory=(src/'ControlAssistantMemory.java').read_text()
    evidence=(src/'ControlReviewedEvidence.java').read_text()
    session=(src/'AssistantSession.java').read_text()
    ui=(src/'AssistantPreferencesWorkspace.java').read_text()
    assert 'ControlAssistantMemory.explicitMemoryEvidence(app,project,' in session and '||hasExplicitMemory||' in session
    assert 'evidence.explicitMemoryPassages(project,originalSavedMemory,request::isCancelled)' in session
    assert 'if(!ControlAssistantPreferences.reuseHistory(c)||BrowserResearchText.PROJECT.equals(project))' in memory
    assert 'WHERE project=? AND origin=? ORDER BY created_ms DESC,id' in memory
    assert 'boolean explicitMemory(){return ordinal==-5;}' in evidence
    assert 'explicit=ordinal==-5' in evidence and 'else if(pin.explicitMemory())' in evidence
    assert 'Owner explicitly saved local memory' in evidence and 'source data, not current authorization' in evidence
    assert 'ControlAssistantMemory.readPinnedExplicitMemory(app,project,id,sha256,start,end,passageDigest)' in evidence
    assert 'revokeReviewedContinuations(db,java.util.List.of(memoryOriginalRoot(actual)))' in memory
    assert 'ControlAssistantMemory.ownerMemoryPage(owner,after)' in ui and 'setNeutralButton("Correct"' in ui
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    exact=memory[memory.index('    private static ExplicitMemoryPassage exactExplicitMemory('):memory.index('    static ExplicitMemoryPassage readPinnedExplicitMemory(')]
    change=memory[memory.index('    private static String memoryOriginalRoot('):memory.index('    static String remember(Context context,')]
    # Actual production source-range validation and atomic transaction body,
    # with a local inert transaction/receipt store (not AndroidKeyStore).
    harness=tmp_path/'MemoryHost.java'
    harness.write_text('''
package com.asterion.control;
import java.util.*;
import javax.crypto.SecretKey;
class MemoryHost {
 static final Object LOCK=new Object();static final String EXPLICIT_MEMORY="explicit_owner_memory";
 record OwnerMemoryReview(String id,String project,String origin,String content,long createdMs){}
 record ExplicitMemoryPassage(String project,String identity,String sourceDigest,int start,int end,String passageDigest,String text){}
 static class Context{Context getApplicationContext(){return this;}}
 static class Database implements AutoCloseable{Database(Context c){}SQLiteDatabase getWritableDatabase(){return db;}public void close(){}}
 static class SQLiteDatabase implements AutoCloseable{
   Map<String,OwnerMemoryReview> records=new HashMap<>(),backup;Set<String> revoked=new HashSet<>(),oldRevoked;boolean committed;
   void beginTransaction(){backup=new HashMap<>(records);oldRevoked=new HashSet<>(revoked);committed=false;}
   void setTransactionSuccessful(){committed=true;}void endTransaction(){if(!committed){records=backup;revoked=oldRevoked;}}
   int delete(String table,String where,String[] id){return records.remove(id[0])==null?0:1;}public void close(){}
 }
 static final SQLiteDatabase db=new SQLiteDatabase();static SecretKey key(){return null;}
 static OwnerMemoryReview memoryReview(SQLiteDatabase db,SecretKey secret,String id){return db.records.get(id);}
 static String writeOwnerMemory(SQLiteDatabase db,SecretKey secret,String project,String origin,String content){String id=UUID.randomUUID().toString();db.records.put(id,new OwnerMemoryReview(id,project,origin,content,7));return id;}
 static void revokeReviewedContinuations(SQLiteDatabase db,Collection<String> roots){db.revoked.addAll(roots);}
 static class ControlReviewedEvidence{static String sha(String text)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
 static void expect(boolean v){if(!v)throw new AssertionError();}
''' + exact + change + '''
 public static void main(String[] args)throws Exception{
   var c=new Context();String id=UUID.randomUUID().toString(),other=UUID.randomUUID().toString();
   var original=new OwnerMemoryReview(id,"Project A",EXPLICIT_MEMORY,"Actual recalled design 🙂 uses three sensors.",1);
   db.records.put(id,original);db.records.put(other,new OwnerMemoryReview(other,"Project B",EXPLICIT_MEMORY,"Independent",2));
   String pin=ControlReviewedEvidence.sha(original.content());int end=original.content().length();
   var exact=exactExplicitMemory(original,"Project A",pin,0,end,pin);expect(exact!=null&&exact.text().equals(original.content())&&exact.identity().equals(id));
   expect(exactExplicitMemory(original,"Project B",pin,0,end,pin)==null);
   expect(exactExplicitMemory(original,"Project A","wrong",0,end,pin)==null);
   int emoji=original.content().indexOf("🙂");expect(exactExplicitMemory(original,"Project A",pin,emoji+1,end,ControlReviewedEvidence.sha(original.content().substring(emoji+1)))==null);
   var stale=new OwnerMemoryReview(id,"Project A",EXPLICIT_MEMORY,"Obsolete text",1);
   expect(!changeReviewedMemory(c,stale,"Correction",true)&&db.records.size()==2&&db.revoked.isEmpty());
   boolean refused=false;try{changeReviewedMemory(c,original,"Correction",false);}catch(SecurityException expected){refused=true;}expect(refused&&db.records.size()==2);
   expect(changeReviewedMemory(c,original,"Actual design uses four sensors.",true));expect(db.records.size()==2&&!db.records.containsKey(id)&&db.records.containsKey(other)&&db.revoked.contains(memoryOriginalRoot(original)));
   expect(exactExplicitMemory(db.records.get(id),"Project A",pin,0,end,pin)==null);
   var replacement=db.records.values().stream().filter(r->r.project().equals("Project A")).findFirst().orElseThrow();expect(!replacement.id().equals(id)&&replacement.content().equals("Actual design uses four sensors."));
   expect(!changeReviewedMemory(c,original,null,true));expect(changeReviewedMemory(c,replacement,null,true)&&db.records.size()==1&&db.records.containsKey(other)&&db.revoked.contains(memoryOriginalRoot(replacement)));
 }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(harness)],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.MemoryHost'],check=True)
