package com.asterion.control;

import java.text.Normalizer;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** One explicitly armed foreground utterance. Energy finds an endpoint, not
 * a word or a person. Only a final from the already accepted native ASR can
 * reach the cue gate. No ambient transcript, audio or learned voiceprint is kept. */
final class NativeWakeGate {
    private static final String WORD="[\\p{L}][\\p{L}\\p{M}'’-]{0,31}";
    // Explicit separators avoid depending on a JVM-specific inline Unicode
    // mode; Android's ICU and host Java both understand these character classes.
    private static final String SPACE="[\\s\\p{Z}]";
    private final Pattern prefix;
    final String cue;
    NativeWakeGate(String raw){
        if(raw==null||raw.length()>96)throw new IllegalArgumentException("Invalid wake phrase");
        cue=Normalizer.normalize(raw.strip(),Normalizer.Form.NFC).replaceAll(SPACE+"+"," ");
        if(!cue.matches(WORD+"(?: "+WORD+"){0,2}"))throw new IllegalArgumentException("Use one to three words");
        String literal=java.util.Arrays.stream(cue.split(" ")).map(Pattern::quote).collect(java.util.stream.Collectors.joining(SPACE+"+"));
        // Punctuation is a delimiter only at the end of the exact cue. A
        // possessive or a longer word must not be reinterpreted as a wake.
        // Admit the conventional “Hey, <cue>” spelling of the same
        // spoken preamble, without allowing an unseparated punctuation match.
        prefix=Pattern.compile("^"+SPACE+"*(?:hey,?"+SPACE+"+)?"+literal+
            "(?:"+SPACE+"+|[,.:;!?]+(?:"+SPACE+"+|$)|$)",Pattern.CASE_INSENSITIVE|Pattern.UNICODE_CASE);
    }
    String command(String accepted){
        if(accepted==null)return null;
        Matcher match=prefix.matcher(accepted);
        if(!match.find())return null;
        String remainder=accepted.substring(match.end()).strip();
        return remainder.codePoints().anyMatch(Character::isLetterOrDigit)?remainder:"";
    }
    /** For evidence-bearing continuous dialogue, the wake prefix gates the
     * final accepted native transcript but does not rewrite it. A cue alone
     * has no cognitive request; the foreground host may open one successor
     * only through its existing session-continuity authority. */
    record ForegroundMatch(boolean matched,boolean cueOnly,String exactRequest){}
    ForegroundMatch foreground(String accepted){
        String tail=command(accepted);
        return tail==null?new ForegroundMatch(false,false,null):tail.isEmpty()?new ForegroundMatch(true,true,null):new ForegroundMatch(true,false,accepted);
    }
    NativeVoiceRuntime.Dialogue guard(NativeVoiceRuntime.Dialogue downstream){
        return new NativeVoiceRuntime.Dialogue(){
            private boolean used;
            private long admitted=-1;
            @Override public boolean submit(long turn,String text,String language,Reply reply){
                if(used)return false;used=true;
                String tail=command(text);
                if(tail==null||tail.isEmpty()){reply.failed(tail==null?"wake_not_matched":"wake_without_command");return true;}
                admitted=turn;
                return downstream.submit(turn,tail,language,reply);
            }
            @Override public void cancel(long turn){if(admitted==turn){admitted=-1;downstream.cancel(turn);}}
        };
    }

    /** Source-clock endpoint for a single bounded listen. A sustained onset
     * then trailing quiet is required. Partitioning/stereo phase do not alter
     * the decision. No synthesis, inserted silence, or automatic re-arming. */
    static final class Endpoint {
        private final int window,channels;
        private int frames,onset,quiet;
        private long squares;
        private double noise=80;
        private boolean heard,done;
        Endpoint(int rate,int channels){
            if(rate<8000||rate>96000||(channels!=1&&channels!=2))throw new IllegalArgumentException("Invalid PCM profile");
            window=Math.max(1,rate/50);this.channels=channels;
        }
        boolean accept(short[] pcm){
            if(pcm==null||pcm.length%channels!=0)throw new IllegalArgumentException("Incomplete native PCM frame");
            if(done)return true;
            for(int i=0;i<pcm.length;i+=channels){
                for(int c=0;c<channels;c++){long v=pcm[i+c];squares+=v*v;}
                if(++frames<window)continue;
                double rms=Math.sqrt((double)squares/(frames*channels));squares=0;frames=0;
                if(!heard){
                    if(rms>Math.max(300,noise*3)){if(++onset>=6)heard=true;}
                    else {onset=0;noise=.98*noise+.02*Math.min(600,rms);}
                }else if(rms<Math.max(190,noise*1.65)){
                    if(++quiet>=45){done=true;return true;}
                }else quiet=0;
            }
            return false;
        }
    }
}
