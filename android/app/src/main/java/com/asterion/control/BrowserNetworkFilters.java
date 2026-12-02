package com.asterion.control;

import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/** URL-anchored EasyList/EasyPrivacy rules with source and request scopes. */
final class BrowserNetworkFilters {
    private static final Set<String> TYPES=Set.of("script","image","stylesheet","font",
        "media","xmlhttprequest","subdocument","document","object","popup","ping");
    private record Rule(String path,boolean exception,boolean sameParty,boolean crossParty,
            Set<String> allowSites,Set<String> excludeSites,Set<String> includeTypes,Set<String> excludeTypes) {
        boolean matches(String resourcePath,String source,boolean thirdParty,String type){
            if(source.isEmpty()&&(sameParty||crossParty))return false;
            if((sameParty&&thirdParty)||(crossParty&&!thirdParty))return false;
            if((!allowSites.isEmpty()&&!includes(allowSites,source))||includes(excludeSites,source))return false;
            if(!includeTypes.isEmpty()&&!includeTypes.contains(type))return false;
            if(!excludeTypes.isEmpty()&&(type.isEmpty()||excludeTypes.contains(type)))return false;
            if(path.equals("^"))return true;
            if(path.endsWith("^")){
                String prefix=path.substring(0,path.length()-1);
                return resourcePath.startsWith(prefix)&&(resourcePath.length()==prefix.length()||
                    separator(resourcePath.charAt(prefix.length())));
            }
            if(path.endsWith("|"))return resourcePath.equals(path.substring(0,path.length()-1));
            return resourcePath.startsWith(path);
        }
    }

    static final class Builder {
        private final Set<String> blockHosts=new HashSet<>();
        private final Set<String> allowHosts=new HashSet<>();
        private final Map<String,List<Rule>> byHost=new HashMap<>();
        private int parsed=0;
        Builder(Set<String> seeds){blockHosts.addAll(seeds);}
        void add(String line){
            boolean exception=line.startsWith("@@");
            if(exception)line=line.substring(2);
            if(!line.startsWith("||")||line.length()>512)return;
            int end=2;
            while(end<line.length()&&hostChar(line.charAt(end)))end++;
            String host=line.substring(2,end).toLowerCase(Locale.ROOT);
            if(!validHost(host))return;
            int optionStart=line.indexOf('$',end);
            String path=optionStart<0?line.substring(end):line.substring(end,optionStart);
            if(path.isEmpty())path="^";
            if(!path.equals("^")&&!path.startsWith("/"))return;
            // Admitted anchored paths are literal prefixes. Full regex,
            // wildcards and substitution rules are skipped, never widened.
            if(path.indexOf('*')>=0||path.indexOf('^')>=0&&path.indexOf('^')!=path.length()-1||
                path.indexOf('|')>=0&&path.indexOf('|')!=path.length()-1)return;
            if(optionStart<0&&path.equals("^")){
                (exception?allowHosts:blockHosts).add(host);
                parsed++;
                return;
            }
            Set<String> includeSites=new HashSet<>(),excludeSites=new HashSet<>();
            Set<String> includeTypes=new HashSet<>(),excludeTypes=new HashSet<>();
            boolean sameParty=false,crossParty=false;
            if(optionStart>=0)for(String option:line.substring(optionStart+1).split(",")){
                if(option.equals("third-party"))crossParty=true;
                else if(option.equals("~third-party"))sameParty=true;
                else if(option.startsWith("domain=")){
                    for(String site:option.substring(7).split("\\|")){
                        boolean excluded=site.startsWith("~");
                        String name=(excluded?site.substring(1):site).toLowerCase(Locale.ROOT);
                        if(!validHost(name))return;
                        (excluded?excludeSites:includeSites).add(name);
                    }
                }else if(option.startsWith("~")&&TYPES.contains(option.substring(1)))
                    excludeTypes.add(option.substring(1));
                else if(TYPES.contains(option))includeTypes.add(option);
                else return;
            }
            if(sameParty&&crossParty)return;
            byHost.computeIfAbsent(host,key->new ArrayList<>()).add(
                new Rule(path.toLowerCase(Locale.ROOT),exception,sameParty,crossParty,
                    includeSites,excludeSites,includeTypes,excludeTypes));
            parsed++;
        }
        int count(){return parsed;}
        BrowserNetworkFilters build(){return new BrowserNetworkFilters(blockHosts,allowHosts,byHost);}
    }

    private final Set<String> blockHosts,allowHosts;
    private final Map<String,List<Rule>> byHost;
    private final int domains;
    private BrowserNetworkFilters(Set<String> blocked,Set<String> allowed,Map<String,List<Rule>> scoped){
        blockHosts=Set.copyOf(blocked);allowHosts=Set.copyOf(allowed);
        Map<String,List<Rule>> copy=new HashMap<>();
        for(Map.Entry<String,List<Rule>> entry:scoped.entrySet())copy.put(entry.getKey(),List.copyOf(entry.getValue()));
        byHost=Collections.unmodifiableMap(copy);
        Set<String> all=new HashSet<>(blockHosts);all.addAll(byHost.keySet());domains=all.size();
    }
    int domainCount(){return domains;}
    boolean blocks(String host,String path,String source,boolean thirdParty,String type){
        if(host.isEmpty()||includes(allowHosts,host))return false;
        // The caller checks only non-user-initiated navigations here.
        boolean navigation=type.equals("document")||type.equals("popup");
        boolean denied=includes(blockHosts,host);
        String normalized=path.toLowerCase(Locale.ROOT);
        for(String suffix=host;;){
            List<Rule> rules=byHost.get(suffix);
            if(rules!=null)for(Rule rule:rules){
                if(navigation&&!rule.includeTypes.isEmpty()&&!rule.includeTypes.contains(type))continue;
                if(!rule.matches(normalized,source,thirdParty,type))continue;
                if(rule.exception)return false;
                denied=true;
            }
            int dot=suffix.indexOf('.');
            if(dot<0)break;
            suffix=suffix.substring(dot+1);
        }
        return denied;
    }
    private static boolean hostChar(char c){
        return c>='a'&&c<='z'||c>='A'&&c<='Z'||c>='0'&&c<='9'||c=='.'||c=='-';
    }
    private static boolean validHost(String host){
        return host.length()>=4&&host.length()<=253&&host.contains(".")&&
            !host.startsWith(".")&&!host.endsWith(".")&&!host.contains("..")&&
            host.chars().allMatch(c->hostChar((char)c));
    }
    private static boolean separator(char c){return !hostChar(c)&&c!='_'&&c!='%';}
    private static boolean includes(Set<String> hosts,String host){
        for(String suffix=host;!suffix.isEmpty();){
            if(hosts.contains(suffix))return true;
            int dot=suffix.indexOf('.');
            if(dot<0)return false;
            suffix=suffix.substring(dot+1);
        }
        return false;
    }
}
