package com.asterion.control;

import org.json.JSONObject;

/** Exact canonical native surface language; never inferred from displayed text. */
final class AssistantNativeSpeech {
    private AssistantNativeSpeech(){}
    static String language(JSONObject result,String delivered){
        if(result==null||delivered==null||!"asterion.control.interaction-result/1".equals(result.optString("schema"))||
                !settledCommunicative(result)||!delivered.equals(result.optString("answer","")))return "";
        String candidate=result.optString("responseLanguage","");
        JSONObject answers=result.optJSONObject("answers");
        if(answers!=null&&"conversation-sequence-complete".equals(answers.optString("status"))){
            JSONObject plan=answers.optJSONObject("coherentTurnRealization");
            JSONObject speech=plan==null?null:plan.optJSONObject("speechPresentation");
            if(speech==null||!"asterion.control.exact-native-discourse-speech-presentation/1".equals(speech.optString("schema"))
                    ||speech.optBoolean("mixedLanguage",true)||!candidate.equals(speech.optString("homogeneousLanguage"))
                    ||!sha256(delivered).equals(speech.optString("finalAnswerSha256")))return "";
        }
        try{return VoiceReplyPolicy.canonicalLocale(candidate);}catch(IllegalArgumentException invalid){return "";}
    }
    static String expression(JSONObject result,String exactSpokenText){
        if(result==null||exactSpokenText==null||!"asterion.control.interaction-result/1".equals(result.optString("schema"))||!settledCommunicative(result))return null;
        JSONObject v=result.optJSONObject("nativeSpeechExpression");
        if(v==null||!"asterion.control.native-semantic-speech-expression/1".equals(v.optString("schema"))||!sha256(result.optString("answer","")).equals(v.optString("actualOriginalAnswerSha256"))||!sha256(exactSpokenText).equals(v.optString("actualSpeakableTextSha256"))||!Boolean.TRUE.equals(v.opt("sourceTextUnchangedForExpression")))return null;
        String encoded=result.optString("nativeSpeechExpressionEncoded","");if(!encoded.isBlank()&&!"null".equals(encoded)){
            try{JSONObject exact=new JSONObject(encoded);if(!v.toString().equals(exact.toString()))return null;return expressionForText(encoded,exactSpokenText);}catch(Exception invalid){return null;}
        }
        return expressionForText(v.toString(),exactSpokenText);
    }
    static boolean distinctConditionalAcousticMeaning(JSONObject result){
        JSONObject source=result==null?null:result.optJSONObject("actualLiveAcousticMeaningComparison");
        org.json.JSONArray rows=source==null?null:source.optJSONArray("actualFinalAcousticMeaningComparison");
        for(int i=0;rows!=null&&i<rows.length();i++){JSONObject row=rows.optJSONObject(i);if(row!=null&&row.optBoolean("complete")&&row.optInt("actualDistinctConditionalMeanings",0)>0)return true;}
        return false;
    }
    private static boolean settledCommunicative(JSONObject result){
        ControlObjectiveOutcome.View proof=ControlObjectiveOutcome.inspect(result);
        if(!proof.present())return "answered".equals(result.optString("state"));
        // The exact native receipt may communicate a clarification or an
        // incomplete interpretation with no proved objective result. Its
        // verified language and expression remain usable for conversation,
        // without changing objective success or effect authorization.
        boolean communicative=proof.meaningful()||"partial".equals(proof.answerState())&&"none".equals(proof.effect());
        return proof.valid()&&communicative&&!proof.suspended()&&!proof.awaitingAction()&&!"deleted".equals(proof.processing())&&
            !"suspended".equals(result.optString("state"))&&!result.optString("answer","").isBlank();
    }
    static String expressionForText(String exact,String spoken){
        if(exact==null||exact.isBlank()||spoken==null)return null;
        try{
            long bytes=exact.getBytes(java.nio.charset.StandardCharsets.UTF_8).length;
            if(bytes>Math.min(1_048_576L,ProjectSourceText.availableHeap()/8))return null;
            JSONObject v=new JSONObject(exact);
            return "asterion.control.native-semantic-speech-expression/1".equals(v.opt("schema"))&&sha256(spoken).equals(v.opt("actualSpeakableTextSha256"))&&
                Boolean.TRUE.equals(v.opt("sourceTextUnchangedForExpression"))&&Boolean.FALSE.equals(v.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(v.opt("spokenContentOrEmotionalFidelityQualified"))?exact:null;
        }catch(Exception|OutOfMemoryError unavailable){return null;}
    }
    private static String sha256(String text){
        try{
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
            StringBuilder hex=new StringBuilder(64);
            for(byte b:digest){hex.append(Character.forDigit((b>>>4)&15,16));hex.append(Character.forDigit(b&15,16));}
            return hex.toString();
        }catch(java.security.NoSuchAlgorithmException unavailable){return "";}
    }
    static String responseLocale(String nativeLanguage,String requestedLocale){
        try{
            if(nativeLanguage==null||nativeLanguage.isEmpty())return requestedLocale;
            String candidate=VoiceReplyPolicy.canonicalLocale(nativeLanguage);
            if(VoiceReplyPolicy.language(candidate).equals(VoiceReplyPolicy.language(requestedLocale)))return requestedLocale;
            return candidate;
        }catch(IllegalArgumentException invalid){return requestedLocale;}
    }
}
