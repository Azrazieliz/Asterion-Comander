"""Exact native-voice source reference persistence; mocked Android document
provider and JSON transport, not acoustic, device or speaker qualification."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class CharacterVoiceReference(unittest.TestCase):
    def test_exact_saved_source_reopen_and_revocation(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            files={
            "Uri.java":"""package android.net; public record Uri(String value){public static Uri parse(String s){return new Uri(s);}public String getScheme(){return value.split(":",2)[0];}public String toString(){return value;}}""",
            "Context.java":"""package android.content; public class Context {private final java.io.File root;private final ContentResolver resolver=new ContentResolver();public Context(java.io.File root){this.root=root;}public Context getApplicationContext(){return this;}public java.io.File getNoBackupFilesDir(){return root;}public ContentResolver getContentResolver(){return resolver;}}""",
            "ContentResolver.java":"""package android.content; import android.net.Uri; import android.database.ContentObserver; public class ContentResolver{
                public final java.util.Map<Uri,byte[]> data=new java.util.HashMap<>();public final java.util.Set<Uri> grants=new java.util.HashSet<>();
                public java.io.InputStream openInputStream(Uri uri){if(!grants.contains(uri))throw new SecurityException("revoked");byte[] b=data.get(uri);return b==null?null:new java.io.ByteArrayInputStream(b);}
                public void registerContentObserver(Uri u,boolean descendants,ContentObserver observer){}public void unregisterContentObserver(ContentObserver observer){}
            }""",
            "AtomicFile.java":"""package android.util; import java.io.*; public class AtomicFile{private final File file;public AtomicFile(File f){file=f;}public File getBaseFile(){return file;}public InputStream openRead()throws Exception{return new FileInputStream(file);}public FileOutputStream startWrite()throws Exception{return new FileOutputStream(file);}public void finishWrite(FileOutputStream s)throws Exception{s.close();}public void failWrite(FileOutputStream s)throws Exception{s.close();file.delete();}public void delete(){file.delete();}}""",
            "ContentObserver.java":"""package android.database; public abstract class ContentObserver{public ContentObserver(android.os.Handler h){}public void onChange(boolean self){}}""",
            "Handler.java":"""package android.os; public class Handler{public Handler(Looper l){}}""",
            "Looper.java":"""package android.os; public class Looper{public static Looper getMainLooper(){return new Looper();}}""",
            "JSONObject.java":"""package org.json; import java.util.*; public class JSONObject {
                private static final Map<String,Map<String,Object>> registry=new HashMap<>();
                private final Map<String,Object> fields=new LinkedHashMap<>();
                public JSONObject(){}public JSONObject(String raw){Map<String,Object> stored=registry.get(raw);if(stored==null)throw new IllegalArgumentException("stub JSON unknown");fields.putAll(stored);}
                public JSONObject put(String k,Object v){fields.put(k,v);return this;}public Object opt(String k){return fields.get(k);}public String optString(String k){return opt(k) instanceof String s?s:"";}public String optString(String k,String d){return opt(k) instanceof String s?s:d;}
                public String getString(String k){return (String)fields.get(k);}public long getLong(String k){return ((Number)fields.get(k)).longValue();}
                public JSONObject getJSONObject(String k){return (JSONObject)fields.get(k);}public JSONArray getJSONArray(String k){return (JSONArray)fields.get(k);}
                public String toString(){String raw=fields.toString();registry.put(raw,new LinkedHashMap<>(fields));return raw;}
            }""",
            "JSONArray.java":"""package org.json; import java.util.*; public class JSONArray{private final List<Object> rows=new ArrayList<>();public JSONArray put(Object value){rows.add(value);return this;}public int length(){return rows.size();}public JSONObject getJSONObject(int i){return (JSONObject)rows.get(i);}public String toString(){return rows.toString();}}""",
            "Host.java":"""package com.asterion.control;
                import android.content.Context;import android.net.Uri;import org.json.*;import java.nio.charset.StandardCharsets;import java.io.File;import java.util.concurrent.atomic.AtomicBoolean;import java.util.function.BooleanSupplier;
                final class NexusLibraryProtocol{static String hash(byte[] raw)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(raw));}}
                final class ProjectSourceText{static long availableHeap(){return 128L<<20;}static final class ResourceLimit extends RuntimeException{ResourceLimit(String text){super(text);}}}
                final class ElysiumCharacterKnowledgeReference{static boolean hasExistingReadGrant(Context c,Uri uri){return c.getContentResolver().grants.contains(uri);}}
                final class ElysiumFloatingCharacter{record ReviewedPresentation(String namespace,String identity,String revision,String representation,String form,String displayName,BooleanSupplier current){}}
                public class Host{
                    static void require(boolean value){if(!value)throw new AssertionError();}
                    static ElysiumFloatingCharacter.ReviewedPresentation character(String revision,BooleanSupplier alive){return new ElysiumFloatingCharacter.ReviewedPresentation("namespace","identity",revision,"representation","form","Character",alive);}
                    public static void main(String[] args)throws Exception{
                        Context app=new Context(new File(args[0]));AtomicBoolean alive=new AtomicBoolean(true);
                        var displayed=character("revision-A",alive::get);var other=character("revision-B",alive::get);
                        Uri uri=Uri.parse("content://owner/original");
                        String original=new JSONObject().put("schema","asterion.control.source-articulation/1").put("artifact","PRIVATE_ORIGINAL_BODY_NOT_PERSISTED").toString();
                        app.getContentResolver().data.put(uri,original.getBytes(StandardCharsets.UTF_8));app.getContentResolver().grants.add(uri);
                        var unscoped=ElysiumVoiceCandidate.articulation(original);unscoped.bindSelectedDocumentOrigins(null,null,uri);
                        var scoped=unscoped.forCharacter(displayed);unscoped.close();
                        var saved=ElysiumCharacterVoiceReference.remember(app,displayed,scoped,()->false);scoped.attachVoiceReferenceLease(saved);
                        require(scoped.current());require(ElysiumCharacterVoiceReference.exists(app,displayed));require(!ElysiumCharacterVoiceReference.exists(app,other));
                        File dir=new File(app.getNoBackupFilesDir(),"elysium-character-voice-references");File stored=dir.listFiles()[0];
                        String metadata=java.nio.file.Files.readString(stored.toPath());require(metadata.contains(uri.toString())&&!metadata.contains("PRIVATE_ORIGINAL_BODY_NOT_PERSISTED"));
                        String oldPin=scoped.sourcePin();scoped.close();
                        require(ElysiumCharacterVoiceReference.reopen(app,other,()->false)==null);
                        var restored=ElysiumCharacterVoiceReference.reopen(app,displayed,()->false);require(restored!=null&&restored.current()&&oldPin.equals(restored.sourcePin())&&restored.characterScope()==displayed);
                        var handoff=restored.copyForForegroundHandoff();restored.close();require(handoff.current());
                        handoff.apply(new JSONObject(),handoff.voice());
                        app.getContentResolver().data.put(uri,"changed artifact".getBytes(StandardCharsets.UTF_8));
                        try{handoff.apply(new JSONObject(),handoff.voice());throw new AssertionError("changed original accepted");}catch(SecurityException expected){}
                        require(!handoff.current()&&!ElysiumCharacterVoiceReference.exists(app,displayed));handoff.close();
                        require(app.getContentResolver().grants.contains(uri));
                    }
                }"""
            }
            for name,text in files.items():(dest/name).write_text(text)
            subprocess.run([javac,"-d",output,*[str(dest/name) for name in files],str(SRC/"ElysiumVoiceCandidate.java"),str(SRC/"ElysiumCharacterVoiceReference.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host",str(dest/"app")],check=True,timeout=30)
    def test_production_reference_selection_and_no_microphone_rearm(self):
        picker=(SRC/"ElysiumSourceSelectionActivity.java").read_text();self.assertIn("selected.bindSelectedDocumentOrigins",picker)
        overlay=(SRC/"ElysiumOverlayService.java").read_text();self.assertIn("Remember exact voice sources for this Character",overlay)
        self.assertIn('setPositiveButton("Remember references"',overlay)
        session=(SRC/"ElysiumVisualVoiceSession.java").read_text();self.assertIn("ElysiumCharacterVoiceReference.reopen(app,displayed,retired)",session)
        self.assertIn("retirePendingVoiceReferences()",session)
        self.assertIn("ElysiumVoiceCandidate.sameScope(old.characterScope(),displayed)",session)
        refs=(SRC/"ElysiumCharacterVoiceReference.java").read_text();self.assertIn("newReadOrActionAuthorityGranted",refs);self.assertNotIn("takePersistableUriPermission",refs)
        self.assertNotIn("beginInput(",refs)
if __name__=="__main__":unittest.main()
