package com.asterion.control;

import java.text.Normalizer;
import java.util.ArrayList;
import java.util.List;

/** Group names are local tab-organization metadata, never a browsing profile or permission. */
final class BrowserTabGroups {
    private BrowserTabGroups(){}

    static String validName(String input){
        if(input==null)return null;
        String name=Normalizer.normalize(input.strip(),Normalizer.Form.NFC);
        if(name.isEmpty()||name.codePointCount(0,name.length())>60)return null;
        if(name.codePoints().anyMatch(c->Character.isISOControl(c)||Character.getType(c)==Character.FORMAT||
                Character.getType(c)==Character.LINE_SEPARATOR||Character.getType(c)==Character.PARAGRAPH_SEPARATOR))return null;
        return name;
    }

    static String existingName(String name,List<String> names){
        if(name==null)return null;
        for(String existing:names)if(existing.equalsIgnoreCase(name))return existing;
        return null;
    }

    /** Reject a corrupt/misaligned vector as a whole; never infer its tab positions. */
    static List<String> restore(List<?> values,int count){
        if(values==null||values.size()!=count)return null;
        List<String> restored=new ArrayList<>(),names=new ArrayList<>();
        for(Object value:values){
            if(!(value instanceof String text))return null;
            if(text.isEmpty()){restored.add("");continue;}
            String name=validName(text);
            if(name==null)return null;
            String existing=existingName(name,names);
            if(existing==null){names.add(name);restored.add(name);}
            else restored.add(existing);
        }
        return restored;
    }
}
