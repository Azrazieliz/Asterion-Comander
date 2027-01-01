package com.asterion.control;

import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.function.Function;

/** HTML input accept rules. Extensions and MIME types are alternatives, not
 * cumulative requirements. Picker hints never synthesize file content. */
final class BrowserUploadAccept {
    private final Set<String> mime,extensions;
    private final boolean unrestricted;

    private BrowserUploadAccept(Set<String> mime,Set<String> extensions,boolean unrestricted){
        this.mime=Set.copyOf(mime);this.extensions=Set.copyOf(extensions);
        this.unrestricted=unrestricted;
    }

    static BrowserUploadAccept parse(String[] raw){
        Set<String> mime=new LinkedHashSet<>(),extensions=new LinkedHashSet<>();boolean all=false;
        if(raw!=null)for(String line:raw)if(line!=null)for(String token:line.split(",")){
            String rule=token.strip().toLowerCase(Locale.ROOT);
            if("*/*".equals(rule))all=true;
            else if(rule.matches("[a-z0-9!#$&^_.+-]+/(?:[a-z0-9!#$&^_.+-]+|\\*)"))mime.add(rule);
            else if(rule.matches("\\.[a-z0-9][a-z0-9._+-]*"))extensions.add(rule);
        }
        return new BrowserUploadAccept(mime,extensions,all||mime.isEmpty()&&extensions.isEmpty());
    }
    boolean unrestricted(){return unrestricted;}
    record Picker(String baseType,List<String> extraTypes){}

    Picker picker(Function<String,String> mimeFromExtension){
        if(unrestricted)return new Picker("*/*",List.of());
        Set<String> types=new LinkedHashSet<>(mime);
        for(String extension:extensions){
            String resolved=mimeFromExtension.apply(extension.substring(1));
            String type=normalizeMime(resolved);
            if(type==null)return new Picker("*/*",List.of()); // provider cannot filter unknown extensions
            types.add(type);
        }
        if(types.size()==1)return new Picker(types.iterator().next(),List.of());
        String major=null;
        for(String type:types){
            String top=type.substring(0,type.indexOf('/'));
            if(major==null)major=top;else if(!major.equals(top)){major="*";break;}
        }
        String base=major+"/*";
        return types.contains(base)?new Picker(base,List.of()):new Picker(base,new ArrayList<>(types));
    }
    boolean accepts(String providerType,String displayName,Function<String,String> mimeFromExtension){
        if(unrestricted)return true;
        String name=displayName==null?"":displayName.toLowerCase(Locale.ROOT);
        for(String extension:extensions)if(name.endsWith(extension))return true;
        String type=normalizeMime(providerType);
        if(type==null||"application/octet-stream".equals(type)){
            int dot=name.lastIndexOf('.');
            if(dot>=0&&dot+1<name.length()){
                String inferred=normalizeMime(mimeFromExtension.apply(name.substring(dot+1)));
                if(inferred!=null)type=inferred;
            }
        }
        if(type==null)return false;
        int slash=type.indexOf('/');
        return mime.contains(type)||mime.contains(type.substring(0,slash)+"/*");
    }
    private static String normalizeMime(String value){
        if(value==null)return null;
        String type=value.split(";",2)[0].strip().toLowerCase(Locale.ROOT);
        return type.matches("[a-z0-9!#$&^_.+-]+/[a-z0-9!#$&^_.+-]+")?type:null;
    }
}
