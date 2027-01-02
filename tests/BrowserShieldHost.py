"""Reproduce the offline browser host checks with a local Android framework jar.
Usage: python3 tests/BrowserShieldHost.py /path/to/robolectric/android-all.jar
Add --nested-host-paths to exercise only the nested CDN path controls and matcher.
Does not open a real network connection, start a browser or touch a phone.
"""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root=Path(__file__).resolve().parents[1]
src=root/'android/app/src/main/java/com/asterion/control'
tests=root/'tests/java/com/asterion/control'
jar=Path(sys.argv[1]).resolve(strict=True)
narrow=sys.argv[2:]==['--nested-host-paths']
if sys.argv[2:] and not narrow:
    raise SystemExit('unknown browser shield test selection: '+str(sys.argv[2:]))
jdk=['javac'] if shutil.which('javac') else ['java','-m','jdk.compiler/com.sun.tools.javac.Main']
with tempfile.TemporaryDirectory(prefix='browser-shield-') as name:
    temp=Path(name)
    # Test launcher thread stands in for main. UI dispatch itself is outside
    # these host checks. All policy, cache, parser and response code is real.
    (temp/'Looper.java').write_text('''package android.os;
public final class Looper {
    private static final Looper MAIN=new Looper();
    private static final ThreadLocal<Boolean> CALLBACK=new ThreadLocal<>();
    public static Looper myLooper(){
        return Thread.currentThread().getName().equals("main")||Boolean.TRUE.equals(CALLBACK.get())?MAIN:null;
    }
    public static Looper getMainLooper(){return MAIN;}
    static boolean dispatch(Runnable task){
        Boolean previous=CALLBACK.get();CALLBACK.set(true);
        try{task.run();}finally{CALLBACK.set(previous);}
        return true;
    }
}''')
    (temp/'Handler.java').write_text('''package android.os;
public final class Handler {
    public Handler(Looper ignored){}
    public boolean post(Runnable action){return Looper.dispatch(action);}
}''')
    classes=['BrowserSiteBoundary','BrowserFilterBundle','BrowserNetworkRules','BrowserCosmeticFilters','BrowserProceduralCosmeticFilters','BrowserProceduralCosmeticScript',
             'BrowserFilterCacheStore','BrowserOwnerSiteRules','BrowserProtection','BrowserNavigationPolicy','TorAddressPolicy','TorRoutePolicy']
    cases=['BrowserOfflineShieldTest','BrowserHostIndexTest','BrowserFilterBundleTest','BrowserNetworkRulesTest',
           'BrowserFilterCacheStoreTest','BrowserCosmeticFiltersTest','BrowserOwnerSiteRulesTest','BrowserNavigationPolicyTest']
    if narrow:
        cases=['BrowserOfflineShieldTest','BrowserNetworkRulesTest']
    subprocess.run([*jdk,'-source','17','-target','17','-encoding','UTF-8','-proc:none','-d',temp,'-cp',jar,
                    temp/'Looper.java',temp/'Handler.java',*[src/(n+'.java') for n in classes],
                    *[tests/(n+'.java') for n in cases]],check=True,cwd=root)
    for case in cases:
        args=[str(temp)] if case=='BrowserOfflineShieldTest' else []
        if narrow and case=='BrowserOfflineShieldTest': args.append('--nested-host-paths')
        subprocess.run(['java','-Xmx96m','-cp',str(temp)+os.pathsep+str(jar),'com.asterion.control.'+case,*args],
                       cwd=root,check=True)
