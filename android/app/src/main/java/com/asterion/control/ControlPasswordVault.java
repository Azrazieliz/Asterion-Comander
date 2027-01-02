package com.asterion.control;

import android.content.Context;
import android.content.BroadcastReceiver;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Build;
import android.os.PowerManager;
import android.app.KeyguardManager;
import android.os.SystemClock;
import android.content.SharedPreferences;
import android.net.Uri;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import org.json.JSONObject;

import java.net.IDN;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.SecureRandom;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;
import java.util.Locale;
import java.util.Map;

import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

/**
 * The ONE Control password vault. All username, password and site information
 * is encrypted at rest with a private AndroidKeyStore AES-256-GCM key.
 * No AI tool, Windows RPC, browser JavaScript bridge, HTTP request, log or
 * remote backup/export route is allowed to read these secrets.
 * Owner-local portable archives are separately encrypted with a passphrase.
 *
 * Deliberately local: OS Autofill is separate, opt-in through system Settings.
 * Android CredentialManager/passkey-provider behavior must be accepted on
 * the owner's OS before being claimed; this class does not counterfeit that.
 */
final class ControlPasswordVault {
    static final class Entry {
        final String origin, username, password;
        Entry(String o,String u,String p){origin=o;username=u;password=p;}
    }
    private static final String STORE="asterion_control_secure_passwords_v1";
    private static final String KEY="asterion_control_vault_aes256_v1";
    private static final String PREFIX="credential:";
    private static final byte[] AAD="Asterion.Control.Vault.v1"
        .getBytes(StandardCharsets.UTF_8);
    private static final SecureRandom RNG=new SecureRandom();
    private static final Object LOCK=new Object();
    private static final String AUTH_TIMEOUT="device_auth_timeout_minutes";
    private static long unlockedUntilElapsed=0L;
    private static boolean screenReceiverRegistered=false;
    // Keep the receiver only for this process. A screen-off event invalidates
    // the lease even if the device is unlocked again before the next vault read.
    private static final BroadcastReceiver SCREEN_LOCK=new BroadcastReceiver(){
        @Override public void onReceive(Context context,Intent intent){
            if(Intent.ACTION_SCREEN_OFF.equals(intent.getAction()))lock();
        }
    };
    private static void watchScreen(Context c){
        if(screenReceiverRegistered)return;
        Context app=c.getApplicationContext();
        IntentFilter filter=new IntentFilter(Intent.ACTION_SCREEN_OFF);
        if(Build.VERSION.SDK_INT>=33)app.registerReceiver(SCREEN_LOCK,filter,Context.RECEIVER_NOT_EXPORTED);
        else app.registerReceiver(SCREEN_LOCK,filter);
        screenReceiverRegistered=true;
    }
    private static boolean deviceInteractive(Context c){
        PowerManager manager=c.getSystemService(PowerManager.class);
        return manager!=null&&manager.isInteractive();
    }
    // Application-level gate over the existing Keystore-encrypted vault.
    // No password or reusable authentication token is written to preferences.
    static int authTimeout(Context c){
        return preferences(c).getInt(AUTH_TIMEOUT,0);
    }
    static boolean canAccess(Context c){
        synchronized(LOCK){
            if(authTimeout(c)==0)return true;
            KeyguardManager manager=c.getSystemService(KeyguardManager.class);
            if(manager==null||!manager.isDeviceSecure()||manager.isDeviceLocked()||!deviceInteractive(c)){
                unlockedUntilElapsed=0L;return false;
            }
            return unlockedUntilElapsed>SystemClock.elapsedRealtime();
        }
    }
    private static void requireAccess(Context c){
        if(!canAccess(c))throw new SecurityException("Vault locked");
    }
    // BrowserActivity calls this only after a successful Android credential
    // confirmation result. The authenticated lease is process-local.
    static void confirmDeviceAuth(Context c,int newTimeout){
        synchronized(LOCK){
            KeyguardManager manager=c.getSystemService(KeyguardManager.class);
            if(manager==null||!manager.isDeviceSecure()||manager.isDeviceLocked()||!deviceInteractive(c))
                throw new SecurityException("Device authentication unavailable");
            if(newTimeout!=-1){
                if(newTimeout!=0&&newTimeout!=1&&newTimeout!=5&&newTimeout!=15)
                    throw new IllegalArgumentException("Invalid vault timeout");
                if(!preferences(c).edit().putInt(AUTH_TIMEOUT,newTimeout).commit())
                    throw new IllegalStateException("Vault policy write failed");
            }
            unlockedUntilElapsed=0L;
            if(authTimeout(c)>0){
                watchScreen(c);
                unlockedUntilElapsed=SystemClock.elapsedRealtime()+authTimeout(c)*60_000L;
            }
        }
    }
    static void lock(){synchronized(LOCK){unlockedUntilElapsed=0L;}}
    static String generatePassword(){
        final String[] groups={"ABCDEFGHJKLMNPQRSTUVWXYZ","abcdefghijkmnopqrstuvwxyz",
            "23456789","!@#$%&*+-=?"};
        String alphabet=String.join("",groups);
        char[] result=new char[24];
        for(int i=0;i<groups.length;i++)result[i]=groups[i].charAt(RNG.nextInt(groups[i].length()));
        for(int i=groups.length;i<result.length;i++)result[i]=alphabet.charAt(RNG.nextInt(alphabet.length()));
        for(int i=result.length-1;i>0;i--){
            int j=RNG.nextInt(i+1);char swap=result[i];result[i]=result[j];result[j]=swap;
        }
        return new String(result);
    }
    private ControlPasswordVault(){}

