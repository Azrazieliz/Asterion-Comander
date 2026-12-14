package com.asterion.control;

import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.Signature;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Host-only test authority. No production trust or independent qualification. */
public final class ControlAcceptedMechanismsTest {
    private static final long NOW=1000;
    private static final Map<String,Object> GRANT=Map.of("memoryBytes",1_000_000,"steps",30,"primitiveWork",1000);
    private static final String RUNTIME="1".repeat(64),SOURCE="2".repeat(64),EVALUATOR="3".repeat(64);
    private static KeyPair evaluator,owner,untrusted;
    private static ControlAcceptedMechanisms.Authority authority;
    private static final Map<String,String> sources=new LinkedHashMap<>();
    private static final ControlAcceptedMechanisms.Sources LIVE=(project,id,pin,now)->project.equals("Project")&&pin.equals(sources.get(id));
    private static int checks;
    private static Map<String,Object> map(Object... args){Map<String,Object> out=new LinkedHashMap<>();for(int i=0;i<args.length;i+=2)out.put((String)args[i],args[i+1]);return out;}
    private static byte[] sign(KeyPair key,String domain,Map<String,Object> value)throws Exception{
        Signature signer=Signature.getInstance("SHA256withECDSA");signer.initSign(key.getPrivate());signer.update(ControlAcceptedMechanisms.signedBytes(domain,value));return signer.sign();
    }
    private static Map<String,Object> mechanism(String id,String revision,List<Object> deps,List<String> roots){
        return map("schema","asterion.control.computational-mechanism/1","id",id,"revision",revision,"programDigest",revision,
            "program",map("body",map("op","const","value",1)),"contract",map("inputTypes",map("/x","integer"),"outputType","integer"),
            "sourceRoots",roots,"dependencies",deps,"predecessor",null);
    }
    private static Map<String,Object> qual(String cap,String revision,String predecessor,Map<String,Object> dependencies,List<Object> mechanismDeps,List<String> roots)throws Exception{
        Map<String,Object> pins=map();for(String root:roots)pins.put(root,SOURCE);
        return map("schema",ControlAcceptedMechanisms.QUALIFICATION,"authority",authority.id,"runtime",RUNTIME,
            "project","Project","capability",cap,"consumer","consumer","mechanism",mechanism(cap,revision,mechanismDeps,roots),
            "expectedPredecessor",predecessor,"sourcePins",pins,"acceptedDependencies",dependencies,
            "inputDomain",map("kind","object","properties",map("x",map("kind","integer","minimum",0,"maximum",9))),
            "resourcePolicy",GRANT,"evaluatorRevision",EVALUATOR,"evidenceDigest","4".repeat(64),"criteriaDigest","5".repeat(64),
            "evaluationPassed",true,"retentionPassed",true,"issuedAtMs",900,"expiresAtMs",2000);
    }
    private static String slot(String cap)throws Exception{return ControlAcceptedMechanisms.pin(List.of("Project",cap,"consumer"));}
    private static Map<String,Object> decision(String action,String cap,String prior,String target,String nonce)throws Exception{
        return map("schema",ControlAcceptedMechanisms.DECISION,"authority",authority.id,"runtime",RUNTIME,"action",action,
            "slot",slot(cap),"expectedPredecessor",prior,"qualification",target,"target",target,"nonce",nonce,"issuedAtMs",900,"expiresAtMs",1500);
    }
    private static String activate(Map<String,Object> registry,Map<String,Object> q,String cap,String prior,String nonce)throws Exception{
        Map<String,Object> d=decision("activate",cap,prior,ControlAcceptedMechanisms.pin(q),nonce);
        return ControlAcceptedMechanisms.activate(registry,authority,q,sign(evaluator,ControlAcceptedMechanisms.QUALIFICATION,q),d,sign(owner,ControlAcceptedMechanisms.DECISION,d),LIVE,m->{if(!m.containsKey("program"))throw new SecurityException();},NOW);
    }
    private static Map<String,Object> resolve(Map<String,Object> registry,String cap,String pin,Object input,Map<String,Object> grant,long now)throws Exception{
        return ControlAcceptedMechanisms.resolve(registry,"Project",cap,"consumer",RUNTIME,pin,input,grant,LIVE,now);
    }
    private interface Checked{void run()throws Exception;}
    private static void reject(Checked work)throws Exception{try{work.run();throw new AssertionError("expected rejection");}catch(SecurityException expected){checks++;}}
    private static void check(boolean yes){if(!yes)throw new AssertionError("check failed");checks++;}
    public static void main(String[] args)throws Exception{
        KeyPairGenerator generator=KeyPairGenerator.getInstance("EC");generator.initialize(256);evaluator=generator.generateKeyPair();owner=generator.generateKeyPair();untrusted=generator.generateKeyPair();
        authority=new ControlAcceptedMechanisms.Authority(evaluator.getPublic(),owner.getPublic(),RUNTIME);sources.put("source-a",SOURCE);sources.put("source-b",SOURCE);
        reject(()->new ControlAcceptedMechanisms.Authority(owner.getPublic(),owner.getPublic(),RUNTIME));
        Map<String,Object> registry=ControlAcceptedMechanisms.empty();
        Map<String,Object> q=qual("base","a".repeat(64),"",map(),List.of(),List.of("source-a"));
        Map<String,Object> d=decision("activate","base","",ControlAcceptedMechanisms.pin(q),"bad");
        reject(()->ControlAcceptedMechanisms.activate(registry,authority,q,sign(untrusted,ControlAcceptedMechanisms.QUALIFICATION,q),d,sign(owner,ControlAcceptedMechanisms.DECISION,d),LIVE,m->{},NOW));
        reject(()->ControlAcceptedMechanisms.activate(registry,authority,q,sign(evaluator,ControlAcceptedMechanisms.QUALIFICATION,q),d,sign(untrusted,ControlAcceptedMechanisms.DECISION,d),LIVE,m->{},NOW));
        reject(()->ControlAcceptedMechanisms.activate(registry,authority,q,sign(evaluator,ControlAcceptedMechanisms.QUALIFICATION,q),d,sign(owner,ControlAcceptedMechanisms.DECISION,d),LIVE,m->{throw new SecurityException("native rejection");},NOW));
        check(ControlAcceptedMechanisms.object(registry.get("entries")).isEmpty());
        String first=activate(registry,q,"base","","first");
        check(first.equals(resolve(registry,"base",null,map("x",3),GRANT,NOW).get("id")));
        reject(()->resolve(registry,"base",null,map("x",12),GRANT,NOW));
        reject(()->resolve(registry,"base",null,map("x",2,"extra",0),GRANT,NOW));
        reject(()->resolve(registry,"base",null,map("x",3),map("memoryBytes",2_000_000,"steps",30,"primitiveWork",1000),NOW));
        reject(()->resolve(registry,"base",null,map("x",3),GRANT,2000));
        reject(()->ControlAcceptedMechanisms.resolve(registry,"Other","base","consumer",RUNTIME,first,map("x",3),GRANT,LIVE,NOW));
        reject(()->ControlAcceptedMechanisms.resolve(registry,"Project","base","consumer","9".repeat(64),first,map("x",3),GRANT,LIVE,NOW));
        Map<String,Object> dep=map("id","base","revision","a".repeat(64),"programDigest","a".repeat(64));
        String downstream=activate(registry,qual("downstream","b".repeat(64),"",map(slot("base"),first),List.of(dep),List.of("source-a","source-b")),"downstream","","downstream");
        check(downstream.equals(resolve(registry,"downstream",null,map("x",2),GRANT,NOW).get("id")));
        reject(()->activate(registry,qual("base","c".repeat(64),"",map(),List.of(),List.of("source-a")),"base","","stale"));
        Map<String,Object> next=qual("base","c".repeat(64),first,map(),List.of(),List.of("source-a"));
        String second=activate(registry,next,"base",first,"second");
        check(second.equals(resolve(registry,"base",null,map("x",2),GRANT,NOW).get("id")));
        check(first.equals(resolve(registry,"base",first,map("x",2),GRANT,NOW).get("id")));
        reject(()->resolve(registry,"downstream",null,map("x",2),GRANT,NOW));
        Map<String,Object> rollback=decision("rollback","base",second,first,"rollback");
        check(first.equals(ControlAcceptedMechanisms.rollback(registry,authority,rollback,sign(owner,ControlAcceptedMechanisms.DECISION,rollback),LIVE,NOW)));
        check(downstream.equals(resolve(registry,"downstream",null,map("x",2),GRANT,NOW).get("id")));
        reject(()->ControlAcceptedMechanisms.rollback(registry,authority,rollback,sign(owner,ControlAcceptedMechanisms.DECISION,rollback),LIVE,NOW));
        Map<String,Object> revoke=decision("revoke","base",first,first,"revoke");
        ControlAcceptedMechanisms.revoke(registry,authority,revoke,sign(owner,ControlAcceptedMechanisms.DECISION,revoke),NOW);
        reject(()->resolve(registry,"base",first,map("x",2),GRANT,NOW));
        reject(()->resolve(registry,"downstream",downstream,map("x",2),GRANT,NOW));
        Map<String,Object> withdraw=decision("withdraw-authority","downstream",downstream,downstream,"withdraw");
        withdraw.put("expectedEpoch",registry.get("epoch"));
        ControlAcceptedMechanisms.withdraw(registry,authority,withdraw,sign(owner,ControlAcceptedMechanisms.DECISION,withdraw),NOW);
        reject(()->resolve(registry,"base",second,map("x",2),GRANT,NOW));
        reject(()->activate(registry,q,"base","","after-withdrawal"));
        sources.remove("source-a");check(ControlAcceptedMechanisms.pruneSources(registry,LIVE,NOW)==3);
        check(ControlAcceptedMechanisms.object(registry.get("entries")).isEmpty());
        check(ControlAcceptedMechanisms.object(registry.get("active")).isEmpty());
        System.out.println("ControlAcceptedMechanisms: "+checks+" isolated authority/lifecycle checks passed");
    }
}
