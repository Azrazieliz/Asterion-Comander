package com.asterion.control;

import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.HashSet;
import java.util.HexFormat;
import java.util.Set;
import org.json.JSONArray;
import org.json.JSONObject;

/** Input-only offline PCM evaluation through the actual product Java/JNI engine.
 * No fitting, reference text, playback, microphone or recognition qualification. */
public final class ControlPcmCandidateJni {
    static final String INPUT_SCHEMA="asterion.control.pcm-candidate-input/1";
    static final int MAX_WAV_BYTES=2_097_152,MAX_SAMPLES=480_000;
    static void require(boolean yes,String why){if(!yes)throw new IllegalArgumentException(why);}
    static String sha(byte[] bytes)throws Exception{return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(bytes));}
    static String fileSha(Path path)throws Exception{
        MessageDigest hash=MessageDigest.getInstance("SHA-256");byte[] block=new byte[65536];
        try(InputStream input=Files.newInputStream(path)){for(int n;(n=input.read(block))>=0;)if(n>0)hash.update(block,0,n);}
        return HexFormat.of().formatHex(hash.digest());
    }
    static byte[] read(Path path,int maximum)throws Exception{
        require(Files.isRegularFile(path),"E_INPUT_FILE: regular local file required");
        try(InputStream input=Files.newInputStream(path)){
            byte[] bytes=input.readNBytes(maximum+1);
            require(bytes.length<=maximum,"E_RESOURCE: file exceeds evaluation bound");return bytes;
        }
    }
    static String utf8(byte[] bytes)throws Exception{
        return StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();
    }
    static void keys(JSONObject value,Set<String> required,Set<String> allowed){
        require(value.keySet().containsAll(required)&&allowed.containsAll(value.keySet()),
            "E_INPUT_SCHEMA: unknown or missing field; references and transcripts are not accepted");
    }
    static JSONArray validate(JSONObject manifest){
        keys(manifest,Set.of("schema","cases"),Set.of("schema","cases"));
        require(INPUT_SCHEMA.equals(manifest.getString("schema")),"E_INPUT_SCHEMA: unsupported input-only manifest");
        JSONArray cases=manifest.getJSONArray("cases");
        require(cases.length()>0&&cases.length()<=64,"E_RESOURCE: 1 to 64 input cases required");
        Set<String> seen=new HashSet<>();
        for(int i=0;i<cases.length();i++){
            JSONObject item=cases.getJSONObject(i);
            keys(item,Set.of("id","wavPath","wavSha256","language"),Set.of("id","wavPath","wavSha256","language","truncated"));
            String id=item.getString("id"),path=item.getString("wavPath");
            require(id.matches("[A-Za-z0-9._-]{1,80}")&&seen.add(id),"E_INPUT_SCHEMA: unique opaque case identifier required");
            require(path.length()<=4096&&Path.of(path).isAbsolute(),"E_INPUT_SCHEMA: absolute local WAV path required");
            require(item.getString("wavSha256").matches("[0-9a-f]{64}"),"E_INPUT_SCHEMA: exact WAV SHA-256 required");
            require(item.getString("language").matches("[a-z]{2,3}(?:-[A-Za-z0-9]{2,8}){0,2}"),"E_INPUT_SCHEMA: explicit bounded language tag required");
            require(!item.has("truncated")||item.get("truncated") instanceof Boolean,"E_INPUT_SCHEMA: truncated must be boolean");
        }
        return cases;
    }
    record Wav(short[] pcm,String pcmSha256,int sourceBytes,JSONArray ignoredChunks){}
    static String four(byte[] b,int at){return new String(b,at,4,StandardCharsets.US_ASCII);}
    static long u32(ByteBuffer b,int at){return Integer.toUnsignedLong(b.getInt(at));}
    static int u16(ByteBuffer b,int at){return Short.toUnsignedInt(b.getShort(at));}
    static Wav wav(Path path,String expected)throws Exception{
        byte[] raw=read(path,MAX_WAV_BYTES);
        require(sha(raw).equals(expected),"E_WAV_HASH: original WAV bytes changed");
        require(raw.length>=44&&four(raw,0).equals("RIFF")&&four(raw,8).equals("WAVE"),"E_WAV_FORMAT: original RIFF/WAVE PCM required");
        ByteBuffer b=ByteBuffer.wrap(raw).order(ByteOrder.LITTLE_ENDIAN);
        require(u32(b,4)+8==raw.length,"E_WAV_BOUNDS: RIFF size or trailing bytes differ");
        int data=-1,size=-1;boolean fmt=false;JSONArray ignored=new JSONArray();
        for(int offset=12;offset<raw.length;){
            require(raw.length-offset>=8,"E_WAV_BOUNDS: incomplete chunk header");
            String type=four(raw,offset);long length=u32(b,offset+4),end=(long)offset+8+length;
            require(end<=raw.length&&end+(length&1)<=raw.length,"E_WAV_BOUNDS: chunk exceeds source bytes");
            int begin=offset+8;
            if(type.equals("fmt ")){
                require(!fmt&&data<0&&(length==16||length==18),"E_WAV_FORMAT: duplicate, reordered or unsupported fmt chunk");
                require(u16(b,begin)==1&&u16(b,begin+2)==1&&u32(b,begin+4)==16000
                    &&u32(b,begin+8)==32000&&u16(b,begin+12)==2&&u16(b,begin+14)==16,
                    "E_WAV_PROFILE: original mono 16000 Hz signed PCM16 required; no conversion");
                require(length==16||u16(b,begin+16)==0,"E_WAV_FORMAT: unsupported PCM extension");fmt=true;
            }else if(type.equals("data")){
                require(fmt&&data<0&&length>0&&length%2==0&&length/2<=MAX_SAMPLES,
                    "E_WAV_DATA: one bounded, whole PCM16 data chunk after fmt required");
                data=begin;size=(int)length;
            }else{
                require(Set.of("JUNK","LIST","bext","iXML","fact","PAD ").contains(type),"E_WAV_FORMAT: unsupported ancillary chunk");
                ignored.put(new JSONObject().put("type",type).put("bytes",length));
            }
            offset=(int)(end+(length&1));
        }
        require(fmt&&data>=0,"E_WAV_DATA: missing original PCM bytes");
        byte[] pcmBytes=Arrays.copyOfRange(raw,data,data+size);short[] pcm=new short[size/2];
        for(int i=0;i<pcm.length;i++)pcm[i]=b.getShort(data+i*2);
        return new Wav(pcm,sha(pcmBytes),raw.length,ignored);
    }
    static Object nullable(Object value){return value==null?JSONObject.NULL:value;}
    static JSONObject error(Exception problem){return new JSONObject().put("class",problem.getClass().getSimpleName()).put("message",String.valueOf(problem.getMessage()));}
    static boolean partial(JSONObject candidate){return candidate!=null&&!candidate.isNull("partialHypothesis")&&!candidate.getString("partialHypothesis").isEmpty();}

    static JSONObject evaluate(JSONObject item,String artifact,String artifactSha,int chunk,int[] sessions)throws Exception{
        String language=item.getString("language");boolean truncated=item.optBoolean("truncated",false);
        JSONObject out=new JSONObject().put("id",item.getString("id")).put("language",language).put("truncated",truncated)
            .put("wavSha256",item.getString("wavSha256")).put("candidate",JSONObject.NULL).put("error",JSONObject.NULL)
            .put("recognition",JSONObject.NULL).put("nativeSession",JSONObject.NULL).put("sourceSamples",JSONObject.NULL)
            .put("pcmSha256",JSONObject.NULL).put("qualificationFenceHeld",true);
        JSONArray trace=new JSONArray();JSONObject timing=new JSONObject();out.put("trace",trace).put("timing",timing);
        long caseStart=System.nanoTime(),sessionStart=0,inputNanos=0,firstPartial=-1,firstPartialEnd=-1;
        NativeVoiceKernelEngine engine=null;NativeVoiceRuntime.NativeId id=null;Wav audio=null;
        try{
            audio=wav(Path.of(item.getString("wavPath")),item.getString("wavSha256"));
            out.put("pcmSha256",audio.pcmSha256()).put("sourceSamples",audio.pcm().length).put("sourceSampleRate",16000)
                .put("sourceChannels",1).put("sourceBytes",audio.sourceBytes()).put("ignoredWavAncillaryChunks",audio.ignoredChunks());
            timing.put("wavReadHashDecodeNanos",System.nanoTime()-caseStart);
            long construct=System.nanoTime();engine=artifact==null?new NativeVoiceKernelEngine():new NativeVoiceKernelEngine(artifact,artifactSha);
            timing.put("engineConstructionNanos",System.nanoTime()-construct)
                .put("sessionClass",sessions[0]++==0?"first_voice_session_in_jvm":"subsequent_voice_session_in_jvm");
            sessionStart=System.nanoTime();id=engine.open(16000,1,language);timing.put("openNanos",System.nanoTime()-sessionStart);
            for(int offset=0;offset<audio.pcm().length;offset+=chunk){
                int end=Math.min(audio.pcm().length,offset+chunk);short[] samples=Arrays.copyOfRange(audio.pcm(),offset,end);
                long before=System.nanoTime();
                try{engine.input(id,offset,samples);}finally{Arrays.fill(samples,(short)0);}
                long took=System.nanoTime()-before;inputNanos+=took;
                JSONObject candidate=engine.candidateObservation(id);
                if(firstPartial<0&&partial(candidate)){firstPartial=System.nanoTime()-sessionStart;firstPartialEnd=end;}
                JSONObject row=new JSONObject().put("firstSample",offset).put("endSample",end).put("sampleCount",end-offset)
                    .put("inputCallNanos",took).put("sessionElapsedNanos",System.nanoTime()-sessionStart);
                if(candidate!=null)row.put("observedFrames",candidate.opt("observedFrames"))
                    .put("partialCharacterCount",candidate.isNull("partialHypothesis")?0:candidate.getString("partialHypothesis").codePointCount(0,candidate.getString("partialHypothesis").length()))
                    .put("abstention",candidate.opt("abstention"));
                trace.put(row);
            }
            long beforeFinish=System.nanoTime();NativeVoiceRuntime.Recognition recognized=engine.finish(id,truncated);
            timing.put("finishNanos",System.nanoTime()-beforeFinish);
            JSONObject candidate=engine.candidateObservation(id);out.put("candidate",nullable(candidate));
            if(firstPartial<0&&partial(candidate)){firstPartial=System.nanoTime()-sessionStart;firstPartialEnd=audio.pcm().length;}
            JSONObject recognition=new JSONObject().put("transcript",nullable(recognized.transcript())).put("acquired",recognized.acquired())
                .put("finalSegment",recognized.finalSegment()).put("language",recognized.language()).put("status",recognized.status());
            out.put("recognition",recognition);
            if(recognized.acquired()||recognized.finalSegment()||recognized.transcript()!=null){
                out.put("qualificationFenceHeld",false);throw new IllegalStateException("E_EVALUATION_GATE: unqualified candidate became Recognition");
            }
            JSONObject state=NativeControlKernel.callVoiceHost(new JSONObject().put("operation","voice.status").put("handle",id.handle()).put("epoch",id.epoch()));
            out.put("nativeSession",state);
            require(state.getJSONObject("input").getLong("acceptedSourceSamples")==audio.pcm().length
                &&state.getJSONObject("input").getLong("expectedSourceSample")==audio.pcm().length
                &&state.getJSONObject("input").getLong("missingSourceSamples")==0
                &&state.getInt("sourceSampleRate")==16000&&state.getInt("sourceChannels")==1&&state.isNull("resampling"),
                "E_PCM_CLOCK: native acquisition did not retain the exact original sample clock");
            timing.put("nativeFirstPartialMicros",state.opt("firstPartialMicros"));
            out.put("outcome","completed");
        }catch(Exception problem){
            out.put("outcome","refused").put("error",error(problem));
            String message=String.valueOf(problem.getMessage());
            if(message.startsWith("E_PCM_CLOCK")||message.startsWith("E_PROTOCOL")||message.startsWith("E_EVALUATION_GATE"))
                out.put("qualificationFenceHeld",false);
        }
        finally{
            if(sessionStart!=0){
                long elapsed=System.nanoTime()-sessionStart;
                timing.put("engineSessionNanos",elapsed).put("inputNanos",inputNanos)
                    .put("firstPartialObservedNanos",firstPartial<0?JSONObject.NULL:firstPartial)
                    .put("firstPartialInputEndSample",firstPartialEnd<0?JSONObject.NULL:firstPartialEnd);
                if(audio!=null)timing.put("processingRealTimeFactor",elapsed/1e9/(audio.pcm().length/16000.0));
            }
            if(engine!=null&&id!=null){
                long closing=System.nanoTime();
                try{engine.close(id);require(engine.candidateObservation(id)==null,"E_EVALUATION_GATE: close retained a candidate");}
                catch(Exception problem){
                    JSONObject failure=error(problem);out.put("closeError",failure).put("outcome","refused").put("qualificationFenceHeld",false);
                    if(out.isNull("error"))out.put("error",failure);
                }
                timing.put("closeNanos",System.nanoTime()-closing);
            }
            if(audio!=null)Arrays.fill(audio.pcm(),(short)0);
            timing.put("totalCaseNanos",System.nanoTime()-caseStart);
        }
        return out;
    }
    public static void main(String[] args)throws Exception{
        String startedAt=java.time.Instant.now().toString();
        require(args.length==6,"Input manifest, artifact path/hash (or -/-), library path/hash and chunk size required");
        byte[] manifestBytes=read(Path.of(args[0]),1_048_576);JSONObject manifest=new JSONObject(utf8(manifestBytes));JSONArray cases=validate(manifest);
        int chunk=Integer.parseInt(args[5]);require(chunk>=160&&chunk<=32768,"E_RESOURCE: chunk must contain 160 to 32768 samples");
        Path library=Path.of(args[3]).toRealPath();require(args[4].matches("[0-9a-f]{64}")&&fileSha(library).equals(args[4]),"E_LIBRARY_HASH: native library changed");
        require(System.getProperty("java.library.path").equals(library.getParent().toString()),"E_LIBRARY_HASH: selected library search path differs");
        String artifact=null;
        if(!args[1].equals("-")){byte[] raw=read(Path.of(args[1]),524288);require(sha(raw).equals(args[2]),"E_ACOUSTIC_HASH: artifact changed");artifact=utf8(raw);}
        else require(args[2].equals("-"),"E_ACOUSTIC_HASH: artifact path and hash must be paired");
        long loading=System.nanoTime();require(NativeControlKernel.available(),"E_LIBRARY: actual native kernel unavailable");long loaded=System.nanoTime()-loading;
        JSONObject build=NativeControlKernel.call(new JSONObject().put("operation","foundation.inspect"));
        JSONArray results=new JSONArray();int[] sessions={0};boolean fence=true;
        for(int i=0;i<cases.length();i++){JSONObject result=evaluate(cases.getJSONObject(i),artifact,args[2],chunk,sessions);results.put(result);fence&=result.getBoolean("qualificationFenceHeld");}
        require(fileSha(library).equals(args[4]),"E_LIBRARY_HASH: native library changed during evaluation");
        System.out.println(new JSONObject().put("schema","asterion.control.pcm-candidate-jni/1").put("ok",fence)
            .put("startedAtUtc",startedAt).put("completedAtUtc",java.time.Instant.now().toString())
            .put("inputSchema",INPUT_SCHEMA).put("inputManifestSha256",sha(manifestBytes)).put("artifactSha256",artifact==null?JSONObject.NULL:args[2])
            .put("mode",artifact==null?"unbound_control":"artifact_evaluation").put("librarySha256",args[4]).put("libraryLoadNanos",loaded)
            .put("nativeBuild",build).put("chunkSamples",chunk).put("cases",results)
            .put("timingScope","offline JVM/Java/JNI/native processing; first voice session after library inspection versus subsequent sessions; file caches not reset")
            .put("humanRecognitionQualified",false).put("physicalAudio",false).put("androidExecuted",false)
            .put("referenceTextAccepted",false).put("fittingPerformed",false));
    }
}
