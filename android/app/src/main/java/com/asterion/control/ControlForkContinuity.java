package com.asterion.control;

import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;

/** An explicit edit/regenerate branch owns only its unchanged visible prefix.
 * Preserve identity and cutoff, not a copied native context, side effects,
 * task receipts, or a duplicate source body. */
final class ControlForkContinuity {
    private ControlForkContinuity(){}
    record Row(String id,String role,String text,String state){}
    record Pin(String project,String parent,List<String> ancestors,int prefixCount,String prefixDigest){
        Pin{
            ancestors=List.copyOf(ancestors);
            if(project==null||project.isBlank()||!identity(parent)||prefixCount<0||prefixDigest==null||
                !prefixDigest.matches("[0-9a-f]{64}")||ancestors.isEmpty()||!parent.equals(ancestors.get(ancestors.size()-1))||
                new HashSet<>(ancestors).size()!=ancestors.size()||ancestors.stream().anyMatch(x->!identity(x)))
                throw new SecurityException("invalid_retained_fork_lineage");
        }
        boolean current(String child,String scope,List<Row> rows){
            try{return identity(child)&&project.equals(scope)&&!ancestors.contains(child)&&prefixCount<=rows.size()&&
                prefixDigest.equals(digest(rows,prefixCount));}
            catch(RuntimeException invalid){return false;}
        }
    }
    static boolean identity(String value){return value!=null&&value.matches("[A-Za-z0-9._:-]{1,200}");}
    /** The intervening assistant text is not recalled. A settled incomplete
     * response must not suppress the owner's next exact correction. */
    static boolean settledOwnerNeighbor(String state,boolean assistant,boolean visual,boolean comparison,boolean action){
        return assistant&&!visual&&!comparison&&!action&&java.util.Set.of("completed","unresolved","failed","interrupted","truncated","cancelled").contains(state);
    }
    static Pin fork(String project,String parent,String child,Pin prior,List<Row> rows){
        List<String> ancestors=new ArrayList<>();
        if(prior!=null){
            if(!prior.current(parent,project,rows))throw new SecurityException("original_fork_lineage_changed");
            ancestors.addAll(prior.ancestors());
        }
        ancestors.add(parent);
        Pin pin=new Pin(project,parent,ancestors,rows.size(),digest(rows,rows.size()));
        if(!pin.current(child,project,rows))throw new SecurityException("fork_scope_changed");
        return pin;
    }
    static Pin truncate(Pin original,String child,String project,List<Row> rows){
        if(original==null)return null;
        if(!original.project().equals(project)||original.ancestors().contains(child)||rows.size()>original.prefixCount())
            throw new SecurityException("invalid_fork_cutoff");
        return new Pin(project,original.parent(),original.ancestors(),rows.size(),digest(rows,rows.size()));
    }
    @FunctionalInterface interface EligibleOwner{boolean current(int index)throws Exception;}
    record Passage(int index,String message,int start,int end,String text,boolean complete){}
    record Prefix(List<Passage> passages,boolean partial){Prefix{passages=List.copyOf(passages);}}
    /** Source-only projection of an independently reopened parent prefix.
     * Always stop before the edit cutoff, even if the caller's row has
     * newer turns. Admit the precise owner role only and retain order. */
    static Prefix select(Pin fork,String child,String project,List<Row> original,int grant,EligibleOwner eligible,
                         java.util.function.BooleanSupplier authority,java.util.function.BooleanSupplier cancelled)throws Exception{
        if(!authority.getAsBoolean()||!fork.current(child,project,original))throw new SecurityException("retained_fork_parent_prefix_changed");
        int remaining=Math.max(0,grant);boolean partial=false;ArrayList<Passage> admitted=new ArrayList<>();
        for(int i=fork.prefixCount()-1;i>=0;i--){
            if(cancelled.getAsBoolean())throw new InterruptedException("retained_fork_prefix_cancelled");
            if(!authority.getAsBoolean())throw new SecurityException("retained_fork_history_revoked");
            Row row=original.get(i);if(!"user".equals(row.role()))continue;
            if(i+1>=fork.prefixCount()||!eligible.current(i)){partial=true;continue;}
            String text=row.text();int end=text.length();
            while(end>0&&remaining>0){
                if(cancelled.getAsBoolean())throw new InterruptedException("retained_fork_prefix_cancelled");
                if(!authority.getAsBoolean())throw new SecurityException("retained_fork_history_revoked");
                int start=Math.max(0,end-Math.min(4096,remaining));if(start>0&&Character.isLowSurrogate(text.charAt(start)))start++;
                if(start>=end)break;String part=text.substring(start,end);
                admitted.add(new Passage(i,row.id(),start,end,part,start==0&&end==text.length()));
                remaining-=end-start;end=start;
            }
            if(end>0||text.length()>4096)partial=true;
        }
        if(!authority.getAsBoolean())throw new SecurityException("retained_fork_history_revoked");
        admitted.sort(java.util.Comparator.comparingInt(Passage::index).thenComparingInt(Passage::start));
        return new Prefix(admitted,partial);
    }
    private static void integer(java.security.MessageDigest hash,int value){
        for(int shift=24;shift>=0;shift-=8)hash.update((byte)(value>>>shift));
    }
    private static void field(java.security.MessageDigest hash,String value){
        if(value==null)throw new SecurityException("missing_fork_field");
        // Preserve the actual UTF-16 code units, including unusual editor input.
        integer(hash,value.length());
        for(int i=0;i<value.length();i++){char c=value.charAt(i);hash.update((byte)(c>>>8));hash.update((byte)c);}
    }
    static String digest(List<Row> rows,int limit){
        if(limit<0||limit>rows.size())throw new SecurityException("invalid_fork_prefix");
        try{
            java.security.MessageDigest hash=java.security.MessageDigest.getInstance("SHA-256");
            field(hash,"asterion.control.exact-visible-fork-prefix/1");integer(hash,limit);
            HashSet<String> ids=new HashSet<>();
            for(int i=0;i<limit;i++){
                Row row=rows.get(i);
                if(!identity(row.id())||!ids.add(row.id())||!("user".equals(row.role())||"assistant".equals(row.role())))
                    throw new SecurityException("invalid_original_fork_row");
                field(hash,row.id());field(hash,row.role());field(hash,row.text());field(hash,row.state());
            }
            return java.util.HexFormat.of().formatHex(hash.digest());
        }catch(java.security.NoSuchAlgorithmException unavailable){throw new IllegalStateException(unavailable);}
    }
}
