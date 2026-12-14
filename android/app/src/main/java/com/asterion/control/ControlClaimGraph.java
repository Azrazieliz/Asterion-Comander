package com.asterion.control;

import java.text.Normalizer;
import java.util.*;
import java.util.function.BooleanSupplier;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONObject;

/**
 * Additional, conversation-local proof construction for ordinary explanatory
 * text. Claims stay attributed. No inference here can materialize world facts,
 * import an action, grant permission or change the accepted language model.
 */
final class ControlClaimGraph {
    private static final String SCHEMA="asterion.control.explanatory-claims/1";
    private static final String WORD="[\\p{L}][\\p{L}\\p{M}\\p{N}_-]*";
    private static final Pattern NAME=Pattern.compile(WORD);
    private static final Set<String> RESERVED=Set.of("and","or","not","unless","possibly","sometimes","never","only","normally","perhaps",
        "every","all","each","some","no","none","any","if","then","un","une","des","le","la","les","est","sont","et","ou","pas",
        "sans","jamais","chaque","tous","tout","certains","aucun","si","alors","peut","may","must","is","are","was","can","a","an","the","i","you","we","they","je","nous","on","ce","that","this","nothing","everyone","something");
    private static final Pattern COPULA=Pattern.compile("^("+WORD+") (is not|is|n'est pas|est) (.+)$");
    private static final Pattern UNIVERSAL=Pattern.compile("^(every|each|all|no|tout|chaque|aucun|tous les) ("+WORD+") (is not|is|are not|are|n'est pas|est|sont) (.+)$");
    private static final Pattern CONDITIONAL=Pattern.compile("^(if|si) (?:something|it|un objet|il) (is|est) (.+?), (?:then |alors )?(?:it|il) (is not|is|est|n'est pas) (.+)$");
    private static final Pattern QUERY=Pattern.compile("^(?:is ("+WORD+")|est-ce que ("+WORD+") est|("+WORD+") est-il) (.+)\\?$");
    private static final Pattern ALIAS=Pattern.compile("^("+WORD+") (means|signifie) ("+WORD+")$");
    private static final Pattern TRANSLATE=Pattern.compile("^(?:translate|traduis) ("+WORD+") (?:into|en) (english|french|anglais|français)$");
    private static String normalize(String s){
        return Normalizer.normalize(s,Normalizer.Form.NFC).replace('’','\'').toLowerCase(Locale.ROOT).trim().replaceAll("\\s+"," ");
    }
    private static String concept(String text){
        String s=text.replaceFirst("^(?:a |an |un |une )","");
        return NAME.matcher(s).matches()&&!RESERVED.contains(s)&&!Set.of("it","he","she","il","elle").contains(s)?s:null;
    }
    private static boolean negative(String verb){return verb.endsWith("not")||verb.endsWith("pas");}
    private static String literal(String term,boolean negative){return (negative?"-":"+")+term;}
    private static void live(BooleanSupplier stop)throws InterruptedException{
        if(stop.getAsBoolean())throw new InterruptedException("claim_closure_cancelled");
    }
    private static JSONObject proof(String literal,int claim,List<String> needs,JSONArray claims)throws Exception{
        return new JSONObject().put("literal",literal).put("claim",claim).put("requires",new JSONArray(needs))
            .put("sourceId",claims.getJSONObject(claim).getString("sourceId"));
    }
    private static String subject(String noun,JSONObject graph){
        if(Set.of("it","il","elle","he","she").contains(noun))return graph.optString("focus","").isEmpty()?null:graph.optString("focus");
        return concept(noun);
    }
    // Never strip a possible plural blindly. Only license an inflection
    // attested by a singular in this conversation or explicitly attributed.
    private static String singular(String word,Set<String> vocabulary){
        if(vocabulary.contains(word))return word;
        List<String> options=new ArrayList<>();
        for(String suffix:List.of("s","es","ies"))if(word.endsWith(suffix)){
            String base=word.substring(0,word.length()-suffix.length())+(suffix.equals("ies")?"y":"");
            if(vocabulary.contains(base))options.add(base);
        }
        return options.size()==1?options.get(0):null;
    }
    private static String collect(JSONObject graph,String text,String source)throws Exception{
        boolean correction=text.startsWith("correction: ")||text.startsWith("correction : ");
        if(correction)text=text.substring(text.indexOf(':')+1).trim();
        Matcher fact=COPULA.matcher(text),rule=UNIVERSAL.matcher(text),condition=CONDITIONAL.matcher(text),alias=ALIAS.matcher(text);
        JSONArray claims=graph.getJSONArray("claims");
        JSONObject row=new JSONObject().put("sourceId",source).put("text",text);
        String entity="",target,verb;List<String> needs=new ArrayList<>();
        boolean plural=false,deny=false;
        if(alias.matches()&&!correction){
            String a=concept(alias.group(1)),b=concept(alias.group(3));
            if(a==null||b==null||a.equals(b))return null;
            boolean en=alias.group(2).equals("means");
            // An unmarked alias is only equivalence. Language comes from
            // an explicit gloss below, never the spelling of an unknown word.
            row.put("alias",a).put("equivalent",b).put("glossLanguage",en?"en":"fr");
            claims.put(row);return "alias";
        }else if(fact.matches()){
            entity=subject(fact.group(1),graph);if(entity==null)return null;
            verb=fact.group(2);target=fact.group(3);
        }else if(rule.matches()&&!correction){
            String quantifier=rule.group(1);plural=quantifier.equals("all")||quantifier.equals("tous les");
            verb=rule.group(3);target=rule.group(4);deny=quantifier.equals("no")||quantifier.equals("aucun");
            if(deny&&negative(verb)||plural!=Set.of("are","are not","sont").contains(verb)&&!deny)return null;
            if(deny&&verb.equals("are"))plural=true;
            String name=concept(rule.group(2));if(name==null)return null;needs.add(name);
        }else if(condition.matches()&&!correction){
            verb=condition.group(4);target=condition.group(5);
            for(String raw:condition.group(3).split(" (?:and|et) ",-1)){
                String name=concept(raw);if(name==null||needs.contains(name))return null;needs.add(name);
            }
        }else return null;
        String name=concept(target);if(name==null)return null;
        if(plural){
            Set<String> seen=new HashSet<>();
            for(int i=0;i<claims.length();i++){
                JSONObject prior=claims.getJSONObject(i);
                if(!prior.has("supersededBy")&&prior.has("term"))seen.add(prior.getString("term"));
            }
            String known=singular(needs.get(0),seen);if(known==null)return null;needs.set(0,known);
            String mapped=singular(name,seen);if(mapped!=null)name=mapped;
        }
        String sign=literal(name,deny||negative(verb));
        row.put("entity",entity).put("term",name).put("literal",sign).put("needs",new JSONArray(needs));
        if(correction){
            JSONArray replaced=new JSONArray();
            for(int i=0;i<claims.length();i++){
                JSONObject old=claims.getJSONObject(i);
                if(!old.has("supersededBy")&&entity.equals(old.opt("entity"))&&name.equals(old.opt("term"))){
                    old.put("supersededBy",source);replaced.put(i);
                }
            }
            if(replaced.length()==0)return null;
            row.put("replaces",replaced);
        }
        if(!entity.isEmpty())graph.put("focus",entity);
        claims.put(row);return correction?"correction":needs.isEmpty()?"assertion":"conditional";
    }
    private static JSONObject infer(JSONArray claims,String entity,String target,BooleanSupplier stop)throws Exception{
        Map<String,List<Integer>> waiting=new HashMap<>();
        Map<String,Set<String>> aliases=new HashMap<>();
        Map<String,JSONObject> proved=new LinkedHashMap<>();
        ArrayDeque<String> pending=new ArrayDeque<>();
        for(int i=0;i<claims.length();i++){
            live(stop);JSONObject row=claims.getJSONObject(i);if(row.has("supersededBy"))continue;
            if(row.has("alias")){
                String a=row.getString("alias"),b=row.getString("equivalent");
                for(String v:List.of(a,b)){
                    aliases.computeIfAbsent(v,k->new HashSet<>()).add(v.equals(a)?b:a);
                    for(String prefix:List.of("+","-"))waiting.computeIfAbsent(prefix+v,k->new ArrayList<>()).add(i);
                }
            }else if(entity.equals(row.getString("entity"))){
                String v=row.getString("literal");
                if(proved.putIfAbsent(v,proof(v,i,List.of(),claims))==null)pending.add(v);
            }else if(row.getString("entity").isEmpty()){
                JSONArray terms=row.getJSONArray("needs");
                for(int k=0;k<terms.length();k++)waiting.computeIfAbsent("+"+terms.getString(k),n->new ArrayList<>()).add(i);
            }
        }
        // A conflicted premise creates a contested derivation. It never
        // becomes unconditional support, even if the negative arrived later.
        boolean ambiguous=false;int visits=0;
        while(!pending.isEmpty()){
            live(stop);String v=pending.remove();
            for(int idx:waiting.getOrDefault(v,List.of())){
                live(stop);visits++;JSONObject rule=claims.getJSONObject(idx);
                List<String> requires=new ArrayList<>();String output;
                if(rule.has("alias")){
                    String a=rule.getString("alias"),b=rule.getString("equivalent");
                    if(aliases.get(a).size()!=1||aliases.get(b).size()!=1){ambiguous=true;continue;}
                    output=v.substring(0,1)+(v.substring(1).equals(a)?b:a);requires.add(v);
                }else{
                    JSONArray terms=rule.getJSONArray("needs");output=rule.getString("literal");
                    for(int j=0;j<terms.length();j++)requires.add("+"+terms.getString(j));
                    if(!proved.keySet().containsAll(requires))continue;
                }
                if(proved.putIfAbsent(output,proof(output,idx,requires,claims))==null)pending.add(output);
            }
        }
        Set<String> used=new LinkedHashSet<>();JSONArray trace=new JSONArray(),conflicts=new JSONArray();
        pending.add("+"+target);pending.add("-"+target);
        while(!pending.isEmpty()){
            live(stop);String v=pending.remove();JSONObject step=proved.get(v);
            if(step==null||!used.add(v))continue;
            String opposite=(v.startsWith("+")?"-":"+")+v.substring(1);
            if(proved.containsKey(opposite)){if(!used.contains(opposite))conflicts.put(v.substring(1));pending.add(opposite);}
            trace.put(step);JSONArray args=step.getJSONArray("requires");
            for(int i=0;i<args.length();i++)pending.add(args.getString(i));
        }
        String status=conflicts.length()>0?"inconsistent":proved.containsKey("+"+target)?"supported":
            proved.containsKey("-"+target)?"refuted":"unknown";
        return new JSONObject().put("status",status).put("conflicts",conflicts).put("proof",trace)
            .put("entity",entity).put("term",target).put("ambiguousAliasesExcluded",ambiguous)
            .put("indexedRuleVisits",visits).put("closureComplete",true);
    }
    // Binary predicates enter the vocabulary through an attributed rule.
    // Role variables specify direction, including inversion in the head.
    // Every derived edge can be replayed against two exact parent edges.
    private static final String REL=WORD+"(?: (?:to|on|for|from|de|à|pour|avec))?";
    private static final Pattern JOIN=Pattern.compile("^(?:if|si) x ("+REL+") y (?:and|et) y ("+REL+") z, (?:then |alors )?([xz]) ("+REL+") ([xz])$");
    private static final Pattern EDGE=Pattern.compile("^("+WORD+") ("+REL+") ("+WORD+")$");
    private static final Pattern ASK=Pattern.compile("^(who|what|qui) ("+REL+") ("+WORD+")[?]$");
    private static boolean admittedRelation(JSONArray rules,String predicate)throws Exception{
        for(int i=0;i<rules.length();i++){
            JSONObject row=rules.getJSONObject(i);
            if(predicate.equals(row.opt("first"))||predicate.equals(row.opt("second"))||predicate.equals(row.opt("head")))return true;
        }
        return false;
    }
    private static boolean relation(JSONObject graph,String line,String source)throws Exception{
        Matcher rule=JOIN.matcher(line);
        JSONArray rules=graph.optJSONArray("joins");
        if(rule.matches()){
            if(rule.group(3).equals(rule.group(5)))return false;
            for(int i:new int[]{1,2,4})if(concept(rule.group(i).split(" ")[0])==null)return false;
            if(rules==null){rules=new JSONArray();graph.put("joins",rules);}
            rules.put(new JSONObject().put("first",rule.group(1)).put("second",rule.group(2)).put("head",rule.group(4))
                .put("inverse",rule.group(3).equals("z")).put("sourceId",source).put("text",line));
            return true;
        }
        if(rules==null)return false;
        Matcher edge=EDGE.matcher(line);
        if(!edge.matches()||!admittedRelation(rules,edge.group(2)))return false;
        String subject=concept(edge.group(1)),object=concept(edge.group(3));
        if(subject==null||object==null||Set.of("who","what","qui").contains(subject))return false;
        JSONArray facts=graph.optJSONArray("edges");
        if(facts==null){facts=new JSONArray();graph.put("edges",facts);}
        facts.put(new JSONObject().put("subject",subject).put("predicate",edge.group(2)).put("object",object).put("sourceId",source));
        // Two mentioned referents cannot safely set a singular pronoun.
        graph.remove("focus");return true;
    }
    private record Edge(String from,String name,String to){}
    private record Support(String source,int rule,Edge left,Edge right){}
    private static String key(Edge edge){return edge.from+" "+edge.name+" "+edge.to;}
    private static JSONObject joined(JSONObject graph,String predicate,String object,long memory,BooleanSupplier stop)throws Exception{
        JSONArray rules=graph.optJSONArray("joins"),facts=graph.optJSONArray("edges");
        if(rules==null||!admittedRelation(rules,predicate)||concept(object)==null)return null;
        if(facts==null)facts=new JSONArray();
        Map<String,List<Integer>> first=new HashMap<>(),second=new HashMap<>();
        Map<String,Map<String,List<Edge>>> outgoing=new HashMap<>(),incoming=new HashMap<>();
        Map<Edge,Support> proof=new LinkedHashMap<>();
        ArrayDeque<Edge> queue=new ArrayDeque<>();
        for(int i=0;i<rules.length();i++){
            live(stop);JSONObject rule=rules.getJSONObject(i);
            first.computeIfAbsent(rule.getString("first"),k->new ArrayList<>()).add(i);
            second.computeIfAbsent(rule.getString("second"),k->new ArrayList<>()).add(i);
        }
        for(int i=0;i<facts.length();i++){
            live(stop);JSONObject row=facts.getJSONObject(i);
            Edge e=new Edge(row.getString("subject"),row.getString("predicate"),row.getString("object"));
            if(proof.putIfAbsent(e,new Support(row.getString("sourceId"),-1,null,null))==null)queue.add(e);
        }
        long attempts=0,bytes=graph.toString().length()*64L;
        while(!queue.isEmpty()){
            live(stop);Edge pivot=queue.remove();
            outgoing.computeIfAbsent(pivot.name,k->new HashMap<>()).computeIfAbsent(pivot.from,k->new ArrayList<>()).add(pivot);
            incoming.computeIfAbsent(pivot.name,k->new HashMap<>()).computeIfAbsent(pivot.to,k->new ArrayList<>()).add(pivot);
            for(boolean forward:new boolean[]{true,false}){
                for(int index:(forward?first:second).getOrDefault(pivot.name,List.of())){
                    live(stop);JSONObject rule=rules.getJSONObject(index);
                    Map<String,List<Edge>> byRole=(forward?outgoing:incoming).get(rule.getString(forward?"second":"first"));
                    if(byRole==null)continue;
                    for(Edge partner:byRole.getOrDefault(forward?pivot.to:pivot.from,List.of())){
                        live(stop);attempts++;
                        Edge a=forward?pivot:partner,b=forward?partner:pivot;
                        boolean inverse=rule.getBoolean("inverse");
                        Edge edge=new Edge(inverse?b.to:a.from,rule.getString("head"),inverse?a.from:b.to);
                        if(proof.containsKey(edge))continue;
                        bytes=Math.addExact(bytes,2048L+16L*(edge.from.length()+edge.to.length()+edge.name.length()));
                        if(bytes>memory)return null;
                        proof.put(edge,new Support(rule.getString("sourceId"),index,a,b));queue.add(edge);
                    }
                }
            }
        }
        TreeSet<String> answers=new TreeSet<>();
        for(Edge e:proof.keySet())if(e.name.equals(predicate)&&e.to.equals(object)){queue.add(e);answers.add(e.from);}
        Set<Edge> seen=new HashSet<>();JSONArray trace=new JSONArray();
        while(!queue.isEmpty()){
            live(stop);Edge e=queue.remove();if(!seen.add(e))continue;
            Support step=proof.get(e);JSONArray parents=new JSONArray();
            if(step.rule>=0){
                queue.add(step.left);queue.add(step.right);
                parents.put(key(step.left)).put(key(step.right));
            }
            trace.put(new JSONObject().put("literal",key(e)).put("sourceId",step.source).put("rule",step.rule).put("requires",parents));
        }
        return new JSONObject().put("status",answers.isEmpty()?"unknown":"supported").put("predicate",predicate)
            .put("object",object).put("subjects",new JSONArray(answers)).put("proof",trace)
            .put("closureComplete",true).put("joinAttempts",attempts);
    }
    static void supplement(JSONObject result,JSONObject prior,String original,String source,String language,long memory,BooleanSupplier stop)throws Exception{
        JSONObject context=result.optJSONObject("context");if(context==null)return;
        if(prior!=null)context.put("localClaims",prior);
        JSONObject blocker=result.optJSONObject("blocker");
        if(!"unresolved".equals(result.opt("state"))||blocker==null||!"linguistic-or-formal-evidence".equals(blocker.opt("kind"))
            ||!result.isNull("meaning")||result.optJSONArray("interpretations")!=null&&result.getJSONArray("interpretations").length()!=0)return;
        if((original.length()+(long)(prior==null?0:prior.toString().length()))*96L>memory)return;
        JSONObject graph=prior==null?new JSONObject().put("schema",SCHEMA).put("claims",new JSONArray()):new JSONObject(prior.toString());
        if(!SCHEMA.equals(graph.getString("schema")))throw new SecurityException("unsupported_claim_graph");
        String text=normalize(original).replace(" ?","?");boolean fr="fr".equals(language)||text.startsWith("est-ce que ")||text.contains(" est ")||text.startsWith("si ")||text.startsWith("traduis ");
        JSONArray claims=graph.getJSONArray("claims");JSONObject evidence=null;String answer="";
        String[] parts=text.split("(?<=\\.) +",-1);
        for(int i=0;i<parts.length;i++){
            live(stop);
            String line=parts[i].replaceFirst("\\.$","");
            Matcher query=QUERY.matcher(line);
            Matcher translate=TRANSLATE.matcher(line),ask=ASK.matcher(line);
            if(i+1==parts.length&&ask.matches()){
                evidence=joined(graph,ask.group(2),ask.group(3),memory,stop);
                if(evidence==null)return;
                JSONArray names=evidence.getJSONArray("subjects");List<String> values=new ArrayList<>();
                for(int k=0;k<names.length();k++)values.add(names.getString(k));
                if(!values.isEmpty())answer=(fr||ask.group(1).equals("qui")?"Selon ces affirmations, ":"According to these claims, ")+String.join(", ",values)+".";
            }else if(i+1==parts.length&&query.matches()){
                String noun=query.group(1)!=null?query.group(1):query.group(2)!=null?query.group(2):query.group(3);
                String entity=subject(noun,graph),term=concept(query.group(4));if(entity==null||term==null)return;
                graph.put("focus",entity);
                evidence=infer(claims,entity,term,stop);String status=evidence.getString("status");
                if(status.equals("supported")||status.equals("refuted")){
                    boolean yes=status.equals("supported");
                    answer=fr?(yes?"Oui":"Non")+", d’après les affirmations de cette conversation.":(yes?"Yes":"No")+", according to the claims in this conversation.";
                }
            }else if(i+1==parts.length&&translate.matches()){
                String name=translate.group(1),requested=translate.group(2);
                String lang=Set.of("english","anglais").contains(requested)?"en":"fr";
                Set<String> readings=new TreeSet<>();JSONArray support=new JSONArray();
                for(int k=0;k<claims.length();k++){
                    JSONObject a=claims.getJSONObject(k);
                    if(name.equals(a.opt("alias"))&&lang.equals(a.opt("glossLanguage"))){
                        readings.add(a.getString("equivalent"));support.put(a.getString("sourceId"));
                    }
                }
                if(readings.isEmpty())return;
                evidence=new JSONObject().put("status",readings.size()==1?"supported":"unknown")
                    .put("alternatives",new JSONArray(readings)).put("sourceRoots",support).put("closureComplete",true);
                if(readings.size()==1)answer=(fr?"Selon votre définition, ":"According to your definition, ")+name+" → "+readings.iterator().next()+".";
            }else{
                if(collect(graph,line,source)==null&&!relation(graph,line,source))return;
                evidence=new JSONObject().put("status","attributed-claim").put("sourceId",source).put("closureComplete",true);
                answer=fr?"J’ai enregistré cette information comme une affirmation dans cette conversation.":"I recorded this as a claim in this conversation.";
            }
        }
        if(evidence==null)return;live(stop);
        context.put("localClaims",graph);
        evidence.put("basis","conversation-claims").put("independentlyVerified",false);
        boolean resolved=Set.of("supported","refuted","attributed-claim").contains(evidence.getString("status"));
        result.put("originalBlocker",blocker).put("answers",evidence).put("answer",resolved?answer:JSONObject.NULL)
            .put("state",resolved?"answered":"unresolved").put("phase",resolved?"done":"blocked")
            .put("objectiveComplete",resolved).put("blocked",!resolved).put("worldEffectsExecuted",false);
        if(resolved){result.remove("blocker");result.remove("blockKind");}
    }
}
