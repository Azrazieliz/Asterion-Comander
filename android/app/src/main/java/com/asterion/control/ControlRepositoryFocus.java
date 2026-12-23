package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;

/** Source-bound investigation focus: objective terms select original owned
 * declarations and the existing measured call graph expands their possible
 * affected callers. This is transparent lexical/source relevance, not a
 * fabricated semantic diagnosis, compiler binding or permission to edit. */
final class ControlRepositoryFocus {
    private ControlRepositoryFocus(){}
    record Node(JSONObject entry,String path,String id,Set<String> direct,Set<String> context){}
    record Result(JSONArray entries,JSONObject report){}
    private static Set<String> terms(String text){
        TreeSet<String> out=new TreeSet<>();
        if(text==null)return out;
        String split=text.replaceAll("([\\p{Ll}\\p{Nd}])([\\p{Lu}])","$1 $2").replaceAll("([\\p{Lu}])([\\p{Lu}][\\p{Ll}])","$1 $2").toLowerCase(Locale.ROOT);
        for(String word:split.split("[^\\p{L}\\p{N}]+")){if(word.isBlank())continue;out.add(word);
            // Keep the original term as well as a conservative English
            // singular candidate for source identifiers such as Downloads.
            if(word.length()>4&&word.endsWith("ies"))out.add(word.substring(0,word.length()-3)+"y");
            else if(word.length()>3&&word.endsWith("s")&&!word.endsWith("ss"))out.add(word.substring(0,word.length()-1));
        }return out;
    }
    private static void sourceTypeTerms(Object value,Set<String> out)throws Exception{
        if(value instanceof JSONObject row){for(String key:new String[]{"name","writtenName","qualifiedName","sourceSpelling"})if(row.opt(key) instanceof String text)out.addAll(terms(text));
            for(String key:new String[]{"parameters","primaryConstructorParameters","arguments","supertypes","returnType","receiverType","receiver","type","aliasedType"}){Object child=row.opt(key);if(child!=null)sourceTypeTerms(child,out);}}
        else if(value instanceof JSONArray rows)for(int i=0;i<rows.length();i++)sourceTypeTerms(rows.get(i),out);
    }
    private static boolean sameDeclaration(JSONObject symbol,JSONObject entry){
        if(!entry.optString("symbol").equals(symbol.opt("name")))return false;
        String language=entry.optString("language");
        if("java".equals(language)||"kotlin".equals(language)){
            JSONObject sig=symbol.optJSONObject(language+"ValueSignature");if(sig==null)return false;
            if(!entry.optJSONArray("parameterTypes").toString().equals(sig.optJSONArray("parameterTypes").toString()))return false;
            return !"java".equals(language)||entry.optString("type").equals(sig.optString("owner"));
        }return true;
    }
    static Result select(JSONObject index,String objective)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original engineering objective");
        JSONArray units=index.getJSONArray("units"),links=index.getJSONArray("links");
        long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
        // Additional focus maps scale with admitted original source graph
        // size, not a fixed number of files or functions.
        long need=units.length()*4096L+links.length()*512L;
        if(need>free/2)throw new IllegalArgumentException("Insufficient current memory for repository objective focus");
        List<Node> nodes=new ArrayList<>();Map<String,List<Integer>> bySymbol=new HashMap<>();
        Map<String,Set<String>> pathContext=new HashMap<>();
        for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);
            if(!"gradle-source-owner".equals(link.opt("kind")))continue;Set<String> labels=pathContext.computeIfAbsent(link.optString("path"),k->new TreeSet<>());
            JSONArray owners=link.optJSONArray("ownerCandidates");for(int j=0;owners!=null&&j<owners.length();j++){JSONObject owner=owners.getJSONObject(j);labels.addAll(terms(owner.optString("module")));labels.addAll(terms(owner.optString("directory")));}}
        for(int i=0;i<units.length();i++){
            JSONObject unit=units.getJSONObject(i);String path=unit.optString("path");JSONObject file=unit.optJSONObject("file");if(file==null)continue;
            JSONArray entries=ControlRepositoryAcquisition.mappedEntriesForUnit(unit,true),symbols=file.optJSONArray("symbols");
            Set<String> common=new TreeSet<>(terms(path));common.addAll(terms(unit.optString("module")));common.addAll(pathContext.getOrDefault(path,Set.of()));
            for(int j=0;j<entries.length();j++){JSONObject entry=entries.getJSONObject(j);Set<String> direct=terms(entry.optString("symbol"));direct.addAll(terms(entry.optString("type")));
                String basename=path.substring(path.lastIndexOf('/')+1);if(objective.toLowerCase(Locale.ROOT).contains(basename.toLowerCase(Locale.ROOT)))direct.addAll(terms(basename));
                Set<String> context=new TreeSet<>(common);String symbolId="";
                for(int k=0;symbols!=null&&k<symbols.length();k++){JSONObject symbol=symbols.getJSONObject(k);if(!sameDeclaration(symbol,entry))continue;
                    if(!symbolId.isEmpty()&&!symbolId.equals(symbol.optString("id"))){symbolId="";break;}symbolId=symbol.optString("id");
                    for(String key:new String[]{"javaOwner","kotlinPackage"})context.addAll(terms(symbol.optString(key)));
                    sourceTypeTerms(symbol.opt("kotlinDeclaredTypeHeader"),context);sourceTypeTerms(symbol.opt("kotlinAnnotations"),context);
                }
                Node node=new Node(entry,path,symbolId,Set.copyOf(direct),Set.copyOf(context));int n=nodes.size();nodes.add(node);
                if(!symbolId.isBlank())bySymbol.computeIfAbsent(path+"\n"+symbolId,k->new ArrayList<>()).add(n);
            }
        }
        if(nodes.isEmpty())throw new IllegalArgumentException("No mapped original source functions are available");
        Set<String> requested=terms(objective);
        Map<String,Integer> frequency=new HashMap<>(),directFrequency=new HashMap<>();
        for(Node node:nodes){Set<String> all=new HashSet<>(node.context());all.addAll(node.direct());for(String word:requested){if(all.contains(word))frequency.merge(word,1,Integer::sum);if(node.direct().contains(word))directFrequency.merge(word,1,Integer::sum);}}
        LinkedHashMap<Integer,Set<String>> selected=new LinkedHashMap<>();
        // Per informative objective term keep all strongest exact source
        // witnesses, rather than choosing an arbitrary first matching symbol.
        for(String word:requested){int df=frequency.getOrDefault(word,0),directDf=directFrequency.getOrDefault(word,0);if(df==0||(df==nodes.size()&&nodes.size()>1&&(directDf==0||directDf==nodes.size())))continue;
            int best=0;for(Node node:nodes)best=Math.max(best,node.direct().contains(word)?2:node.context().contains(word)?1:0);
            for(int i=0;i<nodes.size();i++){Node node=nodes.get(i);int strength=node.direct().contains(word)?2:node.context().contains(word)?1:0;
                if(strength==best&&best>0)selected.computeIfAbsent(i,k->new TreeSet<>()).add(word);}
        }
        if(selected.isEmpty())throw new IllegalArgumentException("No discriminating original source declaration matches this objective");
        Map<Integer,Set<Integer>> callers=new HashMap<>();
        for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);if(!"call-site".equals(link.opt("kind")))continue;
            List<Integer> from=bySymbol.getOrDefault(link.optString("path")+"\n"+link.optString("caller"),List.of());
            JSONArray candidates=link.optJSONArray("candidateSymbols");for(int j=0;candidates!=null&&j<candidates.length();j++){JSONObject c=candidates.getJSONObject(j);
                for(int target:bySymbol.getOrDefault(c.optString("path")+"\n"+c.optString("symbol"),List.of()))callers.computeIfAbsent(target,k->new LinkedHashSet<>()).addAll(from);}
        }
        LinkedHashSet<Integer> closure=new LinkedHashSet<>(selected.keySet());ArrayDeque<Integer> pending=new ArrayDeque<>(closure);
        Map<Integer,Integer> predecessor=new HashMap<>();
        while(!pending.isEmpty()){int target=pending.remove();for(int caller:callers.getOrDefault(target,Set.of()))if(closure.add(caller)){predecessor.put(caller,target);pending.add(caller);}}
        JSONArray entries=new JSONArray(),witnesses=new JSONArray();for(int i=0;i<nodes.size();i++){if(!closure.contains(i))continue;Node node=nodes.get(i);entries.put(node.entry());
            JSONObject witness=new JSONObject().put("entry",node.entry()).put("sourcePath",node.path()).put("symbolIdentity",node.id());
            if(selected.containsKey(i))witness.put("basis","objective-source-term-match").put("matchedTerms",new JSONArray(selected.get(i)));
            else witness.put("basis","candidate-transitive-caller").put("fromEntry",nodes.get(predecessor.get(i)).entry());
            witnesses.put(witness.put("runtimeBindingEstablished",false));
        }
        JSONObject report=new JSONObject().put("schema","asterion.control.repository-objective-focus/1").put("objective",objective)
            .put("snapshotDigest",index.getString("snapshotDigest")).put("selectionBasis","source declaration and candidate caller graph").put("directEntryCount",selected.size())
            .put("affectedEntryCount",closure.size()).put("witnesses",witnesses).put("generalIntentEstablished",false).put("publicationAuthorized",false);
        return new Result(entries,report);
    }
}
