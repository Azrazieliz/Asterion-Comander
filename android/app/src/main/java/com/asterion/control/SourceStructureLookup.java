package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read-only presentation of exact native structural source analysis.
 * Lexical call candidates are never presented as compiler-resolved behavior. */
final class SourceStructureLookup {
    private SourceStructureLookup(){}
    static String language(String name){
        int dot=name.lastIndexOf('.');
        if(dot<0)return "";
        return switch(name.substring(dot+1).toLowerCase(Locale.ROOT)){
            case "rs"->"rust";case "java"->"java";case "kt","kts"->"kotlin";case "xml"->"xml";case "gradle"->"groovy";case "py","pyw"->"python";
            case "c","h"->"c";case "cc","cpp","cxx","hpp","hh","hxx"->"cpp";
            case "cs"->"csharp";case "js","mjs","cjs"->"javascript";case "ts","mts","cts"->"typescript";
            default->"";
        };
    }
    static boolean requested(String prompt,String filename){
        if(language(filename).isEmpty())return false;
        String q=prompt.strip().toLowerCase(Locale.ROOT).replaceAll("[.?!]+$","").strip();
        q=q.replaceFirst("^(?:please |could you |can you |would you )","");
        return q.matches("(?s)^(?:analy[sz]e|inspect|explain|describe) (?:this )?(?:code|source(?: file)?|program|file)(?: structure)?$")||
            q.matches("(?s)^(?:(?:show|list|identify|find|what are) )?(?:(?:all|the) )?(?:functions|methods|classes|symbols|imports|dependencies|call sites|source structure)(?: (?:in|of) (?:this|the) (?:code|source(?: file)?|program|file))?$");
    }
    private static boolean exactInventory(String prompt){
        String q=prompt.strip().toLowerCase(Locale.ROOT);
        return q.matches("(?s).*(?:functions|methods|classes|symbols|imports|dependencies|call sites|source structure).*");
    }
    static DocumentLookup.Answer present(String source,String path,String language,String prompt,JSONObject receipt)throws Exception{
        if(receipt==null||!"asterion.control.source-structure/1".equals(receipt.opt("schema"))||
            !Boolean.FALSE.equals(receipt.opt("external_intelligence_used")))return null;
        JSONObject observed=receipt.optJSONObject("observed");JSONArray files=receipt.optJSONArray("files");
        if(observed==null||!Boolean.TRUE.equals(observed.opt("source_digests"))||!Boolean.TRUE.equals(observed.opt("lexical_spans"))||
            files==null||files.length()!=1)return null;
        JSONObject file=files.optJSONObject(0);
        String digest=DocumentLookup.sourceDigest(source);
        if(file==null||!path.equals(file.opt("path"))||!language.equals(file.opt("language"))||
            !digest.equals(file.opt("source_sha256")))return null;
        byte[] bytes=source.getBytes(StandardCharsets.UTF_8);
        JSONArray symbols=file.optJSONArray("symbols"),calls=receipt.optJSONArray("calls"),deps=receipt.optJSONArray("dependencies");
        if(symbols==null||calls==null||deps==null)return null;
        boolean parsed="native RustPython syntax".equals(file.optString("parser"));
        StringBuilder out=new StringBuilder(parsed?"Native parsed source · ":"Native source structure · ").append(language)
            .append("\n").append(file.optInt("lines")).append(" lines · ").append(symbols.length()).append(parsed?" parsed declarations · ":" lexical declarations · ")
            .append(calls.length()).append(" call sites · ").append(deps.length()).append(" dependency declarations");
        if(symbols.length()>0){
            out.append("\n\nDeclarations");
            for(int i=0;i<symbols.length();i++){
                JSONObject row=symbols.optJSONObject(i);
                if(row==null||!path.equals(row.opt("path")))return null;
                long begin=row.optLong("byte_start",-1),end=row.optLong("byte_end",-1);
                int line=row.optInt("line"),last=row.optInt("end_line");
                if(begin<0||end<=begin||end>bytes.length||line<1||last<line)return null;
                String name=row.optString("name"),kind=row.optString("kind");
                if(name.isBlank()||kind.isBlank()||name.contains("\n")||kind.contains("\n"))return null;
                out.append("\n• ").append(kind).append(" ").append(name).append(" · lines ").append(line);
                if(last!=line)out.append("–").append(last);
            }
        }
        if(deps.length()>0){
            out.append("\n\nDependency declarations");
            for(int i=0;i<deps.length();i++){
                JSONObject row=deps.optJSONObject(i);
                if(row==null||!path.equals(row.opt("path"))||row.optInt("line")<1)return null;
                out.append("\n• ").append(row.optString("target")).append(" · line ").append(row.optInt("line"));
            }
        }
        if(calls.length()>0){
            out.append("\n\nCall sites (not compiler-resolved)");
            for(int i=0;i<calls.length();i++){
                JSONObject row=calls.optJSONObject(i);
                if(row==null||!path.equals(row.opt("path"))||row.optInt("line")<1)return null;
                String resolution=row.optString("resolution");
                if(!Set.of("candidate","ambiguous","unresolved").contains(resolution))return null;
                String qualifier=row.isNull("qualifier")?"":row.optString("qualifier")+".";
                out.append("\n• ").append(qualifier).append(row.optString("target")).append(" · line ").append(row.optInt("line"))
                    .append(" · ").append(resolution);
            }
        }
        out.append(parsed?"\n\nExact selected Python source was parsed locally. This is syntax evidence, not proof of dynamic runtime behavior or general software-engineering competence.":"\n\nExact selected source was inspected locally. This is lexical structure, not a proof of runtime behavior, compiler correctness or general software-engineering competence.");
        return new DocumentLookup.Answer(out.toString(),exactInventory(prompt));
    }
}
