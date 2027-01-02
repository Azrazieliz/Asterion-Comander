package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Base64;
import java.util.Comparator;
import java.util.List;
import java.util.Map;

/** Private index of owner-admitted receipts, not an execution journal.
 * Stores only receipt identity, exact original pairing, original direction,
 * kind, time and a leaf display name. No path, token, URI or file content.
 * Entries never establish progress, success, resume authority or a new route. */
final class TransferReceiptHistory {
    static final String PREFIX="transfer_receipt_history_v1:";
    record Entry(String id,String pair,String direction,boolean batch,long created,String label){
        Entry {
            if(id==null||!id.matches("[a-f0-9]{32}")||pair==null||!pair.matches("[a-f0-9]{64}")||
                !("pc_to_phone".equals(direction)||"phone_to_pc".equals(direction))||created<=0||!leaf(label))
                throw new IllegalArgumentException("Invalid original transfer history identity");
        }
        String encoded(){return "1:"+pair+":"+direction+":"+(batch?"batch":"single")+":"+created+":"+
            Base64.getUrlEncoder().withoutPadding().encodeToString(label.getBytes(StandardCharsets.UTF_8));}
        boolean sameScope(String id,String pair,String direction,boolean batch){
            return this.id.equals(id)&&this.pair.equals(pair)&&this.direction.equals(direction)&&this.batch==batch;
        }
    }
    static String key(String id){return PREFIX+id;}
    private static String hash(String value)throws Exception{
        byte[] raw=java.security.MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
        StringBuilder text=new StringBuilder(64);
        for(byte b:raw)text.append(Character.forDigit((b>>>4)&15,16)).append(Character.forDigit(b&15,16));
        return text.toString();
    }
    static String forwardScopePin(String id,String phone,String windows)throws Exception{
        if(id==null||!id.matches("[a-f0-9]{32}")||phone==null||phone.length()<32||windows==null||windows.length()<32)
            throw new SecurityException("Original reviewed forward pairing unavailable");
        return hash("phone-transfer-forward-scope/1\0"+id+"\0"+hash(phone)+"\0"+hash(windows));
    }
    static String fileLabel(String path){
        if(path==null)return "File";
        int slash=Math.max(path.lastIndexOf('/'),path.lastIndexOf('\\'));
        String name=path.substring(slash+1);
        return leaf(name)?name:"File";
    }
    private static boolean leaf(String value){
        return value!=null&&!value.isBlank()&&value.length()<=255&&!value.equals(".")&&!value.equals("..")&&
            !value.contains("/")&&!value.contains("\\")&&!value.contains(":")&&value.codePoints().noneMatch(c->Character.isISOControl(c)||(c>=0xd800&&c<=0xdfff)||(c>=0x202a&&c<=0x202e)||(c>=0x2066&&c<=0x2069));
    }
    static Entry decode(String id,String encoded){
        if(encoded==null)return null;
        try{
            String[] parts=encoded.split(":",6);
            if(parts.length!=6||!"1".equals(parts[0])||!("batch".equals(parts[3])||"single".equals(parts[3])))return null;
            byte[] raw=Base64.getUrlDecoder().decode(parts[5]);
            String label=StandardCharsets.UTF_8.newDecoder()
                .onMalformedInput(java.nio.charset.CodingErrorAction.REPORT)
                .onUnmappableCharacter(java.nio.charset.CodingErrorAction.REPORT)
                .decode(java.nio.ByteBuffer.wrap(raw)).toString();
            Entry entry=new Entry(id,parts[1],parts[2],"batch".equals(parts[3]),Long.parseLong(parts[4]),label);
            return entry.encoded().equals(encoded)?entry:null;
        }catch(Exception invalid){return null;}
    }
    /** An existing receipt cannot acquire a successor pairing, direction, or
     * type because a later UI action attempts to reopen its identifier. */
    static Entry admit(String id,String original,String pair,String direction,boolean batch,long now,String label){
        if(original!=null){
            Entry saved=decode(id,original);
            if(saved==null||!saved.sameScope(id,pair,direction,batch))throw new SecurityException("Original transfer history scope changed");
            return saved;
        }
        return new Entry(id,pair,direction,batch,now,label);
    }
    static List<Entry> forPair(Map<String,?> settings,String exactPair){
        if(exactPair==null||!exactPair.matches("[a-f0-9]{64}"))return List.of();
        ArrayList<Entry> entries=new ArrayList<>();
        for(var item:settings.entrySet()){
            if(!item.getKey().startsWith(PREFIX)||!(item.getValue() instanceof String encoded))continue;
            String id=item.getKey().substring(PREFIX.length());
            Entry entry=decode(id,encoded);
            if(entry!=null&&entry.pair.equals(exactPair)&&entry.pair.equals(settings.get("phone_receive_pair_v1:"+entry.id)))
                entries.add(entry);
        }
        entries.sort(Comparator.comparingLong(Entry::created).reversed().thenComparing(Entry::id));
        return List.copyOf(entries);
    }
    private TransferReceiptHistory(){}
}
