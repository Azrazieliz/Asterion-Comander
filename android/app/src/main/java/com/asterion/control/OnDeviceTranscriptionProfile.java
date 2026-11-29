package com.asterion.control;

import android.content.Context;
import org.json.JSONObject;
import java.io.FileNotFoundException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;

/** Optional offline speech profile carried inside the owner-signed APK. */
final class OnDeviceTranscriptionProfile {
    final String file, sha, source;
    final long bytes, workspace;
    final int maxSeconds;

    private OnDeviceTranscriptionProfile(JSONObject profile)throws Exception{
        if(profile.getInt("schema_version")!=1||!"whisper_cpp".equals(profile.getString("engine")))
            throw new IllegalArgumentException("invalid_speech_profile");
        file=profile.getString("file");sha=profile.getString("sha256");source=profile.getString("source");
        bytes=profile.getLong("bytes");workspace=profile.getLong("workspace_bytes");
        maxSeconds=profile.getInt("max_seconds");
        if(!file.matches("[A-Za-z0-9][A-Za-z0-9._-]{0,100}\\.bin")||!sha.matches("[0-9a-f]{64}")||
            source.isBlank()||source.length()>200||bytes<1048576||bytes>(1L<<30)||
            workspace<(256L<<20)||workspace>(1L<<30)||maxSeconds<1||maxSeconds>60)
            throw new IllegalArgumentException("invalid_speech_profile_budget");
    }

    static OnDeviceTranscriptionProfile optional(Context context)throws Exception{
        try(InputStream in=context.getAssets().open("models/control-transcription.json")){
            byte[] contents=in.readNBytes(8193);
            if(contents.length==0||contents.length>8192)throw new IllegalArgumentException("invalid_speech_profile_size");
            return new OnDeviceTranscriptionProfile(new JSONObject(new String(contents,StandardCharsets.UTF_8)));
        }catch(FileNotFoundException missing){
            return null;
        }
    }
}