    /** Refuse insecure HTTP and all non-web or credential-bearing origins. */
    static String exactOrigin(String url){
        if(url==null||url.length()>2048)throw new IllegalArgumentException("Invalid site");
        try{
            Uri u=Uri.parse(url);
            if(!"https".equalsIgnoreCase(u.getScheme())||u.getUserInfo()!=null)
                throw new IllegalArgumentException("Passwords require verified HTTPS origin");
            String raw=u.getHost();
            if(raw==null||raw.isBlank())throw new IllegalArgumentException("Missing hostname");
            String host=IDN.toASCII(raw.toLowerCase(Locale.ROOT));
            if(host.length()>180||!host.contains(".")||
               !host.matches("[a-z0-9.-]+")||host.contains(".."))
                throw new IllegalArgumentException("Invalid site hostname");
            int port=u.getPort();
            if(port<-1||port==0||port>65535)throw new IllegalArgumentException("Bad site port");
            return "https://"+host+(port>0&&port!=443?":"+port:"");
        }catch(IllegalArgumentException invalid){throw invalid;}
        catch(Exception failure){throw new IllegalArgumentException("Invalid HTTPS origin");}
    }
    private static String storedIdentity(String value){
        ControlAppCredentialIdentity.Identity app=ControlAppCredentialIdentity.parse(value);
        return app==null?exactOrigin(value):app.key();
    }
    private static String appApprovalKey(ControlAppCredentialIdentity.Identity app){return "app_autofill:"+app.key();}
    private static SharedPreferences preferences(Context c){
        return c.getApplicationContext().getSharedPreferences(STORE,Context.MODE_PRIVATE);
    }
    private static SecretKey key()throws Exception{
        KeyStore store=KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        java.security.Key current=store.getKey(KEY,null);
        if(current instanceof SecretKey)return(SecretKey)current;
        KeyGenerator generator=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,
            "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(KEY,
            KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setRandomizedEncryptionRequired(true)
            .setUserAuthenticationRequired(false)
            .build());
        return generator.generateKey();
    }
    private static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append(String.format(Locale.ROOT,"%02x",b&255));
        return out.toString();
    }
    private static String itemKey(String origin,String user)throws Exception{
        MessageDigest digest=MessageDigest.getInstance("SHA-256");
        String material=origin+"\u0000"+user;
        return PREFIX+hex(digest.digest(material.getBytes(StandardCharsets.UTF_8)));
    }
    private static String encrypt(String plain)throws Exception{
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.ENCRYPT_MODE,key());
        cipher.updateAAD(AAD);
        byte[] iv=cipher.getIV();
        byte[] ciphertext=cipher.doFinal(plain.getBytes(StandardCharsets.UTF_8));
        if(iv.length!=12)throw new IllegalStateException("Unexpected Android nonce length");
        return Base64.encodeToString(iv,Base64.NO_WRAP)+":"+
            Base64.encodeToString(ciphertext,Base64.NO_WRAP);
    }
    private static String decrypt(String payload)throws Exception{
        if(payload==null||payload.length()>16384)
            throw new IllegalStateException("Invalid vault entry");
        int delimiter=payload.indexOf(':');
        if(delimiter<1)throw new IllegalStateException("Invalid vault ciphertext");
        byte[] iv=Base64.decode(payload.substring(0,delimiter),Base64.NO_WRAP);
        byte[] encrypted=Base64.decode(payload.substring(delimiter+1),Base64.NO_WRAP);
        if(iv.length!=12||encrypted.length<16)
            throw new IllegalStateException("Invalid vault authentication tag");
        Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");
        cipher.init(Cipher.DECRYPT_MODE,key(),new GCMParameterSpec(128,iv));
        cipher.updateAAD(AAD);
        return new String(cipher.doFinal(encrypted),StandardCharsets.UTF_8);
    }
    static void save(Context context,String url,String username,String password)throws Exception{
        saveCredential(context,url,username,password,false);
    }
    /** Manual Add is an insert, not permission to replace a different
     * sealed revision. Use the reviewed-record edit for an existing login. */
    static boolean addNew(Context context,String url,String username,String password)throws Exception{
        return saveCredential(context,url,username,password,true);
    }
    private static boolean saveCredential(Context context,String url,String username,String password,boolean insertOnly)throws Exception{
        return saveIdentity(context,exactOrigin(url),username,password,insertOnly,null,false);
    }
    static boolean addAppNew(Context c,ControlAppCredentialIdentity.Identity app,String user,String password,boolean approve)throws Exception{
        if(!ControlAppCredentialIdentity.current(c,app))throw new SecurityException("Installed signer changed");
        return saveIdentity(c,app.key(),user,password,true,app,approve);
    }
    static void saveApp(Context c,ControlAppCredentialIdentity.Identity app,String user,String password)throws Exception{
        synchronized(LOCK){
            if(!appAutofillAllowed(c,app))throw new SecurityException("App Autofill is not approved");
            saveIdentity(c,app.key(),user,password,false,app,false);
        }
    }
    private static boolean saveIdentity(Context context,String origin,String username,String password,boolean insertOnly,
            ControlAppCredentialIdentity.Identity app,boolean approve)throws Exception{
        if(username==null||username.isBlank()||username.length()>256||
            password==null||password.isBlank()||password.length()>4096)
            throw new IllegalArgumentException("Invalid credential length");
        synchronized(LOCK){
            requireAccess(context);
            SharedPreferences prefs=preferences(context);
            if(app!=null&&!ControlAppCredentialIdentity.current(context,app))throw new SecurityException("Installed signer changed");
            String id=itemKey(origin,username),previous=prefs.getString(id,null);
            if(insertOnly&&prefs.contains(id))return false;
            JSONObject value=new JSONObject().put("origin",origin)
                .put("username",username).put("password",password)
                .put("updated_ms",System.currentTimeMillis());
            String sealed=encrypt(value.toString());
            requireAccess(context);
            if(app!=null&&!ControlAppCredentialIdentity.current(context,app))throw new SecurityException("Installed signer changed");
            String approval=app==null?"":appApprovalKey(app);
            boolean priorApproval=app!=null&&prefs.getBoolean(approval,false),hadApproval=app!=null&&prefs.contains(approval);
            SharedPreferences.Editor change=prefs.edit().putString(id,sealed);
            if(approve&&app!=null)change.putBoolean(approval,true);
            if(!change.commit()){
                SharedPreferences.Editor restore=prefs.edit();
                if(previous==null)restore.remove(id);else restore.putString(id,previous);
                if(approve&&app!=null){if(hadApproval)restore.putBoolean(approval,priorApproval);else restore.remove(approval);}
                restore.commit();throw new IllegalStateException("Vault write failed");
            }
            return true;
        }
    }
    static boolean appAutofillAllowed(Context c,ControlAppCredentialIdentity.Identity app){
        synchronized(LOCK){
            return app!=null&&canAccess(c)&&ControlAppCredentialIdentity.current(c,app)&&
                preferences(c).getBoolean(appApprovalKey(app),false);
        }
    }
    static boolean appApprovalRetained(Context c,ControlAppCredentialIdentity.Identity app){
        synchronized(LOCK){return canAccess(c)&&app!=null&&preferences(c).getBoolean(appApprovalKey(app),false);}
    }
    static void setAppAutofill(Context c,ControlAppCredentialIdentity.Identity app,boolean enabled)throws Exception{
        synchronized(LOCK){
            requireAccess(c);
            if(app==null)throw new IllegalArgumentException("Missing reviewed app");
            SharedPreferences prefs=preferences(c);
            if(enabled&&(!ControlAppCredentialIdentity.current(c,app)||!hasOtherIdentity(prefs,app.key(),"")))
                throw new SecurityException("No saved login for the current installed signer");
            String key=appApprovalKey(app);
            boolean had=prefs.contains(key),prior=prefs.getBoolean(key,false);
            SharedPreferences.Editor edit=prefs.edit();
            if(enabled)edit.putBoolean(key,true);else edit.remove(key);
            requireAccess(c);
            if(enabled&&!ControlAppCredentialIdentity.current(c,app))throw new SecurityException("Installed signer changed");
            if(!edit.commit()){
                SharedPreferences.Editor restore=prefs.edit();if(had)restore.putBoolean(key,prior);else restore.remove(key);
                restore.commit();throw new IllegalStateException("App Autofill approval was not saved");
            }
        }
    }
    private static boolean hasOtherIdentity(SharedPreferences prefs,String identity,String excludedId)throws Exception{
        for(Map.Entry<String,?> entry:prefs.getAll().entrySet()){
            if(!entry.getKey().startsWith(PREFIX)||entry.getKey().equals(excludedId)||!(entry.getValue() instanceof String sealed))continue;
            JSONObject data=new JSONObject(decrypt(sealed));
            if(identity.equals(data.getString("origin"))&&entry.getKey().equals(itemKey(identity,data.getString("username"))))return true;
        }
        return false;
    }
    /** Android's owner-selected account change without a username control.
     * The submitted current password must still match that exact vault
     * account at the atomic write, including concurrent vault updates. */
    static boolean updateIfCurrent(Context c,String url,String username,String expectedCurrent,String replacement)throws Exception{
        return updateIdentityIfCurrent(c,exactOrigin(url),username,expectedCurrent,replacement,null);
    }
    static boolean updateAppIfCurrent(Context c,ControlAppCredentialIdentity.Identity app,String username,String expectedCurrent,String replacement)throws Exception{
        synchronized(LOCK){
            if(!appAutofillAllowed(c,app))return false;
            return updateIdentityIfCurrent(c,app.key(),username,expectedCurrent,replacement,app);
        }
    }
    private static boolean updateIdentityIfCurrent(Context c,String origin,String username,String expectedCurrent,String replacement,
            ControlAppCredentialIdentity.Identity app)throws Exception{
        if(username==null||username.isBlank()||username.length()>256||expectedCurrent==null||
            expectedCurrent.isBlank()||expectedCurrent.length()>4096||replacement==null||replacement.isBlank()||replacement.length()>4096)return false;
        synchronized(LOCK){
            requireAccess(c);
            if(app!=null&&!appAutofillAllowed(c,app))return false;
            SharedPreferences prefs=preferences(c);
            String id=itemKey(origin,username),sealed=prefs.getString(id,null);
            if(sealed==null)return false;
            JSONObject value=new JSONObject(decrypt(sealed));
            if(!origin.equals(value.getString("origin"))||!username.equals(value.getString("username")))return false;
            String oldPassword=value.getString("password");
            byte[] old=oldPassword.getBytes(StandardCharsets.UTF_8);
            byte[] submitted=expectedCurrent.getBytes(StandardCharsets.UTF_8);
            boolean exact;
            try{exact=MessageDigest.isEqual(old,submitted)&&oldPassword.equals(expectedCurrent);}
            finally{java.util.Arrays.fill(old,(byte)0);java.util.Arrays.fill(submitted,(byte)0);}
            if(!exact)return false;
            value.put("password",replacement).put("updated_ms",System.currentTimeMillis());
            String updated=encrypt(value.toString());
            requireAccess(c);
            if(app!=null&&!appAutofillAllowed(c,app))return false;
            if(!prefs.edit().putString(id,updated).commit()){
                // SharedPreferences can change memory before a failed
                // disk commit. Restore the exact previous sealed record.
                prefs.edit().putString(id,sealed).commit();
                throw new IllegalStateException("Vault update failed");
            }
            return true;
        }
    }
    static List<Entry> accounts(Context context,String url)throws Exception{
        return accountsForIdentity(context,exactOrigin(url));
    }
    static List<Entry> appAccounts(Context context,ControlAppCredentialIdentity.Identity app)throws Exception{
        synchronized(LOCK){
            if(!appAutofillAllowed(context,app))return List.of();
            return accountsForIdentity(context,app.key());
        }
    }
    private static List<Entry> accountsForIdentity(Context context,String origin)throws Exception{
        synchronized(LOCK){
            requireAccess(context);
            List<Entry> found=new ArrayList<>();
            for(Map.Entry<String,?> item:preferences(context).getAll().entrySet()){
                if(!item.getKey().startsWith(PREFIX)||!(item.getValue() instanceof String))
                    continue;
                JSONObject value=new JSONObject(decrypt((String)item.getValue()));
                if(!origin.equals(value.optString("origin")))continue;
                if(!item.getKey().equals(itemKey(origin,value.getString("username"))))throw new SecurityException("Vault account identity mismatch");
                found.add(new Entry(origin,value.getString("username"),
                    value.getString("password")));
            }
            found.sort(Comparator.comparing(a->a.username.toLowerCase(Locale.ROOT)));
            return Collections.unmodifiableList(found);
        }
    }
    static boolean delete(Context context,String url,String username)throws Exception{
        String origin=exactOrigin(url);
        if(username==null||username.isBlank())return false;
        synchronized(LOCK){
            requireAccess(context);
            String id=itemKey(origin,username);
            if(!preferences(context).contains(id))return false;
            if(!preferences(context).edit().remove(id).commit())
                throw new IllegalStateException("Vault delete not committed");
            return true;
        }
    }
    /** Metadata for the owner-local manager, deliberately without a password.
     * Revision represents encrypted-entry identity, not a password hash. */
    record AccountSummary(String origin,String username,long updatedMillis,
                          String weakness,boolean reused,String revision){}
    private record AccountReview(String origin,String username,long updatedMillis,
                                 String weakness,String fingerprint,String revision){}
    private static String revision(String sealed)throws Exception{
        return hex(MessageDigest.getInstance("SHA-256").digest(sealed.getBytes(StandardCharsets.UTF_8)));
    }
    static List<AccountSummary> reviewAccounts(Context c)throws Exception{
        synchronized(LOCK){
            requireAccess(c);
            Map<String,Integer> occurrences=new java.util.HashMap<>();
            List<AccountReview> reviewed=new ArrayList<>();
            byte[] salt=new byte[32];RNG.nextBytes(salt);
            try{
                for(Map.Entry<String,?> entry:preferences(c).getAll().entrySet()){
                    requireAccess(c);
                    if(!entry.getKey().startsWith(PREFIX))continue;
                    if(!(entry.getValue() instanceof String sealed))throw new IllegalStateException("Vault entry unavailable");
                    JSONObject value=new JSONObject(decrypt(sealed));
                    String origin=storedIdentity(value.getString("origin")),username=value.getString("username"),password=value.getString("password");
                    if(!origin.equals(value.getString("origin"))||!entry.getKey().equals(itemKey(origin,username)))
                        throw new IllegalStateException("Vault entry identity mismatch");
                    MessageDigest digest=MessageDigest.getInstance("SHA-256");digest.update(salt);
                    byte[] secret=password.getBytes(StandardCharsets.UTF_8);
                    String fingerprint;
                    try{fingerprint=hex(digest.digest(secret));}finally{java.util.Arrays.fill(secret,(byte)0);}
                    occurrences.merge(fingerprint,1,Integer::sum);
                    reviewed.add(new AccountReview(origin,username,value.optLong("updated_ms",0),
                        ControlPasswordQuality.obviousWeakness(password,username),fingerprint,revision(sealed)));
                }
                List<AccountSummary> result=new ArrayList<>();
                for(AccountReview row:reviewed)result.add(new AccountSummary(row.origin,row.username,row.updatedMillis,
                    row.weakness,occurrences.get(row.fingerprint)>1,row.revision));
                result.sort(Comparator.comparing(AccountSummary::origin).thenComparing(AccountSummary::username,String.CASE_INSENSITIVE_ORDER));
                requireAccess(c);
                return Collections.unmodifiableList(result);
            }finally{java.util.Arrays.fill(salt,(byte)0);occurrences.clear();reviewed.clear();}
        }
    }
    /** A local explicit edit cannot replace another account or one changed
     * since review. Never fills a website or changes a remote password. */
    static boolean replaceReviewed(Context c,AccountSummary reviewed,String newPassword)throws Exception{
        if(newPassword==null||newPassword.isBlank()||newPassword.length()>4096)
            throw new IllegalArgumentException("Invalid password");
        return mutateReviewed(c,reviewed,newPassword);
    }
    static boolean removeReviewed(Context c,AccountSummary reviewed)throws Exception{
        return mutateReviewed(c,reviewed,null);
    }
    private static boolean mutateReviewed(Context c,AccountSummary reviewed,String replacement)throws Exception{
        synchronized(LOCK){
            requireAccess(c);
            String origin=storedIdentity(reviewed.origin),id=itemKey(origin,reviewed.username);
            if(!origin.equals(reviewed.origin))return false;
            SharedPreferences prefs=preferences(c);
            String sealed=prefs.getString(id,null);
            if(sealed==null||!revision(sealed).equals(reviewed.revision))return false;
            JSONObject value=new JSONObject(decrypt(sealed));
            if(!origin.equals(value.getString("origin"))||!reviewed.username.equals(value.getString("username")))return false;
            requireAccess(c);
            SharedPreferences.Editor editor=prefs.edit();
            ControlAppCredentialIdentity.Identity app=ControlAppCredentialIdentity.parse(origin);
            String approval=app==null?"":appApprovalKey(app);
            boolean revoke=replacement==null&&app!=null&&!hasOtherIdentity(prefs,origin,id);
            boolean hadApproval=revoke&&prefs.contains(approval),priorApproval=revoke&&prefs.getBoolean(approval,false);
            if(replacement==null){editor.remove(id);if(revoke)editor.remove(approval);}
            else{
                value.put("password",replacement).put("updated_ms",System.currentTimeMillis());
                editor.putString(id,encrypt(value.toString()));
            }
            requireAccess(c);
            if(!editor.commit()){
                SharedPreferences.Editor restore=prefs.edit().putString(id,sealed);
                if(revoke){if(hadApproval)restore.putBoolean(approval,priorApproval);else restore.remove(approval);}
                restore.commit();
                throw new IllegalStateException("Vault change failed");
            }
            return true;
        }
    }
    enum RenameResult { RENAMED, UNCHANGED, STALE, TARGET_EXISTS }
    /** Edit only the account identifier, in the same canonical website or
     * signed-app scope. Preserve the existing encrypted password without
     * exposing it to the UI or granting any new Autofill authority. */
    static RenameResult renameReviewed(Context c,AccountSummary reviewed,String newUsername)throws Exception{
        if(reviewed==null||newUsername==null||newUsername.isBlank()||newUsername.length()>256)
            throw new IllegalArgumentException("Invalid username");
        synchronized(LOCK){
            requireAccess(c);
            String origin=storedIdentity(reviewed.origin);
            if(!origin.equals(reviewed.origin))return RenameResult.STALE;
            String id=itemKey(origin,reviewed.username),newId=itemKey(origin,newUsername);
            SharedPreferences prefs=preferences(c);
            String sealed=prefs.getString(id,null);
            if(sealed==null||!revision(sealed).equals(reviewed.revision))return RenameResult.STALE;
            JSONObject value=new JSONObject(decrypt(sealed));
            if(!origin.equals(value.getString("origin"))||!reviewed.username.equals(value.getString("username")))
                return RenameResult.STALE;
            if(newUsername.equals(reviewed.username))return RenameResult.UNCHANGED;
            // Do not replace another account even if its password happens
            // to match. An old signer identity is never remapped.
            if(id.equals(newId)||prefs.contains(newId))return RenameResult.TARGET_EXISTS;
            value.put("username",newUsername).put("updated_ms",System.currentTimeMillis());
            String renamed=encrypt(value.toString());
            requireAccess(c);
            if(!sealed.equals(prefs.getString(id,null)))return RenameResult.STALE;
            if(prefs.contains(newId))return RenameResult.TARGET_EXISTS;
            SharedPreferences.Editor change=prefs.edit().remove(id).putString(newId,renamed);
            if(!change.commit()){
                // SharedPreferences can alter process memory before a failed
                // disk commit. Restore the exact previous sealed record and
                // remove only the target proven absent under this vault lock.
                prefs.edit().remove(newId).putString(id,sealed).commit();
                throw new IllegalStateException("Vault username change not confirmed");
            }
            return RenameResult.RENAMED;
        }
    }
    /** Local UI only, after a fresh Android credential confirmation. No plaintext file. */
    static byte[] exportEncrypted(Context c,char[] passphrase)throws Exception{
        byte[] plain;
        synchronized(LOCK){
            requireAccess(c);
            org.json.JSONArray items=new org.json.JSONArray();
            boolean includesApps=false;
            for(Map.Entry<String,?> entry:preferences(c).getAll().entrySet()){
                if(!entry.getKey().startsWith(PREFIX))continue;
                if(!(entry.getValue() instanceof String)||items.length()>=256)
                    throw new IllegalStateException("Vault archive entry budget exceeded");
                JSONObject data=new JSONObject(decrypt((String)entry.getValue()));
                String identity=storedIdentity(data.getString("origin"));
                if(!identity.equals(data.getString("origin"))||!entry.getKey().equals(itemKey(identity,data.getString("username"))))
                    throw new IllegalStateException("Vault entry identity mismatch");
                includesApps|=ControlAppCredentialIdentity.parse(identity)!=null;
                items.put(data);
            }
            plain=new JSONObject().put("schema",includesApps?"asterion.control.vault-portable/2":"asterion.control.vault-portable/1").put("entries",items)
                .toString().getBytes(StandardCharsets.UTF_8);
        }
        try{return VaultArchive.seal(plain,passphrase);}
        finally{java.util.Arrays.fill(plain,(byte)0);}
    }
    /** Verify/decrypt entire archive and prepare every new sealed entry before
     * committing one merge. Never replace existing credentials or cookie state. */
    static int[] importEncrypted(Context c,byte[] archive,char[] passphrase)throws Exception{
        byte[] plain=VaultArchive.open(archive,passphrase);
        try{
            JSONObject data=new JSONObject(new String(plain,StandardCharsets.UTF_8));
            String schema=data.getString("schema");
            boolean includesApps="asterion.control.vault-portable/2".equals(schema);
            if(data.length()!=2||!includesApps&&!"asterion.control.vault-portable/1".equals(schema))
                throw new IllegalArgumentException("Unsupported archive schema");
            org.json.JSONArray items=data.getJSONArray("entries");
            if(items.length()>256)throw new IllegalArgumentException("Archive entry budget exceeded");
            synchronized(LOCK){
                requireAccess(c);
                SharedPreferences prefs=preferences(c);
                java.util.LinkedHashMap<String,String> additions=new java.util.LinkedHashMap<>();
                java.util.HashSet<String> seen=new java.util.HashSet<>();
                int skipped=0;
                for(int i=0;i<items.length();i++){
                    JSONObject item=items.getJSONObject(i);
                    if(!(item.opt("origin") instanceof String)||!(item.opt("username") instanceof String)||
                       !(item.opt("password") instanceof String)||item.length()!=4||
                       !(item.opt("updated_ms") instanceof Number))
                        throw new IllegalArgumentException("Invalid archive entry");
                    String origin=includesApps?storedIdentity(item.getString("origin")):exactOrigin(item.getString("origin")),user=item.getString("username"),
                        password=item.getString("password");
                    if(!origin.equals(item.getString("origin"))||user.isBlank()||user.length()>256||
                        password.isBlank()||password.length()>4096)
                        throw new IllegalArgumentException("Invalid archived credential");
                    String id=itemKey(origin,user);
                    if(!seen.add(id))throw new IllegalArgumentException("Duplicate archive credential");
                    if(prefs.contains(id)){skipped++;continue;}
                    additions.put(id,encrypt(item.toString()));
                }
                // Refuse to start a write if device auth expired while validating.
                requireAccess(c);
                SharedPreferences.Editor editor=prefs.edit();
                for(Map.Entry<String,String> item:additions.entrySet())editor.putString(item.getKey(),item.getValue());
                if(!editor.commit()){
                    // These exact entries were absent under LOCK before the
                    // merge. A failed disk commit must not leave new in-memory
                    // credentials or silently enable imported identities.
                    SharedPreferences.Editor restore=prefs.edit();
                    for(String id:additions.keySet())restore.remove(id);
                    restore.commit();throw new IllegalStateException("Vault merge could not be confirmed");
                }
                return new int[]{additions.size(),skipped};
            }
        }finally{java.util.Arrays.fill(plain,(byte)0);}
    }
    static int count(Context context)throws Exception{
        synchronized(LOCK){
            int total=0;
            for(String key:preferences(context).getAll().keySet())
                if(key.startsWith(PREFIX))total++;
            return total;
        }
    }
}
