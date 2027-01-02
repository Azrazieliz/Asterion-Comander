package com.asterion.control;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.LinkedHashSet;
import java.util.Set;

/** Declarative domain-scoped subset of the pinned subscription's #?#
 * procedures. A literal substring, optionally within one descendant match.
 * No external script, regex, XPath, CSS mutation, removal or arbitrary code. */
final class BrowserProceduralCosmeticFilters {
    record Procedure(String target,String descendant,String literal){}
    private record Rule(Procedure procedure,boolean exception,List<String> include,List<String> exclude){}
    private BrowserProceduralCosmeticFilters(){}
    static final class Builder{
        private final BrowserSiteBoundary sites;
        private final List<Rule> rules=new ArrayList<>();
        private final Set<String> seen=new LinkedHashSet<>();
        Builder(BrowserSiteBoundary sites){this.sites=sites;}
        void accept(String line){
            if(line==null||line.length()>1500||seen.contains(line))return;
            int except=line.indexOf("#@?#");
            boolean exception=except>=0;
            int at=exception?except:line.indexOf("#?#");
            if(at<0)return;
            Procedure parsed=parse(line.substring(at+(exception?4:3)).trim());
            if(parsed==null)return;
            String domains=line.substring(0,at).trim().toLowerCase(Locale.ROOT);
            List<String> include=new ArrayList<>(),exclude=new ArrayList<>();
            if(!domains.isEmpty())for(String raw:domains.split(",",-1)){
                String value=raw.trim();boolean excluded=value.startsWith("~");
                if(excluded)value=value.substring(1);
                if(!BrowserCosmeticFilters.scopeValid(value))return;
                (excluded?exclude:include).add(value);
            }
            // Text search is only admitted for explicit sites/entities;
            // generic exception rules may still remove an exact procedure.
            if(!exception&&include.isEmpty())return;
            rules.add(new Rule(parsed,exception,List.copyOf(include),List.copyOf(exclude)));
            seen.add(line);
        }
        Book build(){return new Book(List.copyOf(rules),sites);}
    }
    static final class Book{
        private final List<Rule> rules;
        private final BrowserSiteBoundary sites;
        Book(List<Rule> rules,BrowserSiteBoundary sites){this.rules=rules;this.sites=sites;}
        int count(){return (int)rules.stream().filter(r->!r.exception()).count();}
        List<Procedure> forHost(String raw){
            String host=BrowserSiteBoundary.canonicalHost(raw);
            if(host==null)return List.of();
            String entity=sites.cosmeticEntity(host);
            Set<Procedure> active=new LinkedHashSet<>(),exceptions=new LinkedHashSet<>();
            for(Rule rule:rules){
                boolean admitted=rule.include().isEmpty(),excluded=false;
                for(String scope:rule.include()){
                    if(matches(host,entity,scope)||rule.exception()&&entity==null&&scope.endsWith(".*"))admitted=true;
                }
                for(String scope:rule.exclude()){
                    if(matches(host,entity,scope)||!rule.exception()&&entity==null&&scope.endsWith(".*"))excluded=true;
                }
                if(admitted&&!excluded)(rule.exception()?exceptions:active).add(rule.procedure());
            }
            active.removeAll(exceptions);return List.copyOf(active);
        }
        private boolean matches(String host,String entity,String scope){
            String candidate=scope.endsWith(".*")?entity:host;
            return candidate!=null&&(candidate.equals(scope)||candidate.endsWith("."+scope));
        }
    }
    private static Procedure parse(String raw){
        String marker=":has-text(";
        int at=raw.indexOf(marker);
        if(at<=0||raw.indexOf(marker,at+marker.length())>=0||!raw.endsWith(")"))return null;
        int nested=raw.lastIndexOf(":has(",at);
        boolean hasDescendant=nested>=0&&raw.endsWith("))");
        String prefix=raw.substring(0,at);
        String outer=hasDescendant?prefix.substring(0,nested).trim():prefix.trim();
        String inner=hasDescendant?prefix.substring(nested+5).trim():"";
        String text=raw.substring(at+marker.length(),raw.length()-(hasDescendant?2:1)).trim();
        if(text.isEmpty()||text.length()>256||text.startsWith("/")||text.startsWith("\"")||text.startsWith("'")||
            text.chars().anyMatch(c->Character.isISOControl(c)||c=='('||c==')'||c=='\\'))return null;
        if(!safeSelector(outer,false)||hasDescendant&&!safeSelector(inner,true))return null;
        return new Procedure(outer,inner,text);
    }
    // A selector is supplied as quoted data to querySelectorAll, never as
    // JavaScript or interpolated CSS. Reject root-wide, ambiguous and
    // procedure-bearing syntax. Plain narrow element targets are permitted
    // only because the exact domain and text predicate are mandatory.
    private static boolean safeSelector(String raw,boolean descendant){
        if(raw.isEmpty()||raw.length()>320)return false;
        String s=raw;
        if(descendant&&s.startsWith(">"))s=s.substring(1).trim();
        if(s.isEmpty()||s.startsWith("*")||s.startsWith(":")||s.startsWith("+")||s.startsWith("~")||s.startsWith(">"))return false;
        String lower=s.toLowerCase(Locale.ROOT);
        if(lower.matches("^(?:html|body|head|main|form)(?:$|[\\s.#:,>+~\\[]).*")||
            lower.contains(":has-text(")||lower.contains(":-abp-")||lower.contains(":matches-css(")||
            lower.contains(":xpath(")||lower.contains(":remove(")||lower.contains("/*")||lower.contains("*/")||
            lower.contains("url(")||lower.contains("expression("))return false;
        int brackets=0,parens=0;char quote=0;boolean specific=false;
        for(int i=0;i<s.length();i++){
            char ch=s.charAt(i);
            if(Character.isISOControl(ch)||ch=='{'||ch=='}'||ch==';'||ch=='\\'||ch=='@'||ch==96)return false;
            if(quote!=0){if(ch==quote)quote=0;continue;}
            if(ch=='"'||ch==39){if(brackets==0)return false;quote=ch;continue;}
            if(ch=='['){if(brackets!=0)return false;brackets=1;specific=true;continue;}
            if(ch==']'){if(brackets!=1)return false;brackets=0;continue;}
            if(brackets!=0)continue;
            if(ch=='('){parens++;continue;}
            if(ch==')'){if(parens==0)return false;parens--;continue;}
            if(parens==0&&ch==',')return false;
            if(parens==0&&(ch=='.'||ch=='#'))specific=true;
        }
        if(brackets!=0||parens!=0||quote!=0)return false;
        if(descendant||specific)return true;
        return lower.matches("(?:p|span|article|aside|li|td|center|h[1-6]|a|button)");
    }
}
