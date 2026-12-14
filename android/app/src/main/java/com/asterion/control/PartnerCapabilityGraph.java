package com.asterion.control;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** An immutable projection of one actually observed v1 signed capability pack.
 * No cache, inferred provider schema, cross-app execution lease or approval.
 * The opaque authority revision must be rechecked by the existing bridge. */
final class PartnerCapabilityGraph {
    record Action(String name,String intent,String module){
        Action{
            if(!token(name)||!token(intent)||module==null||!module.isEmpty()&&!token(module))
                throw new IllegalArgumentException("Invalid capability route");
        }
    }
    record Route(Action action,String state){}
    record Pack(String owner,String authorityRevision,int version,List<Action> actions){
        Pack{
            if(owner==null||!owner.matches("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*)+")||
                authorityRevision==null||!authorityRevision.matches("[0-9a-f]{64}")||version<1||version>1000||
                actions==null||actions.size()>80)throw new IllegalArgumentException("Invalid observed capability pack");
            actions=List.copyOf(actions);
        }
        List<Route> routes(){
            Map<String,Integer> counts=new LinkedHashMap<>();
            for(Action action:actions)counts.merge(action.name(),1,Integer::sum);
            List<Route> result=new ArrayList<>();
            for(Action action:actions){
                String state=counts.get(action.name())!=1?"ambiguous_name":
                    browserOwned(owner,action.name())?"browser_owner_required":"review_required";
                result.add(new Route(action,state));
            }
            return List.copyOf(result);
        }
        Action reviewable(String name){
            for(Route route:routes())if(route.action().name().equals(name)&&route.state().equals("review_required"))
                return route.action();
            throw new SecurityException("No unique assistant-owned advertised route");
        }
        boolean sameAuthority(Pack current){
            return current!=null&&owner.equals(current.owner)&&authorityRevision.equals(current.authorityRevision)&&
                version==current.version&&actions.equals(current.actions);
        }
    }
    static boolean browserOwned(String pkg,String name){
        return "com.asterion.nexus".equals(pkg)&&"download.enqueue".equals(name);
    }
    private static boolean token(String text){return text!=null&&text.matches("[a-zA-Z0-9_.:-]{1,120}");}
}
