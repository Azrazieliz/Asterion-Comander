package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

/** Read-only projection of the existing durable pre-dispatch journal. No
 * request inputs or result values are retained or reconstructed. */
final class PartnerReceiptJournal {
    private static final int PAGE=24;
    record Identity(String pkg,String signer,String epoch,long version,long update){}
    record Entry(String id,String action,String status,String payloadSha,String typedRevision,String typedContract){
        boolean statusQueryable(){return !"not_dispatched".equals(status)&&!"partner_not_dispatched".equals(status);}
        boolean sameRequest(Entry other){return other!=null&&id.equals(other.id)&&action.equals(other.action)&&
            payloadSha.equals(other.payloadSha)&&typedRevision.equals(other.typedRevision)&&typedContract.equals(other.typedContract);}
    }
    record Page(List<Entry> entries,String next){}
    private PartnerReceiptJournal(){}
    private static String text(Map<String,?> p,String key){Object value=p.get(key);return value instanceof String s?s:"";}
    private static long longValue(Map<String,?> p,String key){Object value=p.get(key);return value instanceof Long n?n:-1;}
    static boolean id(String value){return value!=null&&value.matches("[A-Za-z0-9_.:-]{8,100}");}
    static Entry entry(Map<String,?> p,Identity owner,String id){
        if(!id(id)||owner==null||owner.signer.isBlank()||owner.epoch.isBlank())return null;
        String raw=text(p,"request:"+id),prefix=owner.pkg+"/";
        if(!raw.startsWith(prefix)||!owner.signer.equals(text(p,"request_signer:"+id))||
            !PartnerDispatchPolicy.sameOperationAuthority(text(p,"request_epoch:"+id),longValue(p,"request_version:"+id),
                longValue(p,"request_update:"+id),owner.epoch,owner.version,owner.update))return null;
        int split=raw.indexOf('|',prefix.length());
        if(split<0)return null;
        String action=raw.substring(prefix.length(),split),status=raw.substring(split+1),payload=text(p,"request_payload:"+id);
        if(!action.matches("[a-z][a-z0-9_.-]{0,79}")||!status.matches("[a-z_]{1,48}")||!payload.matches("[a-f0-9]{64}"))return null;
        String typed=text(p,"typed_contract:"+id),revision=text(p,"typed_revision:"+id);
        if(typed.isEmpty()||!revision.matches("[a-f0-9]{64}")){typed="";revision="";}
        return new Entry(id,action,status,payload,revision,typed);
    }
    static Page page(Map<String,?> p,Identity owner,String after){
        if(after!=null&&!id(after))throw new IllegalArgumentException("Invalid receipt cursor");
        // Metadata order is stable, no claimed chronological order for old
        // journal entries. Bound the returned working set without hiding later entries.
        TreeMap<String,Entry> selected=new TreeMap<>();
        for(String key:p.keySet()){
            if(!key.startsWith("request:"))continue;
            String id=key.substring("request:".length());
            if(after!=null&&id.compareTo(after)<=0)continue;
            Entry entry=entry(p,owner,id);
            if(entry==null)continue;
            selected.put(id,entry);if(selected.size()>PAGE+1)selected.pollLastEntry();
        }
        boolean more=selected.size()>PAGE;if(more)selected.pollLastEntry();
        return new Page(List.copyOf(selected.values()),more?selected.lastKey():null);
    }
}
