package com.asterion.control;

import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import org.json.JSONObject;

/** A device-observed, exact original phrase boundary. Not heard words, a
 * semantic answer, an action or an independently qualified speech model. */
final class NativeSpeechResume {
    private NativeSpeechResume(){}
    record Boundary(String originalTextSha256,String expressionSha256,int throughByte,long playedFrames,int completePhrases){
        String remaining(String original){
            if(original==null||!sha(original).equals(originalTextSha256))return null;
            byte[] data=original.getBytes(StandardCharsets.UTF_8);
            if(throughByte<0||throughByte>=data.length)return null;
            try{
                String suffix=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(data,throughByte,data.length-throughByte)).toString();
                return VoiceReplyPolicy.hasSpeechText(suffix)?suffix:null;
            }catch(java.nio.charset.CharacterCodingException invalid){return null;}
        }
    }
    static String sha(String text){try{byte[] digest=MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));StringBuilder out=new StringBuilder(64);for(byte b:digest){out.append(Character.forDigit((b>>>4)&15,16));out.append(Character.forDigit(b&15,16));}return out.toString();}catch(Exception unavailable){throw new IllegalStateException(unavailable);}}
    private static long integer(JSONObject object,String field){Object value=object.opt(field);if(value instanceof Integer||value instanceof Long)return ((Number)value).longValue();throw new IllegalArgumentException("non-integer device clock");}
    static Boundary observed(String exactSpeakable,String exactExpression,JSONObject receipt){
        if(exactSpeakable==null||exactExpression==null||exactExpression.isBlank()||receipt==null)return null;
        try{
            String expression=receipt.getString("actualNativeExpressionReceiptSha256"),digest=receipt.getString("actualSpeakableTextSha256");
            long boundary=integer(receipt,"actualRenderedSourceByteBoundary"),frames=integer(receipt,"actualPlaybackFramePosition"),phrases=integer(receipt,"actualCompletePlannedPhraseFrameCount");
            if(!sha(exactExpression).equals(expression)||!sha(exactSpeakable).equals(digest)||!Boolean.FALSE.equals(receipt.opt("heardWordsOrUnderstandingEstablished"))||
                boundary<0||boundary>Integer.MAX_VALUE||frames<0||phrases<0||phrases>Integer.MAX_VALUE||(boundary==0)!=(phrases==0)||boundary>0&&frames==0)return null;
            Boundary result=new Boundary(digest,expression,(int)boundary,frames,(int)phrases);
            return result.remaining(exactSpeakable)==null?null:result;
        }catch(Exception invalid){return null;}
    }
}
