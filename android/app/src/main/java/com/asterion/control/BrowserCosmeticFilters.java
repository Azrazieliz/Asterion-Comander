package com.asterion.control;

import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Map;
import java.util.HashMap;
import java.util.Locale;
import java.util.Set;

/**
 * Conservative, deterministic element-hiding CSS subset of ABP/EasyList.
 * Not a second network blocker: BrowserProtection owns subscription refresh,
 * WebView interception, site allowlists and this visual rulebook.
 *
 * Supported: ## CSS hide rules, domain-scoped lists, ~domain exclusions and
 * #@# exceptions. Procedural scriptlets, extended selectors and unsafe CSS
 * declarations are deliberately skipped instead of being misrepresented.
 */
final class BrowserCosmeticFilters {
    private static final int MAX_SELECTOR_CHARS=320;
    private static final int MAX_RULES=90000;
    // Bound each WebView IPC, not the total number of applicable rules.
    private static final int MAX_CSS_CHARS=96000;
    private static final int MAX_DOMAIN_CHARS=180;
    private static final String HIDE="{display:none!important;visibility:hidden!important}\n";
    private BrowserCosmeticFilters(){}

    private static boolean domainValid(String domain){
        if(domain==null||domain.length()<4||domain.length()>MAX_DOMAIN_CHARS||
           domain.startsWith(".")||domain.endsWith(".")||
           domain.contains("..")||!domain.contains("."))return false;
        for(int n=0;n<domain.length();n++){
            char ch=domain.charAt(n);
            if(!((ch>='a'&&ch<='z')||(ch>='0'&&ch<='9')||
                 ch=='.'||ch=='-'))return false;
        }
        return true;
    }
    private static boolean scopeValid(String scope){
        if(!scope.endsWith(".*"))return domainValid(scope);
        if(scope.length()>MAX_DOMAIN_CHARS)return false;
        String name=scope.substring(0,scope.length()-2);
        // Only a terminal entity wildcard is supported, never hostname globs.
        return !name.isEmpty()&&!name.endsWith(".")&&name.equals(BrowserSiteBoundary.canonicalHost(name));
    }
    private static boolean scopeMatches(String host,String entity,String scope){
        String value=scope.endsWith(".*")?entity:host;
        return value!=null&&(value.equals(scope)||value.endsWith("."+scope));
    }
    private static final java.util.regex.Pattern ROOT_SELECTOR=java.util.regex.Pattern.compile(
        "^(?:html|body|:root|\\*)(?:$|[\\s.#:,>+~\\[])");
    private static boolean safeSelector(String selector){
        if(selector.isEmpty()||selector.length()>MAX_SELECTOR_CHARS)return false;
        String lower=selector.toLowerCase(Locale.ROOT);
        if(lower.contains("/*")||lower.contains("*/")||
           lower.contains(":-abp-")||lower.contains(":has-text(")||
           lower.contains(":matches-css(")||lower.contains(":xpath(")||
           lower.contains(":remove(")||lower.contains("url(")||
           lower.contains("expression("))return false;
        boolean identifying=false,positiveOutside=false,positiveHas=false;
        int bracket=0,paren=0,branchStart=0;
        char quote=0;
        for(int n=0;n<=selector.length();n++){
            char ch=n==selector.length()?',':selector.charAt(n);
            if(ch<32||ch>126||ch=='{'||ch=='}'||ch==';'||ch=='\\'||
               ch=='@'||ch==96)return false;
            if(quote!=0){if(ch==quote)quote=0;continue;}
            if(ch=='"'||ch==39){if(bracket==0)return false;quote=ch;continue;}
            if(ch=='['){
                if(bracket!=0)return false;
                bracket=1;identifying=true;
                if(paren==0)positiveOutside=true;
                continue;
            }
            if(ch==']'){if(bracket!=1)return false;bracket=0;continue;}
            if(bracket!=0)continue;
            if(ch==':'&&paren==0&&lower.startsWith(":has(",n))positiveHas=true;
            if(ch=='('){paren++;continue;}
            if(ch==')'){if(paren==0)return false;paren--;continue;}
            if(ch=='.'||ch=='#'){
                identifying=true;
                if(paren==0)positiveOutside=true;
            }
            if(paren==0&&ch==','){
                String branch=lower.substring(branchStart,n).trim();
                if(branch.isEmpty()||ROOT_SELECTOR.matcher(branch).find())return false;
                // A bare functional pseudo can make every node or the
                // document root match, e.g. :not(.ad) or :is(html,.ad).
                // Explicit element selectors using ordinary CSS :has()
                // are still meaningful when the remainder is specific.
                boolean explicitElement=branch.charAt(0)>='a'&&branch.charAt(0)<='z';
                if(!identifying||(!positiveOutside&&(!explicitElement||!positiveHas||branch.contains(":not("))))return false;
                identifying=false;positiveOutside=false;positiveHas=false;branchStart=n+1;
            }
        }
        return paren==0&&bracket==0&&quote==0&&branchStart==selector.length()+1;
    }

    private static final class Rule {
        final String selector;
        final boolean exception;
        final int index;
        final String[] domains;
        final String[] excluded;
        Rule(String selector,boolean exception,List<String> domains,List<String> excluded,int index){
            this.selector=selector;
            this.exception=exception;this.index=index;
            this.domains=domains.toArray(new String[0]);
            this.excluded=excluded.toArray(new String[0]);
        }
        boolean applies(String host,String entity){
            for(String item:excluded){
                if(scopeMatches(host,entity,item))return false;
                // If the PSL is unavailable/unlisted, an entity exclusion may
                // protect this page. Never widen a hide rule by guessing.
                if(!exception&&entity==null&&item.endsWith(".*"))return false;
            }
            if(domains.length==0)return true;
            for(String item:domains)
                if(scopeMatches(host,entity,item)||(exception&&entity==null&&item.endsWith(".*")))return true;
            return false;
        }
    }

