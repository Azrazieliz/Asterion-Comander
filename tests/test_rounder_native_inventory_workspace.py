"""Production Rounder inventory validation using inert typed JSON fixtures."""
from pathlib import Path
import os
import shutil
import subprocess

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"


def test_original_rounder_scope_cursor_count_and_receipt_contract(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    files={
      "org/json/JSONObject.java":'''package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
 public static final Object NULL=new Object();
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);}
 public boolean has(String k){return containsKey(k);}
 public String optString(String k){Object v=get(k);return v==null?"":v.toString();}
 public JSONArray optJSONArray(String k){Object v=get(k);return v instanceof JSONArray?(JSONArray)v:null;}
 public JSONArray getJSONArray(String k){return (JSONArray)get(k);}
 public JSONObject optJSONObject(String k){Object v=get(k);return v instanceof JSONObject?(JSONObject)v:null;}
}''',
      "org/json/JSONArray.java":'''package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
 public JSONArray put(Object value){add(value);return this;}
 public int length(){return size();}
 public JSONObject getJSONObject(int i){return (JSONObject)get(i);}
}''',
      "com/asterion/control/RounderInventoryHost.java":r'''
package com.asterion.control;
import org.json.*;
class AppBridge {
 static boolean uniqueAction(JSONArray actions,String name){
   int matches=0;for(int i=0;i<actions.length();i++)if(name.equals(actions.getJSONObject(i).opt("name")))matches++;return matches==1;
 }
}
public class RounderInventoryHost{
 static final String PKG=RounderInventoryContract.PACKAGE,META=RounderInventoryContract.META,PAGE=RounderInventoryContract.PAGE;
 static final String ID="rounder-inventory-"+"a".repeat(32), REV="b".repeat(64),ACCOUNT="c".repeat(24),ROOT="/Folder";
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 interface Check{void run()throws Exception;}
 static void deny(Check action)throws Exception{try{action.run();throw new AssertionError("Invalid inventory admitted");}catch(SecurityException expected){}}
 static JSONObject pack()throws Exception{return new JSONObject().put("ok",true).put("package",PKG).put("owner_approved",true)
   .put("capabilities_available",true).put("authority_revision",REV).put("actions",new JSONArray().put(new JSONObject().put("name",META)).put(new JSONObject().put("name",PAGE)));}
 static JSONObject meta(){return new JSONObject().put("status","completed").put("root",ROOT).put("account_fingerprint",ACCOUNT)
   .put("generation",7).put("entries",2).put("complete_for_index_generation",true);}
 static JSONObject row(String path){return new JSONObject().put("path",path).put("parent",ROOT).put("name",path.substring(ROOT.length()+1))
   .put("type","file").put("folder",false).put("size",12).put("modified",1).put("md5",JSONObject.NULL);}
 static JSONObject page(String path,boolean more){return new JSONObject().put("status","completed").put("root",ROOT).put("account_fingerprint",ACCOUNT)
   .put("generation",7).put("items",new JSONArray().put(row(path))).put("count",1).put("has_more",more).put("next_after",path);}
 static JSONObject bound(JSONObject result,String action){return new JSONObject().put("ok",true).put("status","completed").put("package",PKG).put("request_id",ID)
   .put("result",new JSONObject().put("ok",true).put("status","completed").put("request_id",ID).put("action",action).put("result",result));}
 public static void main(String[] args)throws Exception{
   require(RounderInventoryContract.supports(pack()));
   require(!RounderInventoryContract.supports(pack().put("package","different")));
   require(!RounderInventoryContract.supports(pack().put("owner_approved","true")));
   JSONObject dup=pack();dup.getJSONArray("actions").put(new JSONObject().put("name",PAGE));
   require(!RounderInventoryContract.supports(dup));
   var meta=RounderInventoryContract.observe(bound(meta(),META),ID,META);
   var scope=RounderInventoryContract.scope(meta.body());
   require(scope.entries()==2&&scope.generation()==7);
   deny(()->RounderInventoryContract.observe(bound(meta(),PAGE),ID,META));
   deny(()->RounderInventoryContract.observe(bound(meta(),META).put("request_id","replacement"),ID,META));
   deny(()->RounderInventoryContract.scope(meta().put("complete_for_index_generation",false)));
   // UTF-8 SQLite BINARY order is not Java UTF-16 String order.
   String first=ROOT+"/\uE000.txt",second=ROOT+"/\uD83D\uDE00.txt";
   var one=RounderInventoryContract.page(scope,"",0,page(first,true));
   var two=RounderInventoryContract.page(scope,one.next(),one.seen(),page(second,false));
   require(one.more()&&!two.more()&&two.seen()==2&&two.rows().get(0).path().equals(second));
   deny(()->RounderInventoryContract.page(scope,second,1,page(first,false)));
   deny(()->RounderInventoryContract.page(scope,"",0,page(ROOT+"/../private",true)));
   deny(()->RounderInventoryContract.page(scope,"",0,page(first,true).put("generation",8)));
   deny(()->RounderInventoryContract.page(scope,"",0,page(first,true).put("account_fingerprint","d".repeat(24))));
   deny(()->RounderInventoryContract.page(scope,"",0,page(first,false)));
   deny(()->RounderInventoryContract.page(scope,"",0,page(first,true).put("next_after",second)));
   JSONObject intent=RounderInventoryContract.invocation(REV,PAGE,ID,scope,first);
   require(REV.equals(intent.opt("expected_authority_revision"))&&first.equals(intent.optJSONObject("payload").opt("after")));
   deny(()->RounderInventoryContract.invocation(REV,"download",ID,scope,first));
   require("unknown".equals(RounderInventoryContract.observe(new JSONObject().put("ok",false).put("package",PKG).put("request_id",ID).put("status","outcome_unknown"),ID,PAGE).state()));
   System.out.println("Exact signed actions, original receipt, complete scope, UTF-8 cursor, escaped rows, account/generation and total count passed");
 }
}
'''}
    paths=[]
    for name,value in files.items():
        path=tmp_path/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(value);paths.append(str(path))
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"RounderInventoryContract.java"),*paths],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.RounderInventoryHost"],check=True,timeout=15)
