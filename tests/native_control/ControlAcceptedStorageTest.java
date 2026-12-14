package com.asterion.control;
import org.json.*;
import java.util.*;
import java.security.*;
import java.nio.file.*;
import javax.crypto.spec.SecretKeySpec;

/** Signed, isolated host store exercise. Does not manufacture production trust.
 * The native validation boundary is doubled in this host-only test. */
public final class ControlAcceptedStorageTest {
    static final String consumer="conversation.measurement/1",cap="latency",project="example",root="sample";
    static final KeyPairGenerator keys;
    static {try{keys=KeyPairGenerator.getInstance("EC");keys.initialize(256);}catch(Exception e){throw new AssertionError(e);}}
    final KeyPair evaluator=keys.generateKeyPair(),owner=keys.generateKeyPair();
    final ControlAcceptedMechanisms.Authority authority;
    final String runtime;
    ControlAcceptedStorageTest(String runtime)throws Exception{
        this.runtime=runtime;authority=new ControlAcceptedMechanisms.Authority(evaluator.getPublic(),owner.getPublic(),runtime);
    }
    static void require(boolean value){if(!value)throw new AssertionError();}
    static String pin(JSONObject o)throws Exception{return ControlAcceptedMechanisms.pin(ControlCognitiveStore.acceptedValue(o));}
    byte[] sign(JSONObject value)throws Exception{
        String domain=value.getString("schema");
        Signature s=Signature.getInstance("SHA256withECDSA");
        s.initSign((ControlAcceptedMechanisms.QUALIFICATION.equals(domain)?evaluator:owner).getPrivate());
        s.update(ControlAcceptedMechanisms.signedBytes(domain,ControlCognitiveStore.acceptedValue(value)));
        return s.sign();
    }
    static JSONObject source()throws Exception{
        return new JSONObject().put("id",root).put("kind","task").put("project",project).put("text","synthetic developmental measurements");
    }
    static JSONObject question(String text)throws Exception{
        return new JSONObject().put("text",text).put("project",project).put("conversation_id","isolated");
    }
    static JSONObject query()throws Exception{return ControlCognitionRuntime.measurement(question("Estimate latency in ms for length of 4 m"));}
    JSONObject common(String schema)throws Exception{
        long now=System.currentTimeMillis();
        return new JSONObject().put("schema",schema).put("runtime",runtime).put("authority",authority.id)
            .put("issuedAtMs",now-1000).put("expiresAtMs",now+600000);
    }
    JSONObject qualify(JSONObject body,String sourcePin,String prior)throws Exception{
        return common(ControlAcceptedMechanisms.QUALIFICATION).put("capability",cap).put("consumer",consumer).put("project",project)
            .put("mechanism",body).put("expectedPredecessor",prior).put("acceptedDependencies",new JSONObject())
            .put("sourcePins",new JSONObject().put(root,sourcePin)).put("resourcePolicy",query().getJSONObject("grant"))
            .put("inputDomain",new JSONObject().put("kind","array").put("minItems",1).put("maxItems",1)
                .put("items",new JSONObject().put("kind","number").put("minimum",0).put("maximum",9)))
            .put("evaluatorRevision","4".repeat(64)).put("criteriaDigest","5".repeat(64)).put("evidenceDigest","6".repeat(64))
            .put("evaluationPassed",true).put("retentionPassed",true);
    }
    JSONObject decision(String action,String prior,String target)throws Exception{
        return common(ControlAcceptedMechanisms.DECISION).put("action",action).put("expectedPredecessor",prior)
            .put("slot",ControlAcceptedMechanisms.pin(List.of(project,cap,consumer))).put("qualification",target)
            .put("target",target).put("nonce",UUID.randomUUID().toString());
    }
    static JSONObject contract()throws Exception{
        return new JSONObject().put("representation","ordered-finite-binary64/1")
            .put("numericInputPorts",new JSONArray().put(new JSONObject().put("meaning","length").put("unit","m").put("id","x")))
            .put("numericOutputPorts",new JSONArray().put(new JSONObject().put("meaning",cap).put("unit","ms").put("id","y")));
    }
    static JSONObject shape(String revision)throws Exception{
        return new JSONObject().put("schema","asterion.control.numerical-mechanism/1").put("id","duration")
            .put("sourceRoots",new JSONArray().put(root)).put("dependencies",new JSONArray()).put("revision",revision)
            .put("programDigest",revision).put("predecessor",JSONObject.NULL).put("contract",contract())
            .put("program",new JSONObject().put("modelJson","host boundary only").put("consumer",JSONObject.NULL));
    }
    static JSONObject resolve(ControlCognitiveStore store,String id,JSONObject query,String runtime)throws Exception{
        JSONObject record=store.acceptedResolve(project,cap,consumer,runtime,id,query.get("input"),query.getJSONObject("grant"));
        ControlCognitionRuntime.validateMeasurement(query,record.getJSONObject("mechanism"));
        return record;
    }
    static ControlCognitiveStore open(Path dir)throws Exception{
        return new ControlCognitiveStore(dir.resolve("memory").toFile(),new SecretKeySpec(new byte[16],"AES"),true);
    }
    public static void main(String[] args)throws Exception{
        ControlAcceptedStorageTest test=new ControlAcceptedStorageTest("7".repeat(64));test.run(Files.createTempDirectory("signed-host"));
    }
    void run(Path dir)throws Exception{
        ControlCognitiveStore store=open(dir);store.apply("source.put",source(),"task:isolated");
        String sourcePin=store.metadataSnapshot().getJSONObject("sources").getJSONObject(root).getString("content_identity");
        JSONObject a=qualify(shape("a".repeat(64)),sourcePin,""),b=qualify(shape("b".repeat(64)),sourcePin,pin(a));
        JSONObject activate=decision("activate","",pin(a)),replace=decision("activate",pin(a),pin(b));
        store.acceptedActivate(authority,a,sign(a),activate,sign(activate),m->ControlCognitionRuntime.validateMeasurement(query(),ControlCognitiveStore.acceptedObject(m)));
        store=open(dir);
        require(pin(a).equals(resolve(store,null,query(),runtime).get("id")));
        require(resolve(store,null,query(),runtime).getJSONObject("mechanism").getJSONObject("program").has("consumer"));
        try{
            store.acceptedActivate(authority,b,sign(b),replace,sign(replace),m->{throw new InterruptedException();});
            throw new AssertionError("interruption ignored");
        }catch(InterruptedException expected){}
        store=open(dir);require(pin(a).equals(resolve(store,null,query(),runtime).get("id")));
        store.acceptedActivate(authority,b,sign(b),replace,sign(replace),m->ControlCognitionRuntime.validateMeasurement(query(),ControlCognitiveStore.acceptedObject(m)));
        store=open(dir);require(pin(b).equals(resolve(store,null,query(),runtime).get("id")));
        JSONObject french=ControlCognitionRuntime.measurement(question("Estime latency en ms pour length de 2,5 m"));
        require(french.getBoolean("french")&&pin(a).equals(resolve(store,pin(a),french,runtime).get("id")));
        for(String text:List.of("Estimate latency in ms for length of 10 m","Estimate latency in s for length of 4 m",
                               "Estimate latency in ms for length of 4 cm","Estimate latency in ms for height of 4 m")){
            try{resolve(store,null,ControlCognitionRuntime.measurement(question(text)),runtime);throw new AssertionError(text);}
            catch(SecurityException expected){}
        }
        JSONObject roll=decision("rollback",pin(b),pin(a));store.acceptedDecision(authority,roll,sign(roll));
        store=open(dir);require(pin(a).equals(resolve(store,null,query(),runtime).get("id")));
        require(!store.metadataSnapshot().has("acceptedMechanisms"));
        store.apply("source.delete",new JSONObject().put("id",root),"task:isolated");
        store=open(dir);
        for(String id:List.of(pin(a),pin(b))){
            try{resolve(store,id,query(),runtime);throw new AssertionError("withdrawn source");}
            catch(SecurityException expected){}
        }
        System.out.println("Signed encrypted host store passed reopen, precommit interruption, pinned successor, bilingual contract, rollback and withdrawal (native admission doubled)");
    }
}
