"""Original-source OCR re-observation spatial identity and production scope.
Host candidate facts only; no external model, image capture or OCR qualification."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
class Reobservation(unittest.TestCase):
    def test_exact_original_region_identity_and_nonduplicating_candidates(self):
        home=os.environ.get('ASTERION_JAVA_HOME') or os.environ.get('JAVA_HOME')
        javac=str(Path(home)/'bin/javac') if home else shutil.which('javac')
        java=str(Path(home)/'bin/java') if home else shutil.which('java')
        if not javac or not java:self.skipTest('JDK required')
        src=(SRC/'ControlImageEvidence.java').read_text();sha=src[src.index('    private static String sha('):src.index('    private static String region(')];relation=src[src.index('    private static void relation('):src.index('    /** New observations')];append=src[src.index('    /** New observations'):src.index('    static JSONObject source(String pin,')]
        with tempfile.TemporaryDirectory() as output:
            d=Path(output);(d/'JSONObject.java').write_text('''package org.json;import java.util.*;public final class JSONObject{final Map<String,Object> v=new LinkedHashMap<>();public JSONObject put(String k,Object x){v.put(k,x);return this;}public String getString(String k){return (String)v.get(k);}public String optString(String k){return Objects.toString(v.get(k),"");} public JSONObject getJSONObject(String k){return (JSONObject)v.get(k);}public JSONArray getJSONArray(String k){return (JSONArray)v.get(k);}public String toString(){return v.toString();}}''');(d/'JSONArray.java').write_text('''package org.json;import java.util.*;public final class JSONArray{final List<Object> v=new ArrayList<>();public JSONArray(){} public JSONArray(Collection<?> rows){v.addAll(rows);}public JSONArray put(Object x){v.add(x);return this;}public int length(){return v.size();}public JSONObject getJSONObject(int i){return (JSONObject)v.get(i);}public String getString(int i){return (String)v.get(i);}public int getInt(int i){return ((Number)v.get(i)).intValue();}public String toString(){return v.toString();}}''')
            (d/'Host.java').write_text('''package com.asterion.control;import org.json.*;import java.util.*;import java.security.MessageDigest;import java.nio.charset.StandardCharsets;
            class ControlVisualTextLines{record Line(String text,String tentative,int left,int top,int right,int bottom,int admitted,int total,String recognitionContext,String contextualModelRevision,int contextualEvaluationExamples,int contextualEvaluationWrong){}record Result(List<Line> lines,String modelRevision,boolean resourceAdmitted){}}
            public class Host {'''+sha+relation+append+'''
            static void require(boolean value){if(!value)throw new AssertionError();}
            static ControlVisualTextLines.Line line(String value,int x,int y){return new ControlVisualTextLines.Line(value,value,x,y,x+8,y+5,3,3,"","",0,0);}
            static int count(JSONArray facts,String predicate){int n=0;for(int i=0;i<facts.length();i++)if(predicate.equals(facts.getJSONObject(i).getJSONObject("atom").optString("predicate")))n++;return n;}
            public static void main(String[] args)throws Exception{String pin="a".repeat(64),root="reviewed-image:"+pin,old=root+":ocr-line:1";JSONArray facts=new JSONArray();relation(facts,root,"local_ocr_candidate",root,old);relation(facts,root,"local_ocr_candidate_text",old,"same");relation(facts,root,"local_ocr_candidate_bounds",old,10,10,18,15);relation(facts,root,"local_ocr_candidate_support",old,3,3);String first=facts.getJSONObject(0).toString();JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("facts",facts);var result=new ControlVisualTextLines.Result(List.of(line("changed",10,10),line("same",40,10),line("same",70,20)),"b".repeat(64),true);
              appendReobservedText(source,100,100,result,"c".repeat(64));require(count(facts,"local_ocr_candidate")==3);require(count(facts,"local_ocr_reobserved_alternative_hypothesis")==1);require(facts.getJSONObject(0).toString().equals(first));int before=facts.length();appendReobservedText(source,100,100,result,"c".repeat(64));require(facts.length()==before);appendReobservedText(source,100,100,new ControlVisualTextLines.Result(List.of(line("outside",95,95)),"b".repeat(64),true),"d".repeat(64));require(count(facts,"local_ocr_candidate")==3);
              try{appendReobservedText(source,100,100,result,"invalid");throw new AssertionError();}catch(SecurityException expected){}
            }}''')
            subprocess.run([javac,'-d',output,str(d/'JSONObject.java'),str(d/'JSONArray.java'),str(d/'Host.java')],check=True,timeout=30);subprocess.run([java,'-cp',output,'com.asterion.control.Host'],check=True,timeout=30)
    def test_shared_camera_and_screen_use_exact_source_and_existing_observers(self):
        lease=(SRC/'ElysiumScreenUnderstanding.java').read_text();shared=(SRC/'ElysiumFrozenSourceReobservation.java').read_text();camera=lease[lease.index('private void enrichCameraPhoto('):lease.index('private final LinkedHashMap<String,JSONObject> canonicalOwnerSources')];screen=lease[lease.index('private void enrich(String question'):lease.index('private synchronized void retireReviewedEndpoint')]
        self.assertIn('cameraPin!=selected||cameraWorkingRaster!=raster||cameraSources.get(selected.image())!=original',camera)
        self.assertIn('cameraLocalAnalyses.addAll(local.observed())',camera);self.assertIn('ElysiumFrozenSourceReobservation.observe(',camera)
        self.assertIn('reviewed!=original||capture!=exactCapture||frozenElapsed!=exactFrozen||generation!=exactGeneration',screen)
        self.assertIn('ElysiumFrozenSourceReobservation.observe(',screen);self.assertIn('check(exactStop);reviewed=enriched;',screen)
        self.assertIn('ControlImageTextRecognition.refineTable(width,height,rgb,base,objective,stop)',shared)
        self.assertIn('ControlVisualInterfaceEvidence.append(source,width,height,rgb,measurements,stop)',shared)
        self.assertIn('ControlVisualSceneEvidence.inspect(width,height,rgb,stop)',shared)
        self.assertIn('pin.toString().equals(source.getString("sourceRevision"))',shared)
        self.assertNotIn('CaptureService.',shared);self.assertNotIn('openInputStream',shared)
if __name__=='__main__':unittest.main()
