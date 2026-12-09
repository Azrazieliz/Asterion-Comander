package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.util.Arrays;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/** One encrypted owner voice command pending Android unlock; never stores raw audio.
 * Pending commands are bound to their recipient, language and admission time.
 * An uncertain dispatch claim is retained to prevent replay until explicit review.
 */
final class PendingVoiceStore {
  private PendingVoiceStore(){}
  private static final String PREF="pending_voice_owner_v1";
  private static final String ALIAS="AsterionControlPendingSpeechV1";
  private static final String OWNER_STOP_HOLD="owner_stop_review_hold";
  private static final long MAX_AGE_MS=2L*60L*60L*1000L;
  private static final int MAX_TEXT=2000;
  private static SharedPreferences prefs(Context c){
    return c.getSharedPreferences(PREF,Context.MODE_PRIVATE);
  }
  private static SecretKey key()throws Exception{
    KeyStore ks=KeyStore.getInstance("AndroidKeyStore");
    ks.load(null);
    if(ks.containsAlias(ALIAS))return (SecretKey)ks.getKey(ALIAS,null);
    KeyGenerator generator=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,"AndroidKeyStore");
    generator.init(new KeyGenParameterSpec.Builder(ALIAS,
      KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setKeySize(256).build());
    return generator.generateKey();
  }
  private static final int ROUTE_BOUND_FORMAT=3;
  private static boolean validRoute(String route){return "native".equals(route)||"chatgpt".equals(route);}
  private static byte[] authenticatedContext(String locale,String route,long created){
    return ("voice-dispatch-v3:"+locale+":"+route+":"+created).getBytes(StandardCharsets.UTF_8);
  }
  static synchronized void save(Context context,String message,String locale,String route)throws Exception{
    String language=VoiceReplyPolicy.canonicalLocale(locale);
    if(!validRoute(route))throw new IllegalArgumentException("Invalid voice route");
    if(requiresReview(context))throw new IllegalStateException("Previous submission requires review");
    if(hasSaved(context))throw new IllegalStateException("An earlier spoken request is still retained");
    if(message==null||message.isBlank()||message.length()>MAX_TEXT)
      throw new IllegalArgumentException("Invalid voice command");
    long created=System.currentTimeMillis();
    Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
    cipher.init(Cipher.ENCRYPT_MODE,key());
    cipher.updateAAD(authenticatedContext(language,route,created));
    byte[] plain=message.getBytes(StandardCharsets.UTF_8),encrypted;
    try{encrypted=cipher.doFinal(plain);}finally{Arrays.fill(plain,(byte)0);}
    byte[] nonce=cipher.getIV();
    if(nonce.length!=12)throw new IllegalStateException("Unexpected AES nonce");
    byte[] combined=new byte[nonce.length+encrypted.length];
    try{
      System.arraycopy(nonce,0,combined,0,nonce.length);
      System.arraycopy(encrypted,0,combined,nonce.length,encrypted.length);
      if(!prefs(context).edit().putString("ciphertext",Base64.encodeToString(combined,Base64.NO_WRAP))
        .putString("locale",language).putString("saved_route",route).putInt("format",ROUTE_BOUND_FORMAT)
        .putLong("created",created).commit())
        throw new IllegalStateException("Could not persist pending voice command");
    }finally{Arrays.fill(combined,(byte)0);Arrays.fill(encrypted,(byte)0);}
  }
  static synchronized String restore(Context context){
    SharedPreferences p=prefs(context);
    // An uncertain send is review evidence, not an expiring pending job.
    if(p.getBoolean("dispatch_claimed",false)||p.getBoolean(OWNER_STOP_HOLD,false))return "";
    String raw=p.getString("ciphertext","");
    if(raw.isEmpty())return "";
    // Old encrypted records did not authenticate any recipient. Never infer
    // it from today's preference or upgrade and automatically send them.
    if(p.getInt("format",1)!=ROUTE_BOUND_FORMAT)return "";
    long created=p.getLong("created",0L),now=System.currentTimeMillis();
    if(created<=0||now<created||now-created>MAX_AGE_MS){clearRecord(context);return "";}
    try{
      String route=p.getString("saved_route","");
      if(!validRoute(route))throw new IllegalArgumentException("Invalid stored voice route");
      byte[] bytes=Base64.decode(raw,Base64.NO_WRAP);
      if(bytes.length<=12||bytes.length>MAX_TEXT*4+64)throw new IllegalArgumentException("Invalid record");
      Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
      cipher.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,bytes,0,12));
      cipher.updateAAD(authenticatedContext(restoreLocale(context),route,created));
      byte[] plain=cipher.doFinal(bytes,12,bytes.length-12);
      try{
        String message=new String(plain,StandardCharsets.UTF_8);
        if(message.isBlank()||message.length()>MAX_TEXT)throw new IllegalArgumentException("Invalid voice record text");
        return message;
      }finally{Arrays.fill(plain,(byte)0);Arrays.fill(bytes,(byte)0);}
    }catch(Exception invalid){
      clearRecord(context);return "";
    }
  }
  static synchronized String restoreLocale(Context context){
    return VoiceReplyPolicy.canonicalLocale(prefs(context).getString("locale",""));
  }
  static synchronized String restoreRoute(Context context){
    SharedPreferences p=prefs(context);
    return p.getInt("format",1)==ROUTE_BOUND_FORMAT?p.getString("saved_route",""):"";
  }
  /** One durable claim for the original authenticated recipient only. */
  static synchronized String claimForDispatch(Context context,String message,String locale,String route)throws Exception{
    if(!validRoute(route))throw new IllegalArgumentException("Invalid voice route");
    SharedPreferences p=prefs(context);
    if(p.getBoolean("dispatch_claimed",false))return "";
    if(message==null||message.isBlank()||!route.equals(restoreRoute(context))||!message.equals(restore(context))||
        !VoiceReplyPolicy.canonicalLocale(locale).equals(restoreLocale(context)))return "";
    String id=java.util.UUID.randomUUID().toString();
    if(!p.edit().putBoolean("dispatch_claimed",true).putString("claim_id",id).putString("claim_route",route).commit())
      throw new IllegalStateException("Could not persist voice dispatch claim");
    return id;
  }
  static synchronized boolean claimCurrent(Context context,String id){
    SharedPreferences p=prefs(context);
    return id!=null&&!id.isEmpty()&&p.getBoolean("dispatch_claimed",false)&&id.equals(p.getString("claim_id",""));
  }
  static synchronized boolean releaseClaim(Context context,String id){
    return claimCurrent(context,id)&&prefs(context).edit().remove("dispatch_claimed").remove("claim_id").remove("claim_route").commit();
  }
  static synchronized boolean clearClaim(Context context,String id){
    return claimCurrent(context,id)&&clearRecord(context);
  }
  static synchronized String claimRoute(Context context){
    return hasNativeClaim(context)?prefs(context).getString("claim_route","legacy_unknown"):"";
  }
  static synchronized boolean hasNativeClaim(Context context){
    return prefs(context).getBoolean("dispatch_claimed",false);
  }
  static synchronized boolean requiresReview(Context context){
    SharedPreferences p=prefs(context);
    return hasNativeClaim(context)||(hasSaved(context)&&(p.getBoolean(OWNER_STOP_HOLD,false)||
      p.getInt("format",1)!=ROUTE_BOUND_FORMAT));
  }
  /** Stop is not consent to erase or dispatch a stored owner request. */
  static synchronized boolean holdForOwnerStop(Context owner){
    if(!hasSaved(owner)&&!hasNativeClaim(owner))return true;
    return prefs(owner).edit().putBoolean(OWNER_STOP_HOLD,true).commit();
  }
  static synchronized boolean hasSaved(Context context){
    return !prefs(context).getString("ciphertext","").isEmpty();
  }
  /** Local review only. The opaque snapshot prevents a confirmation from
   * deleting a different command or an intervening dispatch claim. */
  static final class ReviewSnapshot {
    enum Kind {UNSENT, UNBOUND, HELD, CLAIMED}
    private final java.util.Map<String,?> exact;
    final Kind kind;
    final String route;
    private ReviewSnapshot(java.util.Map<String,?> exact,Kind kind,String route){
      this.exact=exact;this.kind=kind;this.route=route;
    }
  }
  enum ReviewRemoval {REMOVED, REPLACED, STORAGE_FAILURE}
  static synchronized ReviewSnapshot reviewSnapshot(Context owner){
    if(!hasSaved(owner)&&!hasNativeClaim(owner))return null;
    ReviewSnapshot.Kind kind=hasNativeClaim(owner)?ReviewSnapshot.Kind.CLAIMED:
        prefs(owner).getBoolean(OWNER_STOP_HOLD,false)?ReviewSnapshot.Kind.HELD:
        requiresReview(owner)?ReviewSnapshot.Kind.UNBOUND:ReviewSnapshot.Kind.UNSENT;
    String route=kind==ReviewSnapshot.Kind.CLAIMED?claimRoute(owner):restoreRoute(owner);
    return new ReviewSnapshot(new java.util.HashMap<>(prefs(owner).getAll()),kind,route);
  }
  static synchronized ReviewRemoval removeReviewedRecord(Context owner,ReviewSnapshot expected){
    if(expected==null||!expected.exact.equals(prefs(owner).getAll()))return ReviewRemoval.REPLACED;
    return clearRecord(owner)?ReviewRemoval.REMOVED:ReviewRemoval.STORAGE_FAILURE;
  }
  private static boolean clearRecord(Context context){
    return prefs(context).edit().remove("ciphertext").remove("created").remove("dispatch_claimed")
      .remove("claim_id").remove("claim_route").remove(OWNER_STOP_HOLD).remove("locale").remove("saved_route").remove("format").commit();
  }
  static synchronized void clear(Context context){clearRecord(context);}
}
