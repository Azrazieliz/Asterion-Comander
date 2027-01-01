"""Actual unique target/bounds logic, plus source routing of noninteractive overlay."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


class ElysiumScreenPointerTests(unittest.TestCase):
    def test_exact_target_identity_and_revocation_on_host(self):
        home = os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
        java = str(Path(home) / "bin/java") if home else shutil.which("java")
        if not javac or not java:
            self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest = Path(output)
            # Inert JSON containers only. The target selection/revalidation
            # under test is the actual production class, not a duplicate.
            (dest / "JSONObject.java").write_text("""package org.json; public class JSONObject {
                private final java.util.Map<String,Object> v=new java.util.HashMap<>();
                public JSONObject put(String k,Object x){v.put(k,x);return this;}
                public Object opt(String k){return v.get(k);}
                public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
                public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray j?j:null;}
                public String optString(String k){return optString(k,"");}
                public String optString(String k,String d){return opt(k) instanceof String s?s:d;}
                public int optInt(String k,int d){return opt(k) instanceof Number n?n.intValue():d;}
                public long optLong(String k,long d){return opt(k) instanceof Number n?n.longValue():d;}
            }""", encoding="utf-8")
            (dest / "JSONArray.java").write_text("""package org.json; public class JSONArray {
                private final java.util.List<Object> v=new java.util.ArrayList<>();
                public JSONArray put(Object x){v.add(x);return this;}
                public Object opt(int i){return i>=0&&i<v.size()?v.get(i):null;}
                public int length(){return v.size();}
                public JSONObject optJSONObject(int i){return opt(i) instanceof JSONObject j?j:null;}
                public int optInt(int i){return opt(i) instanceof Number n?n.intValue():0;}
            }""", encoding="utf-8")
            (dest / "PointerHost.java").write_text(r"""package com.asterion.control; import org.json.*;
                final class PointerHost {
                    static void check(boolean yes){if(!yes)throw new AssertionError();}
                    static JSONObject row(String text,int left){return new JSONObject().put("text",text).put("description","")
                        .put("bounds",new JSONArray().put(left).put(20).put(left+80).put(70));}
                    static JSONObject page(JSONArray rows,int window){return new JSONObject().put("available",true).put("truncated",false)
                        .put("coordinate_space","accessibility_screen").put("foreground_package","owner.app").put("window_id",window).put("regions",rows);}
                    static JSONObject receipt(JSONArray rows){return new JSONObject().put("ok",true).put("text_regions",rows).put("accessibility",page(rows,8))
                        .put("pixels",new JSONObject().put("available",true).put("near_black",false).put("generation",9));}
                    public static void main(String[] args){
                        var rows=new JSONArray().put(row("Settings",16)).put(row("Search",100));
                        var target=ElysiumScreenPointer.selected("Settings","Text",receipt(rows),9);
                        check(target!=null&&target.bounds().equals(new ElysiumScreenPointer.Bounds(16,20,96,70)));
                        check(ElysiumScreenPointer.current(target,page(rows,8)));
                        check(!ElysiumScreenPointer.current(target,page(rows,9)));
                        check(!ElysiumScreenPointer.current(target,page(new JSONArray().put(row("Settings",28)),8)));
                        check(!ElysiumScreenPointer.current(target,page(rows,8).put("truncated",true)));
                        check(!ElysiumScreenPointer.current(target,page(rows,8).put("foreground_package","other.app")));
                        check(ElysiumScreenPointer.selected("Settings","Text",receipt(rows),10)==null);
                        check(ElysiumScreenPointer.selected("Settings","Accessible description",receipt(rows),9)==null);
                        rows.put(row("Settings",200));check(ElysiumScreenPointer.selected("Settings","Text",receipt(rows),9)==null);
                        check(!ElysiumScreenPointer.current(target,page(rows,8)));
                        var duplicate=new JSONArray().put(row("Settings",16)).put(row("Settings",16));
                        check(ElysiumScreenPointer.selected("Settings","Text",receipt(duplicate),9)==null);
                    }
                }""", encoding="utf-8")
            subprocess.run([javac,"-d",output,str(dest/"JSONObject.java"),str(dest/"JSONArray.java"),str(dest/"PointerHost.java"),str(SRC/"ElysiumScreenPointer.java")], check=True, timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.PointerHost"], check=True, timeout=30)

    def test_explicit_overlay_pointing_is_ephemeral_and_never_taps(self):
        s = (SRC / "ElysiumOverlayService.java").read_text(encoding="utf-8")
        menu=s[s.index("private void selectScreenTranslation("):s.index("private void pointScreenRegion(")]
        self.assertIn("ElysiumScreenPointer.selected(selected.text(),selected.label(),receipt,pin.generation())",menu)
        self.assertIn('"Point to this visible region"',menu)
        point=s[s.index("private void pointScreenRegion("):s.index("private void requestSearch(")]
        self.assertIn("previous.dismiss()",point)
        self.assertIn("pin.access().visibleScreen(frame)",point)
        self.assertIn("ElysiumScreenPointer.current(target,page)",point)
        self.assertIn("FLAG_NOT_TOUCHABLE",point)
        self.assertIn("FLAG_NOT_FOCUSABLE",point)
        self.assertIn("ElysiumOverlayInput.passiveAlpha",point)
        self.assertIn("Rect.intersects(bounds",point)
        self.assertIn("!pin.current()",point)
        self.assertIn("now-screenPointerVerified>500",point)
        self.assertIn("screenPointerExpires",point)
        self.assertIn("windows.removeViewImmediate(old)",point)
        self.assertNotIn("performAction",point)
        self.assertNotIn("dispatchGesture",point)
        self.assertNotIn("advance(",point)
        retirement=s[s.index("private void retireScreenTranslation()"):s.index("private boolean showTranslationDialog(")]
        self.assertIn("retireScreenPointer()",retirement)


if __name__ == "__main__":
    unittest.main()
