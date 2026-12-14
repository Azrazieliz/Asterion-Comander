package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.io.DataOutputStream;
import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.PublicKey;
import java.security.Signature;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Base64;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

/** Host-only acceptance logic for pure WP09 and native numerical mechanisms.
 * The owning encrypted cognition transaction persists the returned registry.
 * No caller-supplied key, result, score, or candidate digest can create trust.
 * This class has no OS/effect authority and does not provide production keys. */
final class ControlAcceptedMechanisms {
    static final String SCHEMA="asterion.control.accepted-mechanisms/1";
    static final String QUALIFICATION="asterion.control.independent-mechanism-qualification/1";
    static final String DECISION="asterion.control.mechanism-activation-decision/1";
    private static final Set<String> GRANTS=Set.of("memoryBytes","steps","primitiveWork");
    private static final int MAX_SIGNED_BYTES=16<<20;
    interface Sources { boolean live(String project,String id,String identity,long now)throws Exception; }
    interface NativeValidation { void validate(Map<String,Object> mechanism)throws Exception; }

    /** Constructed only by the separately trusted host/provisioning path. The
     * evaluator and owner decision keys cannot be the same key. No such keys
     * are installed by this implementation. */
    static final class Authority {
        final PublicKey evaluator,owner;
        final String runtime,id;
        Authority(PublicKey evaluator,PublicKey owner,String runtime)throws Exception{
            if(evaluator==null||owner==null||!"EC".equals(evaluator.getAlgorithm())||!"EC".equals(owner.getAlgorithm())||
                Arrays.equals(evaluator.getEncoded(),owner.getEncoded())||!isPin(runtime))throw denied("independent_authorities_required");
            this.evaluator=evaluator;this.owner=owner;this.runtime=runtime;
            this.id=pin(Map.of("evaluator",hash(evaluator.getEncoded()),"owner",hash(owner.getEncoded()),"runtime",runtime));
        }
    }
    private ControlAcceptedMechanisms(){}
    private static SecurityException denied(String why){return new SecurityException(why);}
    private static boolean isPin(Object s){return s instanceof String&&((String)s).matches("[0-9a-f]{64}");}
    private static String identity(Object s){if(!isPin(s))throw denied("exact_identity_required");return (String)s;}
    private static String text(Object s){if(!(s instanceof String)||((String)s).isBlank()||((String)s).length()>4096)throw denied("exact_text_required");return (String)s;}
    @SuppressWarnings("unchecked") static Map<String,Object> object(Object v){
        if(!(v instanceof Map))throw denied("object_required");return (Map<String,Object>)v;
    }
    @SuppressWarnings("unchecked") private static List<Object> array(Object v){if(!(v instanceof List))throw denied("array_required");return (List<Object>)v;}
    private static BigDecimal number(Object v){
        if(!(v instanceof Number))throw denied("finite_number_required");
        try{return new BigDecimal(v.toString());}catch(NumberFormatException e){throw denied("finite_number_required");}
    }
    private static long integer(Object v){try{return number(v).longValueExact();}catch(ArithmeticException e){throw denied("exact_integer_required");}}
    private static long positive(Object v){long n=integer(v);if(n<=0)throw denied("positive_grant_required");return n;}
    private static void equal(Object a,Object b,String reason){if(!java.util.Objects.equals(a,b))throw denied(reason);}
    private static String hash(byte[] bytes)throws Exception{
        StringBuilder out=new StringBuilder();for(byte b:MessageDigest.getInstance("SHA-256").digest(bytes))out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    /** Versioned, language-neutral signed framing: one byte tag, big-endian
     * length/count, sorted object keys, exact UTF-8 strings, normalized decimal
     * numbers. It signs the complete candidate body and not just a claimed pin. */
    static byte[] signedBytes(String domain,Object value)throws Exception{
        ByteArrayOutputStream bytes=new ByteArrayOutputStream();
        try(DataOutputStream out=new DataOutputStream(bytes)){write(out,domain,0);write(out,value,0);}
        if(bytes.size()>MAX_SIGNED_BYTES)throw denied("signed_statement_extent");return bytes.toByteArray();
    }
    private static void write(DataOutputStream out,Object v,int depth)throws Exception{
        if(depth>64||out.size()>MAX_SIGNED_BYTES)throw denied("signed_statement_extent");
        if(v==null){out.writeByte(0);return;}
        if(v instanceof Boolean){out.writeByte(Boolean.TRUE.equals(v)?2:1);return;}
        if(v instanceof String||v instanceof Number){
            out.writeByte(v instanceof String?3:4);String s=v instanceof String?(String)v:number(v).stripTrailingZeros().toString();
            byte[] data=s.getBytes(StandardCharsets.UTF_8);if(data.length>MAX_SIGNED_BYTES-out.size()-5)throw denied("signed_statement_extent");
            // Disallow malformed surrogate replacement in signed identities.
            if(!new String(data,StandardCharsets.UTF_8).equals(s))throw denied("invalid_unicode_in_statement");
            out.writeInt(data.length);out.write(data);return;
        }
        if(v instanceof List){List<Object> list=array(v);out.writeByte(5);out.writeInt(list.size());for(Object item:list)write(out,item,depth+1);return;}
        Map<String,Object> map=new TreeMap<>(object(v));out.writeByte(6);out.writeInt(map.size());
        for(Map.Entry<String,Object> e:map.entrySet()){write(out,e.getKey(),depth+1);write(out,e.getValue(),depth+1);}
    }
    static String pin(Object v)throws Exception{return hash(signedBytes("asterion.control.accepted.identity/1",v));}
    private static void signature(PublicKey key,String domain,Map<String,Object> body,byte[] sig)throws Exception{
        if(sig==null||sig.length==0||sig.length>512)throw denied("signed_authority_required");
        Signature verifier=Signature.getInstance("SHA256withECDSA");verifier.initVerify(key);verifier.update(signedBytes(domain,body));
        if(!verifier.verify(sig))throw denied("independent_signature_invalid");
    }
    private static String slot(String project,String capability,String consumer)throws Exception{return pin(List.of(project,capability,consumer));}
    static Map<String,Object> empty(){Map<String,Object> r=new LinkedHashMap<>();r.put("schema",SCHEMA);r.put("epoch",0L);r.put("entries",new LinkedHashMap<>());r.put("active",new LinkedHashMap<>());r.put("revoked",new LinkedHashMap<>());r.put("usedDecisions",new LinkedHashMap<>());r.put("history",new ArrayList<>());return r;}
    private static Map<String,Object> collection(Map<String,Object> r,String name){equal(r.get("schema"),SCHEMA,"registry_schema_changed");return object(r.get(name));}
    private static Map<String,Object> entry(Map<String,Object> r,String id){return object(collection(r,"entries").get(identity(id)));}
    private static Map<String,Object> qual(Map<String,Object> entry){return object(entry.get("qualification"));}
    private static Map<String,Object> mechanism(Map<String,Object> q){return object(q.get("mechanism"));}
    private static String slot(Map<String,Object> q)throws Exception{return slot(text(q.get("project")),text(q.get("capability")),text(q.get("consumer")));}
    private static String current(Map<String,Object> r,String slot){Object current=collection(r,"active").get(slot);return current==null?"":identity(current);}
    private static void decision(Authority a,Map<String,Object> d,byte[] sig,String action,long now)throws Exception{
        signature(a.owner,DECISION,d,sig);equal(d.get("schema"),DECISION,"decision_schema_changed");
        equal(d.get("authority"),a.id,"decision_authority_changed");equal(d.get("runtime"),a.runtime,"decision_runtime_changed");
        equal(d.get("action"),action,"decision_action_changed");
        if(integer(d.get("issuedAtMs"))>now||integer(d.get("expiresAtMs"))<=now)throw denied("decision_expired_or_not_yet_valid");
        text(d.get("nonce"));
    }
    private static String unusedDecision(Map<String,Object> r,Map<String,Object> d)throws Exception{
        String id=pin(List.of(d.get("authority"),d.get("nonce")));
        if(collection(r,"usedDecisions").containsKey(id))throw denied("decision_nonce_already_consumed");return id;
    }
    private static void consumeDecision(Map<String,Object> r,String nonce,Map<String,Object> d){collection(r,"usedDecisions").put(nonce,d.get("expiresAtMs"));}
    private static void validateDomain(Map<String,Object> d,int depth)throws Exception{
        if(depth>48)throw denied("domain_extent");
        switch(text(d.get("kind"))){
            case "exact": if(!d.containsKey("value"))throw denied("exact_domain_value_required");pin(d.get("value"));break;
            case "number":case "integer":if(number(d.get("minimum")).compareTo(number(d.get("maximum")))>0)throw denied("invalid_domain_range");break;
            case "boolean":break;
            case "object":for(Object child:object(d.get("properties")).values())validateDomain(object(child),depth+1);break;
            case "array":long min=integer(d.get("minItems")),max=integer(d.get("maxItems"));if(min<0||max<min)throw denied("invalid_domain_extent");validateDomain(object(d.get("items")),depth+1);break;
            default:throw denied("unsupported_qualified_domain");
        }
    }
    private static void within(Map<String,Object> d,Object value,int depth)throws Exception{
        if(depth>48)throw denied("domain_extent");
        switch(text(d.get("kind"))){
            case "exact":equal(pin(value),pin(d.get("value")),"outside_qualified_domain");break;
            case "number":case "integer":BigDecimal n=number(value);
                if("integer".equals(d.get("kind"))&&n.stripTrailingZeros().scale()>0||n.compareTo(number(d.get("minimum")))<0||n.compareTo(number(d.get("maximum")))>0)throw denied("outside_qualified_domain");break;
            case "boolean":if(!(value instanceof Boolean))throw denied("outside_qualified_domain");break;
            case "object":Map<String,Object> actual=object(value),props=object(d.get("properties"));equal(actual.keySet(),props.keySet(),"outside_qualified_domain");
                for(String key:props.keySet())within(object(props.get(key)),actual.get(key),depth+1);break;
            case "array":List<Object> items=array(value);if(items.size()<integer(d.get("minItems"))||items.size()>integer(d.get("maxItems")))throw denied("outside_qualified_domain");
                for(Object item:items)within(object(d.get("items")),item,depth+1);break;
            default:throw denied("unsupported_qualified_domain");
        }
    }
    // The proof consumer is explicitly scoped; input evidence must be fixed
    // by the independent signed domain, not invented by a public caller.
    // The native consumer replays the candidate certificate against these
    // exact inputs. This is structural proof, not a source-truth declaration.
    private static void semanticProfileScope(Map<String,Object> qualification)throws Exception{
        Map<String,Object> m=mechanism(qualification),contract=object(m.get("contract"));
        boolean profile="semantic.proof/1".equals(contract.get("consumerProfile"));
        boolean consumer="semantic.proof/1".equals(qualification.get("consumer"));
        if(!profile&&!consumer)return;
        if(!profile||!consumer||!"semantic.operator".equals(qualification.get("capability"))||
            !"asterion.control.computational-mechanism/1".equals(m.get("schema")))
            throw denied("semantic_proof_consumer_scope_changed");
        Map<String,Object> domain=object(qualification.get("inputDomain"));
        Map<String,Object> evidence;
        if("exact".equals(domain.get("kind")))evidence=object(domain.get("value"));
        else if("object".equals(domain.get("kind"))){
            Map<String,Object> properties=object(domain.get("properties"));
            equal(properties.keySet(),Set.of("facts","rules","goal","time"),"semantic_proof_input_scope_changed");
            evidence=new LinkedHashMap<>();
            for(String field:List.of("facts","rules")){
                Map<String,Object> exact=object(properties.get(field));
                equal(exact.get("kind"),"exact","semantic_proof_input_evidence_not_pinned");
                evidence.put(field,exact.get("value"));
            }
        }else throw denied("semantic_proof_input_evidence_not_pinned");
        Set<String> sourcePins=object(qualification.get("sourcePins")).keySet();
        for(String field:List.of("facts","rules"))for(Object value:array(evidence.get(field))){
            List<Object> roots=array(object(value).get("sources"));
            if(roots.isEmpty())throw denied("semantic_proof_input_source_missing");
            for(Object root:roots)if(!sourcePins.contains(text(root)))throw denied("semantic_proof_input_source_unpinned");
        }
    }
    private static void resourcePolicy(Map<String,Object> policy){equal(policy.keySet(),GRANTS,"exact_resource_policy_required");for(String key:GRANTS)positive(policy.get(key));}
    private static void resources(Map<String,Object> policy,Map<String,Object> grant){resourcePolicy(grant);for(String key:GRANTS)if(positive(grant.get(key))>positive(policy.get(key)))throw denied("outside_qualified_resource_policy");}
    private static boolean sourceLive(Map<String,Object> q,Sources sources,long now)throws Exception{
        String project=text(q.get("project"));Map<String,Object> pins=object(q.get("sourcePins"));
        for(Map.Entry<String,Object> s:pins.entrySet())if(!sources.live(project,s.getKey(),identity(s.getValue()),now))return false;
        return true;
    }
    private static void requireAuthority(Map<String,Object> registry,String authority){
        if(registry.containsKey("withdrawnAuthorities")&&collection(registry,"withdrawnAuthorities").containsKey(authority))
            throw denied("mechanism_authority_withdrawn");
    }
    private static void auditDecision(Map<String,Object> r,Map<String,Object> decision,byte[] signature){
        List<Object> ledger=array(r.get("history"));
        Map<String,Object> row=object(ledger.get(ledger.size()-1));
        row.put("decision",decision);row.put("signature",Base64.getEncoder().encodeToString(signature));
    }
    static void withdraw(Map<String,Object> r,Authority a,Map<String,Object> d,byte[] sig,long now)throws Exception{
        decision(a,d,sig,"withdraw-authority",now);
        String nonce=unusedDecision(r,d);requireAuthority(r,a.id);
        if(integer(d.get("expectedEpoch"))!=integer(r.get("epoch")))throw denied("authority_epoch_changed");
        r.putIfAbsent("withdrawnAuthorities",new LinkedHashMap<String,Object>());
        collection(r,"withdrawnAuthorities").put(a.id,now);
        Map<String,Object> active=collection(r,"active");
        for(String key:new ArrayList<>(active.keySet()))
            if(a.id.equals(qual(entry(r,identity(active.get(key)))).get("authority")))active.remove(key);
        consumeDecision(r,nonce,d);history(r,"withdraw-authority","",a.id,"",now);auditDecision(r,d,sig);
    }
    // Explicit postorder traversal. Check every incoming slot, even when
    // the revision was already verified for a different parent in this call.
    private static void eligible(Map<String,Object> r,String id,String runtime,Sources sources,long now)throws Exception{
        Set<String> visiting=new HashSet<>(),checked=new HashSet<>();
        java.util.ArrayDeque<String> stack=new java.util.ArrayDeque<>();stack.push(id);
        while(!stack.isEmpty()){
            String node=stack.pop();
            if(node.startsWith("/")){node=node.substring(1);visiting.remove(node);checked.add(node);continue;}
            if(checked.contains(node))continue;
            if(!visiting.add(node))throw denied("dependency_cycle");
            Map<String,Object> q=qual(entry(r,node));
            equal(pin(q),node,"accepted_body_changed");requireAuthority(r,identity(q.get("authority")));
            if(collection(r,"revoked").containsKey(node)||!runtime.equals(q.get("runtime"))||
                integer(q.get("expiresAtMs"))<=now||integer(q.get("issuedAtMs"))>now||!sourceLive(q,sources,now))
                throw denied("accepted_revision_unavailable");
            stack.push("/"+node);
            for(Map.Entry<String,Object> dep:object(q.get("acceptedDependencies")).entrySet()){
                String target=identity(dep.getValue()),key=identity(dep.getKey());
                equal(current(r,key),target,"accepted_dependency_changed");
                equal(slot(qual(entry(r,target))),key,"accepted_dependency_slot_changed");
                stack.push(target);
            }
        }
    }
    private static void history(Map<String,Object> r,String action,String slot,String before,String after,long now)throws Exception{
        long epoch=Math.addExact(integer(r.get("epoch")),1);r.put("epoch",epoch);
        array(r.get("history")).add(new LinkedHashMap<>(Map.of("epoch",epoch,"action",action,"slot",slot,"before",before,"after",after,"atMs",now)));
    }
    static String activate(Map<String,Object> r,Authority a,Map<String,Object> q,byte[] qs,Map<String,Object> d,byte[] ds,Sources sources,NativeValidation nativeValidation,long now)throws Exception{
        requireAuthority(r,a.id);signature(a.evaluator,QUALIFICATION,q,qs);decision(a,d,ds,"activate",now);String nonce=unusedDecision(r,d);
        equal(q.get("schema"),QUALIFICATION,"qualification_schema_changed");equal(q.get("authority"),a.id,"qualification_authority_changed");equal(q.get("runtime"),a.runtime,"qualification_runtime_changed");
        if(integer(q.get("issuedAtMs"))>now||integer(q.get("expiresAtMs"))<=now)throw denied("qualification_expired_or_not_yet_valid");
        identity(q.get("evaluatorRevision"));identity(q.get("evidenceDigest"));identity(q.get("criteriaDigest"));
        if(!Boolean.TRUE.equals(q.get("evaluationPassed"))||!Boolean.TRUE.equals(q.get("retentionPassed")))throw denied("independent_hard_requirements_failed");
        String id=pin(q),slot=slot(q),prior=current(r,slot);
        equal(d.get("qualification"),id,"decision_candidate_changed");equal(d.get("slot"),slot,"decision_scope_changed");
        equal(d.get("expectedPredecessor"),prior,"activation_predecessor_changed");equal(q.get("expectedPredecessor"),prior,"qualification_predecessor_changed");
        if(collection(r,"entries").containsKey(id)||collection(r,"revoked").containsKey(id))throw denied("qualification_already_used");
        Map<String,Object> m=mechanism(q);if(!Set.of("asterion.control.computational-mechanism/1","asterion.control.numerical-mechanism/1").contains(m.get("schema")))
            throw denied("mechanism_schema_changed");
        identity(m.get("revision"));identity(m.get("programDigest"));text(m.get("id"));object(m.get("program"));object(m.get("contract"));
        Set<String> roots=new HashSet<>();for(Object root:array(m.get("sourceRoots")))if(!roots.add(text(root)))throw denied("duplicate_source_root");
        if(roots.isEmpty()||!roots.equals(object(q.get("sourcePins")).keySet())||!sourceLive(q,sources,now))throw denied("source_closure_unavailable");
        validateDomain(object(q.get("inputDomain")),0);resourcePolicy(object(q.get("resourcePolicy")));
        semanticProfileScope(q);
        if(!prior.isEmpty()){
            Map<String,Object> old=qual(entry(r,prior));equal(pin(mechanism(old).get("contract")),pin(m.get("contract")),"accepted_contract_incompatible");
            equal(pin(old.get("inputDomain")),pin(q.get("inputDomain")),"qualified_domain_incompatible");
        }
        Map<String,Object> declared=object(q.get("acceptedDependencies"));Set<String> matched=new HashSet<>();
        for(Map.Entry<String,Object> dep:declared.entrySet()){
            String depSlot=identity(dep.getKey()),target=identity(dep.getValue());
            if(slot.equals(depSlot))throw denied("self_dependency");equal(current(r,depSlot),target,"accepted_dependency_changed");eligible(r,target,a.runtime,sources,now);
            Map<String,Object> dependency=qual(entry(r,target));equal(dependency.get("project"),q.get("project"),"dependency_project_changed");
            Map<String,Object> body=mechanism(dependency);
            if(!roots.containsAll(object(dependency.get("sourcePins")).keySet()))throw denied("transitive_source_closure_missing");
            for(Object value:array(m.get("dependencies"))){Map<String,Object> row=object(value);
                if(java.util.Objects.equals(body.get("id"),row.get("id"))&&java.util.Objects.equals(body.get("revision"),row.get("revision"))&&java.util.Objects.equals(body.get("programDigest"),row.get("programDigest")))matched.add(pin(row));}
        }
        for(Object value:array(m.get("dependencies"))){Map<String,Object> row=object(value);
            // A directly embedded function is already signed with the entire
            // program; native validation checks its exact definition digest.
            if(!matched.contains(pin(row))&&!(row.get("functionName") instanceof String&&isPin(row.get("definitionDigest"))))throw denied("unbound_mechanism_dependency");
        }
        // No persistence or execution precedes actual native source admission.
        // A successor must not invalidate its own active dependency closure
        // merely by replacing the slot on which an ancestor depended.
        for(Object dep:declared.values())if(dependsOnSlot(r,identity(dep),slot,new HashSet<>()))throw denied("prospective_dependency_cycle");
        nativeValidation.validate(m);
        Map<String,Object> record=new LinkedHashMap<>();record.put("qualification",q);record.put("qualificationSignature",Base64.getEncoder().encodeToString(qs));record.put("decision",d);record.put("decisionSignature",Base64.getEncoder().encodeToString(ds));record.put("predecessor",prior);
        collection(r,"entries").put(id,record);collection(r,"active").put(slot,id);consumeDecision(r,nonce,d);history(r,"activate",slot,prior,id,now);return id;
    }
    private static boolean dependsOnSlot(Map<String,Object> r,String id,String slot,Set<String> seen){
        java.util.ArrayDeque<String> queue=new java.util.ArrayDeque<>();queue.add(id);
        while(!queue.isEmpty()){
            String next=queue.remove();
            if(!seen.add(next))continue;
            Map<String,Object> deps=object(qual(entry(r,next)).get("acceptedDependencies"));
            if(deps.containsKey(slot))return true;
            for(Object dep:deps.values())queue.add(identity(dep));
        }
        return false;
    }
    /** A pinned in-flight record may survive succession, not revocation,
     * source withdrawal, changed dependencies or a runtime replacement. Only
     * the authenticated scheduler, never a public invocation, supplies pinId. */
    static Map<String,Object> resolve(Map<String,Object> r,String project,String capability,String consumer,String runtime,String pinId,Object input,Map<String,Object> grant,Sources sources,long now)throws Exception{
        String slot=slot(project,capability,consumer),id=pinId==null?current(r,slot):identity(pinId);
        if(id.isEmpty())throw denied("accepted_capability_unavailable");eligible(r,id,runtime,sources,now);
        Map<String,Object> q=qual(entry(r,id));equal(slot(q),slot,"accepted_scope_changed");semanticProfileScope(q);within(object(q.get("inputDomain")),input,0);resources(object(q.get("resourcePolicy")),grant);
        return Map.of("id",id,"mechanism",mechanism(q),"resourcePolicy",q.get("resourcePolicy"),"sourceRoots",new ArrayList<>(object(q.get("sourcePins")).keySet()),"capability",capability,"consumer",consumer,"authority",q.get("authority"),"evidenceDigest",q.get("evidenceDigest"));
    }
    static String rollback(Map<String,Object> r,Authority a,Map<String,Object> d,byte[] sig,Sources sources,long now)throws Exception{
        requireAuthority(r,a.id);decision(a,d,sig,"rollback",now);String nonce=unusedDecision(r,d);String slot=identity(d.get("slot")),prior=current(r,slot),target=identity(d.get("target"));
        equal(d.get("expectedPredecessor"),prior,"rollback_predecessor_changed");Map<String,Object> e=entry(r,prior);equal(qual(e).get("authority"),a.id,"predecessor_authority_changed");
        equal(e.get("predecessor"),target,"rollback_not_immediate_predecessor");Map<String,Object> q=qual(entry(r,target));
        equal(q.get("authority"),a.id,"rollback_authority_changed");equal(slot(q),slot,"rollback_scope_changed");eligible(r,target,a.runtime,sources,now);
        collection(r,"active").put(slot,target);consumeDecision(r,nonce,d);history(r,"rollback",slot,prior,target,now);auditDecision(r,d,sig);return target;
    }
    static void revoke(Map<String,Object> r,Authority a,Map<String,Object> d,byte[] sig,long now)throws Exception{
        requireAuthority(r,a.id);decision(a,d,sig,"revoke",now);String nonce=unusedDecision(r,d);String id=identity(d.get("target")),slot=identity(d.get("slot"));Map<String,Object> q=qual(entry(r,id));
        equal(q.get("authority"),a.id,"revocation_authority_changed");equal(slot(q),slot,"revocation_scope_changed");equal(d.get("expectedPredecessor"),current(r,slot),"revocation_predecessor_changed");
        if(collection(r,"revoked").containsKey(id))throw denied("already_revoked");collection(r,"revoked").put(id,now);
        if(id.equals(current(r,slot)))collection(r,"active").remove(slot);consumeDecision(r,nonce,d);history(r,"revoke",slot,id,"",now);auditDecision(r,d,sig);
    }
    /** Remove executable/evidence-bearing bodies when source retention is
     * withdrawn, including transitive accepted dependants. Only opaque IDs
     * survive in the succession history. No automatic reactivation. */
    static int pruneSources(Map<String,Object> r,Sources sources,long now)throws Exception{
        Map<String,Object> entries=collection(r,"entries"),active=collection(r,"active");Set<String> removed=new HashSet<>();boolean changed;
        do{changed=false;for(String id:new ArrayList<>(entries.keySet())){
            Map<String,Object> q=qual(entry(r,id));boolean invalid=!sourceLive(q,sources,now);
            for(Object dep:object(q.get("acceptedDependencies")).values())if(!entries.containsKey(identity(dep)))invalid=true;
            if(invalid){entries.remove(id);removed.add(id);String slot=slot(q);if(id.equals(active.get(slot)))active.remove(slot);history(r,"source-withdrawal",slot,id,"",now);changed=true;}
        }}while(changed);
        return removed.size();
    }
}
