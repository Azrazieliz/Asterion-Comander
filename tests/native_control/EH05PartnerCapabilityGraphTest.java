package com.asterion.control;

import java.util.ArrayList;
import java.util.List;

public final class EH05PartnerCapabilityGraphTest {
    private static int checks;
    private static void check(boolean value){checks++;if(!value)throw new AssertionError("Graph check "+checks);}
    private static void reject(Runnable action){checks++;try{action.run();throw new AssertionError("Unexpected route");}
        catch(IllegalArgumentException|SecurityException expected){}}
    public static void main(String[] args){
        var a=new PartnerCapabilityGraph.Action("document.read","document.read","reader");
        var b=new PartnerCapabilityGraph.Action("download.enqueue","download.enqueue","download");
        var c=new PartnerCapabilityGraph.Action("document.read","document.convert","converter");
        var list=new ArrayList<>(List.of(a,b));
        var pack=new PartnerCapabilityGraph.Pack("com.asterion.nexus","a".repeat(64),1,list);
        list.add(c);
        check(pack.actions().size()==2);
        check(pack.reviewable("document.read").equals(a));
        reject(()->pack.reviewable("download.enqueue"));
        reject(()->pack.reviewable("unpublished"));
        var ambiguous=new PartnerCapabilityGraph.Pack("com.asterion.nexus","b".repeat(64),1,list);
        check(ambiguous.routes().stream().filter(r->r.state().equals("ambiguous_name")).count()==2);
        reject(()->ambiguous.reviewable("document.read"));
        check(!pack.sameAuthority(ambiguous));
        check(pack.sameAuthority(new PartnerCapabilityGraph.Pack("com.asterion.nexus","a".repeat(64),1,List.of(a,b))));
        check(!pack.sameAuthority(new PartnerCapabilityGraph.Pack("com.asterion.nexus","c".repeat(64),1,List.of(a,b))));
        check(!pack.sameAuthority(new PartnerCapabilityGraph.Pack("com.asterion.nexus","a".repeat(64),2,List.of(a,b))));
        check(!pack.sameAuthority(new PartnerCapabilityGraph.Pack("com.asterion.nexus","a".repeat(64),1,List.of(a))));
        reject(()->new PartnerCapabilityGraph.Pack("com.asterion.nexus","missing",1,List.of(a)));
        reject(()->new PartnerCapabilityGraph.Pack("com.asterion.nexus","a".repeat(64),0,List.of(a)));
        reject(()->new PartnerCapabilityGraph.Action("file\nread","read",""));
        reject(()->new PartnerCapabilityGraph.Pack("not a package","a".repeat(64),1,List.of(a)));
        check(new PartnerCapabilityGraph.Pack("com.other.app","a".repeat(64),1,List.of(b)).reviewable(b.name()).equals(b));
        System.out.println("EH05PartnerCapabilityGraphTest: "+checks+" checks passed");
    }
}
