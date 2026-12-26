package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.media.AudioFormat;
import android.media.MediaCodec;
import android.media.MediaExtractor;
import android.media.MediaFormat;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.system.Os;
import android.system.OsConstants;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.concurrent.TimeUnit;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** Decode only the actual selected original recording's audio track. No
 * microphone or new source access; bounded contiguous PCM16 with exact
 * source presentation start, no synthesized gaps, no audio output. */
final class ControlRecordingAudioSource {
    private static final int MAX_BYTES=6<<20;
    private ControlRecordingAudioSource(){}
    record Evidence(byte[] pcm,int rate,int channels,long startPresentationUs,long maxDecoderTimestampResidualUs,String sha256,int track)implements AutoCloseable{
        int sampleFrames(){return pcm.length/(channels*2);}
        JSONObject source()throws Exception{return new JSONObject().put("sampleRateHz",rate).put("interleavedChannelCount",channels)
            .put("pcm16LeHex",hex(pcm)).put("originalPcm16Sha256",sha256).put("startPresentationTimeUs",startPresentationUs);}
        JSONObject receipt()throws Exception{return new JSONObject().put("actualSelectedAudioTrack",track).put("actualOriginalDecodedPcm16Sha256",sha256)
            .put("actualOriginalDecodedSampleRateHz",rate).put("actualOriginalInterleavedChannelCount",channels).put("actualOriginalDecodedSampleFrameCount",sampleFrames())
            .put("actualOriginalPresentationStartUs",startPresentationUs).put("actualMaximumDecoderTimestampResidualUs",maxDecoderTimestampResidualUs)
            .put("completeRecordingAudioEstablished",false).put("noAudioOrMelodyReconstruction",true);}
        @Override public void close(){Arrays.fill(pcm,(byte)0);}
    }
    private static String hex(byte[] b){final char[] alphabet="0123456789abcdef".toCharArray(),out=new char[b.length*2];for(int i=0;i<b.length;i++){int v=b[i]&255;out[i*2]=alphabet[v>>>4];out[i*2+1]=alphabet[v&15];}String value=new String(out);Arrays.fill(out,'\0');return value;}
    private static void permit(Context app,Uri uri,BooleanSupplier stop)throws Exception{if(stop.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("recording_audio_source_cancelled");if(uri==null||!"content".equals(uri.getScheme())||app.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)!=PackageManager.PERMISSION_GRANTED)throw new SecurityException("recording_audio_source_grant_revoked");}
    static Evidence decode(Context app,Uri uri,ParcelFileDescriptor file,long preferredStartUs,BooleanSupplier stop)throws Exception{
        permit(app,uri,stop);if(preferredStartUs<0)preferredStartUs=0;if(preferredStartUs>1_000_000_000_000L)return null;
        long sourceEnd=preferredStartUs>Long.MAX_VALUE-24_000_000L?Long.MAX_VALUE:preferredStartUs+24_000_000L;
        MediaExtractor extractor=new MediaExtractor();MediaCodec codec=null;boolean started=false;byte[] audio=new byte[MAX_BYTES];
        try{
            Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);extractor.setDataSource(file.getFileDescriptor());int track=-1,defaultTrack=-1,audioTracks=0;
            for(int i=0;i<extractor.getTrackCount();i++){MediaFormat f=extractor.getTrackFormat(i);String mime=f.getString(MediaFormat.KEY_MIME);if(mime!=null&&mime.startsWith("audio/")){audioTracks++;track=i;if(f.containsKey("is-default")&&f.getInteger("is-default")==1){if(defaultTrack!=-1)return null;defaultTrack=i;}}}
            if(audioTracks==0)return null;if(audioTracks>1){if(defaultTrack<0)return null;track=defaultTrack;}
            extractor.selectTrack(track);MediaFormat source=extractor.getTrackFormat(track);String mime=source.getString(MediaFormat.KEY_MIME);
            if(preferredStartUs>0)extractor.seekTo(preferredStartUs,MediaExtractor.SEEK_TO_PREVIOUS_SYNC);
            source.setInteger(MediaFormat.KEY_PCM_ENCODING,AudioFormat.ENCODING_PCM_16BIT);codec=MediaCodec.createDecoderByType(mime);codec.configure(source,null,null,0);codec.start();started=true;
            MediaCodec.BufferInfo info=new MediaCodec.BufferInfo();boolean inDone=false,outDone=false,readyFormat=false;int rate=0,channels=0,used=0;long start=Long.MIN_VALUE,maximumResidual=0;long deadline=System.nanoTime()+TimeUnit.SECONDS.toNanos(30);
            while(!outDone&&System.nanoTime()<deadline){permit(app,uri,stop);if(!inDone){int index=codec.dequeueInputBuffer(10000);if(index>=0){ByteBuffer in=codec.getInputBuffer(index);if(in==null)throw new IllegalStateException("recording_audio_decoder_input");in.clear();long pts=extractor.getSampleTime();int n=pts<0||pts>sourceEnd+500000? -1:extractor.readSampleData(in,0);if(n<0){codec.queueInputBuffer(index,0,0,0,MediaCodec.BUFFER_FLAG_END_OF_STREAM);inDone=true;}else{codec.queueInputBuffer(index,0,n,pts,extractor.getSampleFlags()&MediaExtractor.SAMPLE_FLAG_SYNC);extractor.advance();}}}
                int index=codec.dequeueOutputBuffer(info,10000);if(index==MediaCodec.INFO_OUTPUT_FORMAT_CHANGED){MediaFormat out=codec.getOutputFormat();int nr=out.getInteger(MediaFormat.KEY_SAMPLE_RATE),nc=out.getInteger(MediaFormat.KEY_CHANNEL_COUNT);int encoding=out.containsKey(MediaFormat.KEY_PCM_ENCODING)?out.getInteger(MediaFormat.KEY_PCM_ENCODING):AudioFormat.ENCODING_PCM_16BIT;if(encoding!=AudioFormat.ENCODING_PCM_16BIT||nr<8000||nr>96000||nc<1||nc>8)return null;if(used>0&&(rate!=nr||channels!=nc))break;rate=nr;channels=nc;readyFormat=true;continue;}
                if(index<0)continue;try{if(info.size>0&&(info.flags&MediaCodec.BUFFER_FLAG_CODEC_CONFIG)==0){if(!readyFormat){MediaFormat out=codec.getOutputFormat(index);rate=out.getInteger(MediaFormat.KEY_SAMPLE_RATE);channels=out.getInteger(MediaFormat.KEY_CHANNEL_COUNT);int encoding=out.containsKey(MediaFormat.KEY_PCM_ENCODING)?out.getInteger(MediaFormat.KEY_PCM_ENCODING):AudioFormat.ENCODING_PCM_16BIT;if(encoding!=AudioFormat.ENCODING_PCM_16BIT||rate<8000||rate>96000||channels<1||channels>8)return null;readyFormat=true;}
                    int stride=channels*2;if(info.size%stride!=0)return null;int count=info.size/stride;long pts=info.presentationTimeUs;if(pts< -1_000_000_000_000L||pts>1_000_000_000_000L)return null;
                    int skip=pts>=preferredStartUs?0:(int)Math.min(count,Math.max(0,((preferredStartUs-pts)*rate+999999)/1000000));
                    int keep=Math.min(count-skip,Math.max(0,(int)Math.min(Integer.MAX_VALUE,(sourceEnd-pts)*rate/1000000)-skip));
                    if(keep>0){long actual=pts+(long)skip*1000000/rate;if(start==Long.MIN_VALUE)start=actual;long expected=start+(long)(used/stride)*1000000/rate;long residual=Math.abs(actual-expected);if(residual>2000&&used>0)break;maximumResidual=Math.max(maximumResidual,residual);keep=Math.min(keep,(audio.length-used)/stride);
                        ByteBuffer b=codec.getOutputBuffer(index);if(b==null||info.offset<0||(long)info.offset+info.size>b.capacity())return null;ByteBuffer copy=b.duplicate();copy.position(info.offset+skip*stride);copy.limit(info.offset+(skip+keep)*stride);int bytes=keep*stride;copy.get(audio,used,bytes);
                        if(ByteOrder.nativeOrder()==ByteOrder.BIG_ENDIAN)for(int j=used;j<used+bytes;j+=2){byte t=audio[j];audio[j]=audio[j+1];audio[j+1]=t;}
                        used+=bytes;if(keep<count-skip&&(used+stride>audio.length||actual+(long)keep*1000000/rate>=sourceEnd))break;}
                    if(pts>=sourceEnd)break;
                }if((info.flags&MediaCodec.BUFFER_FLAG_END_OF_STREAM)!=0)outDone=true;}finally{codec.releaseOutputBuffer(index,false);}
            }
            permit(app,uri,stop);if(!readyFormat||start==Long.MIN_VALUE||used/(channels*2)<rate/5)return null;byte[] actual=Arrays.copyOf(audio,used);return new Evidence(actual,rate,channels,start,maximumResidual,hex(MessageDigest.getInstance("SHA-256").digest(actual)),track);
        }finally{Arrays.fill(audio,(byte)0);if(codec!=null){if(started)try{codec.stop();}catch(Exception ignored){}codec.release();}extractor.release();Os.lseek(file.getFileDescriptor(),0,OsConstants.SEEK_SET);}
    }
}