    static final class Builder {
        private final BrowserSiteBoundary sites;
        Builder(){this(BrowserSiteBoundary.unavailable());}
        Builder(BrowserSiteBoundary sites){this.sites=java.util.Objects.requireNonNull(sites);}
        private final List<Rule> rules=new ArrayList<>();
        private final Set<String> seen=new LinkedHashSet<>();
        private int parsed=0;
        int parsed(){return parsed;}
        void accept(String line){
            if(rules.size()>=MAX_RULES||line==null||line.length()>1500||seen.contains(line))return;
            int exceptionAt=line.indexOf("#@#");
            boolean exception=exceptionAt>=0;
            int at=exception?exceptionAt:line.indexOf("##");
            if(at<0)return;
            String selector=line.substring(at+(exception?3:2)).trim();
            if(!safeSelector(selector))return;
            String domainPart=line.substring(0,at).trim().toLowerCase(Locale.ROOT);
            List<String> includes=new ArrayList<>(),excludes=new ArrayList<>();
            if(!domainPart.isEmpty()){
                String[] tokens=domainPart.split(",",-1);
                if(tokens.length>16)return;
                for(String raw:tokens){
                    String token=raw.trim();
                    boolean excluded=token.startsWith("~");
                    if(excluded)token=token.substring(1);
                    if(!scopeValid(token))return;
                    if(excluded)excludes.add(token);
                    else includes.add(token);
                }
            }
            rules.add(new Rule(selector,exception,includes,excludes,rules.size()));
            seen.add(line);
            parsed++;
        }
        Book build(){
            return new Book(Collections.unmodifiableList(new ArrayList<>(rules)),sites);
        }
    }

    static final class Book {
        private final List<Rule> genericRules=new ArrayList<>();
        private final Map<String,List<Rule>> byDomain=new HashMap<>();
        private final BrowserSiteBoundary sites;
        private final Set<Rule> entityExceptions=new LinkedHashSet<>();
        private final int total;
        private Book(List<Rule> rules,BrowserSiteBoundary sites){
            this.sites=sites;total=rules.size();
            for(Rule rule:rules){
                if(rule.domains.length==0)genericRules.add(rule);
                else for(String domain:rule.domains){
                    byDomain.computeIfAbsent(domain,k->new ArrayList<>()).add(rule);
                    if(rule.exception&&domain.endsWith(".*"))entityExceptions.add(rule);
                }
            }
        }
        int count(){return total;}
        List<String> cssBatchesForHost(String rawHost){
            return cssBatchesForHost(rawHost,true,true);
        }
        List<String> cssBatchesForHost(String rawHost,boolean genericEnabled,boolean targetedEnabled){
            if(rawHost==null)return Collections.emptyList();
            String host=rawHost.toLowerCase(Locale.ROOT);
            if(!domainValid(host))return Collections.emptyList();
            Set<String> targeted=new LinkedHashSet<>(),generic=new LinkedHashSet<>(),exceptions=new LinkedHashSet<>();
            Set<Rule> scoped=new LinkedHashSet<>();
            String entity=sites.cosmeticEntity(host);
            collectSuffixes(scoped,host);
            if(entity!=null)collectSuffixes(scoped,entity);
            else scoped.addAll(entityExceptions); // conservatively preserve possible exceptions
            List<Rule> selected=new ArrayList<>(scoped);
            selected.sort(java.util.Comparator.comparingInt(rule->rule.index));
            for(Rule rule:selected){
                if(!rule.applies(host,entity))continue;
                if(rule.exception)exceptions.add(rule.selector);
                else if(targetedEnabled)targeted.add(rule.selector);
            }
            for(Rule rule:genericRules){
                if(!rule.applies(host,entity))continue;
                if(rule.exception)exceptions.add(rule.selector);
                else if(genericEnabled)generic.add(rule.selector);
            }
            // Apply all matching exceptions before producing any chunk.
            // Domain-specific rules are delivered first. The prior single
            // 170k character ceiling silently discarded late generic rules.
            Set<String> hides=new LinkedHashSet<>(targeted);hides.addAll(generic);
            List<String> batches=new ArrayList<>();
            StringBuilder out=new StringBuilder(MAX_CSS_CHARS);
            for(String selector:hides){
                if(exceptions.contains(selector))continue;
                if(out.length()+selector.length()+HIDE.length()>MAX_CSS_CHARS){
                    batches.add(out.toString());out.setLength(0);
                }
                out.append(selector).append(HIDE);
            }
            if(out.length()>0)batches.add(out.toString());
            return Collections.unmodifiableList(batches);
        }
        private void collectSuffixes(Set<Rule> result,String suffix){
            while(true){
                List<Rule> bucket=byDomain.get(suffix);
                if(bucket!=null)result.addAll(bucket);
                int dot=suffix.indexOf('.');
                if(dot<0)return;
                suffix=suffix.substring(dot+1);
            }
        }
        // JVM diagnostics and compatibility callers can inspect all emitted
        // CSS. Production WebView delivery uses the bounded chunks directly.
        String cssForHost(String rawHost){
            return String.join("",cssBatchesForHost(rawHost));
        }
    }
}
