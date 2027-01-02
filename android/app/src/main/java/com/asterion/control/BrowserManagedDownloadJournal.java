package com.asterion.control;

import android.content.SharedPreferences;
import org.json.JSONArray;
import org.json.JSONObject;

import java.io.IOException;

/** Browser history for ordinary (not private) Android downloads. A first
 * independently reopened local file establishes a digest, not a source hash.
 * Subsequent observations must never replace it. */
final class BrowserManagedDownloadJournal {
    private static final String KEY="downloads";
    private static final String BASELINE="local_readback_v1";
    private static final int LIMIT=40;
    private static final Object LOCK=new Object();
    // Android may update its in-memory preferences even when commit returns
    // false. Such a digest may not verify another observation until written.
    private static final java.util.Set<Long> UNSAVED=new java.util.HashSet<>();
    private BrowserManagedDownloadJournal(){}

    private static boolean sameId(JSONObject entry,long id){
        Object raw=entry==null?null:entry.opt("id");
        return (raw instanceof Integer||raw instanceof Long)&&((Number)raw).longValue()==id;
    }
    private static JSONObject find(JSONArray entries,long id)throws IOException{
        if(id<=0)throw new IOException("Android download identity unavailable.");
        JSONObject match=null;
        for(int i=0;i<entries.length();i++){
            JSONObject row=entries.optJSONObject(i);
            if(!sameId(row,id))continue;
            if(match!=null)throw new IOException("Ambiguous Browser download history.");
            match=row;
        }
        if(match==null)throw new IOException("This file is no longer in Browser downloads.");
        return match;
    }
    private static void commit(SharedPreferences prefs,JSONArray rows)throws IOException{
        if(!prefs.edit().putString(KEY,rows.toString()).commit())
            throw new IOException("Could not retain the Browser download receipt.");
    }
    static void remember(SharedPreferences prefs,long id,String host,long queuedMs)throws Exception{
        if(id<=0)throw new IOException("Android download identity unavailable.");
        synchronized(LOCK){
            JSONArray previous=new JSONArray(prefs.getString(KEY,"[]")),next=new JSONArray();
            for(int i=0;i<previous.length();i++){
                if(sameId(previous.optJSONObject(i),id))
                    throw new IOException("This Android download ID is already recorded.");
            }
            next.put(new JSONObject().put("id",id).put("host",host).put("queued_ms",queuedMs));
            for(int i=0;i<previous.length()&&next.length()<LIMIT;i++)next.put(previous.get(i));
            commit(prefs,next);
            UNSAVED.removeIf(candidate->{
                for(int i=0;i<next.length();i++)if(sameId(next.optJSONObject(i),candidate))return false;
                return true;
            });
        }
    }
    record CancelIdentity(long id,String host,long queuedMs){}
    static CancelIdentity cancelIdentity(SharedPreferences prefs,long id)throws Exception{
        synchronized(LOCK){
            JSONObject row=find(new JSONArray(prefs.getString(KEY,"[]")),id);
            if(row.has(BASELINE)||row.has("cancelled_ms"))throw new IOException("This transfer is not available for cancellation.");
            Object stamp=row.opt("queued_ms"),host=row.opt("host");
            if(!(host instanceof String)||!(stamp instanceof Number)||((Number)stamp).longValue()<=0)
                throw new IOException("Original Browser download identity unavailable.");
            return new CancelIdentity(id,(String)host,((Number)stamp).longValue());
        }
    }
    static void retainCancellation(SharedPreferences prefs,CancelIdentity reviewed,long now)throws Exception{
        synchronized(LOCK){
            if(!reviewed.equals(cancelIdentity(prefs,reviewed.id())))throw new IOException("Browser download changed.");
            JSONArray entries=new JSONArray(prefs.getString(KEY,"[]"));
            JSONObject row=find(entries,reviewed.id());
            row.put("cancelled_ms",now);
            commit(prefs,entries);
        }
    }
    /** A terminal failure may be retried only once through this original
     * receipt. The reservation precedes OS dispatch; uncertainty never
     * authorizes a duplicate enqueue after a restart. */
    static CancelIdentity retryIdentity(SharedPreferences prefs,long id)throws Exception{
        synchronized(LOCK){
            CancelIdentity identity=cancelIdentity(prefs,id);
            JSONObject row=find(new JSONArray(prefs.getString(KEY,"[]")),id);
            if(row.has("retry_started_ms")||row.has("retry_id"))
                throw new IOException("Retry already attempted. Check Android Downloads.");
            return identity;
        }
    }
    static void reserveRetry(SharedPreferences prefs,CancelIdentity review,long now)throws Exception{
        synchronized(LOCK){
            if(!review.equals(retryIdentity(prefs,review.id())))throw new IOException("Download changed.");
            JSONArray entries=new JSONArray(prefs.getString(KEY,"[]"));
            find(entries,review.id()).put("retry_started_ms",now);
            commit(prefs,entries);
        }
    }
    static void releaseUndispatchedRetry(SharedPreferences prefs,CancelIdentity review)throws Exception{
        synchronized(LOCK){
            JSONArray entries=new JSONArray(prefs.getString(KEY,"[]"));
            JSONObject row=find(entries,review.id());
            if(!review.equals(cancelIdentity(prefs,review.id()))||!row.has("retry_started_ms")||row.has("retry_id"))
                throw new IOException("Retry reservation changed.");
            row.remove("retry_started_ms");
            commit(prefs,entries);
        }
    }
    static void retainRetry(SharedPreferences prefs,CancelIdentity review,long newId,long now)throws Exception{
        synchronized(LOCK){
            JSONArray previous=new JSONArray(prefs.getString(KEY,"[]")),next=new JSONArray();
            JSONObject old=find(previous,review.id());
            if(!review.equals(cancelIdentity(prefs,review.id()))||!old.has("retry_started_ms")||old.has("retry_id")||newId<=0)
                throw new IOException("Retry reservation changed.");
            for(int i=0;i<previous.length();i++)if(sameId(previous.optJSONObject(i),newId))
                throw new IOException("Retry identity already recorded.");
            old.put("retry_id",newId);
            next.put(new JSONObject().put("id",newId).put("host",review.host()).put("queued_ms",now));
            next.put(old);
            for(int i=0;i<previous.length()&&next.length()<LIMIT;i++)
                if(!sameId(previous.optJSONObject(i),review.id()))next.put(previous.get(i));
            commit(prefs,next);
        }
    }
    private static BrowserDownloadContract.DestinationEvidence retained(JSONObject row,String uri,long expected)throws IOException{
        if(!row.has(BASELINE))return null;
        JSONObject checkpoint=row.optJSONObject(BASELINE);
        Object n=checkpoint==null?null:checkpoint.opt("bytes");
        Object d=checkpoint==null?null:checkpoint.opt("sha256");
        if(checkpoint==null||!(d instanceof String hash)||!hash.matches("[a-f0-9]{64}")||
            !(n instanceof Integer||n instanceof Long)||((Number)n).longValue()<0||
            !uri.equals(checkpoint.opt("uri"))||(expected>=0&&expected!=((Number)n).longValue()))
            throw new IOException("The Android destination no longer matches the original Browser receipt.");
        return new BrowserDownloadContract.DestinationEvidence(((Number)n).longValue(),hash);
    }
    static BrowserDownloadContract.DestinationEvidence read(SharedPreferences prefs,long id,String uri,long expected)throws Exception{
        synchronized(LOCK){
            BrowserDownloadContract.DestinationEvidence baseline=retained(
                find(new JSONArray(prefs.getString(KEY,"[]")),id),uri,expected);
            return UNSAVED.contains(id)?null:baseline;
        }
    }
    /** true only for the first successful durable measurement, false for
     * an exact match. Failed, changed or unreadable records are not rewritten. */
    static boolean compareOrRetain(SharedPreferences prefs,long id,String uri,
            BrowserDownloadContract.DestinationEvidence actual)throws Exception{
        if(uri==null||!uri.startsWith("content://")||uri.length()>2048||actual.bytes<0||
            actual.sha256==null||!actual.sha256.matches("[a-f0-9]{64}"))
            throw new IOException("Cannot bind this Android file to a Browser receipt.");
        synchronized(LOCK){
            JSONArray entries=new JSONArray(prefs.getString(KEY,"[]"));
            JSONObject row=find(entries,id);
            BrowserDownloadContract.DestinationEvidence prior=retained(row,uri,actual.bytes);
            if(prior!=null){
                if(!prior.sha256.equals(actual.sha256))throw new IOException("Saved bytes differ from the earlier Browser check.");
                if(!UNSAVED.contains(id))return false;
                commit(prefs,entries);
                UNSAVED.remove(id);
                return true;
            }
            row.put(BASELINE,new JSONObject().put("uri",uri).put("bytes",actual.bytes).put("sha256",actual.sha256));
            UNSAVED.add(id);
            commit(prefs,entries);
            UNSAVED.remove(id);
            return true;
        }
    }
}
