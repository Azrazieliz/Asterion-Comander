package com.asterion.control;

import android.content.Context;
import android.media.AudioFormat;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.net.Uri;
import android.os.SystemClock;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.MessageDigest;
import java.util.Arrays;

/** Decodes the selected document to bounded mono PCM through Android media codecs. */
final class OnDeviceAudioInput implements AutoCloseable {
    static final int SAMPLE_RATE=16000;
    final float[] samples;
    final long durationMs;
    final String sha256;

    private OnDeviceAudioInput(float[] samples)throws Exception{
        this.samples=samples;
        durationMs=samples.length*1000L/SAMPLE_RATE;
        MessageDigest sha=MessageDigest.getInstance("SHA-256");
        sha.update(ByteBuffer.allocate(4).putInt(SAMPLE_RATE).array());
        for(float value:samples){
            int bits=Float.floatToIntBits(value);
            sha.update((byte)(bits>>>24));sha.update((byte)(bits>>>16));
            sha.update((byte)(bits>>>8));sha.update((byte)bits);
        }
        StringBuilder digest=new StringBuilder(64);
        for(byte item:sha.digest())digest.append(String.format(java.util.Locale.ROOT,"%02x",item&255));
        sha256=digest.toString();
    }

    static OnDeviceAudioInput read(Context context,Uri uri,int maxSeconds,InferenceGate.Request request)throws Exception{
        if(uri==null||!"content".equals(uri.getScheme()))throw new IllegalArgumentException("document_provider_required");
        MediaExtractor extractor=new MediaExtractor();
        try{
            extractor.setDataSource(context,uri,null);
            MediaFormat track=null;
            for(int i=0;i<extractor.getTrackCount();i++){
                MediaFormat format=extractor.getTrackFormat(i);
                String mime=format.getString(MediaFormat.KEY_MIME);
                if(mime!=null&&mime.startsWith("audio/")){
                    extractor.selectTrack(i);track=format;break;
                }
            }
            if(track==null)throw new IllegalArgumentException("no_audio_track");
            long limitUs=maxSeconds*1_000_000L;
            if(track.containsKey(MediaFormat.KEY_DURATION)&&track.getLong(MediaFormat.KEY_DURATION)>limitUs)
                throw new IllegalArgumentException("signed_audio_duration_limit");
            long deadline=SystemClock.elapsedRealtime()+Math.max(30,maxSeconds+10)*1000L;
            if("audio/raw".equals(track.getString(MediaFormat.KEY_MIME))){
                try(Resampler sink=new Resampler(track,maxSeconds)){
                    ByteBuffer packet=ByteBuffer.allocateDirect(2<<20);
                    while(extractor.getSampleSize()>=0){
                        check(request,deadline);
                        if(extractor.getSampleSize()>packet.capacity())throw new IllegalArgumentException("audio_packet_budget");
                        packet.clear();
                        int size=extractor.readSampleData(packet,0);
                        if(size<0)break;
                        packet.position(0);packet.limit(size);
                        sink.feed(packet);
                        extractor.advance();
                    }
                    return sink.finish();
                }
            }
            return decodeCompressed(extractor,track,maxSeconds,request,deadline);
        }finally{extractor.release();}
    }

