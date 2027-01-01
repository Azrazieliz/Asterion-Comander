package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** A unique actually observed accessible region, in Android screen coordinates.
 * No pixel-to-screen transform, target action or click authority is inferred. */
final class ElysiumScreenPointer {
    private ElysiumScreenPointer(){}
    record Bounds(int left,int top,int right,int bottom){}
    record Target(String text,String kind,String pkg,int window,long generation,Bounds bounds){}
    static Target selected(String text,String kind,JSONObject receipt,long generation){
        if(text==null||text.isBlank()||receipt==null||!Boolean.TRUE.equals(receipt.opt("ok")))return null;
        JSONObject pixels=receipt.optJSONObject("pixels"),page=receipt.optJSONObject("accessibility");
        if(pixels==null||!Boolean.TRUE.equals(pixels.opt("available"))||!Boolean.FALSE.equals(pixels.opt("near_black"))||pixels.optLong("generation",-1)!=generation||!validPage(page))return null;
        Bounds bounds=unique(text,kind,receipt.optJSONArray("text_regions"));if(bounds==null)return null;
        return new Target(text,kind,page.optString("foreground_package"),page.optInt("window_id",-1),generation,bounds);
    }
    static boolean current(Target expected,JSONObject page){
        if(expected==null||!validPage(page)||!expected.pkg().equals(page.optString("foreground_package"))||expected.window()!=page.optInt("window_id",-1))return false;
        return expected.bounds().equals(unique(expected.text(),expected.kind(),page.optJSONArray("regions")));
    }
    private static boolean validPage(JSONObject page){
        return page!=null&&Boolean.TRUE.equals(page.opt("available"))&&Boolean.FALSE.equals(page.opt("truncated"))&&
            "accessibility_screen".equals(page.optString("coordinate_space"))&&!page.optString("foreground_package").isBlank()&&page.optInt("window_id",-1)>=0;
    }
    private static Bounds unique(String text,String kind,JSONArray rows){
        if(rows==null||!("Text".equals(kind)||"Accessible description".equals(kind)))return null;
        Bounds found=null;int count=0;
        for(int i=0;i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i);if(row==null)return null;
            String value=row.optString("text","").strip(),label="Text";
            if(value.isEmpty()){value=row.optString("description","").strip();label="Accessible description";}
            if(!text.equals(value)||!kind.equals(label))continue;
            // Duplicate equal text is not an independently identifiable object,
            // even if two accessibility nodes happen to share the same bounds.
            if(++count!=1)return null;
            JSONArray b=row.optJSONArray("bounds");if(b==null||b.length()!=4)return null;
            for(int j=0;j<4;j++){Object raw=b.opt(j);if(!(raw instanceof Integer||raw instanceof Long)||((Number)raw).longValue()<Integer.MIN_VALUE||((Number)raw).longValue()>Integer.MAX_VALUE)return null;}
            int l=b.optInt(0),t=b.optInt(1),r=b.optInt(2),bottom=b.optInt(3);
            if(r<=l||bottom<=t)return null;found=new Bounds(l,t,r,bottom);
        }
        return found;
    }
}
