package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.function.BooleanSupplier;
/** Current-conversation reference hypotheses from the owned source-trained
 * native model. No other conversation, document, or external service is read.
 * Ranking is a hypothesis, never command authority or a verified interpretation. */
final class ControlConversationAntecedents {
    private ControlConversationAntecedents(){}
    static List<String> history(List<AssistantConversation.Message> messages,String currentUserId){
        ArrayList<String> rows=new ArrayList<>();rows.add("");rows.add(""); // The ordinary conversation has no external article metadata.
        String pending=null;
        for(var message:messages){
            if(message.id.equals(currentUserId))break;
            if(message.role.equals("user")){
                if(pending!=null){rows.add(pending);rows.add("");}pending=message.text;
            }else if(pending!=null){
                rows.add(pending);rows.add(java.util.Set.of("completed","unresolved").contains(message.state)?message.text:"");pending=null;
            }
        }
        if(pending!=null){rows.add(pending);rows.add("");}
        return List.copyOf(rows);
    }
    static String possibleReferences(List<String> history,String question,String language,BooleanSupplier cancelled)throws Exception{
        if(history.size()<4||!("auto".equals(language)||language.startsWith("en")))return "";
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
        JSONObject result=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.context_reference")
            .put("history",new JSONArray(history)).put("question",question).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
        if(!"asterion.control.learned-contextual-reference-hypotheses/1".equals(result.opt("schema"))||
            !Boolean.FALSE.equals(result.opt("externalModel"))||!Boolean.FALSE.equals(result.opt("exactQuestionRewriteEstablished"))||
            !Boolean.TRUE.equals(result.opt("originalSourceTermsOnly")))throw new IllegalStateException("invalid_context_reference_hypothesis");
        if(!Boolean.TRUE.equals(result.opt("ordinaryConversationProfile")))return "";
        JSONArray candidates=result.getJSONArray("candidateAntecedentTerms");if(candidates.length()==0)return "";
        // Merge contiguous exact surfaces in a prior message so an entity
        // name is presented as a possible phrase, rather than unrelated
        // single tokens. The model's candidate set remains intact.
        record Surface(String raw,double score){}
        record Phrase(String text,double score,int turn){}
        java.util.Map<Integer,java.util.TreeMap<Integer,Surface>> byTurn=new java.util.TreeMap<>();
        for(int i=0;i<candidates.length();i++){
            JSONObject row=candidates.getJSONObject(i);JSONArray occurrences=row.getJSONArray("occurrences");
            if(occurrences.length()==0)continue;JSONObject occurrence=occurrences.getJSONObject(occurrences.length()-1);
            int turn=occurrence.getInt("historyIndex");if(turn<2||turn>=history.size())continue;
            byTurn.computeIfAbsent(turn,k->new java.util.TreeMap<>()).put(occurrence.getInt("tokenIndex"),new Surface(occurrence.getString("exactSurface"),row.getDouble("score")));
        }
        java.util.ArrayList<Phrase> phrases=new java.util.ArrayList<>();
        for(var turn:byTurn.entrySet()){
            int previous=-2;StringBuilder phrase=new StringBuilder();double score=0;int count=0;
            for(var item:turn.getValue().entrySet()){
                if(item.getKey()!=previous+1&&count>0){phrases.add(new Phrase(phrase.toString(),score/count,turn.getKey()));phrase.setLength(0);score=0;count=0;}
                if(count>0)phrase.append(' ');phrase.append(item.getValue().raw());score+=item.getValue().score();count++;previous=item.getKey();
            }
            if(count>0)phrases.add(new Phrase(phrase.toString(),score/count,turn.getKey()));
        }
        phrases.sort(java.util.Comparator.comparingDouble(Phrase::score).reversed().thenComparing(java.util.Comparator.comparingInt(Phrase::turn).reversed()));
        java.util.LinkedHashSet<String> shown=new java.util.LinkedHashSet<>();
        for(Phrase phrase:phrases){shown.add(phrase.text());if(shown.size()==5)break;} // presentation, not retrieval, shortlist
        return shown.isEmpty()?"":"\n\nPossible earlier references (learned hypotheses, not a confirmed interpretation): "+String.join(", ",shown)+".";
    }
}
