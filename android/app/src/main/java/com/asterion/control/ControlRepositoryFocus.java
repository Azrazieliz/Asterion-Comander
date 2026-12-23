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
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.charset.CodingErrorAction;
import java.util.regex.Pattern;

/** Source-bound investigation focus: objective terms select original owned
 * declarations and the existing measured call graph expands their possible
 * affected callers. This is transparent lexical/source relevance, not a
 * fabricated semantic diagnosis, compiler binding or permission to edit. */
final class ControlRepositoryFocus {
    private ControlRepositoryFocus(){}
    @FunctionalInterface interface SourceReader { byte[] read(String path,String expectedSha256)throws Exception; }
    record Node(JSONObject entry,String path,String id,Set<String> direct,Set<String> context,Set<String> body,JSONObject originalSpan){}
    record Result(JSONArray entries,JSONObject report){}
    private static final Pattern WORD=Pattern.compile("[\\p{L}\\p{N}]+");
    private static final Pattern CAMEL=Pattern.compile("([\\p{Ll}\\p{Nd}])([\\p{Lu}])");
    private static final Pattern ACRONYM=Pattern.compile("([\\p{Lu}])([\\p{Lu}][\\p{Ll}])");
    private static Set<String> terms(String text){return terms(text,null);}
    private static Set<String> terms(String text,Set<String> desired){
        TreeSet<String> out=new TreeSet<>();if(text==null)return out;
        var matcher=WORD.matcher(text);
        while(matcher.find()){
            String split=ACRONYM.matcher(CAMEL.matcher(matcher.group()).replaceAll("$1 $2")).replaceAll("$1 $2").toLowerCase(Locale.ROOT);
            for(String word:split.split(" ")){if(word.isBlank())continue;
                if(desired==null||desired.contains(word))out.add(word);
                String singular=word.length()>4&&word.endsWith("ies")?word.substring(0,word.length()-3)+"y":
                    word.length()>3&&word.endsWith("s")&&!word.endsWith("ss")?word.substring(0,word.length()-1):null;
                if(singular!=null&&(desired==null||desired.contains(singular)))out.add(singular);
            }
        }return out;
    }
    private static int strength(Node node,String word){return node.direct().contains(word)?3:node.body().contains(word)?2:node.context().contains(word)?1:0;}
    private static void expand(Set<Integer> seeds,Map<Integer,Set<Integer>> graph,LinkedHashSet<Integer> closure,Map<Integer,Integer> predecessor,Map<Integer,String> route,String basis){
        Set<Integer> visited=new HashSet<>(seeds);ArrayDeque<Integer> pending=new ArrayDeque<>(seeds);
        while(!pending.isEmpty()){
            int node=pending.remove();for(int next:graph.getOrDefault(node,Set.of()))if(visited.add(next)){
                if(closure.add(next)){predecessor.put(next,node);route.put(next,basis);}pending.add(next);
            }
        }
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
    static Result select(JSONObject index,String objective)throws Exception{return select(index,objective,null);}
    static Result select(JSONObject index,String objective,SourceReader sourceReader)throws Exception{
        if(objective==null||objective.isBlank())throw new IllegalArgumentException("Describe the original engineering objective");
        JSONArray units=index.getJSONArray("units"),links=index.getJSONArray("links");
        long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
        // Additional focus maps scale with admitted original source graph
        // size, not a fixed number of files or functions.
        long need=units.length()*4096L+links.length()*512L;
        if(need>free/2)throw new IllegalArgumentException("Insufficient current memory for repository objective focus");
        List<Node> nodes=new ArrayList<>();Map<String,List<Integer>> bySymbol=new HashMap<>();Set<String> requested=terms(objective);
        Map<String,Set<String>> pathContext=new HashMap<>();
        for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);
            if(!"gradle-source-owner".equals(link.opt("kind")))continue;Set<String> labels=pathContext.computeIfAbsent(link.optString("path"),k->new TreeSet<>());
            JSONArray owners=link.optJSONArray("ownerCandidates");for(int j=0;owners!=null&&j<owners.length();j++){JSONObject owner=owners.getJSONObject(j);labels.addAll(terms(owner.optString("module")));labels.addAll(terms(owner.optString("directory")));}}
        for(int i=0;i<units.length();i++){
            JSONObject unit=units.getJSONObject(i);String path=unit.optString("path");JSONObject file=unit.optJSONObject("file");if(file==null)continue;
            JSONArray entries=ControlRepositoryAcquisition.mappedEntriesForUnit(unit,true),symbols=file.optJSONArray("symbols");
            Set<String> common=new TreeSet<>(terms(path));common.addAll(terms(unit.optString("module")));common.addAll(pathContext.getOrDefault(path,Set.of()));
            byte[] original=null;String sourceSha=file.optString("source_sha256");
            if(sourceReader!=null&&entries.length()>0){
                if(!sourceSha.matches("[a-f0-9]{64}")||!sourceSha.equals(unit.optString("sourceSha256")))throw new SecurityException("focused_original_source_identity_changed");
                original=sourceReader.read(path,sourceSha);
                if(original.length>free/4)throw new IllegalArgumentException("Insufficient current memory for original source focus");
            }
            for(int j=0;j<entries.length();j++){JSONObject entry=entries.getJSONObject(j);Set<String> direct=terms(entry.optString("symbol"));direct.addAll(terms(entry.optString("type")));
                String basename=path.substring(path.lastIndexOf('/')+1);if(objective.toLowerCase(Locale.ROOT).contains(basename.toLowerCase(Locale.ROOT)))direct.addAll(terms(basename));
                Set<String> context=new TreeSet<>(common);String symbolId="";JSONObject symbolWitness=null;
                for(int k=0;symbols!=null&&k<symbols.length();k++){JSONObject symbol=symbols.getJSONObject(k);if(!sameDeclaration(symbol,entry))continue;
                    if(!symbolId.isEmpty()&&!symbolId.equals(symbol.optString("id"))){symbolId="";symbolWitness=null;break;}symbolId=symbol.optString("id");symbolWitness=symbol;
                    for(String key:new String[]{"javaOwner","kotlinPackage"})context.addAll(terms(symbol.optString(key)));
                    sourceTypeTerms(symbol.opt("kotlinDeclaredTypeHeader"),context);sourceTypeTerms(symbol.opt("kotlinAnnotations"),context);
                }
                Set<String> body=new TreeSet<>();JSONObject span=null;
                if(original!=null&&symbolWitness!=null&&!symbolId.isBlank()){
                    int start=symbolWitness.optInt("byte_start",-1),end=symbolWitness.optInt("byte_end",-1);
                    if(start>=0&&end>start&&end<=original.length){
                        // Native declarations are measured in original UTF-8
                        // bytes, not Java UTF-16 indices. Refuse invalid spans.
                        String declaration=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original,start,end-start)).toString();
                        body.addAll(terms(declaration,requested));
                        span=new JSONObject().put("sourceSha256",sourceSha).put("startByte",start).put("endByte",end);
                    }
                }
                Node node=new Node(entry,path,symbolId,Set.copyOf(direct),Set.copyOf(context),Set.copyOf(body),span);int n=nodes.size();nodes.add(node);
                if(!symbolId.isBlank())bySymbol.computeIfAbsent(path+"\n"+symbolId,k->new ArrayList<>()).add(n);
            }
        }
        if(nodes.isEmpty())throw new IllegalArgumentException("No mapped original source functions are available");
        Map<String,Integer> frequency=new HashMap<>(),directFrequency=new HashMap<>();
        for(Node node:nodes){Set<String> all=new HashSet<>(node.context());all.addAll(node.direct());all.addAll(node.body());for(String word:requested){if(all.contains(word))frequency.merge(word,1,Integer::sum);if(node.direct().contains(word))directFrequency.merge(word,1,Integer::sum);}}
        LinkedHashMap<Integer,Set<String>> selected=new LinkedHashMap<>();
        // Per informative objective term keep all strongest exact source
        // witnesses, rather than choosing an arbitrary first matching symbol.
        for(String word:requested){int df=frequency.getOrDefault(word,0),directDf=directFrequency.getOrDefault(word,0);if(df==0||(df==nodes.size()&&nodes.size()>1&&(directDf==0||directDf==nodes.size())))continue;
            int best=0;for(Node node:nodes)best=Math.max(best,strength(node,word));
            for(int i=0;i<nodes.size();i++){Node node=nodes.get(i);int strength=strength(node,word);
                if(strength==best&&best>0)selected.computeIfAbsent(i,k->new TreeSet<>()).add(word);}
        }
        Map<Integer,JSONArray> contextual=new LinkedHashMap<>();
        if(selected.isEmpty()&&NativeControlKernel.available()){
            // Use the phone-local learned language component only when the
            // original request did not bind any discriminating source
            // terms. The vocabulary comes from the exact retained source
            // declarations/types/paths, not a predefined project lexicon.
            Map<String,Integer> allTerms=new java.util.TreeMap<>(),directTerms=new java.util.TreeMap<>();
            for(Node node:nodes){Set<String> labels=new HashSet<>(node.context());labels.addAll(node.direct());
                for(String label:labels)allTerms.merge(label,1,Integer::sum);
                for(String label:node.direct())directTerms.merge(label,1,Integer::sum);
            }
            JSONArray vocabulary=new JSONArray();for(var term:allTerms.entrySet()){
                if(term.getValue()==nodes.size()&&nodes.size()>1)continue;
                vocabulary.put(new JSONObject().put("term",term.getKey()).put("frequency",term.getValue()).put("directFrequency",directTerms.getOrDefault(term.getKey(),0)));
            }
            long currentFree=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
            JSONObject report=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.rank_source_vocabulary")
                .put("text",objective).put("vocabulary",vocabulary).put("grant",new JSONObject().put("memoryBytes",Math.max(1,currentFree/4))));
            if(!"asterion.control.source-vocabulary-hypotheses/1".equals(report.opt("schema"))||
                !Boolean.FALSE.equals(report.opt("meaningEstablished"))||!Boolean.FALSE.equals(report.opt("externalEffectsAuthorized")))
                throw new SecurityException("invalid_contextual_source_retrieval");
            JSONArray hypotheses=report.getJSONArray("hypotheses");
            for(int i=0;i<hypotheses.length();i++){JSONObject hypothesis=hypotheses.getJSONObject(i);JSONArray alternatives=hypothesis.getJSONArray("alternatives");
                for(int j=0;j<alternatives.length();j++){JSONObject candidate=alternatives.getJSONObject(j);String label=candidate.getString("sourceTerm");
                    if(!allTerms.containsKey(label))throw new SecurityException("contextual_source_term_not_admitted");
                    int best=0;for(Node node:nodes)best=Math.max(best,node.direct().contains(label)?2:node.context().contains(label)?1:0);
                    for(int n=0;n<nodes.size();n++){Node node=nodes.get(n);int score=node.direct().contains(label)?2:node.context().contains(label)?1:0;
                        if(best>0&&score==best){contextual.computeIfAbsent(n,k->new JSONArray()).put(new JSONObject().put("objectiveSurface",hypothesis.getString("objectiveSurface"))
                                .put("objectiveSourceSpan",hypothesis.getJSONArray("sourceSpan")).put("candidate",candidate).put("semanticRevision",report.getString("semanticRevision"))
                                .put("lexicalEquivalenceEstablished",false));}
                    }
                }
            }
            // One distributional neighbor can be an unrelated concept.
            // Admit an independently acquired lemma, or corroboration by
            // distinct objective spans and distinct terms in the same
            // original declaration/context including a direct source term.
            // Retain every hypothesis for each admitted source candidate.
            var iterator=contextual.entrySet().iterator();
            while(iterator.hasNext()){var row=iterator.next();Node node=nodes.get(row.getKey());
                Set<String> objectiveTerms=new HashSet<>(),sourceTerms=new TreeSet<>();boolean lemma=false,direct=false;
                JSONArray evidence=row.getValue();
                for(int i=0;i<evidence.length();i++){JSONObject witness=evidence.getJSONObject(i),candidate=witness.getJSONObject("candidate");
                    String label=candidate.getString("sourceTerm");objectiveTerms.add(witness.getJSONArray("objectiveSourceSpan").toString());sourceTerms.add(label);
                    lemma|="original-learned-lemma".equals(candidate.opt("basis"));direct|=node.direct().contains(label);
                }
                if(lemma||(direct&&objectiveTerms.size()>1&&sourceTerms.size()>1))selected.put(row.getKey(),sourceTerms);
                else iterator.remove();
            }
        }
        if(selected.isEmpty())throw new IllegalArgumentException("No discriminating original source evidence or corroborated contextual candidate matches this objective");
        Map<Integer,Set<Integer>> callers=new HashMap<>(),callees=new HashMap<>();
        for(int i=0;i<links.length();i++){JSONObject link=links.getJSONObject(i);if(!"call-site".equals(link.opt("kind")))continue;
            List<Integer> from=bySymbol.getOrDefault(link.optString("path")+"\n"+link.optString("caller"),List.of());
            JSONArray candidates=link.optJSONArray("candidateSymbols");for(int j=0;candidates!=null&&j<candidates.length();j++){JSONObject c=candidates.getJSONObject(j);
                for(int target:bySymbol.getOrDefault(c.optString("path")+"\n"+c.optString("symbol"),List.of())){
                    callers.computeIfAbsent(target,k->new LinkedHashSet<>()).addAll(from);
                    for(int caller:from)callees.computeIfAbsent(caller,k->new LinkedHashSet<>()).add(target);
                }}
        }
        // A failure in a selected entry can originate in a dependency
        // rather than in that entry or an affected caller. Explore both
        // actual candidate graph directions, separately, with explicit
        // evidence for each route. No guessed compiler binding.
        LinkedHashSet<Integer> closure=new LinkedHashSet<>(selected.keySet());
        Map<Integer,Integer> predecessor=new HashMap<>();Map<Integer,String> route=new HashMap<>();
        expand(selected.keySet(),callees,closure,predecessor,route,"candidate-transitive-callee");
        expand(selected.keySet(),callers,closure,predecessor,route,"candidate-transitive-caller");
        JSONArray entries=new JSONArray(),witnesses=new JSONArray();
        for(int i:closure){Node node=nodes.get(i);entries.put(node.entry());
            JSONObject witness=new JSONObject().put("entry",node.entry()).put("sourcePath",node.path()).put("symbolIdentity",node.id());
            if(selected.containsKey(i)){
                Set<String> matched=selected.get(i),body=new TreeSet<>(matched),direct=new TreeSet<>(matched);
                body.retainAll(node.body());direct.retainAll(node.direct());
                witness.put("basis",contextual.containsKey(i)?"contextual-source-candidate":"objective-source-term-match").put("matchedTerms",new JSONArray(matched)).put("matchedDeclarationTerms",new JSONArray(direct))
                    .put("matchedOriginalBodyTerms",new JSONArray(body));
                if(!body.isEmpty()&&node.originalSpan()!=null)witness.put("originalDeclarationSpan",node.originalSpan());
                if(contextual.containsKey(i))witness.put("contextualHypotheses",contextual.get(i));
            }else witness.put("basis",route.get(i)).put("fromEntry",nodes.get(predecessor.get(i)).entry());
            witnesses.put(witness.put("runtimeBindingEstablished",false));
        }
        JSONObject report=new JSONObject().put("schema","asterion.control.repository-objective-focus/1").put("objective",objective)
            .put("snapshotDigest",index.getString("snapshotDigest")).put("selectionBasis","source declaration, exact original body spans, contextual source candidates when necessary, and bidirectional candidate call graph").put("directEntryCount",selected.size())
            .put("affectedEntryCount",closure.size()).put("witnesses",witnesses).put("generalIntentEstablished",false).put("publicationAuthorized",false);
        return new Result(entries,report);
    }
}
