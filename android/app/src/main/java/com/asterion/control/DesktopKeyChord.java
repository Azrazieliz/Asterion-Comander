package com.asterion.control;

import java.util.ArrayList;
import java.util.List;

/** Existing physical Windows named-key route, not literal Unicode text. */
final class DesktopKeyChord {
    static final List<String> MODIFIERS=List.of("ctrl","shift","alt","winleft");
    static final List<String> LABELS=List.of("Ctrl","Shift","Alt","Windows");
    static final List<String> KEYS;
    static {
        ArrayList<String> keys=new ArrayList<>(List.of("enter","space","esc","tab","backspace","delete",
            "insert","home","end","pageup","pagedown","left","right","up","down","printscreen",
            "pause","capslock","numlock","scrolllock","apps","ctrl","shift","alt","winleft"));
        for(int i=1;i<=24;i++)keys.add("f"+i);
        for(char key='a';key<='z';key++)keys.add(String.valueOf(key));
        for(char key='0';key<='9';key++)keys.add(String.valueOf(key));
        KEYS=List.copyOf(keys);
    }
    private DesktopKeyChord(){}
    static String[] keys(boolean[] modifiers,String key){
        if(modifiers==null||modifiers.length!=MODIFIERS.size()||!KEYS.contains(key))
            throw new IllegalArgumentException("Invalid Windows key selection");
        ArrayList<String> chord=new ArrayList<>();
        for(int i=0;i<modifiers.length;i++)if(modifiers[i]&&!MODIFIERS.get(i).equals(key))chord.add(MODIFIERS.get(i));
        chord.add(key);
        return chord.toArray(new String[0]);
    }
    static String label(String key){
        int modifier=MODIFIERS.indexOf(key);
        if(modifier>=0)return LABELS.get(modifier);
        return switch(key){
            case "pageup"->"Page Up";case "pagedown"->"Page Down";case "printscreen"->"Print Screen";
            case "numlock"->"Num Lock";case "capslock"->"Caps Lock";case "scrolllock"->"Scroll Lock";
            case "esc"->"Esc";case "apps"->"Menu";default->key.length()==1||key.startsWith("f")?key.toUpperCase(java.util.Locale.ROOT):
                Character.toUpperCase(key.charAt(0))+key.substring(1);
        };
    }
}
