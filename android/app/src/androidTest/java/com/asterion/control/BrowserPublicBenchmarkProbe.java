package com.asterion.control;

import android.app.Activity;
import android.app.Application;
import android.app.Instrumentation;
import android.content.Context;
import android.content.Intent;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.EditorInfo;
import android.webkit.WebView;
import android.widget.EditText;
import java.io.File;
import java.io.FileOutputStream;
import java.io.OutputStreamWriter;
import java.lang.reflect.Field;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.Callable;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import org.json.JSONArray;
import org.json.JSONObject;
import org.json.JSONTokener;

/** Opt-in public benchmark on an isolated emulator using the actual ordinary
 * BrowserActivity. No alternate WebViewClient, rule injection, spoofed DNS,
 * JavaScript bridge, DNS test interpretation, or external user submission. */
public final class BrowserPublicBenchmarkProbe extends Instrumentation {
    static final String URL="https://adblock.turtlecute.org/";
    static final String RECEIPT="control-browser-turtlecute.json";
    // The pinned public page starts the benchmark by itself. Only read its
    // finished/partial rendered state: never set classes, dispatch synthetic
    // network requests, click third-party links or alter the page's outcome.
    private static final String READ_ONLY_SAMPLE="""
      (()=>{
        if(location.href!==%s)return null;
        const get=id=>document.getElementById(id);
        const text=(el,n)=>el?(el.textContent||'').trim().slice(0,n):'';
        const classify=(el,green='_bg-green',red='_bg-red')=>{
          if(!el)return 'unknown';
          const a=el.classList.contains(green), b=el.classList.contains(red);
          return a!==b?(a?'blocked':'not_blocked'):'unknown';
        };
        const span=Array.from(get('adb_test_r')?.children||[]).slice(0,3);
        const totals=span.map(el=>text(el,60).replace(/\\s+/g,' '));
        const count=(i,re)=>{const m=(totals[i]||'').match(re);return m?Number(m[1]):null;};
        const aggregate={total:count(0,/^Total:\\s*(\\d+)$/i),blocked:count(1,/^(\\d+) blocked$/i),
                         not_blocked:count(2,/^(\\d+) not blocked$/i)};
        const cosmetic={static:classify(get('ct_static')),dynamic:classify(get('ct_dynamic'))};
        const scripts={ads_js:classify(get('sfa_1')),pagead_js:classify(get('sfa_2'))};
        const hidden=el=>el?getComputedStyle(el).display==='none'||(!el.offsetHeight&&!el.clientHeight):null;
        const rendered_baits={static_hidden:hidden(get('cts_test')),dynamic_hidden:hidden(get('ad_ctd'))};
        const categories=[];
        const groups=Array.from(get('test')?.children||[]).slice(0,32);
        let host_rows=0,unknown_rows=0,blocked_rows=0,not_blocked_rows=0;
        for(const group of groups){
          const category={id:(group.id||'').slice(0,64),label:text(group.querySelector('h2'),80),
                          blocked:0,not_blocked:0,unknown:0,providers:[]};
          for(const provider of Array.from(group.querySelectorAll('.test')).slice(0,200)){
            if(host_rows>=512)break;
            const item={id:(provider.id||'').slice(0,100),hosts:[]};
            for(const row of Array.from(provider.children[1]?.children||[]).slice(0,128)){
              if(host_rows>=512)break;
              const host=text(row.querySelector('span'),253);
              const stroke=row.querySelector('svg')?.getAttribute('stroke');
              const outcome=/^[A-Za-z0-9.-]{1,253}$/.test(host)&&stroke==='var(--green)'?'blocked':
                 /^[A-Za-z0-9.-]{1,253}$/.test(host)&&stroke==='var(--red)'?'not_blocked':'unknown';
              item.hosts.push({host,outcome});host_rows++;category[outcome]++;
              if(outcome==='blocked')blocked_rows++;
              else if(outcome==='not_blocked')not_blocked_rows++;
              else unknown_rows++;
            }
            category.providers.push(item);
          }
          categories.push(category);
        }
        const four=[...Object.values(cosmetic),...Object.values(scripts)];
        const tally_b=blocked_rows+four.filter(x=>x==='blocked').length;
        const tally_n=not_blocked_rows+four.filter(x=>x==='not_blocked').length;
        const done=!!get('share_result')&&!get('share_result').disabled&&!get('adb_test')?.classList.contains('measuring');
        const consistent=done&&host_rows>0&&unknown_rows===0&&!four.includes('unknown')&&
          aggregate.total===host_rows+4&&aggregate.blocked===tally_b&&aggregate.not_blocked===tally_n&&
          aggregate.total===tally_b+tally_n;
        let version='';
        try{for(const entry of JSON.parse(document.querySelector('script[type="application/ld+json"]').textContent)['@graph']||[])
          if(entry['@type']==='WebApplication')version=String(entry.softwareVersion||'').slice(0,40);}catch(ignored){}
        return JSON.stringify({url:location.href,title:document.title.slice(0,100),version,site_finished:done,
          consistent,metrics:aggregate,rendered_totals:totals,host_rows,unknown_rows,cosmetic,scripts,
          rendered_baits,categories});
      })()
      """.formatted(JSONObject.quote(URL));

