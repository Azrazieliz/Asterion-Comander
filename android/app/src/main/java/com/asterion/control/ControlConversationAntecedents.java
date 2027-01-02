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
            // Voice-origin retained text enters the exact reviewed role-pair
            // source path, not this unlabelled lexical-history shortcut.
            if(message.retainedElysiumVoiceText){pending=null;continue;}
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
        if(shown.isEmpty())return "";
        String note="\n\nPossible earlier references (learned hypotheses, not a confirmed interpretation): "+String.join(", ",shown)+".";
        if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
        try{
            JSONObject copy=NativeControlKernel.call(new JSONObject().put("operation","cognition.language.context_copy_edit")
                .put("history",new JSONArray(history)).put("question",question).put("grant",new JSONObject().put("memoryBytes",64L<<20)));
            if(cancelled!=null&&cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
            if(!"asterion.control.original-source-copy-edit-hypothesis/1".equals(copy.opt("schema"))||
                !Boolean.FALSE.equals(copy.opt("confirmedMeaning"))||!Boolean.FALSE.equals(copy.opt("autoApplyAuthorized"))||
                !Boolean.TRUE.equals(copy.opt("exactSourceCopyOnly")))return note;
            JSONObject edit=copy.optJSONObject("questionEdit"),source=edit==null?null:edit.optJSONObject("sourceSpan");
            if(source==null||source.optInt("historyIndex",-1)<2||source.optInt("historyIndex",-1)>=history.size())return note;
            JSONArray inserted=source.optJSONArray("exactSurfaceTokens"),removed=edit.optJSONArray("removedSurfaceTokens");
            if(inserted==null||inserted.length()==0||removed==null||removed.length()==0)return note;
            java.util.Set<String> admitted=new java.util.HashSet<>();for(int i=0;i<candidates.length();i++)admitted.add(candidates.getJSONObject(i).getString("term"));
            List<String> from=new ArrayList<>(),into=new ArrayList<>();boolean corroborated=false;
            for(int i=0;i<inserted.length();i++){String raw=inserted.getString(i);into.add(raw);String normalized=raw.toLowerCase(java.util.Locale.ROOT).replace('’','\'');if(normalized.endsWith("'s"))normalized=normalized.substring(0,normalized.length()-2);corroborated|=admitted.contains(normalized);}
            for(int i=0;i<removed.length();i++)from.add(removed.getString(i));
            if(corroborated&&!from.equals(into))note+=" Possible earlier-context edit (not applied): “"+String.join(" ",from)+"” → “"+String.join(" ",into)+"”.";
        }catch(InterruptedException stopped){throw stopped;}catch(Exception unavailable){/* The separately verified term hypotheses remain available. */}
        return note;
    }
}
