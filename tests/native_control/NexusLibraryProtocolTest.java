package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Map;

/** Development contract tests. These do not connect to Nexus or grant access. */
public final class NexusLibraryProtocolTest {
    private static int assertions;
    interface Checked { void run()throws Exception; }
    static void check(boolean value){assertions++;if(!value)throw new AssertionError();}
    static void denied(Checked operation)throws Exception{
        assertions++;try{operation.run();throw new AssertionError("Unexpected authorization");}
        catch(SecurityException expected){}
    }
    static final String A="a".repeat(64),B="b".repeat(64),C="c".repeat(64),D="d".repeat(64);
    static JSONObject character()throws Exception{return new JSONObject().put("itemId",A).put("revision",B).put("type","K01")
        .put("bytes",200).put("sha256",C).put("mime","application/x-asterion");}
    static JSONObject original()throws Exception{return new JSONObject().put("itemId",D).put("revision",C).put("type","original")
        .put("bytes",10).put("sha256",A).put("mime","text/plain").put("parentItemId",A).put("parentRevision",B);}
    static JSONObject inventory(JSONObject...items)throws Exception{
        JSONArray rows=new JSONArray();for(JSONObject item:items)rows.put(item);
        return new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT).put("items",rows);
    }
    static JSONObject grant()throws Exception{return new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT)
        .put("authority",NexusLibraryProtocol.AUTHORITY).put("scope",D).put("expires_at_ms",1000+NexusLibraryProtocol.TTL);}
    static JSONObject request()throws Exception{return new JSONObject().put("operationId","01234567-89ab-cdef-0123-456789abcdef")
        .put("profile","K07").put("namespace","11111111-2222-3333-4444-555555555555")
        .put("revision",A).put("bytes",250).put("sha256",C);}
    static JSONObject receipt()throws Exception{return new JSONObject().put("contract",NexusLibraryProtocol.CONTRACT)
        .put("state","committed").put("operationId",request().getString("operationId")).put("profile","K07")
        .put("namespace",request().getString("namespace")).put("revision",A).put("sha256",C).put("bytes",250)
        .put("projectId","Research").put("collectionId","nexus-control-v1-"+D).put("itemId",B);}
    public static void main(String[] args)throws Exception{
        Map<String,NexusLibraryProtocol.Item> items=NexusLibraryProtocol.inventory(inventory(character(),original()));
        check(items.size()==2);check(items.get(D).parentId.equals(A));
        check(items.get(A).same(new NexusLibraryProtocol.Item(character())));
        denied(()->NexusLibraryProtocol.inventory(inventory(character(),character())));
        denied(()->NexusLibraryProtocol.inventory(inventory(original())));
        denied(()->NexusLibraryProtocol.inventory(inventory(character(),original().put("parentRevision",A))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("locator","private"))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("bytes",200.0))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("type","E09"))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("mime","application/vnd.asterion"))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("itemId","../"+A))));
        denied(()->NexusLibraryProtocol.inventory(inventory(character().put("bytes",NexusLibraryProtocol.MAX_READ+1))));
        JSONObject mutable=items.get(A).json();mutable.put("revision",D);check(items.get(A).revision.equals(B));
        NexusLibraryProtocol.Grant read=NexusLibraryProtocol.Grant.accept(grant(),NexusLibraryProtocol.READ,1000,10);
        check(read.active(1001,11));check(!read.active(999,11));check(!read.active(1001,9));
        check(!read.active(1000+NexusLibraryProtocol.TTL,10));
        check(!read.active(1001,10+NexusLibraryProtocol.TTL));
        check(read.readAddress(items.get(A)).equals("content://com.asterion.nexus.control-library/v1/read/"+D+"/"+A+"/"+B));
        denied(()->NexusLibraryProtocol.Grant.accept(grant().put("expires_at_ms",1001+NexusLibraryProtocol.TTL),NexusLibraryProtocol.READ,1000,10));
        denied(()->NexusLibraryProtocol.Grant.accept(grant().put("authority","com.fake.control-library"),NexusLibraryProtocol.READ,1000,10));
        denied(()->NexusLibraryProtocol.Grant.accept(grant().put("scope","secret/other"),NexusLibraryProtocol.READ,1000,10));
        NexusLibraryProtocol.Grant write=NexusLibraryProtocol.Grant.accept(grant(),NexusLibraryProtocol.WRITE,1000,10);
        denied(()->write.readAddress(items.get(A)));
        check(NexusLibraryProtocol.sameRequest(request(),new JSONObject(request().toString())));
        denied(()->NexusLibraryProtocol.writeRequest(request().put("profile","E01")));
        denied(()->NexusLibraryProtocol.writeRequest(request().put("uri","content://unapproved")));
        denied(()->NexusLibraryProtocol.writeRequest(request().put("bytes",251.0)));
        denied(()->NexusLibraryProtocol.receipt(receipt().put("sha256",B),request()));
        denied(()->NexusLibraryProtocol.receipt(receipt().put("bytes",251),request()));
        denied(()->NexusLibraryProtocol.receipt(receipt().put("state","accepted"),request()));
        NexusLibraryProtocol.WriteState state=new NexusLibraryProtocol.WriteState(request());
        check(state.state().equals("prepared"));denied(()->state.accept(receipt()));
        state.begin();check(state.state().equals("outcome-unknown"));
        state.notCommitted();denied(state::begin); // NOT_COMMITTED is not replay permission.
        check(state.accept(receipt()).getString("itemId").equals(B));
        check(state.state().equals("committed"));denied(state::begin);
        check(!state.status().getBoolean("dispatchRetrySafe"));
        check(!state.status().toString().contains(D)); // No bearer capability in public state.
        System.out.println("Nexus scoped Library protocol assertions passed: "+assertions);
    }
}