    private boolean optIn,extended,ipPrivacy;
    @Override public void onCreate(Bundle args){
        super.onCreate(args);
        optIn=args!=null&&"true".equals(args.getString("isolated_public_benchmark"));
        extended=args!=null&&"true".equals(args.getString("extended_sites"));
        ipPrivacy=args!=null&&"true".equals(args.getString("ip_privacy"));
        start();
    }
    @Override public void onStart(){
        Bundle result=new Bundle();
        if(!optIn){result.putString("browser_public_benchmark","explicit_opt_in_required");finish(Activity.RESULT_CANCELED,result);return;}
        Context context=getTargetContext();
        if(ipPrivacy){measureIpPrivacy(context,result);return;}
        JSONObject receipt=new JSONObject();
        BrowserActivity browser=null;
        BrowserProtection shield=null;
        Boolean initialShield=null;
        String state="runner_failure";
        try{
            receipt.put("schema",1).put("url",URL).put("engine","Asterion Control BrowserActivity")
                .put("target_process",Application.getProcessName()).put("android_api",Build.VERSION.SDK_INT)
                .put("model",Build.MODEL).put("started_utc_ms",System.currentTimeMillis())
                .put("host_interpretation","The site counts timeouts, DNS and TLS failures as blocked; raw score is not attributable exclusively to Control.");
            require((context.getPackageName()+":asterion_browser").equals(Application.getProcessName()),"browser_process_not_targeted");
            Intent launch=new Intent(context,BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            browser=(BrowserActivity)startActivitySync(launch);
            final BrowserActivity real=browser;
            shield=main(()->(BrowserProtection)read(real,"protection"));
            final BrowserProtection policy=shield;
            initialShield=main(policy::isEnabled);
            require(!main(()->policy.isAllowedSite(URL)),"benchmark_site_has_owner_exception");
            // Wait for the ordinary app startup refresh; no mirror, edited
            // subscriptions, or site-supplied test rules are introduced.
            long until=SystemClock.uptimeMillis()+90000;
            while(main(policy::isUpdating)&&SystemClock.uptimeMillis()<until)Thread.sleep(150);
            receipt.put("initial_subscriptions",main(()->filters(policy)));
            android.content.pm.PackageInfo webView=main(WebView::getCurrentWebViewPackage);
            if(webView!=null)receipt.put("webview_package",webView.packageName).put("webview_version",webView.versionName);
            JSONObject off=measure(real,policy,false);
            receipt.put("shield_off",off);
            save(context,receipt);
            JSONObject on=measure(real,policy,true);
            receipt.put("shield_on",on);
            if("measured".equals(off.optString("status"))&&"measured".equals(on.optString("status"))){
                JSONObject a=off.getJSONObject("site").getJSONObject("metrics"),b=on.getJSONObject("site").getJSONObject("metrics");
                boolean sameSuite=off.getJSONObject("site").optString("version").equals(on.getJSONObject("site").optString("version"))&&
                    suite(off.getJSONObject("site")).equals(suite(on.getJSONObject("site")));
                boolean comparableFilters=sameFilterInputs(off,on);
                receipt.put("matching_site_suite",sameSuite)
                    .put("matching_filter_generation",comparableFilters)
                    .put("full_subscriptions_active",comparableFilters&&on.getJSONObject("filters_at_end").getBoolean("subscriptions_loaded"));
                if(sameSuite&&comparableFilters)receipt.put("reported_blocked_difference",b.getInt("blocked")-a.getInt("blocked"));
                state=!sameSuite?"site_suite_changed":!comparableFilters?"filter_generation_changed_between_arms":"both_runs_measured";
            }else state="inconclusive";
            if(extended){
                JSONArray independent=new JSONArray();
                receipt.put("independent_public_sites",independent);
                for(String[] site:new String[][]{
                    {"adblock-tester","https://adblock-tester.com/"},
                    {"can-you-block-it-banners","https://canyoublockit.com/advanced-adblocker-test/web-banners/"},
                    {"can-you-block-it-popunder","https://canyoublockit.com/advanced-adblocker-test/pop-under-ads/"}}){
                    JSONObject pair=new JSONObject().put("name",site[0]).put("url",site[1]);
                    independent.put(pair);
                    pair.put("shield_off",measureIndependent(real,policy,site[0],site[1],false));
                    save(context,receipt);
                    pair.put("shield_on",measureIndependent(real,policy,site[0],site[1],true));
                    save(context,receipt);
                }
            }
        }catch(Exception|AssertionError failure){
            try{receipt.put("runner_error",failure.getClass().getSimpleName()+": "+failure.getMessage());}catch(Exception ignored){}
        }finally{
            final BrowserActivity activity=browser;final BrowserProtection policy=shield;final Boolean restore=initialShield;
            if(activity!=null)try{main(()->{if(policy!=null&&restore!=null)policy.setEnabled(restore);activity.finish();return null;});}catch(Exception ignored){}
            try{receipt.put("status",state).put("finished_utc_ms",System.currentTimeMillis());save(context,receipt);result.putString("receipt_file",RECEIPT);}
            catch(Exception unavailable){state="receipt_write_failed";}
            result.putString("browser_public_benchmark",state);
            finish("runner_failure".equals(state)||"receipt_write_failed".equals(state)?Activity.RESULT_CANCELED:Activity.RESULT_OK,result);
        }
    }

    private static final String IP_TRACE="https://www.cloudflare.com/cdn-cgi/trace";
    private static JSONObject traceReceipt(String body)throws Exception{
        if(body==null)return null;
        java.util.regex.Matcher ip=java.util.regex.Pattern.compile("(?:^|\\n)ip=([a-fA-F0-9:.]+)(?:\\s|$)").matcher(body);
        java.util.regex.Matcher country=java.util.regex.Pattern.compile("(?:^|\\n)loc=([A-Z]{2})(?:\\s|$)").matcher(body);
        if(!ip.find()||!country.find())return null;
        String address=ip.group(1);
        if(!TorProofPolicy.isTor(true,address)||!VpnEvidencePolicy.validExitCountry(country.group(1)))return null;
        return new JSONObject().put("ip",address).put("country",country.group(1));
    }
    private String readDirectTrace(WebView web)throws Exception{
        CountDownLatch observed=new CountDownLatch(1);
        AtomicReference<String> raw=new AtomicReference<>();
        main(()->{if(IP_TRACE.equals(web.getUrl()))web.evaluateJavascript("document.body ? document.body.innerText : ''",v->{raw.set(v);observed.countDown();});else observed.countDown();return null;});
        if(!observed.await(4,TimeUnit.SECONDS))return "";
        Object value=new JSONTokener(raw.get()==null?"null":raw.get()).nextValue();
        return value instanceof String?(String)value:"";
    }
    private static void collectVisible(android.view.accessibility.AccessibilityNodeInfo node,StringBuilder out,int[] count){
        if(node==null||count[0]++>1000)return;
        if(node.isVisibleToUser()&&node.getText()!=null)out.append(node.getText()).append('\n');
        for(int i=0;i<node.getChildCount()&&count[0]<1000;i++){
            android.view.accessibility.AccessibilityNodeInfo child=node.getChild(i);
            if(child!=null)try{collectVisible(child,out,count);}finally{child.recycle();}
        }
    }
    /** Real isolated ordinary browser vs real isolated Tor Activity.
     * Launch the exact production Activity rather than depending on changing
     * dashboard accessibility labels. No provider account, private profile
     * import, fake exit, external WebViewClient or test-only route. */
    private void measureIpPrivacy(Context context,Bundle result){
        JSONObject receipt=new JSONObject();BrowserActivity browser=null;
        String state="ip_privacy_unverified";
        try{
            require((context.getPackageName()+":asterion_browser").equals(Application.getProcessName()),"browser_process_not_targeted");
            receipt.put("schema",1).put("trace_url",IP_TRACE).put("owner_phone_verified",false);
            browser=(BrowserActivity)startActivitySync(new Intent(context,BrowserActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
            final BrowserActivity real=browser;
            WebView web=main(()->{enter(real,IP_TRACE);return (WebView)read(tab(real),"web");});
            JSONObject direct=null;
            long deadline=SystemClock.uptimeMillis()+60000;
            while(SystemClock.uptimeMillis()<deadline){
                direct=traceReceipt(readDirectTrace(web));
                if(direct!=null)break;
                Thread.sleep(800);
            }
            require(direct!=null,"direct_public_ip_not_observed");
            receipt.put("direct_exit",direct);
            Intent tor=new Intent(context,TorActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra("tor_url",IP_TRACE);
            main(()->{context.startActivity(tor);return null;});
            boolean verified=false;
            JSONObject exit=null;
            deadline=SystemClock.uptimeMillis()+220000;
            while(SystemClock.uptimeMillis()<deadline){
                StringBuilder observed=new StringBuilder();android.view.accessibility.AccessibilityNodeInfo root=getUiAutomation().getRootInActiveWindow();
                if(root!=null)try{if(root.getPackageName()!=null&&context.getPackageName().contentEquals(root.getPackageName()))collectVisible(root,observed,new int[]{0});}finally{root.recycle();}
                String body=observed.toString();
                if(body.contains("No direct fallback")){
                    receipt.put("route_state","fail_closed");state="tor_unavailable_fail_closed";break;
                }
                if(body.contains("Tor WebView exit verified · Restricted browser mode"))verified=true;
                if(verified){
                    exit=traceReceipt(body);
                    if(exit!=null)break;
                }
                Thread.sleep(1200);
            }
            receipt.put("official_tor_webview_verified",verified);
            if(exit!=null&&verified){
                receipt.put("tor_exit",exit);
                boolean changed=!direct.getString("ip").equals(exit.getString("ip"));
                receipt.put("public_ip_replaced",changed).put("public_country_changed",
                    !direct.getString("country").equals(exit.getString("country")));
                state=changed?"public_ip_replaced":"public_ip_unchanged";
            }else if(!"tor_unavailable_fail_closed".equals(state))state=verified?"independent_exit_not_observed":"tor_route_unverified";
        }catch(Exception|AssertionError failure){
            try{receipt.put("error",failure.getClass().getSimpleName()+": "+failure.getMessage());}catch(Exception ignored){}
        }finally{
            try{
                receipt.put("status",state);
                java.nio.file.Files.writeString(new File(context.getFilesDir(),"control-ip-privacy.json").toPath(),receipt.toString(2));
            }catch(Exception unavailable){state="receipt_write_failed";}
            result.putString("ip_privacy",state);
            finish("public_ip_replaced".equals(state)?Activity.RESULT_OK:Activity.RESULT_CANCELED,result);
        }
    }

    private JSONObject measure(BrowserActivity browser,BrowserProtection shield,boolean enabled)throws Exception{
        final long started=SystemClock.uptimeMillis();
        JSONObject out=new JSONObject().put("requested_shield_enabled",enabled);
        File dir=getTargetContext().getFilesDir();
        main(()->{shield.setEnabled(enabled);enter(browser,"");return null;});
        final WebView web=main(()->{
            // Native Home removes the actual WebView from the viewport; this
            // prevents reading stale results from the preceding same URL.
            Object tab=tab(browser);
            WebView candidate=(WebView)read(tab,"web");
            require(candidate.getParent()==null,"native_home_not_reached");
            candidate.clearCache(true);
            enter(browser,URL);
            require(candidate.getParent()!=null,"browser_webview_not_attached");
            return candidate;
        });
        JSONObject start=main(()->filters(shield));
        out.put("filters_at_start",start);
        JSONObject observed=null;
        String state="timeout_or_no_test_document";
        long deadline=started+110000;
        while(SystemClock.uptimeMillis()<deadline){
            JSONObject tabState=main(()->tabState(browser,web));
            out.put("tab",tabState);
            if(tabState.has("main_frame_failure")){state="site_navigation_failed";break;}
            if(URL.equals(tabState.optString("webview_url"))){
                JSONObject snapshot=sample(web);
                if(snapshot!=null){
                    observed=snapshot;out.put("site",snapshot);
                    if(snapshot.optBoolean("site_finished")){
                        state=snapshot.optBoolean("consistent")?"measured":"site_result_unrecognized";
                        break;
                    }
                }
            }else if(tabState.optBoolean("committed_other_address")){
                state="site_redirected_away_from_exact_url";break;
            }
            Thread.sleep(800);
        }
        JSONObject end=main(()->filters(shield));
        out.put("filters_at_end",end).put("elapsed_ms",SystemClock.uptimeMillis()-started);
        if("measured".equals(state)&&(!start.getString("sha256").equals(end.getString("sha256"))||
            start.getBoolean("subscriptions_loaded")!=end.getBoolean("subscriptions_loaded")||
            end.getBoolean("shield_enabled")!=enabled))state="filter_generation_changed";
        if(observed==null&&!out.has("site"))out.put("site",JSONObject.NULL);
        out.put("status",state);
        if("measured".equals(state)){
            try{
                android.graphics.Bitmap image=getUiAutomation().takeScreenshot();
                if(image!=null){try(FileOutputStream file=new FileOutputStream(new File(dir,enabled?"control-browser-shield-on.png":"control-browser-shield-off.png"))){
                    image.compress(android.graphics.Bitmap.CompressFormat.PNG,100,file);
                }finally{image.recycle();}}
            }catch(RuntimeException|java.io.IOException unavailable){out.put("screenshot","unavailable");}
        }
        return out;
    }

    /** Independent public sites use their own displayed results, not
     * Turtlecute rules or a locally generated score. Inconclusive cases
     * retain actual page state and screenshots. */
    private JSONObject measureIndependent(BrowserActivity browser,BrowserProtection shield,
            String name,String url,boolean enabled)throws Exception{
        JSONObject out=new JSONObject().put("requested_shield_enabled",enabled);
        final WebView web=main(()->{
            shield.setEnabled(enabled);enter(browser,"");
            WebView candidate=(WebView)read(tab(browser),"web");
            candidate.clearCache(true);enter(browser,url);return candidate;
        });
        JSONObject start=main(()->filters(shield));out.put("filters_at_start",start);
        long deadline=SystemClock.uptimeMillis()+35000;
        long seenAt=0;
        JSONObject snap=null;
        while(SystemClock.uptimeMillis()<deadline){
            boolean exact=main(()->url.equals(web.getUrl()));
            if(exact){
                if(seenAt==0)seenAt=SystemClock.uptimeMillis();
                snap=sampleIndependent(web,url,name);
                if(snap!=null&&snap.optBoolean("loaded")&&SystemClock.uptimeMillis()-seenAt>=14000)break;
            }
            Thread.sleep(1100);
        }
        if(snap!=null)out.put("site",snap);
        final boolean loaded=snap!=null&&snap.optBoolean("loaded");
        if(loaded&&name.endsWith("popunder")){
            // Ordinary real touch on non-interactive page content only.
            final JSONObject before=main(()->independentTab(browser,web));
            out.put("before_touch",before);
            final JSONObject target=sampleIndependent(web,url,"safe-touch");
            if(target!=null&&target.optBoolean("safe")){
                int[] location=main(()->{int[] pos=new int[2];web.getLocationOnScreen(pos);return pos;});
                float scale=main(()->web.getResources().getDisplayMetrics().density);
                float x=location[0]+(float)target.getDouble("x")*scale;
                float y=location[1]+(float)target.getDouble("y")*scale;
                long now=SystemClock.uptimeMillis();
                android.view.MotionEvent down=android.view.MotionEvent.obtain(now,now,0,x,y,0);
                android.view.MotionEvent up=android.view.MotionEvent.obtain(now,now+100,1,x,y,0);
                try{getUiAutomation().injectInputEvent(down,true);getUiAutomation().injectInputEvent(up,true);}
                finally{down.recycle();up.recycle();}
                Thread.sleep(3500);
                out.put("touch_attempted",true);
            }else out.put("touch_attempted",false);
        }
        out.put("tab",main(()->independentTab(browser,web)));
        out.put("filters_at_end",main(()->filters(shield)));
        out.put("status",loaded?"measured":"site_unavailable_or_incomplete");
        try{
            android.graphics.Bitmap image=getUiAutomation().takeScreenshot();
            if(image!=null)try(FileOutputStream file=new FileOutputStream(new File(getTargetContext().getFilesDir(),
                    "independent-"+name+"-"+(enabled?"on":"off")+".png"))){
                image.compress(android.graphics.Bitmap.CompressFormat.PNG,100,file);
            }finally{image.recycle();}
        }catch(Exception unavailable){out.put("screenshot","unavailable");}
        return out;
    }
    private static JSONObject independentTab(BrowserActivity browser,WebView web)throws Exception{
        Object active=null;
        java.util.List<?> tabs=(java.util.List<?>)read(browser,"tabs");
        for(Object candidate:tabs)if(read(candidate,"web")==web){active=candidate;break;}
        JSONObject out=new JSONObject().put("tab_count",tabs.size());
        if(active!=null)out.put("intercepted_requests",((AtomicInteger)read(active,"blocked")).get())
                .put("blocked_popups",((AtomicInteger)read(active,"popups")).get());
        return out;
    }
    private JSONObject sampleIndependent(WebView web,String url,String name)throws Exception{
        String script="""
            (()=>{
              if(location.href!==%s)return null;
              const visible=e=>e&&e.getClientRects().length&&getComputedStyle(e).display!=='none'&&getComputedStyle(e).visibility!=='hidden';
              const name=%s;
              if(name==='safe-touch'){
                for(const y of [innerHeight*.45,innerHeight*.65,innerHeight*.8]){
                  const x=innerWidth*.5,e=document.elementFromPoint(x,y);
                  if(e&&!e.closest('a,button,input,textarea,select,iframe,ins,[role=button],[onclick]'))return JSON.stringify({safe:true,x,y});
                }return JSON.stringify({safe:false});
              }
              if(name==='adblock-tester'){
                const statuses=[...document.querySelectorAll('.check-list .status[data-status]')].map(e=>({
                  status:e.getAttribute('data-status'),label:e.parentElement?.querySelector('.name')?.innerText||''
                }));
                const score=document.querySelector('.final-score-value');
                return JSON.stringify({loaded:document.readyState==='complete'&&!!score&&statuses.length>=10,
                  score:score?Number(score.innerText):null,checks:statuses,
                  summary:document.querySelector('.final-score')?.innerText||''});
              }
              const ads=[...document.querySelectorAll('ins.adsbygoogle')].map(e=>({
                visible:!!visible(e),filled:e.getAttribute('data-ad-status'),
                frames:[...e.querySelectorAll('iframe')].filter(visible).length
              }));
              return JSON.stringify({loaded:document.readyState==='complete'&&!!document.body&&
                  document.title.toLowerCase().includes('can you block'),
                  title:document.title,ads,visible_ad_slots:ads.filter(a=>a.visible).length,
                  filled_ad_slots:ads.filter(a=>a.filled==='filled').length,
                  visible_ad_frames:ads.reduce((n,a)=>n+a.frames,0)});
            })()
            """.formatted(JSONObject.quote(url),JSONObject.quote(name));
        CountDownLatch observed=new CountDownLatch(1);
        AtomicReference<String> raw=new AtomicReference<>();
        main(()->{if(url.equals(web.getUrl()))web.evaluateJavascript(script,value->{raw.set(value);observed.countDown();});else observed.countDown();return null;});
        if(!observed.await(4,TimeUnit.SECONDS))return null;
        Object decoded=new JSONTokener(raw.get()==null?"null":raw.get()).nextValue();
        return decoded instanceof String?new JSONObject((String)decoded):null;
    }

    private static boolean sameFilterInputs(JSONObject off,JSONObject on)throws Exception{
        JSONObject reference=off.getJSONObject("filters_at_start");
        boolean subscribed=reference.getBoolean("subscriptions_loaded");
        String digest=reference.getString("sha256");
        // An empty digest can only represent the built-in bootstrap; never
        // compare two unidentifiable, supposedly fully loaded generations.
        if(subscribed&&!digest.matches("[a-f0-9]{64}"))return false;
        int rules=reference.getInt("network_rules_including_bootstrap");
        for(JSONObject arm:new JSONObject[]{off,on}){
            for(String edge:new String[]{"filters_at_start","filters_at_end"}){
                JSONObject current=arm.getJSONObject(edge);
                if(current.getBoolean("subscriptions_loaded")!=subscribed||
                   !digest.equals(current.getString("sha256"))||
                   current.getInt("network_rules_including_bootstrap")!=rules)return false;
            }
        }
        return true;
    }

    private static java.util.SortedSet<String> suite(JSONObject site)throws Exception{
        java.util.SortedSet<String> keys=new java.util.TreeSet<>();
        JSONArray categories=site.getJSONArray("categories");
        for(int i=0;i<categories.length();i++){
            JSONObject category=categories.getJSONObject(i);
            JSONArray providers=category.getJSONArray("providers");
            for(int j=0;j<providers.length();j++){
                JSONObject provider=providers.getJSONObject(j);
                JSONArray hosts=provider.getJSONArray("hosts");
                for(int k=0;k<hosts.length();k++)keys.add(category.optString("id")+"/"+provider.optString("id")+"/"+hosts.getJSONObject(k).getString("host"));
            }
        }
        if(keys.size()!=site.getInt("host_rows"))throw new IllegalStateException("ambiguous_host_identity");
        return keys;
    }
    private JSONObject sample(WebView web)throws Exception{
        CountDownLatch observed=new CountDownLatch(1);
        AtomicReference<String> raw=new AtomicReference<>();
        main(()->{if(URL.equals(web.getUrl()))web.evaluateJavascript(READ_ONLY_SAMPLE,value->{raw.set(value);observed.countDown();});else observed.countDown();return null;});
        if(!observed.await(4,TimeUnit.SECONDS))return null;
        String value=raw.get();
        if(value==null||"null".equals(value)||value.length()>300000)return null;
        Object decoded=new JSONTokener(value).nextValue();
        return decoded instanceof String?new JSONObject((String)decoded):null;
    }
    private static JSONObject filters(BrowserProtection protection)throws Exception{
        return new JSONObject().put("shield_enabled",protection.isEnabled())
            .put("subscriptions_loaded",protection.subscriptionsLoaded()).put("refresh_in_progress",protection.isUpdating())
            .put("network_rules_including_bootstrap",protection.domainRules()).put("sha256",protection.sourceDigest())
            .put("last_verified_update_ms",protection.lastUpdated()).put("update_error",protection.updateError());
    }
    private static JSONObject tabState(BrowserActivity activity,WebView web)throws Exception{
        Object tab=tab(activity);
        require(read(tab,"web")==web,"benchmark_tab_replaced");
        Object committed=read(tab,"committedUrl");
        JSONObject result=new JSONObject().put("webview_url",publicLocation(web.getUrl()))
            .put("page_url",publicLocation((String)read(tab,"pageUrl"))).put("committed_url",publicLocation((String)committed))
            .put("committed_other_address",committed!=null&&!URL.equals(committed))
            .put("intercepted_requests",((AtomicInteger)read(tab,"blocked")).get());
        BrowserNavigationPolicy.NavigationFailure f=(BrowserNavigationPolicy.NavigationFailure)read(tab,"failure");
        if(f!=null)result.put("main_frame_failure",new JSONObject().put("url",publicLocation(f.url)).put("type",f.kind.name()).put("http_status",f.status));
        return result;
    }
    private static Object publicLocation(String url){
        if(url==null||url.isEmpty())return JSONObject.NULL;
        if(URL.equals(url)||"about:blank".equals(url))return url;
        try{
            java.net.URI parsed=java.net.URI.create(url);
            if(parsed.getHost()!=null&&("https".equals(parsed.getScheme())||"http".equals(parsed.getScheme())))
                return parsed.getScheme()+"://"+parsed.getHost()+(parsed.getPort()<0?"":":"+parsed.getPort())+"/<unexpected-address-redacted>";
        }catch(IllegalArgumentException ignored){}
        return "unexpected_address_redacted";
    }
    private static Object tab(BrowserActivity activity)throws Exception{
        java.lang.reflect.Method method=BrowserActivity.class.getDeclaredMethod("current");
        method.setAccessible(true);
        Object tab=method.invoke(activity);
        require(tab!=null,"browser_has_no_active_tab");
        return tab;
    }
    // Instrumentation-only access; no production test flags, JS bridges or
    // alternate BrowserActivity entry points are added to the application.
    private static Object read(Object object,String field)throws Exception{
        Field member=object.getClass().getDeclaredField(field);member.setAccessible(true);return member.get(object);
    }
    private static void enter(BrowserActivity activity,String url){
        EditText address=findAddress(activity.getWindow().getDecorView());
        require(address!=null,"owner_address_control_missing");
        require(address.requestFocus(),"owner_address_editor_not_focused");
        address.setText(url);address.onEditorAction(EditorInfo.IME_ACTION_GO);
    }
    private static EditText findAddress(View view){
        if(view instanceof EditText&&"Address and search".contentEquals(view.getContentDescription()==null?"":view.getContentDescription()))return (EditText)view;
        if(view instanceof ViewGroup){ViewGroup group=(ViewGroup)view;
            for(int i=0;i<group.getChildCount();i++){EditText found=findAddress(group.getChildAt(i));if(found!=null)return found;}}
        return null;
    }
    private <T> T main(Callable<T> action)throws Exception{
        AtomicReference<T> value=new AtomicReference<>();AtomicReference<Exception> error=new AtomicReference<>();
        runOnMainSync(()->{try{value.set(action.call());}catch(Exception failure){error.set(failure);}});
        if(error.get()!=null)throw error.get();return value.get();
    }
    private static void save(Context context,JSONObject data)throws Exception{
        android.util.AtomicFile file=new android.util.AtomicFile(new File(context.getFilesDir(),RECEIPT));
        FileOutputStream stream=file.startWrite();
        try{
            OutputStreamWriter writer=new OutputStreamWriter(stream,StandardCharsets.UTF_8);
            writer.write(data.toString(2));writer.write('\n');writer.flush();file.finishWrite(stream);
        }catch(Exception error){file.failWrite(stream);throw error;}
    }
    private static void require(boolean valid,String message){if(!valid)throw new IllegalStateException(message);}
}
