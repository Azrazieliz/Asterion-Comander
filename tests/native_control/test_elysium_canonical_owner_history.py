"""Read-only selected history admission: actual source pins, not response quality."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"


class CanonicalOwnerHistoryTests(unittest.TestCase):
    def test_exact_pin_and_ordinary_owner_eligibility_on_java_host(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        memory=(SRC/"ControlAssistantMemory.java").read_text(encoding="utf-8")
        eligible=memory[memory.index("private static boolean eligibleHistoricalOwner("):memory.index("private static JSONObject openHistoricalConversation(")]
        eligible+=memory[memory.index("private static boolean eligibleCanonicalOwner("):memory.index("/** The same-conversation read-only source bridge shares")]
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            (dest/"Context.java").write_text("package android.content; public class Context {}",encoding="utf-8")
            (dest/"JSONObject.java").write_text("""package org.json; public class JSONObject {
                private final java.util.Map<String,Object> v=new java.util.TreeMap<>();
                public JSONObject put(String k,Object x){v.put(k,x);return this;}
                public Object opt(String k){return v.get(k);}
                public boolean has(String k){return v.containsKey(k);}
                public String getString(String k){return (String)v.get(k);}
                public String optString(String k){return opt(k) instanceof String s?s:"";}
                public boolean optBoolean(String k){return Boolean.TRUE.equals(opt(k));}
                public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
                public String toString(){return v.toString();}
            }""",encoding="utf-8")
            (dest/"JSONArray.java").write_text("""package org.json; public class JSONArray {
                private final java.util.List<Object> v=new java.util.ArrayList<>();
                public JSONArray put(Object x){v.add(x);return this;}
                public int length(){return v.size();} public JSONObject getJSONObject(int i){return (JSONObject)v.get(i);}
                public String toString(){return v.toString();}
            }""",encoding="utf-8")
            (dest/"Host.java").write_text(r"""package com.asterion.control; import org.json.*; import android.content.Context; import java.util.*; import java.util.function.BooleanSupplier;
                final class ControlAssistantPreferences {static boolean allowed=true;static boolean reuseHistory(Context app){return allowed;}}
                final class ControlCognitiveTasks {static String requestSha256(JSONObject o)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(o.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
                final class ControlObjectiveOutcome {static JSONObject restorePresentationSummary(JSONObject outcome,String text){return outcome;}}
                final class AssistantCapabilities {static JSONObject proposal(String s){return s.equals("action")?new JSONObject():null;}}
                final class ControlAssistantMemory {
                    record CanonicalAssistantPassage(String conversation,String message,String ownerMessage,String ownerTextSha256,String replyTextSha256,int messageIndex,int start,int end,String text,boolean complete){}
                    record CanonicalOwnerHistory(String project,String conversation,String rowPin,List<String> passages,List<CanonicalAssistantPassage> replies,boolean partial){}
                    record HistoricalOwnerSearch(List<String> passages,boolean partial){}
                    record ElysiumHandoffPassage(String originalInputOrigin){}
                    record ElysiumHandoffSearch(List<ElysiumHandoffPassage> passages,boolean partial){}
                    static ElysiumHandoffSearch retainedElysiumHistory(Context c,String p,String s,BooleanSupplier cancelled){return new ElysiumHandoffSearch(List.of(new ElysiumHandoffPassage(ElysiumOrdinaryHandoff.VOICE)),false);}
                    static String currentPin="row";static String observedProject,observedConversation;static boolean invalidSource;
                    static boolean canonicalOwnerHistoryCurrent(Context c,String project,String conversation,String pin){return ControlAssistantPreferences.allowed&&currentPin.equals(pin)&&project.equals(observedProject)&&conversation.equals(observedConversation);}
                    static CanonicalOwnerHistory canonicalOwnerHistory(Context c,String p,String s,String q,BooleanSupplier cancelled){observedProject=p;observedConversation=s;return new CanonicalOwnerHistory(p,s,"row",List.of("prior owner statement"),List.of(new CanonicalAssistantPassage(s,"reply-1","owner-1","a".repeat(64),"b".repeat(64),1,0,5,"reply",true)),false);}
                """+eligible+r"""
                    static boolean eligible(JSONArray rows)throws Exception{return eligibleCanonicalOwner(rows,0);}
                    static boolean assistant(JSONArray rows)throws Exception{return eligibleCanonicalAssistant(rows,1);}
                }
                final class ControlReviewedEvidence {
                    static String sha(String text)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}
                    private JSONArray rows=new JSONArray();ControlReviewedEvidence(Context c){}
                    void historicalOwnerPassages(String p,ControlAssistantMemory.HistoricalOwnerSearch s,BooleanSupplier c){
                        rows.put(new JSONObject().put("sourceRoot",ControlAssistantMemory.invalidSource?"reviewed-other:x":"reviewed-project:x").put("kind","document").put("text",s.passages().get(0)));
                    }
                    void retainedElysiumPassages(String p,String s,ControlAssistantMemory.ElysiumHandoffSearch search,BooleanSupplier cancelled){if(!search.passages().isEmpty())rows.put(new JSONObject().put("sourceRoot","reviewed-project:voice").put("kind","typed-observation").put("text","owner-confirmed voice-origin pair"));}
                    JSONArray sources(){return rows;}
                }
                public final class Host {
                    static void check(boolean yes){if(!yes)throw new AssertionError();}
                    static JSONObject owner(){return new JSONObject().put("role","user").put("state","completed").put("text","prior owner statement");}
                    static JSONObject reply(){return new JSONObject().put("role","assistant").put("state","completed").put("text","reply").put("native_objective_presentation",new JSONObject().put("meaningfulAnswerDelivered",true));}
                    public static void main(String[] args)throws Exception {
                        check(ControlAssistantMemory.eligible(new JSONArray().put(owner()).put(reply())));
                        check(ControlAssistantMemory.assistant(new JSONArray().put(owner()).put(reply())));
                        check(!ControlAssistantMemory.assistant(new JSONArray().put(owner()).put(reply().put("visual",true))));
                        check(!ControlAssistantMemory.assistant(new JSONArray().put(owner()).put(reply().put("state","unresolved"))));
                        check(!ControlAssistantMemory.assistant(new JSONArray().put(owner()).put(reply().put("action_receipt",new JSONObject()))));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner()).put(reply().put("visual",true))));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner()).put(reply().put("reviewed_evidence",true))));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner()).put(reply().put("text","action"))));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner().put("reviewed_local_work_root","task")).put(reply())));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner().put("elysium_voice_origin_text",true)).put(reply())));
                        check(!ControlAssistantMemory.eligible(new JSONArray().put(owner()).put(reply().put("native_objective_presentation",new JSONObject().put("fulfillmentState","awaiting-action")))));
                        var app=new Context();var admission=ElysiumCanonicalHistory.open(app,"Project A","conversation-1","that issue",()->false);
                        check(admission.pin().current(app)&&admission.pin().project().equals("Project A")&&admission.pin().conversation().equals("conversation-1"));
                        check(admission.pin().matches(admission.sources().get(0)));
                        check(admission.sources().size()==3&&admission.pin().matches(admission.sources().get(1))&&admission.pin().matches(admission.sources().get(2)));
                        check(admission.sources().get(1).getString("sourceRoot").startsWith("reviewed-elysium-assistant-history:")&&admission.sources().get(1).getString("text").contains("actualPriorAssistantRoleNotOwnerStatement=true"));
                        JSONObject altered=new JSONObject().put("sourceRoot","reviewed-project:x").put("kind","document").put("text","changed owner statement");
                        check(!admission.pin().matches(altered));
                        JSONObject later=new JSONObject().put("sourceRoot","reviewed-project:later").put("kind","document").put("text","new relevant original passage");
                        var incoming=new ElysiumCanonicalHistory.Admission(new ElysiumCanonicalHistory.Pin("Project A","conversation-1","row",Map.of(later.getString("sourceRoot"),ControlCognitiveTasks.requestSha256(later)),true),List.of(later));
                        var merged=ElysiumCanonicalHistory.extend(admission.pin(),admission.sources(),incoming,1000,source->30L);
                        check(merged.sources().size()==4&&merged.pin().matches(later)&&merged.pin().matches(admission.sources().get(0)));
                        var budget=ElysiumCanonicalHistory.extend(admission.pin(),admission.sources(),incoming,0,source->30L);
                        check(budget.sources().size()==3&&budget.pin().partial()&&!budget.pin().matches(later));
                        var duplicate=ElysiumCanonicalHistory.extend(merged.pin(),merged.sources(),incoming,0,source->30L);
                        check(duplicate.sources().size()==4);
                        var edited=new ElysiumCanonicalHistory.Admission(new ElysiumCanonicalHistory.Pin("Project A","conversation-1","edited",incoming.pin().sourceDigests(),false),incoming.sources());
                        try{ElysiumCanonicalHistory.extend(merged.pin(),merged.sources(),edited,1000,source->30L);throw new AssertionError();}catch(SecurityException expected){}
                        var alteredCandidate=new ElysiumCanonicalHistory.Admission(new ElysiumCanonicalHistory.Pin("Project A","conversation-1","row",Map.of(altered.getString("sourceRoot"),ControlCognitiveTasks.requestSha256(altered)),true),List.of(altered));
                        try{ElysiumCanonicalHistory.extend(admission.pin(),admission.sources(),alteredCandidate,1000,source->30L);throw new AssertionError();}catch(SecurityException expected){}
                        ControlAssistantMemory.currentPin="edited";check(!admission.pin().current(app));
                        try{ElysiumCanonicalHistory.open(app,"Project A","conversation-1","x",()->false);throw new AssertionError();}catch(InterruptedException expected){}
                        ControlAssistantMemory.currentPin="row";ControlAssistantMemory.invalidSource=true;
                        try{ElysiumCanonicalHistory.open(app,"Project A","conversation-1","x",()->false);throw new AssertionError();}catch(SecurityException expected){}
                        ControlAssistantPreferences.allowed=false;check(!admission.pin().current(app));check(ElysiumCanonicalHistory.open(app,"Project A","conversation-1","x",()->false)==null);
                    }
                }
            """,encoding="utf-8")
            subprocess.run([javac,"-d",output,str(dest/"Context.java"),str(dest/"JSONObject.java"),str(dest/"JSONArray.java"),str(dest/"Host.java"),str(SRC/"ElysiumCanonicalHistory.java"),str(SRC/"ElysiumOrdinaryHandoff.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)

    def test_production_source_lease_and_native_historical_contract_are_exact(self):
        memory=(SRC/"ControlAssistantMemory.java").read_text(encoding="utf-8")
        selection=memory[memory.index("static CanonicalOwnerHistory canonicalOwnerHistory("):memory.index("/** A current approved retrieval may include several exact original")]
        self.assertIn('FROM conversation WHERE id=?',selection)
        self.assertIn('!project.equals(saved.optString("project"))',selection)
        self.assertIn("eligibleCanonicalOwner(messages,i)",selection)
        self.assertIn("exactHistoricalOwner(saved,project,conversation",selection)
        self.assertIn("AssistantMemorySearch",selection)
        self.assertIn("ControlAssistantPreferences.reuseHistory(c)",selection)
        self.assertNotIn("saveConversation(",selection)
        lease=(SRC/"ElysiumScreenUnderstanding.java").read_text(encoding="utf-8")
        self.assertIn("for(JSONObject v:canonicalOwnerSources.values())sources.put(v)",lease)
        self.assertIn("CURRENT_CANONICAL_OWNER_HISTORY.remove(conversation(),old)",lease)
        self.assertIn("retireSources(canonicalOwnerSources)",lease)
        self.assertIn('refreshCanonicalOwnerHistory("",engine,cancelled,false)',lease)
        self.assertIn('canonicalHistoryEpoch!=historyEpoch',lease)
        self.assertIn('old!=null&&!old.rowPin().equals(opened.pin().rowPin())',lease)
        self.assertIn('ElysiumCanonicalHistory.extend(old,canonicalOwnerSources.values(),opened,additionalSourceBudget()',lease)
        self.assertIn('old!=null&&(!old.partial()||queryPin.equals(canonicalOwnerQueryPin))',lease)
        self.assertIn('canonicalOwnerAttempted=!enabled;canonicalOwnerQueryPin=""',lease)
        overlay=(SRC/"ElysiumOverlayService.java").read_text(encoding="utf-8")
        self.assertIn('project.equals(owner.project)&&conversation.equals(owner.id)&&!owner.privateWindows()&&!AssistantSession.INSTANCE.deletingConversation()',overlay)
        self.assertEqual(overlay.count('Refresh selected Chat history on next turn'),2)
        self.assertIn('session.pauseForSourceChange();if(lease.configureCanonicalHistory(true))',overlay)
        self.assertEqual(overlay.count('lease.configureCanonicalHistory(false)'),2)
        runtime=(SRC/"ControlCognitionRuntime.java").read_text(encoding="utf-8")
        self.assertIn("ownerHistory&&canonicalOwner.matches(source)",runtime)
        self.assertIn("!roots.containsAll(canonicalOwner.sourceDigests().keySet())",runtime)
        self.assertGreaterEqual(runtime.count("!canonicalOwnerHistoryCurrent(original,languageScope,canonicalOwner)"),4)
        self.assertIn("scope.project().equals(pin.project())&&scope.conversation().equals(pin.conversation())",runtime)
        self.assertIn('"canonicalActionOrSensorContextImported",false',runtime)
        bridge=(SRC/"ElysiumCanonicalHistory.java").read_text(encoding="utf-8")
        self.assertIn("exact.historicalOwnerPassages(project",bridge)
        self.assertNotIn("reviewedContext(",bridge)


if __name__=="__main__":unittest.main()
