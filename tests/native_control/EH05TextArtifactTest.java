package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.io.ByteArrayOutputStream;
import java.util.Arrays;
import java.util.Random;

/** JVM checks of actual Java UTF-8 patch generation and exact output fence.
 * Reassembly below is a deterministic byte-range fixture, not native execution. */
final class EH05TextArtifactTest {
    static int checks;
    static void expect(boolean yes){checks++;if(!yes)throw new AssertionError("check "+checks);}
    static void reject(Runnable action){checks++;try{action.run();throw new AssertionError("unexpected success");}catch(IllegalArgumentException|SecurityException expected){}}
    static byte[] reconstruct(String original,String edited){
        var patch=AssistantTextPatch.between(original,edited);
        byte[] raw=AssistantTextPatch.utf8(original);
        expect(patch.start()>=0&&patch.end()>=patch.start()&&patch.end()<=raw.length);
        expect(Arrays.equals(Arrays.copyOfRange(raw,patch.start(),patch.end()),patch.expected().getBytes(StandardCharsets.UTF_8)));
        var result=new ByteArrayOutputStream();
        result.write(raw,0,patch.start());result.writeBytes(patch.replacement().getBytes(StandardCharsets.UTF_8));
        result.write(raw,patch.end(),raw.length-patch.end());
        expect(Arrays.equals(result.toByteArray(),AssistantTextPatch.utf8(edited)));
        return result.toByteArray();
    }
    public static void main(String[] args){
        String source="\ufeffa\r\n\u00e9\ud83d\ude00<b>literal</b>\n",target="\ufeffa\r\n\u65e5\ud83d\ude01<b>literal</b>\n";
        var patch=AssistantTextPatch.between(source,target);
        expect(patch.start()==6&&patch.end()==12);
        byte[] result=reconstruct(source,target);
        var original=AssistantArtifact.create("html",source);
        expect(original.editableText()&&source.equals(original.inertText()));
        var revision=AssistantArtifact.editedText(original,result,AssistantArtifact.digest(result),target);
        expect("asterion-edited.html".equals(revision.filename)&&"text/html".equals(revision.mime));
        expect(original.sha256.equals(revision.parentSha256)&&revision.verified(result));
        result[0]=0;expect(revision.inertText().equals(target));
        reject(()->AssistantArtifact.editedText(original,result,AssistantArtifact.digest(result),target));
        reject(()->AssistantArtifact.editedText(original,revision.data(),"0".repeat(64),target));
        reject(()->AssistantTextPatch.between(source,source));
        reject(()->AssistantTextPatch.between(source,"\ud800"));
        reject(()->AssistantTextPatch.between(source,"a\u0000b"));
        reject(()->AssistantTextPatch.between(source,""));
        reject(()->AssistantTextPatch.between(source,"\u00e9".repeat(AssistantTextPatch.MAX_BYTES)));
        expect(!AssistantArtifact.create("csv","a,b").editableText());
        reconstruct("prefix","prefix\ud83d\ude00");reconstruct("prefix\ud83d\ude00","prefix");
        reconstruct("\ud83d\ude00xyz","xyz");reconstruct("xyz","\ud83d\ude00xyz");
        Random random=new Random(873219L);int[] alphabet={65,0xe9,0x65e5,0x1f600,0x1f601,10,13,9,0x301};
        for(int i=0;i<200;i++){
            StringBuilder x=new StringBuilder(),y=new StringBuilder();
            for(int j=0;j<20;j++)x.appendCodePoint(alphabet[random.nextInt(alphabet.length)]);
            for(int j=0;j<20;j++)y.appendCodePoint(alphabet[random.nextInt(alphabet.length)]);
            reconstruct("prefix"+x+"suffix","prefix"+y+"suffix");
        }
        System.out.println("EH05 text artifact checks: "+checks);
    }
}