    private static OnDeviceAudioInput decodeCompressed(MediaExtractor source,MediaFormat track,int maxSeconds,
                                                       InferenceGate.Request request,long deadline)throws Exception{
        MediaCodec codec=MediaCodec.createDecoderByType(track.getString(MediaFormat.KEY_MIME));
        Resampler sink=null;
        try{
            track.setInteger(MediaFormat.KEY_PCM_ENCODING,AudioFormat.ENCODING_PCM_16BIT);
            codec.configure(track,null,null,0);
            codec.start();
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();
            boolean inputDone=false,outputDone=false;
            while(!outputDone){
                check(request,deadline);
                int input=inputDone?-1:codec.dequeueInputBuffer(5000);
                if(input>=0){
                    ByteBuffer packet=codec.getInputBuffer(input);
                    if(packet==null)throw new IllegalStateException("audio_decoder_input_unavailable");
                    packet.clear();
                    if(source.getSampleSize()>packet.capacity())throw new IllegalArgumentException("audio_packet_budget");
                    int size=source.readSampleData(packet,0);
                    inputDone=size<0;
                    codec.queueInputBuffer(input,0,Math.max(size,0),inputDone?0:source.getSampleTime(),
                        inputDone?MediaCodec.BUFFER_FLAG_END_OF_STREAM:0);
                    if(!inputDone)source.advance();
                }
                int output=codec.dequeueOutputBuffer(info,5000);
                if(output==MediaCodec.INFO_OUTPUT_FORMAT_CHANGED){
                    if(sink!=null&&sink.frames>0)throw new IllegalArgumentException("audio_format_changed");
                    if(sink!=null)sink.close();
                    sink=new Resampler(codec.getOutputFormat(),maxSeconds);
                }else if(output>=0){
                    try{
                        if(info.size>0&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0){
                            if(sink==null)sink=new Resampler(codec.getOutputFormat(output),maxSeconds);
                            ByteBuffer pcm=codec.getOutputBuffer(output);
                            if(pcm==null)throw new IllegalStateException("audio_decoder_output_unavailable");
                            pcm.position(info.offset);pcm.limit(info.offset+info.size);
                            sink.feed(pcm);
                        }
                        outputDone=(info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0;
                    }finally{codec.releaseOutputBuffer(output,false);}
                }
            }
            if(sink==null)throw new IllegalArgumentException("empty_audio_track");
            return sink.finish();
        }finally{if(sink!=null)sink.close();codec.release();}
    }

    private static void check(InferenceGate.Request request,long deadline)throws InterruptedException{
        if(request.isCancelled())throw new InterruptedException("user_cancelled");
        if(SystemClock.elapsedRealtime()>deadline)throw new IllegalStateException("audio_decode_timeout");
    }

    private static final class Resampler implements AutoCloseable {
        final int rate,channels,encoding,bytesPerValue;
        final long maxFrames;
        final float[] normalized;
        long frames,nextPosition;
        int count;
        float previous;
        Resampler(MediaFormat format,int maxSeconds){
            rate=format.getInteger(MediaFormat.KEY_SAMPLE_RATE);
            channels=format.getInteger(MediaFormat.KEY_CHANNEL_COUNT);
            encoding=format.getInteger(MediaFormat.KEY_PCM_ENCODING,AudioFormat.ENCODING_PCM_16BIT);
            if(rate<8000||rate>192000||channels<1||channels>8||
                (encoding!=AudioFormat.ENCODING_PCM_16BIT&&encoding!=AudioFormat.ENCODING_PCM_FLOAT))
                throw new IllegalArgumentException("audio_pcm_format");
            bytesPerValue=encoding==AudioFormat.ENCODING_PCM_FLOAT?4:2;
            maxFrames=rate*(long)maxSeconds;
            normalized=new float[SAMPLE_RATE*maxSeconds];
        }
        void feed(ByteBuffer input){
            input.order(ByteOrder.nativeOrder());
            int frameBytes=channels*bytesPerValue;
            if(input.remaining()%frameBytes!=0)throw new IllegalArgumentException("audio_pcm_alignment");
            while(input.remaining()>=frameBytes){
                if(frames>=maxFrames)throw new IllegalArgumentException("signed_audio_duration_limit");
                float mono=0;
                for(int channel=0;channel<channels;channel++)
                    mono+=bytesPerValue==4?input.getFloat():input.getShort()/32768f;
                mono/=channels;
                if(!Float.isFinite(mono))throw new IllegalArgumentException("invalid_pcm_value");
                mono=Math.max(-1f,Math.min(1f,mono));
                long current=frames*SAMPLE_RATE;
                while(nextPosition<=current&&count<normalized.length){
                    double part=frames==0?1:(nextPosition-(current-SAMPLE_RATE))/(double)SAMPLE_RATE;
                    normalized[count++]=(float)(previous+(mono-previous)*part);
                    nextPosition+=rate;
                }
                previous=mono;
                frames++;
            }
        }
        OnDeviceAudioInput finish()throws Exception{
            if(count<SAMPLE_RATE/10)throw new IllegalArgumentException("empty_audio_track");
            return new OnDeviceAudioInput(Arrays.copyOf(normalized,count));
        }
        @Override public void close(){Arrays.fill(normalized,0);}
    }
    @Override public void close(){Arrays.fill(samples,0);}
}
