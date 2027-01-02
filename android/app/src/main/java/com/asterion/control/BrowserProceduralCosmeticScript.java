package com.asterion.control;

/** Fixed DOM interpreter. Only quoted selector/text data and native numeric
 * generation/marker values are supplied by BrowserProtection. */
final class BrowserProceduralCosmeticScript {
    private BrowserProceduralCosmeticScript(){}
    static String install(String quotedRules,String quotedPage,long generation,String quotedMarker){
        return "(function(){var rules="+quotedRules+",expected="+quotedPage+",generation="+generation+",marker="+quotedMarker+";"+BODY+"})();";
    }
    static String append(String quotedRules,String quotedPage,long generation){
        return "(function(){var s=window.__asterionCosmeticV2;return !!(s&&s.generation==="+generation+
            "&&location.href==="+quotedPage+"&&s.procAddRules&&s.procAddRules("+quotedRules+"));})();";
    }
    private static final String BODY="""
        var s=window.__asterionCosmeticV2;
        if(!s||s.generation!==generation||location.href!==expected)return false;
        if(s.procCleanup)s.procCleanup();
        var root=document.head||document.documentElement;
        if(!root)return false;
        var style=document.createElement('style');
        style.textContent='.'+marker+'{display:none!important;visibility:hidden!important}';
        s.nodes.push(style);root.appendChild(style);
        var hidden=new Set(),timer=null,observer=null,stopped=false;
        function current(){return !stopped&&window.__asterionCosmeticV2===s&&location.href===expected;}
        function cleanup(){
          if(stopped)return;
          stopped=true;
          if(timer!==null)clearTimeout(timer);
          if(observer)observer.disconnect();
          window.removeEventListener('hashchange',schedule);
          window.removeEventListener('popstate',schedule);
          document.removeEventListener('visibilitychange',schedule);
          hidden.forEach(function(el){el.classList.remove(marker);});hidden.clear();
          var at=s.nodes.indexOf(style);if(at>=0)s.nodes.splice(at,1);
          style.remove();
        }
        s.procCleanup=cleanup;
        s.procAddRules=function(more){
          if(!current())return false;
          rules=rules.concat(more);schedule();return true;
        };
        function scan(){
          timer=null;
          if(!current()){cleanup();return;}
          if(document.hidden)return;
          var parent=document.head||document.documentElement;
          if(!style.isConnected&&parent)parent.appendChild(style);
          var next=new Set();
          rules.forEach(function(r){
            try{
              document.querySelectorAll(r[0]).forEach(function(el){
                var match=false;
                if(r[1]){
                  var selector=r[1].startsWith('>')?':scope '+r[1]:r[1];
                  el.querySelectorAll(selector).forEach(function(child){
                    if(!match&&(child.textContent||'').includes(r[2]))match=true;
                  });
                }else match=(el.textContent||'').includes(r[2]);
                if(match)next.add(el);
              });
            }catch(unsupported){/* One unsupported selector is not a broad hide rule. */}
          });
          hidden.forEach(function(el){
            if(!next.has(el)){el.classList.remove(marker);hidden.delete(el);}
          });
          next.forEach(function(el){
            if(hidden.has(el)){
              if(!el.classList.contains(marker))el.classList.add(marker);
            }else if(!el.classList.contains(marker)){
              el.classList.add(marker);hidden.add(el);
            }
          });
        }
        function schedule(){
          if(!current()){cleanup();return;}
          if(timer===null&&!document.hidden)timer=setTimeout(scan,180);
        }
        if(typeof MutationObserver==='function'&&document.documentElement){
          observer=new MutationObserver(schedule);
          observer.observe(document.documentElement,{childList:true,subtree:true,characterData:true,attributes:true});
        }
        window.addEventListener('hashchange',schedule);
        window.addEventListener('popstate',schedule);
        document.addEventListener('visibilitychange',schedule);
        scan();
        return true;
        """;
}
