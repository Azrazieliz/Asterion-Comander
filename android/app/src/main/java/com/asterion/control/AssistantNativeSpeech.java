package com.asterion.control;

import org.json.JSONObject;

/** Exact canonical native surface language; never inferred from displayed text. */
final class AssistantNativeSpeech {
    private AssistantNativeSpeech(){}
    static String language(JSONObject result,String delivered){
        if(result==null||delivered==null||!"asterion.control.interaction-result/1".equals(result.optString("schema"))||
                !"answered".equals(result.optString("state"))||!delivered.equals(result.optString("answer","")))return "";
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
        if(result==null||exactSpokenText==null||!"asterion.control.interaction-result/1".equals(result.optString("schema"))||!"answered".equals(result.optString("state")))return null;
        JSONObject v=result.optJSONObject("nativeSpeechExpression");
        if(v==null||!"asterion.control.native-semantic-speech-expression/1".equals(v.optString("schema"))||!sha256(result.optString("answer","")).equals(v.optString("actualOriginalAnswerSha256"))||!sha256(exactSpokenText).equals(v.optString("actualSpeakableTextSha256"))||!Boolean.TRUE.equals(v.opt("sourceTextUnchangedForExpression")))return null;
        String encoded=v.toString();return encoded.length()<=128000?encoded:null;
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
