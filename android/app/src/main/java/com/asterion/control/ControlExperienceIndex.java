package com.asterion.control;

import android.content.ContentValues;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;
import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import java.security.KeyStore;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.function.BooleanSupplier;
import javax.crypto.KeyGenerator;
import javax.crypto.Mac;
import javax.crypto.SecretKey;
import org.json.*;

/** Scope-separated blind postings for *value-free* native source witnesses.
 * No historical inputs, answers or plaintext role labels enter the index.
 * The existing encrypted row is always reopened and authenticated. A match
 * is a retrieval cue, never a proof, execution grant, or source lease. */
final class ControlExperienceIndex {
    private static final String KEY="asterion_control_experience_postings_v1";
    private ControlExperienceIndex(){}
    interface Opener { JSONObject open(Cursor cursor)throws Exception; }
    static void create(SQLiteDatabase db){
        db.execSQL("CREATE TABLE IF NOT EXISTS continual_experience_posting(id TEXT NOT NULL,token TEXT NOT NULL,PRIMARY KEY(id,token))");
        db.execSQL("CREATE INDEX IF NOT EXISTS continual_experience_posting_lookup ON continual_experience_posting(token,id)");
        db.execSQL("CREATE TABLE IF NOT EXISTS continual_experience_indexed(id TEXT PRIMARY KEY)");
        db.execSQL("CREATE TABLE IF NOT EXISTS continual_experience_index_meta(id INTEGER PRIMARY KEY,epoch TEXT NOT NULL,generation INTEGER NOT NULL)");
    }
    private static Mac mac()throws Exception{
        KeyStore ks=KeyStore.getInstance("AndroidKeyStore");ks.load(null);java.security.Key key=ks.getKey(KEY,null);
        if(!(key instanceof SecretKey)){KeyGenerator kg=KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_HMAC_SHA256,"AndroidKeyStore");kg.init(new KeyGenParameterSpec.Builder(KEY,KeyProperties.PURPOSE_SIGN|KeyProperties.PURPOSE_VERIFY).setKeySize(256).setDigests(KeyProperties.DIGEST_SHA256).build());key=kg.generateKey();}
        Mac mac=Mac.getInstance("HmacSHA256");mac.init(key);return mac;
    }
    private static String pin(Mac mac,String scope,String term){return Base64.getUrlEncoder().withoutPadding().encodeToString(mac.doFinal((scope+"\n"+term).getBytes(StandardCharsets.UTF_8)));}
    private static String scope(String project,String conversation){return project.length()+":"+project+conversation.length()+":"+conversation;}
    private static void ensureEpoch(SQLiteDatabase db,Mac mac){String epoch=pin(mac,"index-key","epoch");try(Cursor c=db.rawQuery("SELECT epoch FROM continual_experience_index_meta WHERE id=1",null)){if(c.moveToFirst()&&epoch.equals(c.getString(0)))return;}
        db.delete("continual_experience_posting",null,null);db.delete("continual_experience_indexed",null,null);ContentValues cv=new ContentValues();cv.put("id",1);cv.put("epoch",epoch);cv.put("generation",0);db.insertWithOnConflict("continual_experience_index_meta",null,cv,SQLiteDatabase.CONFLICT_REPLACE);
    }
    static void remove(SQLiteDatabase db,String id){db.delete("continual_experience_posting","id=?",new String[]{id});db.delete("continual_experience_indexed","id=?",new String[]{id});db.execSQL("UPDATE continual_experience_index_meta SET generation=generation+1 WHERE id=1");}
    private static String normal(String s){return s.toLowerCase(Locale.ROOT).replaceAll("[^\\p{L}\\p{N}]+"," ").strip();}
    private static void roles(Set<String> out,String s){String t=normal(s);if(t.isEmpty())return;out.add("role:"+t);for(String w:t.split(" +"))if(!w.isBlank())out.add("word:"+w);}
    /** Traverse typed schema, not original evidence values or user text.
     * Names are cues, ordered arity/equality/polarity structure is separate. */
    private static void typed(Set<String> out,Object root)throws JSONException{
        ArrayDeque<Object> queue=new ArrayDeque<>();if(root instanceof JSONObject||root instanceof JSONArray)queue.add(root);
        while(!queue.isEmpty()){Object v=queue.removeFirst();if(v instanceof JSONArray a){for(int i=0;i<a.length();i++){Object child=a.opt(i);if(child instanceof JSONObject||child instanceof JSONArray)queue.add(child);}continue;}
            JSONObject o=(JSONObject)v;for(String field:new String[]{"predicate","logicalRole","actualPredicateSymbol","relation","nativeFamily","roleName","requiredRolePointer","requiredRole","exactCapabilityRolePointer"})if(o.opt(field) instanceof String text)roles(out,text);
            String kind=o.optString("kind",o.optString("type",""));if(!kind.isBlank())out.add("kind:"+normal(kind));JSONArray args=o.optJSONArray("argumentRoles");if(args==null)args=o.optJSONArray("typedArgumentRoles");if(args==null)args=o.optJSONArray("anonymousTypedArgumentRoles");if(args!=null){StringBuilder pattern=new StringBuilder("arity:").append(args.length());for(int i=0;i<args.length();i++){JSONObject a=args.optJSONObject(i);pattern.append(':').append(a==null?"?":a.optString("kind",a.optString("type","?"))).append('/').append(a==null?"?":a.optString("equalityRole","?"));}out.add(pattern.toString());out.add("arity-only:"+args.length());}
            for(Iterator<String> it=o.keys();it.hasNext();){String k=it.next();Object item=o.opt(k);if(item instanceof JSONObject||item instanceof JSONArray)queue.add(item);}
        }
    }
    private static Set<String> witnessTerms(JSONObject w)throws JSONException{
        TreeSet<String> out=new TreeSet<>();String artifact=w.optString("artifactIdentity"),family=w.optString("familyDigest"),kind=w.optString("kind"),state=w.optString("epistemicState");out.add("artifact:"+artifact);out.add("family:"+family);out.add("witness-kind:"+kind);out.add("state:"+state);
        if(state.contains("counterexample")||state.contains("contradict"))out.add("counterevidence");
        if(ControlNativeContextRepresentationArchive.KIND.equals(kind))out.add("native-context-representation-archive");
        if(Set.of("independently-observed-native-relational-application-comparison","independently-observed-native-relational-application-counterexample").contains(state))out.add("ordinary-native-comparison");
        if(Set.of("native-qualified-observed-principle","native-inductive-rule-outcome","native-qualified-document-explanation","native-attributed-explanation-mechanism","native-acquired-relational-concept-bridge").contains(kind))out.add("transferable");
        typed(out,w.optJSONObject("typedFamily"));typed(out,w.optJSONObject("typedRole"));JSONArray sources=w.optJSONArray("originalEvidenceContentPins");for(int i=0;sources!=null&&i<sources.length();i++)out.add("content:"+sources.optString(i));JSONObject evidence=w.optJSONObject("originalEvidenceReceipt");JSONArray macro=evidence==null?null:evidence.optJSONArray("actualOriginalMacroSourceContentPins");for(int i=0;macro!=null&&i<macro.length();i++)out.add("content:"+macro.optString(i));
        // New source-qualified executable interfaces may be relevant even
        // if the current objective and artifact names are entirely new.
        // Store only HMAC postings of the sealed value-free role evidence.
        JSONObject map=evidence==null?null:evidence.optJSONObject("actualAcquiredSourceProcedureRoleMap"),body=map==null?null:map.optJSONObject("body");
        if("native-executable-outcome".equals(kind)&&body!=null&&Boolean.TRUE.equals(body.opt("actualStructuralIdentityPreservesLiteralsAndControlFlow"))&&
            Boolean.FALSE.equals(body.opt("historicalValuesRetained"))&&body.optString("actualExactExternalRoleAlphaNormalizedProgramIdentity").matches("[a-f0-9]{64}")){
            out.add("transferable");out.add("structural-executable:"+body.getString("actualExactExternalRoleAlphaNormalizedProgramIdentity"));
            roles(out,body.optString("actualNativeOutputRole"));roles(out,body.optString("actualIndependentOutputRole"));
            JSONArray correspondences=body.optJSONArray("actualOriginalReadRoleCorrespondences");for(int i=0;correspondences!=null&&i<correspondences.length();i++){
                JSONObject row=correspondences.getJSONObject(i);roles(out,row.optString("nativeRole"));roles(out,row.optString("fitRole"));roles(out,row.optString("observedIndependentRole"));
                typed(out,row.optJSONObject("fitShape"));typed(out,row.optJSONObject("independentObservedShape"));
            }
        }
        // Independently compared signed-relation interfaces retain only
        // typed anonymous argument slots and original predicate roles.
        // Index coherent case shards as well as their primary qualification.
        JSONArray cases=evidence==null?null:evidence.optJSONArray("actualCompactIndependentExecutableCaseComparisons");
        for(int i=0;cases!=null&&i<cases.length();i++){
            JSONObject row=cases.optJSONObject(i),profile=row==null?null:row.optJSONObject("actualRelationalApplicationProfile"),layout=profile==null?null:profile.optJSONObject("body");
            if(layout==null||!"asterion.control.typed-signed-relational-application/1".equals(layout.optString("schema"))||!Boolean.FALSE.equals(layout.opt("actualHistoricalValuesRetained")))continue;
            out.add("transferable");typed(out,layout);
            JSONObject query=layout.optJSONObject("query");JSONArray args=query==null?null:query.optJSONArray("arguments");if(args!=null)out.add("arity-only:"+args.length());
        }
        JSONObject fresh=evidence==null?null:evidence.optJSONObject("actualRelationalApplicationProfile"),freshLayout=fresh==null?null:fresh.optJSONObject("body");
        if(freshLayout!=null&&"asterion.control.typed-signed-relational-application/1".equals(freshLayout.optString("schema"))&&Boolean.FALSE.equals(freshLayout.opt("actualHistoricalValuesRetained"))){out.add("transferable");typed(out,freshLayout);}
        return out;
    }
    static void index(SQLiteDatabase db,String id,JSONObject w)throws Exception{
        try(Cursor row=db.rawQuery("SELECT project,conversation FROM continual_experience WHERE id=?",new String[]{id})){if(!row.moveToFirst())return;Mac mac=mac();ensureEpoch(db,mac);index(db,mac,scope(row.getString(0),row.getString(1)),id,w);}
    }
    private static void index(SQLiteDatabase db,Mac mac,String scope,String id,JSONObject w)throws Exception{
        for(String t:witnessTerms(w)){ContentValues v=new ContentValues();v.put("id",id);v.put("token",pin(mac,scope,t));db.insertWithOnConflict("continual_experience_posting",null,v,SQLiteDatabase.CONFLICT_IGNORE);}
        ContentValues done=new ContentValues();done.put("id",id);db.insertWithOnConflict("continual_experience_indexed",null,done,SQLiteDatabase.CONFLICT_IGNORE);db.execSQL("UPDATE continual_experience_index_meta SET generation=generation+1 WHERE id=1");
    }
    private static long generation(SQLiteDatabase db){try(Cursor c=db.rawQuery("SELECT generation FROM continual_experience_index_meta WHERE id=1",null)){return c.moveToFirst()?c.getLong(0):-1;}}
    /** Renewable physical scan of legacy index sources. The cursor is an
     * inert location within the exact scope/key generation, never a proof.
     * First inspect lengths without fetching encrypted bodies into a cursor
     * window; oversized or unavailable historical rows remain deferred and
     * cannot prevent later independently accessible records from being found. */
    private record Backfill(String after,long deferred,boolean exhausted) {
        boolean complete(){return exhausted&&deferred==0;}
    }
    static JSONObject openExact(SQLiteDatabase db,String id,String project,String conversation,long expectedBytes,BooleanSupplier cancelled,Opener opener)throws Exception{
        // CursorWindow is only a transport window, not a witness-size
        // limit. Reassemble the exact encrypted envelope in a grant-admitted
        // byte array on demand; the existing authenticated opener remains
        // the sole source of decoded evidence and authority.
        if(expectedBytes<0||expectedBytes>Integer.MAX_VALUE-8)return null;
        if(expectedBytes<=256L*1024L){try(Cursor row=db.rawQuery("SELECT id,nonce,payload FROM continual_experience WHERE id=? AND project=? AND conversation=? AND length(payload)=?",new String[]{id,project,conversation,Long.toString(expectedBytes)})){return row.moveToFirst()?opener.open(row):null;}}
        byte[] nonce;try(Cursor metadata=db.rawQuery("SELECT nonce,length(payload) FROM continual_experience WHERE id=? AND project=? AND conversation=?",new String[]{id,project,conversation})){
            if(!metadata.moveToFirst()||metadata.getLong(1)!=expectedBytes)return null;nonce=metadata.getBlob(0);
        }
        byte[] payload=new byte[(int)expectedBytes];int offset=0;
        while(offset<payload.length){if(cancelled.getAsBoolean())throw new InterruptedException("experience_source_reopening_cancelled");int count=Math.min(256*1024,payload.length-offset);
            try(Cursor part=db.rawQuery("SELECT substr(payload,?,?) FROM continual_experience WHERE id=? AND project=? AND conversation=? AND length(payload)=?",new String[]{Long.toString((long)offset+1L),Integer.toString(count),id,project,conversation,Long.toString(expectedBytes)})){
                if(!part.moveToFirst())return null;byte[] bytes=part.getBlob(0);if(bytes==null||bytes.length!=count)return null;System.arraycopy(bytes,0,payload,offset,count);
            }offset+=count;
        }
        try(android.database.MatrixCursor row=new android.database.MatrixCursor(new String[]{"id","nonce","payload"},1)){row.addRow(new Object[]{id,nonce,payload});if(!row.moveToFirst())return null;return opener.open(row);}
    }
    private static Backfill backfill(SQLiteDatabase db,Mac mac,String scope,String project,String conversation,long budget,long deadline,BooleanSupplier cancelled,Opener opener,String initialAfter,long initialDeferred)throws Exception{
        long used=0,deferred=initialDeferred;String after=initialAfter;
        // Updating the postings changes the set of unindexed records.
        // Never iterate a mutable SQL result window while indexing it:
        // reopen the next exact identifier from a monotone key frontier.
        // One transaction amortizes all index publications in this grant.
        db.beginTransaction();try{
            while(true){
                if(cancelled.getAsBoolean())throw new InterruptedException("experience_index_cancelled");
                if(android.os.SystemClock.elapsedRealtime()>=deadline){db.setTransactionSuccessful();return new Backfill(after,deferred,false);}
                String id;long bytes;
                try(Cursor candidate=db.rawQuery("SELECT e.id,length(e.payload) FROM continual_experience e LEFT JOIN continual_experience_indexed i ON i.id=e.id WHERE e.project=? AND e.conversation=? AND i.id IS NULL AND e.id>? ORDER BY e.id LIMIT 1",new String[]{project,conversation,after})){
                    if(!candidate.moveToFirst())break;id=candidate.getString(0);bytes=candidate.getLong(1);
                }
                if(bytes>budget){after=id;deferred++;continue;}
                if(bytes>Math.max(0,budget-used)){db.setTransactionSuccessful();return new Backfill(after,deferred,false);}
                used+=bytes;JSONObject witness=null;
                try{JSONObject v=openExact(db,id,project,conversation,bytes,cancelled,opener);if(v!=null)witness=v.optJSONObject("witness");}catch(java.security.GeneralSecurityException|JSONException|android.database.sqlite.SQLiteBlobTooBigException unavailable){/* actual source remains unindexed */}
                after=id;if(witness==null){deferred++;continue;}index(db,mac,scope,id,witness);
            }
            // A scope can gain a new earlier record. Never declare complete
            // if an original encrypted record still has no live posting.
            try(Cursor remaining=db.rawQuery("SELECT COUNT(*) FROM continual_experience e LEFT JOIN continual_experience_indexed i ON i.id=e.id WHERE e.project=? AND e.conversation=? AND i.id IS NULL",new String[]{project,conversation})){
                if(remaining.moveToFirst())deferred=remaining.getLong(0);
            }
            db.setTransactionSuccessful();return new Backfill(after,deferred,true);
        }finally{db.endTransaction();}
    }
    private static void add(Map<String,Integer> q,String token,int weight){q.merge(token,weight,Math::max);}
    private static Map<String,Integer> queryTerms(String query,Set<String> artifacts,JSONObject typedContext)throws JSONException{
        TreeMap<String,Integer> q=new TreeMap<>();for(String a:artifacts)add(q,"artifact:"+a,1000);
        if(typedContext!=null&&typedContext.optBoolean("actualExactExperienceCohortOnly")){
            JSONArray families=typedContext.optJSONArray("actualExperienceFamilyDigests");for(int i=0;families!=null&&i<families.length();i++){String family=families.optString(i);if(family.matches("[a-f0-9]{64}"))add(q,"family:"+family,1000);}
            if(!q.isEmpty())add(q,"counterevidence",2000);return q;
        }
        TreeSet<String> role=new TreeSet<>();roles(role,query);typed(role,typedContext);for(String text:role)add(q,text,text.startsWith("role:")?40:text.startsWith("arity:")?24:text.startsWith("word:")?8:4);
        // Current verified native roles use the exact same anonymous
        // relation representation as retained experience. Surface wording
        // and older discourse remain weaker alternatives, not prerequisites
        // for cross-language retrieval. Existing postings remain reusable.
        JSONObject current=typedContext==null?null:typedContext.optJSONObject("actualCurrentVerifiedRetrievalProjection");
        if(current!=null&&"asterion.control.exact-original-value-free-retrieval-roles/1".equals(current.opt("schema"))&&Boolean.TRUE.equals(current.opt("actualVerifiedNativeCurrentSourceInterpretation"))&&Boolean.FALSE.equals(current.opt("historicalValuesRetained"))&&Boolean.FALSE.equals(current.opt("externalEffectsAuthorized"))){TreeSet<String> fresh=new TreeSet<>();typed(fresh,current.optJSONArray("actualOriginalAnonymousRelationRoles"));for(String token:fresh)add(q,token,token.startsWith("role:")?120:token.startsWith("arity:")?72:token.startsWith("arity-only:")?28:token.startsWith("word:")?24:8); }
        // Transfer candidates with unfamiliar names remain reachable, behind
        // exact source and current structural matches. Counterexamples join
        // their exact artifact/family cohort rather than global disqualification.
        JSONArray content=typedContext==null?null:typedContext.optJSONArray("actualExperienceArtifactContentPins");for(int i=0;content!=null&&i<content.length();i++)add(q,"content:"+content.optString(i),100);
        if((typedContext==null||!typedContext.optBoolean("actualExperienceExecutableIndexesOnly"))&&(!query.isBlank()||typedContext!=null||artifacts.contains("current-original-structured-observation")))add(q,"transferable",1);return q;
    }
    static JSONObject page(SQLiteDatabase db,String project,String conversation,String query,Set<String> artifacts,JSONObject typedContext,JSONObject cursor,long budget,BooleanSupplier cancelled,Opener opener,Opener indexOpener,boolean ordinaryOnly)throws Exception{
        return pageCategory(db,project,conversation,query,artifacts,typedContext,cursor,budget,cancelled,opener,indexOpener,ordinaryOnly?"ordinary":"work");
    }
    static JSONObject contextRepresentationPage(SQLiteDatabase db,String project,String conversation,String query,Set<String> artifacts,JSONObject typedContext,JSONObject cursor,long budget,BooleanSupplier cancelled,Opener opener,Opener indexOpener)throws Exception{
        return pageCategory(db,project,conversation,query,artifacts,typedContext,cursor,budget,cancelled,opener,indexOpener,"context-representation");
    }
    private static JSONObject pageCategory(SQLiteDatabase db,String project,String conversation,String query,Set<String> artifacts,JSONObject typedContext,JSONObject cursor,long budget,BooleanSupplier cancelled,Opener opener,Opener indexOpener,String category)throws Exception{
        boolean ordinaryOnly="ordinary".equals(category),contextOnly="context-representation".equals(category);
        JSONArray out=new JSONArray();long deadline=android.os.SystemClock.elapsedRealtime()+Math.max(30L,Math.min(700L,budget/4096L));Mac mac=mac();ensureEpoch(db,mac);String scope=scope(project,conversation);Map<String,Integer> queryTerms=queryTerms(query,artifacts,typedContext);if(contextOnly)add(queryTerms,"native-context-representation-archive",1);String queryPin=pin(mac,scope,new JSONObject(queryTerms).toString()+":"+(contextOnly?category:Boolean.toString(ordinaryOnly)));
        long now=android.os.SystemClock.elapsedRealtime();long indexDeadline=now+Math.max(1L,(deadline-now)/3L);long beforeGeneration=generation(db);
        boolean sameCursor=cursor!=null&&queryPin.equals(cursor.optString("queryPin"))&&beforeGeneration==cursor.optLong("generation",-1);
        boolean resumeIndex=sameCursor&&cursor.has("backfillAfter")&&!(cursor.optLong("backfillDeferred",0L)>0&&budget>cursor.optLong("originalWitnessBudget",budget));
        Backfill indexPage=resumeIndex&&cursor.optBoolean("backfillExhausted",false)
            ?new Backfill(cursor.optString("backfillAfter"),Math.max(0L,cursor.optLong("backfillDeferred",0L)),true)
            :backfill(db,mac,scope,project,conversation,budget,indexDeadline,cancelled,indexOpener,resumeIndex?cursor.optString("backfillAfter"):"",resumeIndex?Math.max(0L,cursor.optLong("backfillDeferred",0L)):0L);
        boolean indexed=indexPage.complete();long generation=generation(db);if(queryTerms.isEmpty())return new JSONObject().put("records",out).put("complete",indexed).put("indexBackfillComplete",indexed);
        long score=Long.MAX_VALUE;String after="";long deferred=0;if(sameCursor&&generation==beforeGeneration&&!(cursor.optLong("deferredOriginalWitnesses",0L)>0&&budget>cursor.optLong("originalWitnessBudget",budget))){score=cursor.optLong("score",Long.MAX_VALUE);after=cursor.optString("id");deferred=Math.max(0L,cursor.optLong("deferredOriginalWitnesses",0L));}
        db.beginTransaction();try{db.execSQL("CREATE TEMP TABLE IF NOT EXISTS continual_experience_query(token TEXT PRIMARY KEY,weight INTEGER NOT NULL)");db.execSQL("DELETE FROM continual_experience_query");
            boolean exactCohort=typedContext!=null&&typedContext.optBoolean("actualExactExperienceCohortOnly");
            if(exactCohort){db.execSQL("CREATE TEMP TABLE IF NOT EXISTS continual_experience_cohort(token TEXT PRIMARY KEY)");db.execSQL("DELETE FROM continual_experience_cohort");for(String token:queryTerms.keySet())if(token.startsWith("artifact:")||token.startsWith("family:")){if(cancelled.getAsBoolean())throw new InterruptedException("experience_cohort_cancelled");ContentValues v=new ContentValues();v.put("token",pin(mac,scope,token));db.insertOrThrow("continual_experience_cohort",null,v);}}
            for(var t:queryTerms.entrySet()){if(cancelled.getAsBoolean())throw new InterruptedException("experience_query_postings_cancelled");ContentValues v=new ContentValues();v.put("token",pin(mac,scope,t.getKey()));v.put("weight",t.getValue());db.insertOrThrow("continual_experience_query",null,v);}
            String ordinaryGate="EXISTS(SELECT 1 FROM continual_experience_posting k WHERE k.id=e.id AND k.token=?)",representationGate="EXISTS(SELECT 1 FROM continual_experience_posting r WHERE r.id=e.id AND r.token=?)";
            String gate=contextOnly?representationGate:ordinaryOnly?ordinaryGate:"NOT "+ordinaryGate+" AND NOT "+representationGate;
            ArrayList<String> parameters=new ArrayList<>(List.of(project,conversation));if(!contextOnly)parameters.add(pin(mac,scope,"ordinary-native-comparison"));if(contextOnly||!ordinaryOnly)parameters.add(pin(mac,scope,"native-context-representation-archive"));parameters.add(Long.toString(score));parameters.add(Long.toString(score));parameters.add(after);
            String sql="SELECT e.id,length(e.payload),m.score FROM (SELECT p.id,SUM(q.weight) score FROM continual_experience_posting p JOIN continual_experience_query q ON q.token=p.token GROUP BY p.id) m JOIN continual_experience e ON e.id=m.id WHERE e.project=? AND e.conversation=? AND "+gate+" AND (m.score<? OR (m.score=? AND e.id>?))"+(exactCohort?" AND EXISTS(SELECT 1 FROM continual_experience_posting p JOIN continual_experience_cohort f ON f.token=p.token WHERE p.id=e.id)":"")+" ORDER BY m.score DESC,e.id";
            long used=0;boolean exhausted=true;try(Cursor c=db.rawQuery(sql,parameters.toArray(new String[0]))){
                while(c.moveToNext()){
                    if(cancelled.getAsBoolean())throw new InterruptedException("experience_retrieval_cancelled");
                    if(android.os.SystemClock.elapsedRealtime()>=deadline){exhausted=false;break;}
                    long bytes=c.getLong(1);long candidateScore=c.getLong(2);String candidateId=c.getString(0);
                    if(bytes>budget){deferred++;score=candidateScore;after=candidateId;continue;}
                    if(bytes>budget-used){exhausted=false;break;}
                    JSONObject v;try{v=openExact(db,candidateId,project,conversation,bytes,cancelled,opener);}catch(java.security.GeneralSecurityException|JSONException|android.database.sqlite.SQLiteBlobTooBigException unavailable){v=null;}
                    if(v==null){deferred++;score=candidateScore;after=candidateId;continue;}
                    long extent=v.toString().getBytes(StandardCharsets.UTF_8).length;
                    if(extent>budget){deferred++;score=candidateScore;after=candidateId;continue;}
                    if(extent>budget-used){exhausted=false;break;}
                    out.put(v);used+=extent;score=candidateScore;after=candidateId;
                }
            }
            db.execSQL("DELETE FROM continual_experience_query");if(exactCohort)db.execSQL("DELETE FROM continual_experience_cohort");db.setTransactionSuccessful();boolean complete=indexed&&exhausted&&deferred==0;JSONObject next=complete?null:new JSONObject().put("queryPin",queryPin).put("generation",generation).put("score",score).put("id",after).put("deferredOriginalWitnesses",deferred).put("originalWitnessBudget",budget).put("backfillAfter",indexPage.after()).put("backfillDeferred",indexPage.deferred()).put("backfillExhausted",indexPage.exhausted());return new JSONObject().put("records",out).put("complete",complete).put("actualCandidateScanExhausted",exhausted).put("actualDeferredOriginalWitnessCount",deferred).put("actualDeferredUnindexedOriginalWitnessCount",indexPage.deferred()).put("indexBackfillComplete",indexed).put("actualIndexBackfillScanExhausted",indexPage.exhausted()).put("indexGeneration",generation).put("transportBytes",used).put("nextCursor",next==null?JSONObject.NULL:next);
        }finally{db.endTransaction();}
    }
}
