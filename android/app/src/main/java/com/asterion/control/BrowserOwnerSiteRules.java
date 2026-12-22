package com.asterion.control;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/**
 * Local owner-authored resource rules. The two exact canonical hostnames are
 * intentionally distinct from subscription wildcard/entity syntax: a change
 * on one tab's site never silently applies to another host or its subdomains.
 * No URL path, page content, network history, or executable rule is retained.
 */
final class BrowserOwnerSiteRules {
    static final int BLOCK=1, ALLOW=-1, INHERIT=0;
    private static final int MAX_RULES=256;
    private static final int MAX_SERIALIZED=132000;
    record Rule(String site,String destination,int decision) {}
    private record Key(String site,String destination) {}
    private final Map<Key,Rule> rules;

    private BrowserOwnerSiteRules(Map<Key,Rule> values){
        rules=Collections.unmodifiableMap(new LinkedHashMap<>(values));
    }
    static BrowserOwnerSiteRules empty(){return new BrowserOwnerSiteRules(Collections.emptyMap());}
    static String exactHost(String input){
        if(input==null||input.length()>253||!input.equals(input.trim()))return null;
        return BrowserSiteBoundary.canonicalHost(input);
    }
    int decision(String site,String destination){
        String source=exactHost(site),target=exactHost(destination);
        if(source==null||target==null)return INHERIT;
        Rule rule=rules.get(new Key(source,target));
        return rule==null?INHERIT:rule.decision();
    }
    List<Rule> forSite(String site){
        String canonical=exactHost(site);
        if(canonical==null)return Collections.emptyList();
        List<Rule> selected=new ArrayList<>();
        for(Rule rule:rules.values())if(canonical.equals(rule.site()))selected.add(rule);
        selected.sort(java.util.Comparator.comparing(Rule::destination));
        return List.copyOf(selected);
    }
    BrowserOwnerSiteRules change(String site,String destination,int decision){
        String source=exactHost(site),target=exactHost(destination);
        if(source==null||target==null||!(decision==BLOCK||decision==ALLOW||decision==INHERIT))
            throw new IllegalArgumentException("Enter an exact hostname, not a URL or wildcard.");
        Key key=new Key(source,target);
        Map<Key,Rule> changed=new LinkedHashMap<>(rules);
        if(decision==INHERIT)changed.remove(key);
        else changed.put(key,new Rule(source,target,decision));
        if(changed.size()>MAX_RULES)throw new IllegalArgumentException("Custom rule limit reached. Remove an existing rule.");
        return new BrowserOwnerSiteRules(changed);
    }
    String encode(){
        StringBuilder out=new StringBuilder("asterion-browser-site-rules/1\n");
        for(Rule rule:rules.values())
            out.append(rule.site()).append('\t').append(rule.destination()).append('\t').append(rule.decision()).append('\n');
        if(out.length()>MAX_SERIALIZED)throw new IllegalStateException("Custom rule storage limit reached.");
        return out.toString();
    }
    static BrowserOwnerSiteRules decode(String value){
        if(value==null||value.isEmpty())return empty();
        if(value.length()>MAX_SERIALIZED||!value.startsWith("asterion-browser-site-rules/1\n")||!value.endsWith("\n"))
            throw new IllegalArgumentException("Invalid stored custom rules");
        Map<Key,Rule> found=new LinkedHashMap<>();
        String[] lines=value.split("\n",-1);
        for(int i=1;i<lines.length-1;i++){
            String[] fields=lines[i].split("\t",-1);
            if(fields.length!=3||!fields[0].equals(exactHost(fields[0]))||!fields[1].equals(exactHost(fields[1]))||
                !(fields[2].equals("1")||fields[2].equals("-1")))
                throw new IllegalArgumentException("Invalid stored custom rule");
            Key key=new Key(fields[0],fields[1]);
            if(found.putIfAbsent(key,new Rule(fields[0],fields[1],Integer.parseInt(fields[2])))!=null||found.size()>MAX_RULES)
                throw new IllegalArgumentException("Duplicate or excessive stored custom rules");
        }
        return new BrowserOwnerSiteRules(found);
    }
}
