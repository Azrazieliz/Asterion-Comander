package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import org.json.JSONArray;
import org.json.JSONObject;

/** Engineering-only admission and byte-preservation tests. The optional native
 * fixture reuses the existing oscillator fitter, never a human recording. */
public final class ControlPcmCandidateHarnessTest {
    static int checks;
    interface Checked{void run()throws Exception;}
    static void check(boolean yes,String why){checks++;if(!yes)throw new AssertionError(why);}
    static void rejects(Checked operation)throws Exception{
        try{operation.run();throw new AssertionError("Expected admission refusal");}
        catch(IllegalArgumentException|org.json.JSONException expected){checks++;}
    }
    static byte[] pcm(short[] samples){ByteBuffer b=ByteBuffer.allocate(samples.length*2).order(ByteOrder.LITTLE_ENDIAN);for(short s:samples)b.putShort(s);return b.array();}
    static byte[] chunk(String tag,byte[] bytes)throws Exception{
        ByteArrayOutputStream out=new ByteArrayOutputStream();out.write(tag.getBytes(StandardCharsets.US_ASCII));
        out.write(ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(bytes.length).array());out.write(bytes);
        if(bytes.length%2!=0)out.write(0);return out.toByteArray();
    }
    static byte[] fmt(){return ByteBuffer.allocate(16).order(ByteOrder.LITTLE_ENDIAN).putShort((short)1).putShort((short)1)
        .putInt(16000).putInt(32000).putShort((short)2).putShort((short)16).array();}
    static byte[] riff(byte[]...chunks)throws Exception{
        ByteArrayOutputStream body=new ByteArrayOutputStream();body.write("WAVE".getBytes(StandardCharsets.US_ASCII));for(byte[] c:chunks)body.write(c);
        ByteArrayOutputStream out=new ByteArrayOutputStream();out.write("RIFF".getBytes(StandardCharsets.US_ASCII));
        out.write(ByteBuffer.allocate(4).order(ByteOrder.LITTLE_ENDIAN).putInt(body.size()).array());out.write(body.toByteArray());return out.toByteArray();
    }
    static byte[] wav(short[] samples)throws Exception{return riff(chunk("fmt ",fmt()),chunk("data",pcm(samples)));}
    static ControlPcmCandidateJni.Wav decode(Path file,byte[] bytes)throws Exception{
        Files.write(file,bytes);return ControlPcmCandidateJni.wav(file,ControlPcmCandidateJni.sha(bytes));
    }
    static JSONObject row(String id,Path wav)throws Exception{return new JSONObject().put("id",id).put("wavPath",wav.toAbsolutePath().toString())
        .put("wavSha256",ControlPcmCandidateJni.sha(Files.readAllBytes(wav))).put("language","en");}
    static JSONObject manifest(JSONObject row){return new JSONObject().put("schema",ControlPcmCandidateJni.INPUT_SCHEMA).put("cases",new JSONArray().put(row));}
    static void admissions(Path dir)throws Exception{
        Path file=dir.resolve("bit-patterns.wav");short[] values={Short.MIN_VALUE,-32000,-257,-1,0,1,255,256,32000,Short.MAX_VALUE};
        byte[] base=wav(values);var decoded=decode(file,base);
        check(Arrays.equals(values,decoded.pcm()),"Original signed PCM16 bits changed");
        check(decoded.pcmSha256().equals(ControlPcmCandidateJni.sha(pcm(values))),"PCM byte hash changed");
        byte[] ancillary=riff(chunk("fmt ",fmt()),chunk("LIST","ignored source metadata".getBytes(StandardCharsets.US_ASCII)),chunk("data",pcm(values)));
        decoded=decode(file,ancillary);check(Arrays.equals(values,decoded.pcm())&&decoded.ignoredChunks().length()==1,"Ancillary text entered PCM");
        decode(file,base);rejects(()->ControlPcmCandidateJni.wav(file,"0".repeat(64)));
        for(int[] mutation:new int[][]{{0,3},{2,2},{4,22050},{8,32001},{12,4},{14,8}}){
            byte[] f=fmt();ByteBuffer b=ByteBuffer.wrap(f).order(ByteOrder.LITTLE_ENDIAN);
            if(mutation[0]==4||mutation[0]==8)b.putInt(mutation[0],mutation[1]);else b.putShort(mutation[0],(short)mutation[1]);
            byte[] wrong=riff(chunk("fmt ",f),chunk("data",pcm(values)));rejects(()->decode(file,wrong));
        }
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("fmt ",fmt()),chunk("data",pcm(values)))));
        rejects(()->decode(file,riff(chunk("data",pcm(values)),chunk("fmt ",fmt()))));
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("data",pcm(values)),chunk("data",pcm(values)))));
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("data",new byte[]{0,1,2}))));
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("data",new byte[0]))));
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("Zzzz",new byte[]{0,1}),chunk("data",pcm(values)))));
        rejects(()->decode(file,Arrays.copyOf(base,base.length+1)));
        byte[] declared=base.clone();ByteBuffer.wrap(declared).order(ByteOrder.LITTLE_ENDIAN).putInt(40,Integer.MAX_VALUE);
        rejects(()->decode(file,declared));
        rejects(()->decode(file,riff(chunk("fmt ",fmt()),chunk("data",new byte[(ControlPcmCandidateJni.MAX_SAMPLES+1)*2]))));
        rejects(()->decode(file,new byte[ControlPcmCandidateJni.MAX_WAV_BYTES+1]));
        decode(file,base);JSONObject valid=row("engineering-case",file);
        check(ControlPcmCandidateJni.validate(manifest(valid)).length()==1,"Valid manifest refused");
        for(String forbidden:new String[]{"reference","transcript","expected","metadata"}){
            JSONObject bad=new JSONObject(valid.toString()).put(forbidden,"not an input");rejects(()->ControlPcmCandidateJni.validate(manifest(bad)));
        }
        rejects(()->ControlPcmCandidateJni.validate(manifest(valid).put("transcript","not an input")));
        rejects(()->ControlPcmCandidateJni.validate(manifest(new JSONObject(valid.toString()).put("truncated","true"))));
        rejects(()->ControlPcmCandidateJni.validate(manifest(new JSONObject(valid.toString()).put("wavPath","relative.wav"))));
        rejects(()->ControlPcmCandidateJni.validate(manifest(new JSONObject(valid.toString()).put("wavSha256","bad"))));
        rejects(()->ControlPcmCandidateJni.validate(manifest(new JSONObject(valid.toString()).put("language",true))));
        JSONObject duplicate=manifest(valid);duplicate.getJSONArray("cases").put(valid);
        rejects(()->ControlPcmCandidateJni.validate(duplicate));
        rejects(()->new JSONObject("{\"same\":1,\"same\":2}"));
    }
    static void nativeFixtures(Path dir)throws Exception{
        check(NativeControlKernel.available(),"Actual native fixture fitter unavailable");
        JSONObject fitted=ControlAcousticScorerJniTest.fit("en");
        Files.writeString(dir.resolve("engineering-artifact.json"),fitted.getString("artifactJson"),StandardCharsets.UTF_8);
        short[] fresh=ControlAcousticScorerJniTest.signal(new int[]{0,0,3,3,3,0,0,2,2,2,0,0,1,1,1,0,0});
        Path order=dir.resolve("fresh-oscillator-order.wav"),silence=dir.resolve("silence.wav"),invalid=dir.resolve("wrong-rate.wav");
        Files.write(order,wav(fresh));Files.write(silence,wav(new short[3200]));
        byte[] f=fmt();ByteBuffer.wrap(f).order(ByteOrder.LITTLE_ENDIAN).putInt(4,8000).putInt(8,16000);
        Files.write(invalid,riff(chunk("fmt ",f),chunk("data",pcm(fresh))));
        JSONArray cases=new JSONArray().put(row("engineering-fresh-order",order))
            .put(row("engineering-silence",silence)).put(row("engineering-truncated",order).put("truncated",true))
            .put(row("engineering-fr-binding-refusal",order).put("language","fr"))
            .put(row("engineering-hash-refusal",order).put("wavSha256","0".repeat(64)))
            .put(row("engineering-rate-refusal",invalid));
        Files.writeString(dir.resolve("input-only.json"),new JSONObject().put("schema",ControlPcmCandidateJni.INPUT_SCHEMA).put("cases",cases).toString());
        Files.writeString(dir.resolve("engineering-fixture-pins.json"),new JSONObject().put("artifactSha256",fitted.getString("artifactSha256"))
            .put("evidenceKind","synthetic_engineering").put("humanRecordings",0).toString());
    }
    public static void main(String[] args)throws Exception{
        Path dir=Path.of(args[0]);Files.createDirectories(dir);admissions(dir);
        if(args.length>1&&args[1].equals("native-fixtures"))nativeFixtures(dir);
        System.out.println(new JSONObject().put("schema","asterion.control.pcm-harness-engineering/1").put("ok",true).put("checks",checks)
            .put("humanRecordings",0).put("referenceInputs",false));
    }
}
