package com.asterion.control;

import android.app.Activity;
import android.app.KeyguardManager;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.database.Cursor;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.net.http.SslError;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.text.InputType;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.webkit.CookieManager;
import android.webkit.SslErrorHandler;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.net.URI;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.atomic.AtomicInteger;

/** Asterion Browser: actual on-device multi-tab WebView browser, not a crawler mock.
 *
 * Runs in a dedicated Android process with its own WebView data-directory
 * suffix, isolated from Control's authenticated Windows dashboard WebView.
 * No JavaScript bridge, shell integration, silent downloads or remote credential export.
 * Signed cross-app browser automation, richer profiles and PC crawler are separate
 * future capabilities; this Activity does not claim those are already delivered.
 */
public final class BrowserActivity extends Activity {
    // Only the real foreground WebView URL can authorize vault Autofill.
    // The OS AssistStructure's webDomain alone is not trusted.
    private static volatile BrowserActivity activeBrowser;
    // Only the dedicated normal WebView profile has an explicit data wipe.
    // Prevent new regular-page traffic while its asynchronous wipe is pending;
    // private WebViews continue to use their separate profiles.
    private static volatile boolean normalWebsiteDataClearing;
    // Service worker callbacks run outside a WebView/Activity and may
    // survive closing every reviewed tab. Use the same process-wide fence.
    static boolean normalWebsiteDataClearPending(){return normalWebsiteDataClearing;}
    private static long normalWebsiteDataClearSequence;
    // Browser Activities share this process and permission policy. Keep
    // lifecycle-only membership to retire already-granted hidden tabs too.
    private static final java.util.Set<BrowserActivity> openBrowsers=
        java.util.Collections.newSetFromMap(new java.util.WeakHashMap<>());
    static String verifiedActiveHttpsOrigin(){
        BrowserActivity browser=activeBrowser;
        if(browser==null||browser.isFinishing())return null;
        final String[] value={null};
        Runnable read=()->{
            try{
                if(activeBrowser!=browser)return;
                BrowserTab tab=browser.current();
                if(tab==null||tab.privateProfile!=null||tab.web.getParent()!=browser.viewport||!BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())||tab.web.getCertificate()==null)return;
                value[0]=ControlPasswordVault.exactOrigin(tab.committedUrl);
            }catch(Exception invalid){value[0]=null;}
        };
        if(Looper.myLooper()==Looper.getMainLooper())read.run();
        else{
            java.util.concurrent.CountDownLatch done=new java.util.concurrent.CountDownLatch(1);
            new Handler(Looper.getMainLooper()).post(()->{
                try{read.run();}finally{done.countDown();}
            });
            try{if(!done.await(1500,java.util.concurrent.TimeUnit.MILLISECONDS))return null;}
            catch(InterruptedException interrupted){Thread.currentThread().interrupt();return null;}
        }
        return value[0];
    }
    static final String EXTRA_OPEN_PASSWORDS="com.asterion.control.OPEN_PASSWORDS";
    private static final String VAULT_MANAGER_SCOPE="vault-manager";
    private static final int MAX_TABS = 8;
    private static final String START = "about:blank";
    private final List<BrowserTab> tabs = new ArrayList<>();
    // Only actually selected regular tabs participate; private tab ordering
    // must not implicitly change which regular tab reopens after a restart.
    private final List<BrowserTab> regularSelectionOrder=new ArrayList<>();
    private LinearLayout root, navigation, addressBar;
    private static boolean webDirectoryConfigured;
    private FrameLayout viewport;
    private final BrowserFullscreenMedia fullscreenMedia=new BrowserFullscreenMedia(this);
    private EditText address;
    private BrowserTab addressEditingTab;
    private boolean updatingAddressText;
    private TextView status, counter, site, failureText, failureAction;
    private LinearLayout failureBanner;
    private static final int SITE_PERMISSION_CODE=4107;
    private static final int FILE_UPLOAD_FIRST_CODE=0x5000,FILE_UPLOAD_LAST_CODE=0x7fff;
    private static int nextFileUploadCode=FILE_UPLOAD_FIRST_CODE;
    private FileUploadRequest pendingFileUpload,filePickerInFlight;
    private static final int OFFLINE_EXPORT_FIRST_CODE=0x4000,OFFLINE_EXPORT_LAST_CODE=0x4fff;
    private static int nextOfflineExportCode=OFFLINE_EXPORT_FIRST_CODE;
    private OfflineArchiveRequest pendingOfflineArchive;
    private static final int BLOB_EXPORT_FIRST_CODE=0x3000,BLOB_EXPORT_LAST_CODE=0x3fff;
    private static int nextBlobExportCode=BLOB_EXPORT_FIRST_CODE;
    private BlobDownloadRequest pendingBlobDownload;
    private final Handler blobHandler=new Handler(Looper.getMainLooper());
    private ScriptDialogRequest pendingScriptDialog;
    private boolean browserResumed;
    private final java.util.concurrent.ExecutorService filePickerMetadataIo=java.util.concurrent.Executors.newSingleThreadExecutor();
    private static final int VAULT_AUTH_CODE=4108,HOME_WALLPAPER_CODE=4113;
    private final java.util.concurrent.ExecutorService appearanceIo=java.util.concurrent.Executors.newSingleThreadExecutor();
    private final java.util.concurrent.ExecutorService downloadReadbackIo=java.util.concurrent.Executors.newSingleThreadExecutor();
    private final java.util.concurrent.atomic.AtomicBoolean downloadReadbackInFlight=new java.util.concurrent.atomic.AtomicBoolean();
    private android.graphics.Bitmap homeWallpaper;
    private boolean homePreviewNeedsRebuild;
    private static final int VAULT_EXPORT_FILE=4110,VAULT_IMPORT_FILE=4111,VAULT_ARCHIVE_AUTH=4112;
    private static final int SAVED_COPY_CODE=4114;
    private record CopyChoice(BrowserSavedFileReview.Source source,BrowserSavedFileReview.Reviewed reviewed){}
    // Deliberately ephemeral: never replay a picker grant after recreation.
    private CopyChoice pendingSavedCopy;
    private Uri pendingArchive;
    private boolean archiveExport,archiveBusy;
    private final java.util.concurrent.ExecutorService vaultArchiveIo=java.util.concurrent.Executors.newSingleThreadExecutor();
    private Integer pendingVaultPolicy;
    private String pendingVaultOrigin;
    private SiteRequest pendingSiteRequest, androidPermissionInFlight;
    private AlertDialog siteRequestDialog;
    private View back,reload,homeSearchIcon,addressCancel;
    private boolean addressSurfaceKnown,addressOnHome;
    private FrameLayout addressAction;
    private ProgressBar progress;
    private int active = -1;
    private BrowserProtection protection;
    private final Runnable shieldObserver=()->{
        if(isFinishing()||isDestroyed()||status==null)return;
        refreshOpenTabShields();
        refreshToolbar();
    };
    private SharedPreferences browserPrefs;

    private int dp(int value) { return DesignSystem.dp(this, value); }
    private TextView label(String text, int size, int color, boolean bold) {
        return DesignSystem.text(this, text, size, color, bold);
    }
    private void notice(String msg) { Toast.makeText(this, msg, Toast.LENGTH_SHORT).show(); }
    private void add(LinearLayout parent, View child) {
        parent.addView(child, new LinearLayout.LayoutParams(-1, -2));
    }
    private TextView control(String text, Runnable action) {
        TextView item = label(text, 12, DesignSystem.TEXT, true);
        item.setGravity(Gravity.CENTER);
        item.setPadding(dp(10), dp(12), dp(10), dp(12));
        DesignSystem.clickable(item, this, DesignSystem.SURFACE2, DesignSystem.EDGE, 13);
        item.setOnClickListener(v -> action.run());
        return item;
    }
    /** Packaged Material Rounded vectors, scoped to Browser chrome. Keep
     * unrelated app screens and the owner's selected app mark unchanged. */
    private View browserGlyph(String symbol,int tint){
        android.widget.ImageView image=new android.widget.ImageView(this);
        image.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
        image.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        int resource=getResources().getIdentifier("ac_icon_"+symbol,"drawable",getPackageName());
        image.setImageResource(resource!=0?resource:android.R.drawable.ic_menu_more);
        image.setImageTintList(android.content.res.ColorStateList.valueOf(tint));
        return image;
    }

    private View iconButton(String kind,String description,Runnable action){
        FrameLayout target=new FrameLayout(this);
        target.setMinimumWidth(dp(48));target.setMinimumHeight(dp(48));
        DesignSystem.clickable(target,this,DesignSystem.SURFACE,0,16);
        target.setContentDescription(description);target.setTooltipText(description);target.setFocusable(true);
        String symbol="reload".equals(kind)?"refresh":"go".equals(kind)?"arrow":kind;
        target.addView(browserGlyph(symbol,DesignSystem.TEXT),
            new FrameLayout.LayoutParams(dp(23),dp(23),Gravity.CENTER));
        target.setOnClickListener(v->action.run());return target;
    }
    private TextView navButton(String symbol,String title,Runnable action){
        TextView item=label(title,12,DesignSystem.TEXT,false);
        item.setGravity(Gravity.CENTER);item.setPadding(dp(2),dp(5),dp(2),dp(5));
        item.setMinHeight(dp(52));item.setMaxLines(2);
        // Keep the label and icon one focusable/tappable element. Wrap the rail
        // height instead of clipping the second line at larger system font sizes.
        int id=getResources().getIdentifier("ac_icon_"+symbol,"drawable",getPackageName());
        android.graphics.drawable.Drawable glyph=id==0?null:getDrawable(id);
        if(glyph!=null){
            glyph=glyph.mutate();glyph.setTint(DesignSystem.TEXT);glyph.setBounds(0,0,dp(22),dp(22));
            item.setCompoundDrawablesRelative(null,glyph,null,null);item.setCompoundDrawablePadding(dp(3));
        }
        DesignSystem.clickable(item,this,DesignSystem.SURFACE,0,12);
        item.setContentDescription(title);item.setFocusable(true);item.setOnClickListener(v->action.run());
        navigation.addView(item,new LinearLayout.LayoutParams(0,-2,1));return item;
    }

    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);DesignSystem.configure(this);
        protection=BrowserProtection.forBrowserProcess(this);
        protection.addObserver(shieldObserver);
        workerShield=new BrowserWorkerShield(protection);
        browserPrefs=getSharedPreferences("asterion_browser_session_v1",Context.MODE_PRIVATE);
        openBrowsers.add(this);
        protection.refresh(false,null);
        // The WebView suffix is process-global; recreating this Activity must not reset it.
        if(!webDirectoryConfigured){WebView.setDataDirectorySuffix("asterion_browser");webDirectoryConfigured=true;}
        BrowserPrivateProfiles.cleanPreviousProcess();
        BrowserIdentityProfiles.cleanPending(this,browserPrefs);
        BrowserOfflineArchive.cleanOldStages(this);
        boolean dark=(getResources().getConfiguration().uiMode &
            android.content.res.Configuration.UI_MODE_NIGHT_MASK)==android.content.res.Configuration.UI_MODE_NIGHT_YES;
        getWindow().setStatusBarColor(Color.TRANSPARENT);getWindow().setNavigationBarColor(Color.TRANSPARENT);
        getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        root=DesignSystem.vertical(this);root.setBackgroundColor(DesignSystem.BG);root.setFocusableInTouchMode(true);
        setContentView(root);
        if(Build.VERSION.SDK_INT>=30){
            getWindow().setDecorFitsSystemWindows(false);
            android.view.WindowInsetsController controller=getWindow().getInsetsController();
            if(controller!=null){
                int flags=android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS |
                    android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                controller.setSystemBarsAppearance(dark?0:flags,flags);
            }
            root.setOnApplyWindowInsetsListener((v,insets)->{
                android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|
                    android.view.WindowInsets.Type.displayCutout());
                android.graphics.Insets ime=insets.getInsets(android.view.WindowInsets.Type.ime());
                root.setPadding(bars.left,bars.top,bars.right,Math.max(bars.bottom,ime.bottom));
                boolean keyboard=insets.isVisible(android.view.WindowInsets.Type.ime());
                if(navigation!=null)navigation.setVisibility(keyboard?View.GONE:View.VISIBLE);
                if(keyboard&&address!=null&&address.hasFocus())requestAddressVisibility(addressEditingTab);
                return insets;
            });
        }else{
            getWindow().setStatusBarColor(DesignSystem.BG);getWindow().setNavigationBarColor(DesignSystem.BG);
            root.setSystemUiVisibility(dark?0:View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        }
        LinearLayout search=DesignSystem.horizontal(this);addressBar=search;search.setPadding(dp(8),dp(4),dp(8),dp(4));
        search.setBackgroundColor(DesignSystem.SURFACE);
        site=control("Site",this::showSiteInfo);site.setMinWidth(dp(48));site.setMinHeight(dp(48));site.setFocusable(true);
        site.setPadding(dp(7),dp(2),dp(7),dp(2));
        search.addView(site,new LinearLayout.LayoutParams(-2,-2));
        homeSearchIcon=browserGlyph("search",DesignSystem.PURPLE);
        homeSearchIcon.setVisibility(View.GONE);
        // The decorative lens and whitespace use the same real editor. Never
        // let an empty start-page affordance submit a search or open a site.
        search.setOnClickListener(v->{BrowserTab t=current();
            if(t!=null&&!t.rendererRecovery&&t.failure==null&&START.equals(t.pageUrl))focusSearch();});
        search.setFocusable(false);search.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        search.addView(homeSearchIcon,new LinearLayout.LayoutParams(dp(28),dp(24)));
        // Exactly one leading action while editing: cancel the draft,
        // rather than keeping site information beside a narrow URL field.
        addressCancel=iconButton("back","Cancel address editing",this::cancelAddressEdit);
        addressCancel.setVisibility(View.GONE);
        search.addView(addressCancel,new LinearLayout.LayoutParams(dp(48),dp(48)));
        address=new EditText(this);address.setSingleLine(true);address.setTextSize(15);
        address.setSaveEnabled(false);address.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        address.setTextColor(DesignSystem.TEXT);address.setHintTextColor(DesignSystem.MUTED);
        address.setHint("Search or enter an address");address.setContentDescription("Address and search");
        address.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);
        address.setImeOptions(EditorInfo.IME_ACTION_GO);address.setPadding(dp(12),0,dp(12),0);address.setSelectAllOnFocus(true);
        address.setMinHeight(dp(48));address.setBackgroundColor(Color.TRANSPARENT);

        address.setOnKeyListener((view,key,event)->{
            if(key==KeyEvent.KEYCODE_ESCAPE&&event.getAction()==KeyEvent.ACTION_DOWN){
                cancelAddressEdit();return true;
            }
            return false;
        });
        address.setOnEditorActionListener((view,action,event)->{
            if(action==EditorInfo.IME_ACTION_GO||(event!=null&&event.getKeyCode()==KeyEvent.KEYCODE_ENTER&&event.getAction()==KeyEvent.ACTION_DOWN)){
                submitAddressEdit();return true;
            }return false;
        });
        LinearLayout.LayoutParams addressLp=new LinearLayout.LayoutParams(0,-2,1);
        addressLp.leftMargin=dp(4);search.addView(address,addressLp);
        // One contextual action replaces separate permanent Go and Reload buttons.
        addressAction=new FrameLayout(this);
        View go=iconButton("go","Open address or search",this::submitAddressEdit);
        reload=iconButton("reload","Reload current page",this::reloadCurrentPage);
        addressAction.addView(go,new FrameLayout.LayoutParams(-1,-1));
        addressAction.addView(reload,new FrameLayout.LayoutParams(-1,-1));
        go.setVisibility(View.GONE);
        search.addView(addressAction,new LinearLayout.LayoutParams(dp(48),dp(48)));
        address.setEllipsize(android.text.TextUtils.TruncateAt.END);
        address.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence value,int start,int count,int after){}
            public void onTextChanged(CharSequence value,int start,int before,int count){
                if(!updatingAddressText&&addressEditingTab!=null&&addressEditingTab==current()&&address.hasFocus())
                    addressEditingTab.addressDraft.edit(value.toString());
            }
            public void afterTextChanged(android.text.Editable value){}
        });
        address.setOnFocusChangeListener((view,focused)->{
            if(focused)beginAddressEdit(current());
            else endAddressFocus();
            go.setVisibility(focused?View.VISIBLE:View.GONE);
            reload.setVisibility(focused?View.GONE:View.VISIBLE);
            if(!focused&&status!=null)refreshToolbar();
        });
        add(root,search);
        progress=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);
        progress.setMax(100);progress.setVisibility(View.GONE);
        root.addView(progress,new LinearLayout.LayoutParams(-1,dp(2)));
        viewport=new FrameLayout(this);root.addView(viewport,new LinearLayout.LayoutParams(-1,0,1));
        navigation=DesignSystem.horizontal(this);navigation.setBackgroundColor(DesignSystem.SURFACE);
        navigation.setPadding(dp(4),dp(2),dp(4),dp(2));
        back=navButton("back","Back",()->{BrowserTab t=current();if(t!=null&&t.web.canGoBack())traverseHistory(t,-1);});
        navButton("home","Home",()->navigate(""));
        counter=navButton("tabs","Tabs",this::showTabSwitcher);
        navButton("more","Menu",this::showBrowserMenu);
        status=label("",12,DesignSystem.MUTED,false);
        status.setMaxLines(2);status.setEllipsize(android.text.TextUtils.TruncateAt.END);
        status.setPadding(dp(16),dp(7),dp(16),dp(7));
        status.setMinHeight(dp(48));status.setGravity(Gravity.CENTER_VERTICAL);
        DesignSystem.clickable(status,this,DesignSystem.SURFACE,DesignSystem.EDGE,10);
        status.setFocusable(true);
        status.setOnClickListener(v->{
            if(activeBrowser==this&&current()!=null&&!isFinishing()&&!isDestroyed())showProtectionDetails();
        });
        status.setVisibility(View.GONE);
        root.addView(status,root.indexOfChild(viewport),new LinearLayout.LayoutParams(-1,-2));
        failureBanner=DesignSystem.horizontal(this);failureBanner.setGravity(Gravity.CENTER_VERTICAL);
        failureBanner.setBackgroundColor(DesignSystem.SURFACE2);failureBanner.setPadding(dp(12),0,dp(6),0);
        failureText=label("",13,DesignSystem.TEXT,false);failureText.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        failureBanner.addView(failureText,new LinearLayout.LayoutParams(0,-2,1));
        failureAction=control("Retry",this::actOnNavigationFailure);
        failureAction.setMinHeight(dp(48));failureBanner.addView(failureAction,new LinearLayout.LayoutParams(-2,-2));
        failureBanner.setVisibility(View.GONE);
        root.addView(failureBanner,root.indexOfChild(viewport),new LinearLayout.LayoutParams(-1,-2));
        add(root,navigation);root.requestFocus();root.requestApplyInsets();

        ArrayList<String> restoredUrls=saved==null?null:saved.getStringArrayList("urls");
        if(restoredUrls==null)restorePersistedTabs();
        else{
            // Explicitly empty means no regular tabs remained. A missing
            // bundle entry instead falls back to the durable regular session.
            boolean hasRecovery=saved.containsKey("renderer_recovery");
            ArrayList<Integer> recovery=null;
            if(hasRecovery){
                try{recovery=saved.getIntegerArrayList("renderer_recovery");}
                catch(ClassCastException unreadable){/* Keep the saved page available for manual reopen. */}
            }
            int index=0;
            for(String url:restoredUrls){
                if(tabs.size()>=MAX_TABS)break;
                if(!restoreInitialTab(url,BrowserNavigationPolicy.bundleRecovery(hasRecovery,restoredUrls.size(),recovery,index)))return;
                index++;
            }
            if(tabs.size()==restoredUrls.size()&&saved.containsKey("renderer_incident_pending")){
                try{
                    List<?> incidents=saved.getIntegerArrayList("renderer_incident_pending");
                    if(incidents!=null&&incidents.size()==tabs.size()&&incidents.stream().allMatch(v->Integer.valueOf(0).equals(v)||Integer.valueOf(1).equals(v)))
                        for(int i=0;i<tabs.size();i++)
                            tabs.get(i).rendererIncidentPending=BrowserRendererEvidence.restorePending(tabs.get(i).manualCheckpoint,tabs.size(),incidents.size(),incidents.get(i),true);
                }catch(ClassCastException unreadable){/* Ambiguous provenance never claims renderer recovery. */}
            }
            if(!tabs.isEmpty()){
                int selected=Math.min(tabs.size()-1,Math.max(0,saved.getInt("current",0)));
                if(tabs.size()==restoredUrls.size()&&saved.containsKey("regular_desktop")){
                    try{restoreDesktopLayouts(saved.getIntegerArrayList("regular_desktop"));}
                    catch(ClassCastException unreadable){/* Use the default mobile layout. */}
                }
                if(tabs.size()==restoredUrls.size()&&saved.containsKey("regular_selection")){
                    try{restoreRegularSelection(saved.getIntegerArrayList("regular_selection"),selected);}
                    catch(ClassCastException unreadable){/* Keep the selected tab without an inferred return order. */}
                }
                if(tabs.size()==restoredUrls.size()&&saved.containsKey("regular_groups")){
                    try{restoreTabGroups(saved.getStringArrayList("regular_groups"));}
                    catch(ClassCastException unreadable){/* Keep tabs ungrouped. */}
                }
                showTab(selected);
            }
        }
        if(interruptedRestore)return;
        // A reviewed search on cold launch owns the initial surface. Do not
        // first display and load a previous page or create a spare Home tab.
        if(saved==null)consumeAssistantSearch(getIntent());
        if(interruptedRestore)return;
        if(tabs.isEmpty()){
            if(!addInitialTab(START))return;
            showTab(0);
        }else if(current()==null)showTab(normalActiveIndex());
        loadHomeWallpaper();
    }
    @Override protected void onNewIntent(Intent incoming){
        super.onNewIntent(incoming);setIntent(incoming);
        consumeAssistantSearch(incoming);
        if(activeBrowser==this)consumePasswordCenterRequest();
    }
    private void consumeAssistantSearch(Intent incoming){
        if(incoming==null)return;
        String raw=incoming.getStringExtra("assistant_search_query");
        incoming.removeExtra("assistant_search_query");
        if(raw==null)return;
        if(normalWebsiteDataClearing){notice("Website data is being cleared. Start the search again when it finishes.");return;}
        try{
            String query=AssistantResearchPlan.query(raw);
            if(tabs.size()>=MAX_TABS){notice("Close a tab before starting the reviewed search");return;}
            // Search terms are encoded as query data even if they look like a URL.
            String url=searchPrefix()+java.net.URLEncoder.encode(query,java.nio.charset.StandardCharsets.UTF_8);
            if(!BrowserNavigationPolicy.isWeb(url))throw new IllegalArgumentException("invalid_search_provider");
            if(current()==null){
                // Restored pages are still deferred. An unavailable search
                // surface must not fall through to loading a previous page.
                if(!addInitialTab(url))return;
            }else addTab(url);
            showTab(tabs.size()-1);
        }catch(IllegalArgumentException invalid){notice("Reviewed search terms were invalid");}
    }

    private String safeAddress(String raw) {
        return BrowserNavigationPolicy.resolve(raw,searchPrefix());
    }

    private BrowserTab current() {
        return active >= 0 && active < tabs.size() ? tabs.get(active) : null;
    }
    private void newTab() {
        if(tabs.size() >= MAX_TABS) { notice("Close a tab before opening another"); return; }
        addTab(START);
        showTab(tabs.size()-1);
    }
    private void newPrivateTab(){
        if(tabs.size()>=MAX_TABS){notice("Close a tab first");return;}
        if(!BrowserPrivateProfiles.supported()){notice("This WebView cannot isolate and clear private profiles");return;}
        String profile=BrowserPrivateProfiles.newName();
        try{addTab(START,true,profile);showTab(tabs.size()-1);}
        catch(RuntimeException failure){notice("Private profile could not be opened");}
        finally{BrowserPrivateProfiles.dropUnopened(profile);}
    }
    private boolean namedIdentity(BrowserTab tab){return tab!=null&&BrowserIdentityProfiles.named(tab.privateProfile);}
    private String identityLabel(BrowserTab tab){
        if(!namedIdentity(tab))return "";
        BrowserIdentityProfiles.Identity named=BrowserIdentityProfiles.current(browserPrefs,tab.privateProfile);
        return named==null?"Unavailable identity":named.label();
    }
    private void newIdentityTab(String profile){
        if(tabs.size()>=MAX_TABS){notice("Close a tab first.");return;}
        if(!BrowserIdentityProfiles.supported()||BrowserIdentityProfiles.current(browserPrefs,profile)==null){
            notice("Named identity is unavailable. No default profile was opened.");return;
        }
        try{addTab(START,true,profile);showTab(tabs.size()-1);}
        catch(RuntimeException unavailable){notice("The isolated identity could not be opened. No default profile was opened.");}
    }
    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> identityTabs(String profile){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> result=new java.util.LinkedHashMap<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))for(BrowserTab tab:browser.tabs)
            if(profile.equals(tab.privateProfile))result.computeIfAbsent(browser,ignored->new ArrayList<>()).add(tab);
        return result;
    }
    private void showBrowserIdentities(){
        if(isFinishing()||isDestroyed())return;
        BrowserIdentityProfiles.cleanPending(this,browserPrefs);
        OwnerWorkspace page=new OwnerWorkspace(this,"Site identities");
        page.add(page.body,page.text("Persistent separate WebView sign-ins and website storage. Normal Browser history, the shared credential vault and research pins are not used in an identity. Private tabs remain disposable and separate.",14,DesignSystem.MUTED,false));
        page.heading("Named identities");
        boolean supported=BrowserIdentityProfiles.supported();
        if(!supported)page.add(page.body,page.text("This WebView provider cannot isolate and clear named profiles. Update Android System WebView. No default-profile fallback is permitted; retained identity deletion remains available.",14,DesignSystem.WARNING,false));
        java.util.List<BrowserIdentityProfiles.Identity> identities=BrowserIdentityProfiles.list(browserPrefs);
        for(var identity:identities){
            int opened=identityTabs(identity.name()).values().stream().mapToInt(List::size).sum();
            page.row("shield",identity.label(),opened+" open tab(s) · separate retained site storage",()->{
                page.dialog.dismiss();showIdentityWorkspace(identity);
            });
        }
        if(identities.isEmpty())page.add(page.body,page.text("No named identities yet.",14,DesignSystem.MUTED,false));
        if(supported){
            page.row("plus","Create identity","Choose a name; sign in only on the sites you open",()->{
                page.dialog.dismiss();
                EditText title=new EditText(this);title.setSingleLine(true);title.setHint("Identity name");title.setSaveEnabled(false);
                AlertDialog editor=new AlertDialog.Builder(this).setTitle("Create separate site identity")
                    .setMessage("Sites opened here use their own WebView cookies and site storage. Other identities and private tabs remain unchanged.")
                    .setView(title).setNegativeButton("Cancel",(d,w)->showBrowserIdentities()).setPositiveButton("Create",null).show();
                editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
                    try{var identity=BrowserIdentityProfiles.create(browserPrefs,title.getText().toString());
                        editor.dismiss();newIdentityTab(identity.name());}
                    catch(Exception invalid){title.setError(invalid.getMessage()==null?"Identity unavailable":invalid.getMessage());}
                });
            });
        }
        int pending=BrowserIdentityProfiles.pendingCount(browserPrefs);
        if(pending>0)page.add(page.body,page.text(pending+" retired identity cleanup(s) pending provider confirmation. These cannot reopen.",13,DesignSystem.MUTED,false));
        page.row("globe","Normal Browser","Open an ordinary tab instead",()->{page.dialog.dismiss();newTab();});
        page.row("shield","Private tab","Open a separate disposable private session",()->{page.dialog.dismiss();newPrivateTab();});
        page.show();
    }
    private void showIdentityWorkspace(BrowserIdentityProfiles.Identity identity){
        if(!identity.equals(BrowserIdentityProfiles.current(browserPrefs,identity.name()))){notice("Original identity changed.");showBrowserIdentities();return;}
        OwnerWorkspace page=new OwnerWorkspace(this,identity.label());
        page.add(page.body,page.text("This named identity retains its own site storage after its tabs close. It does not import normal sign-in, autofill or shared history.",14,DesignSystem.MUTED,false));
        page.heading("Open pages");
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed=identityTabs(identity.name());
        for(BrowserTab tab:reviewed.getOrDefault(this,java.util.List.of())){
            String name=tab.committedUrl==null||START.equals(tab.pageUrl)?"Identity home":entryHost(tab.pageUrl);
            page.row("globe",name,"Open the already loaded identity tab",()->{
                if(!identity.equals(BrowserIdentityProfiles.current(browserPrefs,identity.name()))||!tabs.contains(tab)||!identity.name().equals(tab.privateProfile)){
                    page.dialog.dismiss();notice("The identity tab changed.");return;}
                page.dialog.dismiss();showTab(tabs.indexOf(tab));
            });
        }
        page.row("plus","New identity tab","Reuse only this identity’s WebView profile",()->{page.dialog.dismiss();newIdentityTab(identity.name());});
        page.heading("Manage identity");
        boolean thirdParty=BrowserIdentityProfiles.thirdPartyRequested(this,identity.name());
        page.row("shield","Third-party cookies · "+(thirdParty?"Allowed":"Blocked"),
            "This identity’s view policy only; existing cookies are not cleared",()->{
                page.dialog.dismiss();confirmIdentityCookies(identity,reviewed,thirdParty);
            });
        int count=reviewed.values().stream().mapToInt(List::size).sum();
        if(count>0)page.row("storage","Close identity tabs","Keep separate website storage and sign-in",()->{
            page.dialog.dismiss();new AlertDialog.Builder(this).setTitle("Close "+count+" identity tabs?")
                .setMessage("Close only "+identity.label()+" tabs. Unsaved page work may be lost; its site storage is retained.")
                .setNegativeButton("Cancel",null).setPositiveButton("Close tabs",(d,w)->{
                    if(!identity.equals(BrowserIdentityProfiles.current(browserPrefs,identity.name()))||!reviewed.equals(identityTabs(identity.name()))){notice("Identity tabs changed. Review again.");return;}
                    boolean closed=true;for(var owner:reviewed.entrySet())if(!owner.getKey().retireSiteGrantTabs(owner.getValue()))closed=false;
                    notice(closed?"Identity tabs closed. Its site storage was kept.":"Some identity views could not be closed.");showBrowserIdentities();
                }).show();
        });
        page.row("shield","Delete identity and site data","Retire this exact identity, not normal or private storage",()->{
            page.dialog.dismiss();confirmIdentityDeletion(identity,reviewed,count);
        });
        page.topAction("Back",()->{page.dialog.dismiss();showBrowserIdentities();});page.show();
    }
    private void confirmIdentityCookies(BrowserIdentityProfiles.Identity identity,
            java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed,boolean prior){
        new AlertDialog.Builder(this).setTitle(prior?"Block identity third-party cookies?":"Allow identity third-party cookies?")
            .setMessage("Change the per-WebView policy only for "+identity.label()+". Normal Browser, private tabs and other identities are unchanged. Existing site cookies are not removed. If restoring a failed provider change cannot be confirmed, close this identity’s tabs to prevent an unknown policy.")
            .setNegativeButton("Cancel",null).setPositiveButton(prior?"Block":"Allow",(d,w)->{
                if(!identity.equals(BrowserIdentityProfiles.current(browserPrefs,identity.name()))||!reviewed.equals(identityTabs(identity.name()))||
                    BrowserIdentityProfiles.thirdPartyRequested(this,identity.name())!=prior){notice("Identity or its view policy changed.");return;}
                java.util.Map<WebView,Boolean> previous=new java.util.IdentityHashMap<>();
                for(var entry:reviewed.entrySet())for(BrowserTab tab:entry.getValue()){
                    Boolean value=BrowserIdentityProfiles.thirdPartyCookies(tab.web,identity.name());
                    if(value==null){notice("Identity cookie policy unavailable. Nothing was changed.");return;}previous.put(tab.web,value);
                }
                boolean applied=true;for(WebView view:previous.keySet())if(!BrowserIdentityProfiles.applyThirdPartyCookies(view,identity.name(),!prior)){applied=false;break;}
                SharedPreferences prefs=BrowserIdentityProfiles.permissions(this,identity.name());
                if(applied)applied=prefs.edit().putBoolean(BrowserIdentityProfiles.THIRD_PARTY,!prior).commit();
                if(!applied){
                    boolean restored=prefs.edit().putBoolean(BrowserIdentityProfiles.THIRD_PARTY,prior).commit();
                    for(var view:previous.entrySet())if(!BrowserIdentityProfiles.applyThirdPartyCookies(view.getKey(),identity.name(),view.getValue()))restored=false;
                    if(!restored)for(var owner:reviewed.entrySet())owner.getKey().retireSiteGrantTabs(owner.getValue());
                    notice(restored?"Identity cookie change could not be saved; previous policy restored.":"Identity cookie policy unconfirmed; its reviewed tabs were retired where possible.");
                }else notice(prior?"Identity third-party cookies blocked.":"Identity third-party cookies allowed.");
                showIdentityWorkspace(identity);
            }).show();
    }
    private void confirmIdentityDeletion(BrowserIdentityProfiles.Identity identity,
            java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed,int count){
        new AlertDialog.Builder(this).setTitle("Delete "+identity.label()+"?")
            .setMessage("Close its "+count+" reviewed tabs and erase only this named identity’s cookies and website data. This may remove its sign-ins and unsaved site work. Normal Browser, other named identities, disposable private tabs and already saved downloads are not cleared.")
            .setNegativeButton("Cancel",null).setPositiveButton("Delete identity",(d,w)->{
                if(!identity.equals(BrowserIdentityProfiles.current(browserPrefs,identity.name()))||!reviewed.equals(identityTabs(identity.name()))||websiteDataSaveInFlight()){
                    notice("Identity tabs or a file operation changed. Review again.");return;}
                if(!BrowserIdentityProfiles.retire(browserPrefs,identity)){notice("Identity deletion could not be saved. Do not assume its data was erased.");return;}
                boolean closed=true;for(var owner:reviewed.entrySet())if(!owner.getKey().retireSiteGrantTabs(owner.getValue()))closed=false;
                if(!closed||!identityTabs(identity.name()).isEmpty()){notice("Identity retired, but some view cleanup was unconfirmed. Provider deletion remains pending.");return;}
                notice("Identity retired. Provider data deletion is being checked.");
                BrowserIdentityProfiles.purge(this,browserPrefs,identity.name(),()->{
                    if(!isFinishing()&&!isDestroyed())notice("Provider confirmed this identity’s website data wipe; profile-name cleanup may complete later.");
                });
                showBrowserIdentities();
            }).show();
    }
    private void addTab(String url){addTab(url,true,null);}
    /** A restored URL is an already admitted destination, not a new search.
     * Defer network loading until the owner actually selects this tab. */
    private BrowserTab restoreTab(String stored,boolean rendererRecovery){
        String url=BrowserNavigationPolicy.sessionUrl(stored);
        addTab(url,false,null);
        BrowserTab tab=tabs.get(tabs.size()-1);
        tab.savedUrl=url;tab.completedRestoreUrl=url;
        tab.rendererRecovery=rendererRecovery;
        tab.manualCheckpoint=rendererRecovery;
        tab.restorePending=!rendererRecovery&&!START.equals(url);
        return tab;
    }
    private void addTab(String url,boolean load,String privateProfile) {
        WebView view=new WebView(this);
        boolean attached=false,ready=false;
        try{
            if(privateProfile!=null){
                if(BrowserIdentityProfiles.named(privateProfile))BrowserIdentityProfiles.attach(view,browserPrefs,privateProfile);
                else BrowserPrivateProfiles.attach(view,privateProfile);
                attached=true;
            }
            installTab(view,url,load,privateProfile);
            ready=true;
        }finally{
            if(!ready){
                tabs.removeIf(candidate->candidate.web==view);
                workerShield.detach(view,privateProfile);
                try{view.destroy();}finally{
                    if(attached)try{
                        if(BrowserIdentityProfiles.named(privateProfile))BrowserIdentityProfiles.released(privateProfile);
                        else BrowserPrivateProfiles.released(privateProfile,()->{});
                    }catch(RuntimeException ignored){}
                }
            }
        }
    }
    private void installTab(WebView view,String url,boolean load,String privateProfile){
        if(privateProfile!=null){
            if(BrowserIdentityProfiles.named(privateProfile)&&!BrowserIdentityProfiles.applyThirdPartyCookies(view,privateProfile,
                BrowserIdentityProfiles.thirdPartyRequested(this,privateProfile)))
                throw new IllegalStateException("Named identity cookie policy unavailable");
            view.setSaveEnabled(false);view.setSaveFromParentEnabled(false);
            view.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS);
        }else if(!BrowserThirdPartyCookies.apply(view,BrowserThirdPartyCookies.requested(browserPrefs))){
            // An unconfirmed normal-cookie preference must not silently
            // begin a new web session with a different policy.
            throw new IllegalStateException("Regular WebView cookie preference unavailable");
        }
        // Match native chrome during a new document's initial paint. Sites
        // still supply their own document backgrounds and rendered colors.
        view.setBackgroundColor(DesignSystem.BG);
        WebSettings s = view.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        if(BrowserIdentityProfiles.named(privateProfile))
            s.setGeolocationEnabled(!BrowserIdentityProfiles.permissions(this,privateProfile).getBoolean("block_site_location_v1",true));
        else s.setGeolocationEnabled(privateProfile==null&&!locationBlocked());
        s.setAllowFileAccess(false);
        s.setAllowContentAccess(false);
        s.setJavaScriptCanOpenWindowsAutomatically(false);
        s.setSupportMultipleWindows(true);
        s.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        if(Build.VERSION.SDK_INT >= 26) s.setSafeBrowsingEnabled(true);
        s.setBuiltInZoomControls(true);
        s.setDisplayZoomControls(false);
        BrowserTab tab = new BrowserTab(view,privateProfile);
        tab.pageUrl=url;
        // A new native tap or key press distinguishes an owner's next
        // interaction from a script repeatedly reopening its own dialogs.
        view.setOnTouchListener((v,event)->{
            if(event.getActionMasked()==android.view.MotionEvent.ACTION_DOWN)tab.scriptDialogs.userInteraction();
            return false;
        });
        view.setOnKeyListener((v,key,event)->{
            if(event.getAction()==KeyEvent.ACTION_DOWN)tab.scriptDialogs.userInteraction();
            return false;
        });
        view.setWebViewClient(new WebViewClient() {
            @Override public boolean shouldOverrideUrlLoading(WebView web, WebResourceRequest request) {
                if(BrowserIdentityProfiles.retired(tab.privateProfile))return true;
                if(tab.privateProfile==null&&normalWebsiteDataClearing&&!START.equals(request.getUrl().toString()))return true;
                if(web==tab.web&&request.isForMainFrame()){
                    if(denyInitialPopup(tab,request))return true;
                    // WebView can create a provisional blank document before
                    // the target arrives. Allow only this armed child's blank.
                    if(tab.popupStart!=null&&tab.popupStart.pending()&&START.equals(request.getUrl().toString()))return false;
                }
                if(TorRoutePolicy.onionHost(request.getUrl().toString())){
                    String onion=TorRoutePolicy.onionAddress(request.getUrl().toString());
                    if(onion!=null&&request.isForMainFrame()&&request.hasGesture()&&current()==tab)openEmbeddedTor(onion);
                    return true;
                }
                if(!BrowserNavigationPolicy.isWeb(request.getUrl().toString()))return true;
                // Prevent automatic advertising/popunder navigation, never all
                // cross-origin redirects (legitimate OAuth would be broken).
                if(request.isForMainFrame()&&!request.hasGesture() &&
                   protection.blocks(request.getUrl().toString(),tab.pageUrl)) {
                    tab.blocked.incrementAndGet();
                    return true;
                }
                return false;
            }
            @Override public WebResourceResponse shouldInterceptRequest(
                    WebView web,WebResourceRequest request) {
                if(BrowserIdentityProfiles.retired(tab.privateProfile)||tab.privateProfile==null&&normalWebsiteDataClearing)
                    return new WebResourceResponse("text/plain","UTF-8",new java.io.ByteArrayInputStream(new byte[0]));
                if(TorRoutePolicy.onionHost(request.getUrl().toString()))return new WebResourceResponse("text/plain","UTF-8",new java.io.ByteArrayInputStream(new byte[0]));
                WebResourceResponse denied=protection.intercept(request,tab.pageUrl,tab.committedUrl);
                if(denied!=null)tab.blocked.incrementAndGet();
                return denied;
            }
            @Override public void onPageStarted(WebView web,String url,
                    android.graphics.Bitmap icon) {
                if(!tabs.contains(tab))return;
                fullscreenMedia.end(tab);
                cancelFileUploadFor(tab);
                cancelScriptDialogFor(tab);tab.scriptDialogs.newDocument();
                cancelOfflineCaptureFor(tab);
                if(tab.popupStart!=null&&!tab.popupStart.started(url,tab.navigationEpoch))tab.popupStart=null;
                tab.navigationEpoch++;
                protection.invalidateCosmetic(web);
                if(pendingSiteRequest!=null&&pendingSiteRequest.tab==tab)finishSiteRequest(false);
                tab.siteGrants.clear();
                tab.committedUrl=null;
                tab.title.clear();
                tab.historyVisitKey=null;
                tab.visitPending=false;
                tab.failure=null;
                tab.preview=null;tab.previewUrl=null;
                tab.pageUrl=url;
                if(START.equals(url)){tab.savedUrl=START;tab.completedRestoreUrl=START;tab.manualCheckpoint=false;tab.rendererIncidentPending=false;}
                applyNavigationFailure(tab,tab.failures.start(url,android.os.SystemClock.elapsedRealtime()));
                tab.blocked.set(0);
                if(current()==tab){
                    if(!START.equals(url)&&tab.web.getParent()!=viewport)showTab(active);
                    else if(START.equals(url)&&tab.web.getParent()==viewport)showTab(active);
                    refreshToolbar();
                }
            }
            @Override public boolean onRenderProcessGone(WebView web,android.webkit.RenderProcessGoneDetail detail){
                return retireFailedRenderer(tab,web,detail);
            }
            @Override public void onReceivedSslError(WebView web, SslErrorHandler handler, SslError error) {
                handler.cancel();
                if(error!=null)recordFailedNavigation(tab,error.getUrl(),null,
                    BrowserNavigationPolicy.FailureKind.CERTIFICATE,0);
            }
            @Override public void doUpdateVisitedHistory(WebView web,String url,boolean reload){
                if(reload||url==null||!tabs.contains(tab))return;
                if(commitHistoryNavigation(tab,web,url))return;
                // A history callback may precede the WebView's URL/history
                // snapshot within one UI turn. Recheck once, but never let
                // it cross a new load, a failure, or a more recent commit.
                long epoch=tab.navigationEpoch;
                web.post(()->{if(tab.navigationEpoch==epoch)commitHistoryNavigation(tab,web,url);});
            }
            @Override public void onPageCommitVisible(WebView web,String url){
                if(tabs.contains(tab)&&BrowserNavigationPolicy.isWeb(url)&&url.equals(web.getUrl())){
                    tab.pageUrl=url;
                    applyNavigationFailure(tab,tab.failures.commit(url,android.os.SystemClock.elapsedRealtime()));
                    if(url.equals(tab.failedUrl()))return;
                    if(!url.equals(tab.committedUrl))commitNewBrowserLocation(tab,url);
                    protection.applyCosmetic(web,url);
                    if(current()==tab)refreshToolbar();
                    persistTabs();
                }
            }
            @Override public void onReceivedError(WebView web,WebResourceRequest request,android.webkit.WebResourceError error){
                if(request.isForMainFrame())recordFailedNavigation(tab,request.getUrl().toString(),request.getMethod(),
                    webFailureKind(error.getErrorCode()),0);
            }
            @Override public void onReceivedHttpError(WebView web,WebResourceRequest request,WebResourceResponse error){
                if(request.isForMainFrame())recordFailedNavigation(tab,request.getUrl().toString(),request.getMethod(),
                    BrowserNavigationPolicy.FailureKind.HTTP,error.getStatusCode());
            }
            @Override public void onPageFinished(WebView web, String url) {
                if(!tabs.contains(tab)||!url.equals(web.getUrl()))return;
                if(!url.equals(tab.pageUrl)&&url.equals(currentHistoryUrl(web))){
                    BrowserNavigationPolicy.NavigationFailure pending=tab.failures.commit(url,android.os.SystemClock.elapsedRealtime());
                    if(pending!=null){tab.pageUrl=url;applyNavigationFailure(tab,pending);}
                }
                if(!url.equals(tab.pageUrl)&&!commitHistoryNavigation(tab,web,url))return;
                applyNavigationFailure(tab,tab.failures.finish(url,android.os.SystemClock.elapsedRealtime()));
                // Cached or same-document navigations can finish without a
                // new visual-commit callback. Require the exact WebView
                // history entry and a nonfailed main document before saving.
                if(tab.committedUrl==null&&url.equals(tab.pageUrl)&&BrowserNavigationPolicy.isWeb(url)&&!url.equals(tab.failedUrl())){
                    if(url.equals(currentHistoryUrl(web)))commitNewBrowserLocation(tab,url);
                }
                protection.applyCosmetic(web,url);
                if(namedIdentity(tab))BrowserIdentityProfiles.flush(tab.privateProfile);
                if(tab.privateProfile==null){
                    flushRegularCookies();
                    if(tab.visitPending&&tab.failure==null&&url.equals(tab.committedUrl))
                        observeHistoryTitle(tab,web,url);
                    rememberCommittedPage(tab);
                    updateExistingVisitTitle(tab,tab.title.forPage(url,null));
                    rememberBookmarkIcon(tab);
                }
                if(current()==tab) refreshToolbar();
                refreshTabs();persistTabs();
            }
        });
        view.setWebChromeClient(new WebChromeClient() {
            @Override public boolean onJsAlert(WebView web,String url,String message,android.webkit.JsResult result){
                return reviewScriptDialog(tab,web,url,message,null,result,0);
            }
            @Override public boolean onJsConfirm(WebView web,String url,String message,android.webkit.JsResult result){
                return reviewScriptDialog(tab,web,url,message,null,result,1);
            }
            @Override public boolean onJsPrompt(WebView web,String url,String message,String initial,android.webkit.JsPromptResult result){
                return reviewScriptDialog(tab,web,url,message,initial,result,2);
            }
            @Override public boolean onShowFileChooser(WebView web,android.webkit.ValueCallback<Uri[]> callback,
                    WebChromeClient.FileChooserParams parameters){
                return reviewFileUpload(tab,web,callback,parameters);
            }
            @Override public void onShowCustomView(View media,WebChromeClient.CustomViewCallback callback){
                fullscreenMedia.show(tab,root,media,callback,
                    current()==tab&&activeBrowser==BrowserActivity.this&&tabs.contains(tab)&&
                    tab.web.getParent()==viewport&&currentCommittedPageLink()!=null&&
                    (tab.privateProfile!=null||!normalWebsiteDataClearing));
            }
            @Override public void onShowCustomView(View media,int requestedOrientation,WebChromeClient.CustomViewCallback callback){
                // Keep Android's current orientation policy. The embedded
                // media view fills the actual current window.
                onShowCustomView(media,callback);
            }
            @Override public void onHideCustomView(){fullscreenMedia.end(tab);}
            @Override public boolean onCreateWindow(WebView web,boolean isDialog,
                    boolean isUserGesture,android.os.Message resultMsg) {
                boolean shieldActive=protection.isEnabled()&&!protection.isAllowedSite(tab.pageUrl);
                boolean committedOpener=BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.pageUrl)&&
                    tab.committedUrl.equals(web.getUrl());
                boolean scriptedAllowed=committedOpener&&tab.privateProfile==null&&protection.scriptedPopupAllowed(tab.committedUrl);
                WebView.HitTestResult hit=web.getHitTestResult();
                String clickedLink=null;
                if(committedOpener&&hit!=null&&(hit.getType()==WebView.HitTestResult.SRC_ANCHOR_TYPE||
                    hit.getType()==WebView.HitTestResult.SRC_IMAGE_ANCHOR_TYPE)&&
                    BrowserNavigationPolicy.isWeb(hit.getExtra()))clickedLink=hit.getExtra();
                if(!BrowserNavigationPolicy.allowPopupIntent(isUserGesture,current()==tab&&tab.web.getParent()==viewport,
                    tabs.size()<MAX_TABS,shieldActive,scriptedAllowed,clickedLink)){
                    tab.popups.incrementAndGet();
                    if(current()==tab)notice("Popup blocked");
                    return false;
                }
                if(!(resultMsg.obj instanceof WebView.WebViewTransport))return false;
                try{addTab(START,false,tab.privateProfile);}catch(RuntimeException failure){notice("New window unavailable");return false;}
                BrowserTab child=tabs.get(tabs.size()-1);
                child.popup=true;child.group=tab.group;
                child.popupLinkedDestination=shieldActive&&!scriptedAllowed?clickedLink:null;
                child.popupOpener=new java.lang.ref.WeakReference<>(tab);
                ((WebView.WebViewTransport)resultMsg.obj).setWebView(child.web);
                child.popupStart=BrowserNavigationPolicy.PopupStart.from(tab.committedUrl,tab.pageUrl,
                    tab.navigationEpoch,child.navigationEpoch);
                resultMsg.sendToTarget();
                showTab(tabs.size()-1);
                return true;
            }
            @Override public void onPermissionRequest(android.webkit.PermissionRequest request){
                runOnUiThread(()->requestMediaPermission(tab,request));
            }
            @Override public void onPermissionRequestCanceled(android.webkit.PermissionRequest request){
                runOnUiThread(()->{
                    SiteRequest pending=pendingSiteRequest;
                    if(pending!=null&&pending.media==request)clearSitePrompt(pending);
                });
            }
            @Override public void onGeolocationPermissionsShowPrompt(String origin,android.webkit.GeolocationPermissions.Callback callback){
                runOnUiThread(()->requestLocationPermission(tab,origin,callback));
            }
            @Override public void onGeolocationPermissionsHidePrompt(){
                runOnUiThread(()->{
                    SiteRequest pending=pendingSiteRequest;
                    if(pending!=null&&pending.tab==tab&&pending.location!=null)clearSitePrompt(pending);
                });
            }
            @Override public void onCloseWindow(WebView web){if(tab.popup&&tabs.contains(tab))closeTab(tabs.indexOf(tab));}
            @Override public void onProgressChanged(WebView web, int amount) {
                if(current()==tab&&web==tab.web)refreshPageProgress(tab);
            }
            @Override public void onReceivedIcon(WebView web,android.graphics.Bitmap icon){
                if(tabs.contains(tab)&&tab.privateProfile==null&&icon!=null&&BrowserNavigationPolicy.sameDocument(tab.committedUrl,web.getUrl()))rememberBookmarkIcon(tab);
            }
            @Override public void onReceivedTitle(WebView web, String title) {
                if(!tabs.contains(tab)||web!=tab.web||tab.failure!=null)return;
                // An unavailable title is not a confirmed title removal.
                String location,live;
                try{location=web.getUrl();live=web.getTitle();}
                catch(RuntimeException unavailable){return;}
                if(!tab.title.observe(location,title,live))return;
                // A confirmed cleared title must also remove the old search
                // label from History. Use the same fallback as a first visit.
                updateExistingVisitTitle(tab,tab.title.forPage(tab.committedUrl,tab.committedUrl));
                refreshTabs();
            }
        });
        view.setDownloadListener((address,agent,disposition,type,size) -> {
            if(current()!=tab||tab.web.getParent()!=viewport)return;
            if(address!=null&&address.startsWith("blob:"))reviewBlobDownload(tab,address,disposition,type,size);
            else confirmDownload(address,agent,disposition,type,size,tab.privateProfile!=null);
        });
        // An inline image or linked file is not necessarily marked as an
        // attachment by the site. Native WebView hit testing exposes those
        // owner-selected resources without scraping the whole document.
        view.setOnLongClickListener(ignored->offerSelectedPageDownload(tab));
        tabs.add(tab);
        workerShield.attach(view,privateProfile,()->tab.committedUrl,tab.blocked::incrementAndGet);
        if(load)view.loadUrl(url);
    }
    private static android.webkit.WebHistoryItem currentHistoryItem(WebView web){
        android.webkit.WebBackForwardList list=web.copyBackForwardList();
        return list==null?null:list.getCurrentItem();
    }
    private static String currentHistoryUrl(WebView web){
        // A missing snapshot cannot confirm a cached or same-document move.
        try{
            android.webkit.WebHistoryItem item=currentHistoryItem(web);
            return item==null?null:item.getUrl();
        }catch(RuntimeException unavailable){return null;}
    }
    private static void observeHistoryTitle(BrowserTab tab,WebView web,String url){
        // The location is already confirmed. Missing optional title evidence
        // must not erase a verified label or interrupt the restore checkpoint.
        String recorded,live;
        try{
            android.webkit.WebHistoryItem item=currentHistoryItem(web);
            if(item==null||!url.equals(item.getUrl()))return;
            recorded=item.getTitle();live=web.getTitle();
        }catch(RuntimeException unavailable){return;}
        tab.title.observe(url,recorded,live);
    }
    private void refreshBackAction(BrowserTab tab){
        boolean enabled;
        try{enabled=tab.web.canGoBack();}
        catch(RuntimeException unavailable){enabled=false;}
        if(current()!=tab)return;
        back.setEnabled(enabled);
        back.setAlpha(enabled?1f:0.4f);
    }
    private boolean commitHistoryNavigation(BrowserTab tab,WebView web,String url){
        if(!tabs.contains(tab)||tab.committedUrl==null||!BrowserNavigationPolicy.confirmsHistoryNavigation(
            tab.committedUrl,url,web.getUrl(),currentHistoryUrl(web),tab.failedUrl(),false))return false;
        if(url.equals(tab.committedUrl)){
            // Same-address history entries can change the cursor without a
            // page finish. Update Back only; this is not a new saved visit.
            if(current()==tab&&web==tab.web)refreshBackAction(tab);
            return true;
        }
        tab.preview=null;tab.previewUrl=null;
        // A page can change its chapter or query before its first load
        // finishes. Update the address now, but keep the previous restore
        // point until completion. Already-finished pages need no new load.
        boolean awaitingFinish=tab.visitPending;
        commitNewBrowserLocation(tab,url);
        if(!awaitingFinish)rememberCommittedPage(tab);
        protection.applyCosmetic(web,url);
        if(current()==tab)refreshToolbar();
        persistTabs();
        return true;
    }
    private void commitNewBrowserLocation(BrowserTab tab,String url){
        cancelBlobDownloadFor(tab);
        SiteRequest pending=pendingSiteRequest;
        if(pending!=null&&pending.tab==tab)finishSiteRequest(pending,false);
        tab.navigationEpoch++;
        tab.committedUrl=url;tab.pageUrl=url;
        tab.priorSavedUrl=tab.savedUrl;
        tab.priorCompletedRestoreUrl=tab.completedRestoreUrl;
        tab.priorManualCheckpoint=tab.manualCheckpoint;
        tab.priorRendererIncidentPending=tab.rendererIncidentPending;
        tab.savedUrl=BrowserNavigationPolicy.committedSessionUrl(url,tab.committedUrl,tab.failedUrl());
        tab.historyVisitKey=null;
        tab.visitPending=tab.privateProfile==null;
    }
    private static BrowserNavigationPolicy.FailureKind webFailureKind(int code){
        switch(code){
            case WebViewClient.ERROR_FAILED_SSL_HANDSHAKE: return BrowserNavigationPolicy.FailureKind.CERTIFICATE;
            case WebViewClient.ERROR_HOST_LOOKUP: return BrowserNavigationPolicy.FailureKind.DNS;
            case WebViewClient.ERROR_CONNECT: case WebViewClient.ERROR_IO: return BrowserNavigationPolicy.FailureKind.NETWORK;
            case WebViewClient.ERROR_TIMEOUT: return BrowserNavigationPolicy.FailureKind.TIMEOUT;
            default: return BrowserNavigationPolicy.FailureKind.OTHER;
        }
    }
    private void recordFailedNavigation(BrowserTab tab,String failed,String method,BrowserNavigationPolicy.FailureKind kind,int status){
        if(!tabs.contains(tab))return;
        applyNavigationFailure(tab,tab.failures.response(tab.pageUrl,failed,method,kind,status,android.os.SystemClock.elapsedRealtime()));
    }
    private void applyNavigationFailure(BrowserTab tab,BrowserNavigationPolicy.NavigationFailure evidence){
        if(evidence==null||!evidence.url.equals(tab.pageUrl))return;
        // WebView may report a second generic load failure after we cancel a
        // bad certificate. Preserve the observed certificate block.
        if(tab.failure!=null&&tab.failure.kind==BrowserNavigationPolicy.FailureKind.CERTIFICATE)return;
        tab.navigationEpoch++;
        tab.failure=evidence;
        tab.preview=null;tab.previewUrl=null;
        // A failed attempt never overwrites the last accepted restore point.
        // If a terminal error arrived after the provisional visual commit,
        // roll back that route while leaving the failure visible in this tab.
        if(evidence.url.equals(tab.committedUrl))tab.savedUrl=tab.priorSavedUrl;
        if(evidence.url.equals(tab.committedUrl)&&!tab.visitPending&&safeSessionUrl(evidence.url).equals(tab.completedRestoreUrl)){
            tab.completedRestoreUrl=tab.priorCompletedRestoreUrl;
            tab.manualCheckpoint=tab.priorManualCheckpoint;
            if(!tab.rendererIncidentPending&&tab.priorRendererIncidentPending&&tab.privateProfile==null)
                ControlEventJournal.write(this,"browser_renderer_recovery_failure","webview_renderer","failed","completion_invalidated",0);
            tab.rendererIncidentPending=tab.priorRendererIncidentPending;
        }
        tab.committedUrl=null;
        tab.title.clear();
        tab.historyVisitKey=null;
        tab.visitPending=false;
        persistTabs();
        if(current()==tab)refreshToolbar();
    }
    private void actOnNavigationFailure(){
        BrowserTab tab=current();
        if(tab==null||tab.failure==null)return;
        BrowserNavigationPolicy.NavigationFailure failure=tab.failure;
        if(!failure.retryable){focusSearch();return;}
        if(failure.url.equals(tab.pageUrl))navigateResolved(failure.url);
    }
    private void showNavigationFailure(BrowserTab tab){
        BrowserNavigationPolicy.NavigationFailure failure=tab.failure;
        if(failure==null){failureBanner.setVisibility(View.GONE);return;}
        String message=failure.message(),action=failure.retryable?"Retry":"Edit address";
        if(!message.contentEquals(failureText.getText()))failureText.setText(message);
        if(!action.contentEquals(failureAction.getText()))failureAction.setText(action);
        failureBanner.setVisibility(View.VISIBLE);
    }
    private void refreshPageProgress(BrowserTab tab){
        if(tab.rendererRecovery||tab.failure!=null||START.equals(tab.pageUrl)||tab.web.getParent()!=viewport){
            progress.setVisibility(View.GONE);return;
        }
        // A background load can advance or finish without another callback
        // after selection. Read only the WebView attached to this surface.
        int amount=tab.web.getProgress();
        progress.setProgress(amount);
        progress.setVisibility(amount>=100?View.GONE:View.VISIBLE);
    }
    private void showTab(int index) {
        if(index<0||index>=tabs.size()) return;
        BrowserTab target=tabs.get(index);
        if(normalWebsiteDataClearing&&target.privateProfile==null&&!START.equals(target.pageUrl)){
            notice("Website data is being cleared. Choose the tab again when it finishes.");return;
        }
        BrowserTab before=current();
        // Choosing the visible tab again (including after Add link) is a
        // chrome refresh, not a reason to interrupt an attached WebView.
        boolean keepMounted=before!=null&&before==tabs.get(index)&&!before.rendererRecovery&&
            !before.restorePending&&!START.equals(before.pageUrl)&&before.web.getParent()==viewport;
        if(before!=null&&before!=tabs.get(index)&&pendingSiteRequest!=null)finishSiteRequest(false);
        if(before!=null&&!keepMounted) {
            fullscreenMedia.end(before);
            if(before!=tabs.get(index)){cancelFileUploadFor(before);cancelScriptDialogFor(before);cancelOfflineCaptureFor(before);}
            if(before!=tabs.get(index))captureTabPreview(before);
            if(before.web.getParent()==viewport)viewport.removeView(before.web);
            before.web.onPause();
        }
        if(!keepMounted)viewport.removeAllViews();
        active=index;
        BrowserTab selected=current();
        if(selected.privateProfile==null){
            regularSelectionOrder.remove(selected);
            regularSelectionOrder.add(selected);
        }
        if(before!=selected)leaveAddressEdit();
        if(selected.rendererRecovery){
            attachAddressToPage();
            viewport.addView(createRendererRecovery(selected),new FrameLayout.LayoutParams(-1,-1));
        }else if(START.equals(selected.pageUrl)){
            viewport.addView(createNativeHome(),new FrameLayout.LayoutParams(-1,-1));
        }else{
            attachAddressToPage();
            if(!keepMounted){
                if(selected.web.getParent()!=null)
                    ((android.view.ViewGroup)selected.web.getParent()).removeView(selected.web);
                viewport.addView(selected.web,new FrameLayout.LayoutParams(-1,-1));
                selected.web.onResume();
            }
            if(selected.restorePending){
                selected.restorePending=false;
                if(selected.desktop)applyViewportMode(selected);
                selected.web.loadUrl(selected.savedUrl);
            }else if(selected.committedUrl!=null){
                protection.applyCosmetic(selected.web,selected.committedUrl);
            }
        }
        refreshToolbar();
        refreshTabs();
        persistTabs();
    }
    private boolean rendererRefreshQueued,rendererVisibleSurfaceNeedsRefresh;
    private int rendererRecoveryIndex;
    /** A dead Android WebView cannot be resumed or navigated. Retire only
     * the view named by this callback; Android reports each affected view. */
    private boolean retireFailedRenderer(BrowserTab tab,WebView web,android.webkit.RenderProcessGoneDetail detail){
        int index=tabs.indexOf(tab);
        if(index<0||web!=tab.web)return true;
        String observedReason=BrowserRendererEvidence.exitReason(detail==null?null:detail.didCrash());
        fullscreenMedia.end(tab);
        cancelFileUploadFor(tab);cancelScriptDialogFor(tab);cancelOfflineCaptureFor(tab);
        boolean selected=current()==tab;
        int selection=regularSelectionOrder.indexOf(tab);
        tab.committedUrl=null;
        tab.navigationEpoch++;
        if(pendingSiteRequest!=null&&pendingSiteRequest.tab==tab){
            try{finishSiteRequest(false);}
            catch(RuntimeException deadRequest){android.util.Log.w("ControlBrowser","Stopped tab permission request already ended");}
        }
        tab.siteGrants.clear();
        tab.grantedDeviceOrigins.clear();
        protection.invalidateCosmetic(web);
        workerShield.detach(web,tab.privateProfile);
        if(web.getParent() instanceof android.view.ViewGroup)
            ((android.view.ViewGroup)web.getParent()).removeView(web);
        boolean stopAddressEditor=addressEditingTab==tab;
        if(stopAddressEditor)endAddressFocus();
        tabs.remove(index);
        regularSelectionOrder.remove(tab);
        try{web.destroy();}
        catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Stopped renderer cleanup unavailable");}
        finally{releasePrivate(tab);}

        boolean replaced=false;
        if(tab.privateProfile==null&&!isFinishing()&&!isDestroyed()){
            try{
                // No WebView history, form body, pending URL or app session
                // is exported from a dead renderer. No load in restoreTab.
                BrowserTab replacement=restoreTab(tab.completedRestoreUrl,true);
                tabs.remove(tabs.size()-1);tabs.add(index,replacement);
                replacement.desktop=tab.desktop;replacement.group=tab.group;
                replacement.rendererIncidentPending=true;
                if(tab.addressDraft.typed()!=null){
                    replacement.addressDraft.edit(tab.addressDraft.typed());
                    replacement.addressDraft.selection(tab.addressDraft.start(),tab.addressDraft.end());
                }
                if(selection>=0)regularSelectionOrder.add(selection,replacement);
                replaced=true;
            }catch(RuntimeException unavailable){
                notice("The browser could not recreate a stopped tab");
            }
        }else if(selected&&tab.privateProfile!=null&&!isFinishing()){
            notice(namedIdentity(tab)?"An identity tab closed when its renderer stopped; its profile was not cleared.":"A private tab closed when its renderer stopped");
        }
        if(!replaced&&index<active)active--;
        if(selected){
            rendererVisibleSurfaceNeedsRefresh=true;
            rendererRecoveryIndex=index;
            active=replaced?index:-1;
        }
        if(stopAddressEditor)leaveAddressEdit();
        // One ordinary affected view callback is an observation, not an
        // independently identified renderer process. Never retain private-tab
        // incidents or URLs, cookies, form contents, titles, or raw messages.
        if(tab.privateProfile==null)ControlEventJournal.write(this,"browser_renderer_view_failure",
            "webview_renderer","failed",observedReason,0);
        persistTabs();
        if(rendererRefreshQueued||isFinishing()||isDestroyed())return true;
        rendererRefreshQueued=true;
        // Don't resume a sibling here: it might receive its own renderer
        // death callback in this dispatch. Rebuild the visible surface later.
        new Handler(Looper.getMainLooper()).post(()->{
            rendererRefreshQueued=false;
            if(isFinishing()||isDestroyed())return;
            boolean rebuild=rendererVisibleSurfaceNeedsRefresh;
            rendererVisibleSurfaceNeedsRefresh=false;
            if(tabs.isEmpty()){showHomeAfterFinalRetirement();return;}
            if(rebuild||current()==null||viewport.getChildCount()==0){
                int neighbor=Math.max(0,Math.min(rendererRecoveryIndex,tabs.size()-1));
                showTab(current()!=null?active:preferViewedTab(neighbor));
            }else refreshTabs();
        });
        return true;
    }
    private View createRendererRecovery(BrowserTab tab){
        LinearLayout surface=DesignSystem.vertical(this);
        surface.setPadding(dp(20),dp(20),dp(20),dp(20));surface.setGravity(Gravity.CENTER_VERTICAL);
        LinearLayout card=DesignSystem.card(this);
        TextView heading=label("This tab was not reloaded",23,DesignSystem.TEXT,true);
        heading.setAccessibilityHeading(true);add(card,heading);
        boolean recoverable=!START.equals(tab.completedRestoreUrl);
        add(card,label(recoverable?"You can reopen the last completed page. In-progress work was not retried.":
            "There is no saved page to reopen. In-progress work was not retried.",14,DesignSystem.MUTED,false));
        if(recoverable)add(card,browserAction("refresh","Reopen saved page",tab.completedRestoreUrl,
            ()->reopenAfterRendererFailure(tab)));
        add(card,browserAction("home","Return to Browser Home",null,()->{
            if(current()==tab&&tab.rendererRecovery)navigateResolved(START);
        }));
        add(surface,card);return surface;
    }
    private boolean denyInitialPopup(BrowserTab child,WebResourceRequest request){
        BrowserNavigationPolicy.PopupStart start=child.popupStart;
        if(start==null)return false;
        // A second callback replaces any deferred close for the first. Never
        // close a different tab, an owner-entered navigation or a later page.
        BrowserTab opener=child.popupOpener==null?null:child.popupOpener.get();
        if(opener==null||!tabs.contains(opener)||!tabs.contains(child)||
            !java.util.Objects.equals(opener.privateProfile,child.privateProfile)){
            child.popupStart=null;return false;
        }
        String url=request.getUrl().toString();
        String source=start.take(url,request.isRedirect(),opener.committedUrl,opener.pageUrl,
            opener.navigationEpoch,child.navigationEpoch);
        boolean unrelated=source!=null&&child.popupLinkedDestination!=null&&
            !BrowserNavigationPolicy.samePopupDestination(child.popupLinkedDestination,url);
        if(source==null||!"GET".equals(request.getMethod())||
            (!unrelated&&!protection.blocksInitialPopup(url,source,request.getRequestHeaders()))){
            if(!start.pending())child.popupStart=null;
            return false;
        }
        opener.popups.incrementAndGet();
        long epoch=child.navigationEpoch;
        new Handler(Looper.getMainLooper()).post(()->{
            if(isFinishing()||isDestroyed()||child.popupStart!=start||child.navigationEpoch!=epoch||
                child.committedUrl!=null)return;
            int index=tabs.indexOf(child);
            if(index>=0){
                boolean visible=current()==child;
                closeTab(index);
                if(visible)notice("Ad popup blocked");
            }
        });
        return true;
    }
    private void reopenAfterRendererFailure(BrowserTab tab){
        if(current()!=tab||!tab.rendererRecovery||START.equals(tab.completedRestoreUrl))return;
        navigateResolved(tab.completedRestoreUrl);
    }
    private void closeTab(int index) {
        if(index<0||index>=tabs.size())return;
        BrowserTab selected=current(),removed=tabs.get(index);
        removeTabView(removed);
        if(tabs.isEmpty()){showHomeAfterFinalRetirement();return;}
        if(selected!=removed&&tabs.contains(selected)){
            active=tabs.indexOf(selected);
            refreshTabs();persistTabs();return;
        }
        int next=Math.min(index,tabs.size()-1);
        // Windows are appended, not necessarily beside their opener. Return
        // to that exact live tab, never an old slot or a same-URL replacement.
        if(selected==removed&&removed.popupOpener!=null){
            BrowserTab opener=removed.popupOpener.get();
            int parent=opener==null?-1:tabs.indexOf(opener);
            if(parent>=0)next=parent;
        }
        if(selected==removed)next=preferViewedTab(next);
        active=-1;leaveAddressEdit();showTab(next);
    }
    private void showHomeAfterFinalRetirement(){
        active=-1;
        try{addTab(START);}
        catch(RuntimeException unavailable){
            // The final tab is already retired. A failed Home allocation
            // must not resurrect its saved URL on the next launch.
            persistTabs();
            notice("No tabs remain. Browser Home could not open. Reopen Browser to retry.");
            finish();return;
        }
        showTab(0);
    }
    // Both closing a tab and failing to recreate its renderer can leave a
    // deferred page in the vacated slot. After all retirements, prefer a
    // known selection over starting that unrelated page solely by position.
    private int preferViewedTab(int neighbor){
        if(!tabs.get(neighbor).restorePending||regularSelectionOrder.isEmpty())return neighbor;
        BrowserTab previous=regularSelectionOrder.get(regularSelectionOrder.size()-1);
        int index=tabs.indexOf(previous);
        return index>=0?index:neighbor;
    }
    /** Retire an exact authorized view without selecting another tab or
     * implicitly loading a deferred location between batch removals. */
    private void removeTabView(BrowserTab removed){
        fullscreenMedia.end(removed);
        cancelFileUploadFor(removed);cancelScriptDialogFor(removed);cancelOfflineCaptureFor(removed);
        if(pendingSiteRequest!=null&&pendingSiteRequest.tab==removed)finishSiteRequest(false);
        if(addressEditingTab==removed)endAddressFocus();
        viewport.removeView(removed.web);
        tabs.remove(removed);
        regularSelectionOrder.remove(removed);
        workerShield.detach(removed.web,removed.privateProfile);
        removed.committedUrl=null;
        removed.grantedDeviceOrigins.clear();removed.siteGrants.clear();
        removed.preview=null;removed.previewUrl=null;
        protection.invalidateCosmetic(removed.web);
        try{removed.web.stopLoading();}
        finally{try{removed.web.destroy();}finally{releasePrivate(removed);}}
    }
    private void refreshTabs(){
        if(counter!=null){
            counter.setText("Tabs · "+tabs.size());
            counter.setContentDescription(tabs.size()==1?"Show 1 open tab":"Show "+tabs.size()+" open tabs");
        }
    }
    private void captureTabPreview(BrowserTab tab){
        if(tab==null||tab.privateProfile!=null||tab.rendererRecovery||tab!=current()||
            viewport.getWidth()<1||viewport.getHeight()<1)return;
        boolean home=START.equals(tab.pageUrl);
        if(home&&(address.hasFocus()||homePreviewNeedsRebuild)||!home&&START.equals(safeSessionUrl(tab.committedUrl)))return;
        if(!home&&(!BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())||
            tab.web.getParent()!=viewport||!tab.pageUrl.equals(tab.committedUrl)))return;
        try{
            int w=viewport.getWidth(),h=viewport.getHeight();
            float factor=Math.min(240f/w,360f/h);
            android.graphics.Bitmap image=android.graphics.Bitmap.createBitmap(Math.max(1,Math.round(w*factor)),Math.max(1,Math.round(h*factor)),android.graphics.Bitmap.Config.ARGB_8888);
            android.graphics.Canvas canvas=new android.graphics.Canvas(image);canvas.scale(factor,factor);
            viewport.draw(canvas);
            // Do not display an empty compositor surface as an actual preview.
            int first=image.getPixel(0,0);boolean variation=false;
            for(int y=0;y<image.getHeight()&&!variation;y+=Math.max(1,image.getHeight()/20))
                for(int x=0;x<image.getWidth();x+=Math.max(1,image.getWidth()/20))
                    if(image.getPixel(x,y)!=first){variation=true;break;}
            if(variation){tab.preview=image;tab.previewUrl=tab.pageUrl;}
            else{image.recycle();tab.preview=null;tab.previewUrl=null;}
        }catch(RuntimeException unavailable){tab.preview=null;tab.previewUrl=null;}
    }
    private void invalidateHomePreviews(){
        // All Home tabs use about:blank. A URL match cannot distinguish
        // a screenshot with old shortcuts or wallpaper from the current UI.
        // Do not recapture a still-mounted stale grid before its next rebuild.
        homePreviewNeedsRebuild=true;
        for(BrowserTab tab:tabs)if(START.equals(tab.previewUrl)){
            tab.preview=null;tab.previewUrl=null;
        }
    }
    private void showTabSwitcher(){
        BrowserTab tab=current();if(tab!=null)captureTabPreview(tab);
        if(namedIdentity(tab)){showBrowserIdentities();return;}
        showTabSwitcher(tab!=null&&tab.privateProfile!=null);
    }
    private void showTabSwitcher(boolean privateMode){
        showTabSwitcher(privateMode,0);
    }
    private void showTabSwitcher(boolean privateMode,int returnY){
        boolean dark=(getResources().getConfiguration().uiMode&android.content.res.Configuration.UI_MODE_NIGHT_MASK)==android.content.res.Configuration.UI_MODE_NIGHT_YES;
        android.app.Dialog dialog=new android.app.Dialog(this,dark?android.R.style.Theme_Material_NoActionBar:android.R.style.Theme_Material_Light_NoActionBar);
        LinearLayout page=DesignSystem.vertical(this);page.setBackgroundColor(DesignSystem.BG);
        page.setPadding(dp(14),dp(12),dp(14),dp(10));
        LinearLayout top=DesignSystem.horizontal(this);TextView heading=label("Tabs",24,DesignSystem.TEXT,true);
        top.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
        top.addView(control("Done",dialog::dismiss),new LinearLayout.LayoutParams(-2,dp(48)));add(page,top);
        LinearLayout modes=DesignSystem.horizontal(this);
        int regularCount=0,privateCount=0;for(BrowserTab t:tabs){if(t.privateProfile==null)regularCount++;else if(!namedIdentity(t))privateCount++;}
        TextView regular=control("Normal · "+regularCount,()->{dialog.dismiss();showTabSwitcher(false);});
        TextView isolated=control("Private · "+privateCount,()->{dialog.dismiss();showTabSwitcher(true);});
        regular.setTextColor(privateMode?DesignSystem.MUTED:DesignSystem.TEAL);isolated.setTextColor(privateMode?DesignSystem.TEAL:DesignSystem.MUTED);
        regular.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,privateMode?0:DesignSystem.TEAL,12));
        isolated.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,privateMode?DesignSystem.TEAL:0,12));
        LinearLayout.LayoutParams left=new LinearLayout.LayoutParams(0,dp(46),1);left.rightMargin=dp(8);
        modes.addView(regular,left);modes.addView(isolated,new LinearLayout.LayoutParams(0,dp(46),1));
        modes.addView(control("Identities",()->{dialog.dismiss();showBrowserIdentities();}),new LinearLayout.LayoutParams(0,dp(46),1));
        LinearLayout.LayoutParams modeLp=new LinearLayout.LayoutParams(-1,-2);modeLp.topMargin=dp(12);modeLp.bottomMargin=dp(12);page.addView(modes,modeLp);
        // Closing a card rebuilds the grid. Restore its position once the
        // new rows have a height, letting ScrollView clamp a shorter grid.
        ScrollView scroll=new ScrollView(this){
            private int pendingY=returnY;
            @Override protected void onLayout(boolean changed,int left,int top,int right,int bottom){
                super.onLayout(changed,left,top,right,bottom);
                if(pendingY>0&&bottom>top){scrollTo(0,pendingY);pendingY=0;}
            }
        };
        LinearLayout grid=DesignSystem.vertical(this);scroll.addView(grid);
        page.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        int columns=getResources().getConfiguration().screenWidthDp>=600?3:2,shown=0;
        java.util.LinkedHashMap<String,List<BrowserTab>> sections=new java.util.LinkedHashMap<>();
        for(BrowserTab item:tabs)if(!namedIdentity(item)&&(item.privateProfile!=null)==privateMode)
            sections.computeIfAbsent(item.group,key->new ArrayList<>()).add(item);
        for(java.util.Map.Entry<String,List<BrowserTab>> section:sections.entrySet()){
            String group=section.getKey();
            if(sections.size()>1||!group.isEmpty()){
                LinearLayout header=DesignSystem.horizontal(this);header.setGravity(Gravity.CENTER_VERTICAL);
                TextView groupTitle=label(group.isEmpty()?"Ungrouped":group,16,DesignSystem.TEXT,true);
                groupTitle.setMaxLines(2);groupTitle.setEllipsize(android.text.TextUtils.TruncateAt.END);
                header.addView(groupTitle,new LinearLayout.LayoutParams(0,-2,1));
                if(!group.isEmpty())header.addView(control("Manage",()->manageTabGroup(dialog,scroll,privateMode,group)),new LinearLayout.LayoutParams(-2,dp(44)));
                add(grid,header);
            }
            LinearLayout row=null;
            int groupShown=0;
            for(BrowserTab item:section.getValue()){
            if(groupShown%columns==0){
                row=DesignSystem.horizontal(this);row.setGravity(Gravity.TOP);
                LinearLayout.LayoutParams rp=new LinearLayout.LayoutParams(-1,-2);rp.bottomMargin=dp(10);grid.addView(row,rp);
            }
            LinearLayout tile=DesignSystem.vertical(this);
            tile.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,item==current()?DesignSystem.TEAL:DesignSystem.EDGE,16));
            tile.setPadding(dp(7),dp(5),dp(7),dp(7));
            LinearLayout titleRow=DesignSystem.horizontal(this);
            String name=item.rendererRecovery?"Stopped tab":START.equals(item.pageUrl)?"Start page":
                item.title.forPage(item.committedUrl,entryHost(item.pageUrl));
            String subtitle=item.rendererRecovery?
                (START.equals(item.completedRestoreUrl)?"No saved page":entryHost(item.completedRestoreUrl)):
                (START.equals(item.pageUrl)?"New tab":entryHost(item.pageUrl));
            String description=item.rendererRecovery?name+", "+subtitle:name;
            TextView title=label(name,14,DesignSystem.TEXT,true);title.setMaxLines(1);title.setEllipsize(android.text.TextUtils.TruncateAt.END);
            titleRow.addView(title,new LinearLayout.LayoutParams(0,-2,1));
            TextView close=control("×",()->{
                if(!dialog.isShowing()||isFinishing()||isDestroyed())return;
                int index=tabs.indexOf(item),position=scroll.getScrollY();
                dialog.dismiss();if(index>=0)closeTab(index);
                if(!isFinishing()&&!isDestroyed())showTabSwitcher(privateMode,position);
            });close.setTextSize(21);close.setPadding(0,0,0,0);close.setContentDescription("Close "+description);
            titleRow.addView(close,new LinearLayout.LayoutParams(dp(44),dp(44)));add(tile,titleRow);
            FrameLayout preview=new FrameLayout(this);preview.setBackground(DesignSystem.shape(this,DesignSystem.BG,0,9));preview.setClipToOutline(true);
            if(!privateMode&&item.preview!=null&&!item.rendererRecovery&&item.pageUrl.equals(item.previewUrl)){
                android.widget.ImageView picture=new android.widget.ImageView(this);picture.setImageBitmap(item.preview);
                picture.setScaleType(android.widget.ImageView.ScaleType.CENTER_CROP);preview.addView(picture,new FrameLayout.LayoutParams(-1,-1));
            }else{
                LinearLayout fallback=DesignSystem.vertical(this);fallback.setGravity(Gravity.CENTER);fallback.setPadding(dp(8),0,dp(8),0);
                View glyph=privateMode?new DesignSystem.Icon(this,"shield",DesignSystem.PURPLE):START.equals(item.pageUrl)?new DesignSystem.AsterionMark(this):new DesignSystem.Icon(this,"globe",DesignSystem.MUTED);
                fallback.addView(glyph,new LinearLayout.LayoutParams(dp(38),dp(38)));
                TextView note=label(privateMode?"Private preview hidden":item.rendererRecovery?"View recovery options":
                    START.equals(item.pageUrl)?"Start page":item.restorePending?"Open to load":"Preview unavailable",11,DesignSystem.MUTED,false);
                note.setGravity(Gravity.CENTER);note.setPadding(0,dp(10),0,0);add(fallback,note);preview.addView(fallback,new FrameLayout.LayoutParams(-1,-1));
            }
            tile.addView(preview,new LinearLayout.LayoutParams(-1,dp(getResources().getConfiguration().orientation==android.content.res.Configuration.ORIENTATION_LANDSCAPE?132:188)));
            TextView domain=label(subtitle,11,DesignSystem.MUTED,false);
            domain.setMaxLines(1);domain.setEllipsize(android.text.TextUtils.TruncateAt.END);domain.setPadding(dp(3),dp(8),0,dp(3));add(tile,domain);
            Runnable open=()->{
                if(!dialog.isShowing()||isFinishing()||isDestroyed())return;
                int index=tabs.indexOf(item);dialog.dismiss();
                if(index>=0)showTab(index);
                else{
                    // A stopped renderer can replace the tab while this
                    // chooser is open. Never select its old position.
                    notice("This tab changed. Choose a tab again.");
                    showTabSwitcher(privateMode);
                }
            };
            preview.setOnClickListener(v->open.run());title.setOnClickListener(v->open.run());domain.setOnClickListener(v->open.run());
            preview.setFocusable(true);preview.setContentDescription("Open "+description);
            TextView groupAction=control(item.group.isEmpty()?"Group tab":"Move to group",()->chooseTabGroup(dialog,scroll,privateMode,item));
            groupAction.setContentDescription("Change group for "+description);groupAction.setTextSize(12);
            tile.addView(groupAction,new LinearLayout.LayoutParams(-1,dp(44)));
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,-2,1);if(groupShown%columns!=columns-1)lp.rightMargin=dp(10);
            row.addView(tile,lp);shown++;groupShown++;
            }
            if(row!=null&&groupShown%columns!=0)for(int n=groupShown%columns;n<columns;n++)row.addView(new View(this),new LinearLayout.LayoutParams(0,1,1));
        }
        if(shown==0){TextView empty=label(privateMode?"No private tabs":"No normal tabs",17,DesignSystem.MUTED,false);empty.setGravity(Gravity.CENTER);empty.setPadding(0,dp(40),0,0);add(grid,empty);}
        TextView plus=control(privateMode?"+ New private tab":"+ New tab",()->{dialog.dismiss();if(privateMode)newPrivateTab();else newTab();});
        plus.setTextColor(DesignSystem.TEAL);plus.setTextSize(16);add(page,plus);
        dialog.setContentView(page);dialog.show();
        if(dialog.getWindow()!=null){
            dialog.getWindow().setLayout(-1,-1);dialog.getWindow().setStatusBarColor(DesignSystem.BG);dialog.getWindow().setNavigationBarColor(DesignSystem.BG);
            if(!dark)dialog.getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        }
    }
    private boolean tabGroupTargetLive(android.app.Dialog switcher,boolean privateMode,BrowserTab item){
        return switcher.isShowing()&&!isFinishing()&&!isDestroyed()&&tabs.contains(item)&&!namedIdentity(item)&&(item.privateProfile!=null)==privateMode;
    }
    private List<String> tabGroupNames(boolean privateMode){
        java.util.LinkedHashSet<String> names=new java.util.LinkedHashSet<>();
        for(BrowserTab tab:tabs)if(!namedIdentity(tab)&&(tab.privateProfile!=null)==privateMode&&!tab.group.isEmpty())names.add(tab.group);
        return new ArrayList<>(names);
    }
    private void refreshGroupedTabs(android.app.Dialog switcher,ScrollView scroll,boolean privateMode){
        if(!switcher.isShowing()||isFinishing()||isDestroyed())return;
        persistTabs();int position=scroll.getScrollY();switcher.dismiss();showTabSwitcher(privateMode,position);
    }
    private void chooseTabGroup(android.app.Dialog switcher,ScrollView scroll,boolean privateMode,BrowserTab item){
        if(!tabGroupTargetLive(switcher,privateMode,item))return;
        List<String> names=tabGroupNames(privateMode);
        ArrayList<String> choices=new ArrayList<>();choices.add("Create group…");choices.add("Ungroup tab");
        for(String name:names)choices.add("Move to "+name);
        new AlertDialog.Builder(this).setTitle("Tab group").setItems(choices.toArray(new String[0]),(d,index)->{
            if(!tabGroupTargetLive(switcher,privateMode,item))return;
            if(index==0){
                editTabGroupName("Create tab group","",raw->{
                    if(!tabGroupTargetLive(switcher,privateMode,item))return "This tab changed. Reopen the tab switcher.";
                    String name=BrowserTabGroups.existingName(raw,tabGroupNames(privateMode));
                    if(name!=null)return "A group with this name exists. Choose it in Move to group.";
                    item.group=raw;refreshGroupedTabs(switcher,scroll,privateMode);return null;
                });return;
            }
            if(index==1)item.group="";
            else{
                String requested=names.get(index-2);
                if(!tabGroupNames(privateMode).contains(requested)){notice("This group changed. Reopen the tab switcher.");return;}
                item.group=requested;
            }
            refreshGroupedTabs(switcher,scroll,privateMode);
        }).setNegativeButton("Cancel",null).show();
    }
    private void manageTabGroup(android.app.Dialog switcher,ScrollView scroll,boolean privateMode,String group){
        if(!switcher.isShowing()||!tabGroupNames(privateMode).contains(group))return;
        new AlertDialog.Builder(this).setTitle(group).setItems(new String[]{"Rename group","Ungroup all tabs"},(d,index)->{
            if(!switcher.isShowing()||isFinishing()||isDestroyed()||!tabGroupNames(privateMode).contains(group))return;
            if(index==0)editTabGroupName("Rename tab group",group,raw->{
                if(!switcher.isShowing()||!tabGroupNames(privateMode).contains(group))return "This group changed. Reopen the tab switcher.";
                String existing=BrowserTabGroups.existingName(raw,tabGroupNames(privateMode));
                if(existing!=null&&!existing.equals(group))return "Another group has this name.";
                for(BrowserTab tab:tabs)if(!namedIdentity(tab)&&(tab.privateProfile!=null)==privateMode&&tab.group.equals(group))tab.group=raw;
                refreshGroupedTabs(switcher,scroll,privateMode);return null;
            });
            else{
                for(BrowserTab tab:tabs)if(!namedIdentity(tab)&&(tab.privateProfile!=null)==privateMode&&tab.group.equals(group))tab.group="";
                refreshGroupedTabs(switcher,scroll,privateMode);
            }
        }).setNegativeButton("Cancel",null).show();
    }
    private interface GroupNameChange{String apply(String name);}
    private void editTabGroupName(String title,String initial,GroupNameChange apply){
        EditText input=new EditText(this);input.setSingleLine(true);input.setText(initial);input.setSelectAllOnFocus(true);
        input.setHint("Group name");input.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        AlertDialog editor=new AlertDialog.Builder(this).setTitle(title).setView(input)
            .setPositiveButton("Save",null).setNegativeButton("Cancel",null).create();
        editor.setOnShowListener(ignored->editor.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            String name=BrowserTabGroups.validName(input.getText().toString());
            if(name==null){input.setError("Enter a name of 1–60 characters.");return;}
            String error=apply.apply(name);
            if(error==null)editor.dismiss();else input.setError(error);
        }));
        editor.show();
    }
    private void showSiteInfo(){
        BrowserTab t=current();
        if(t!=null&&t.rendererRecovery){notice("Use the recovery options on the page before viewing site information.");return;}
        String url=t==null?START:t.pageUrl;String scheme=Uri.parse(url).getScheme();
        String origin=START.equals(url)?"Home":("https".equalsIgnoreCase(scheme)?"HTTPS address":"HTTP address (not encrypted)");
        new AlertDialog.Builder(this).setTitle("Site information")
            .setMessage(origin+"\n"+(START.equals(url)?"":url+"\n")+status.getText())
            .setPositiveButton("Shields",(d,w)->showProtectionDetails())
            .setNeutralButton("Permissions",(d,w)->showSitePermissions()).setNegativeButton("Close",null).show();
    }
    private String addressEditorLocation(BrowserTab tab){
        if(tab.failure!=null)return tab.failure.url;
        if(tab.rendererRecovery)return tab.completedRestoreUrl;
        if(BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl()))return tab.committedUrl;
        return tab.pageUrl;
    }
    private void beginAddressEdit(BrowserTab tab){
        addressEditingTab=tab;
        refreshStartEntryChrome(tab);
        // Keep the address row reachable in a short IME-resized window.
        // On leaving the editor refreshToolbar restores the real shield state.
        if(status!=null)status.setVisibility(View.GONE);
        if(tab==null)return;
        BrowserNavigationPolicy.AddressDraft draft=tab.addressDraft;
        setAddressText(draft.display(addressEditorLocation(tab)));
        if(draft.typed()==null)address.selectAll();
        else address.setSelection(draft.start(),draft.end());
        requestAddressVisibility(tab);
    }
    private void requestAddressVisibility(BrowserTab tab){
        if(tab==null||addressBar==null)return;
        // The Home editor lives inside its own scrolling content. Request
        // the whole real editor row above the IME without recreating or
        // reparenting it (which could lose focus, selection or draft).
        addressBar.post(()->{
            if(current()!=tab||addressEditingTab!=tab||!address.hasFocus()||!addressBar.isAttachedToWindow())return;
            addressBar.requestRectangleOnScreen(new android.graphics.Rect(0,0,addressBar.getWidth(),addressBar.getHeight()),true);
        });
    }
    private void endAddressFocus(){
        BrowserTab edited=addressEditingTab;
        if(edited!=null){
            edited.addressDraft.selection(address.getSelectionStart(),address.getSelectionEnd());
            // Losing focus may itself be part of a tab switch or navigation.
            // Recheck the same Home after the current transition finishes.
            if(homePreviewNeedsRebuild&&edited.privateProfile==null&&START.equals(edited.pageUrl))
                root.post(()->{if(current()==edited)refreshHomeAppearance();});
        }
        addressEditingTab=null;
    }
    private void setAddressText(String value){
        if(value.contentEquals(address.getText()))return;
        updatingAddressText=true;
        try{address.setText(value);}
        finally{updatingAddressText=false;}
    }
    private void submitAddressEdit(){
        BrowserTab submitted=addressEditingTab;
        if(!address.hasFocus()||submitted==null||submitted!=current())return;
        String direct=submitted.addressDraft.typed();
        // Merely opening the exact URL for inspection is not an explicit
        // request to redispatch it, especially if the tab just navigated.
        if(direct==null){leaveAddressEdit();return;}
        if(navigate(direct)){submitted.addressDraft.clear();leaveAddressEdit();}
    }
    private void cancelAddressEdit(){
        BrowserTab edited=addressEditingTab;
        if(!address.hasFocus()||edited==null||edited!=current())return;
        edited.addressDraft.clear();leaveAddressEdit();
    }
    private void leaveAddressEdit(){
        if(address==null||root==null)return;
        address.clearFocus();root.requestFocus();
        android.view.inputmethod.InputMethodManager keyboard=(android.view.inputmethod.InputMethodManager)getSystemService(INPUT_METHOD_SERVICE);
        if(keyboard!=null)keyboard.hideSoftInputFromWindow(address.getWindowToken(),0);
    }
    private void reloadCurrentPage(){
        BrowserTab tab=current();
        if(tab!=null&&tab.rendererRecovery){reopenAfterRendererFailure(tab);return;}
        if(tab!=null&&tab.failure!=null){actOnNavigationFailure();return;}
        if(tab!=null&&!START.equals(tab.pageUrl)){
            tab.navigationEpoch++;tab.failures.prepare();leaveAddressEdit();tab.web.reload();
        }else focusSearch();
    }
    private void refreshReloadAction(BrowserTab tab){
        // Keep the shared control aligned with reloadCurrentPage. A stopped
        // tab may have no completed destination to reopen.
        boolean unavailable=tab.rendererRecovery&&START.equals(tab.completedRestoreUrl);
        String action="Reload current page";
        if(tab.rendererRecovery)action=unavailable?"No saved page to reopen":"Reopen saved page";
        else if(tab.failure!=null)action=tab.failure.retryable?"Retry page":"Edit address";
        else if(START.equals(tab.pageUrl))action="Search or enter an address";
        reload.setContentDescription(action);
        reload.setEnabled(!unavailable);
        reload.setAlpha(unavailable?0.4f:1f);
    }
    private void traverseHistory(BrowserTab tab,int step){
        tab.navigationEpoch++;tab.failures.prepare();leaveAddressEdit();tab.web.goBackOrForward(step);
    }
    private void refreshToolbar() {
        BrowserTab tab=current();
        if(tab==null) return;
        String url=tab.pageUrl;
        address.setHint("Search or enter an address");
        address.setImeOptions(EditorInfo.IME_ACTION_GO|(tab.privateProfile!=null?EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING:0));
        boolean committed=BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl());
        if(!address.hasFocus()){
            setAddressText(BrowserNavigationPolicy.compactAddress(committed?tab.committedUrl:url,committed));
            address.setSelection(0);
        }else if(addressEditingTab==tab&&tab.addressDraft.typed()==null){
            String reviewed=tab.addressDraft.display(addressEditorLocation(tab));
            if(!reviewed.contentEquals(address.getText())){
                boolean all=address.getSelectionStart()==0&&address.getSelectionEnd()==address.length();
                int start=Math.max(0,address.getSelectionStart()),end=Math.max(0,address.getSelectionEnd());
                setAddressText(reviewed);
                if(all)address.selectAll();
                else address.setSelection(Math.min(start,address.length()),Math.min(end,address.length()));
            }
        }
        refreshReloadAction(tab);
        showNavigationFailure(tab);
        refreshPageProgress(tab);
        site.setText(tab.rendererRecovery?"Stopped":namedIdentity(tab)?"Identity":tab.privateProfile!=null?"Private":(START.equals(url)?"Site":tab.failure!=null?"Failed":
            ("https".equalsIgnoreCase(Uri.parse(url).getScheme())?
              (committed&&tab.web.getCertificate()!=null?"HTTPS":"Loading"):"HTTP")));
        refreshStartEntryChrome(tab);
        if(Build.VERSION.SDK_INT>=30)site.setStateDescription(site.getText());
        site.setContentDescription("Site information and protection");
        refreshBackAction(tab);
        if(url!=null) {
            if(tab.privateProfile!=null){status.setText((namedIdentity(tab)?identityLabel(tab)+" · separate identity":"Isolated private profile")+" · "+tab.blocked.get()+" requests blocked");}
            else if(START.equals(url)){
                status.setText(providerName()+" search · "+
                    (protection.isEnabled()?"Shield on":"Shield off"));
            }else try {
                String domain=Uri.parse(url).getHost();
                status.setText((committed?"":"Page not yet verified · ")+domain+
                    " · "+tab.blocked.get()+" blocked"+
                    (protection.isEnabled()?"":" · Shield off"));
            }catch(Exception ignored){status.setText("Browser");}
        }
        // Healthy browsing has no extra status strip. Keep degraded shielding
        // visible, and expose normal details through Site information.
        boolean excepted=protection.isAllowedSite(url);
        status.setVisibility(!address.hasFocus()&&(!protection.isEnabled()||excepted||protection.preparing()||protection.limited())?
            View.VISIBLE:View.GONE);
        if(!protection.isEnabled())status.setText("Ad blocking is off · Tap for settings");
        else if(excepted)status.setText("Ads allowed on this site · Tap to change");
        else if(protection.preparing())status.setText("Preparing ad protection…");
        else if(protection.limited())status.setText("Limited ad protection · Tap for details");
        status.setContentDescription(status.getText()+", Open ad protection details");
    }
    private void openEmbeddedTor(String url){
        Intent intent=new Intent(this,TorActivity.class);
        if(url!=null)intent.putExtra("tor_url",url);
        startActivity(intent);
    }
    private void showTorOptions(){
        new AlertDialog.Builder(this).setTitle("IP and location protection")
            .setItems(new String[]{"Private web through Tor (no setup, restricted browsing)","Protect the whole phone","Official Tor options"},(d,choice)->{
                if(choice==0)openEmbeddedTor(null);
                else if(choice==1)startActivity(new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true));
                else ControlTorRoute.panel(this);
            }).setNegativeButton("Cancel",null).show();
    }
    private boolean navigate(String value) {
        if(current()==null)return false;
        if(normalWebsiteDataClearing&&current().privateProfile==null){
            notice("Website data is being cleared. Wait before opening another page.");return false;
        }
        String onion=TorRoutePolicy.onionAddress(value);
        if(onion!=null){openEmbeddedTor(onion);return true;}
        if(TorAddressPolicy.looksOnion(value)){notice("Invalid onion address; not sent to search");return false;}
        String url=safeAddress(value);
        if(START.equals(url)&&value!=null&&!value.trim().isEmpty()&&!START.equals(value.trim())){notice("Unsupported or invalid address");return false;}
        navigateResolved(url);return true;
    }
    /** Saved destinations never enter search interpretation or a remote/Windows action. */
    private void openSavedPage(String stored){
        String exact=safeSessionUrl(stored);
        if(START.equals(exact)||!exact.equals(stored)){notice("Saved address is unavailable; edit or revisit it");return;}
        navigateResolved(exact);
    }
    private void navigateResolved(String url){
        BrowserTab tab=current();if(tab==null)return;
        if(normalWebsiteDataClearing&&tab.privateProfile==null&&!START.equals(url)){
            notice("Website data is being cleared. Wait before opening another page.");return;
        }
        if(!START.equals(url)&&!BrowserNavigationPolicy.isWeb(url)){notice("Invalid destination");return;}
        if(pendingSiteRequest!=null)finishSiteRequest(false);
        cancelFileUploadFor(tab);cancelScriptDialogFor(tab);cancelOfflineCaptureFor(tab);
        tab.navigationEpoch++;
        tab.failures.prepare();
        if(BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())&&
            BrowserNavigationPolicy.fragmentOnlyNavigation(tab.committedUrl,url)){
            // Do not discard the accepted document before WebView has told
            // us whether it actually moved to the requested anchor.
            tab.web.loadUrl(url);leaveAddressEdit();return;
        }
        tab.committedUrl=null;
        tab.title.clear();
        tab.failure=null;
        tab.preview=null;tab.previewUrl=null;
        tab.restorePending=false;
        tab.rendererRecovery=false;
        tab.pageUrl=url;
        applyViewportMode(tab);
        if(START.equals(url)){
            tab.savedUrl=START;tab.completedRestoreUrl=START;tab.manualCheckpoint=false;tab.rendererIncidentPending=false;
            tab.web.stopLoading();tab.web.loadUrl(START);showTab(active);
        }else{
            attachAddressToPage();
            if(tab.web.getParent()!=viewport){
                viewport.removeAllViews();
                if(tab.web.getParent()!=null)((android.view.ViewGroup)tab.web.getParent()).removeView(tab.web);
                viewport.addView(tab.web,new FrameLayout.LayoutParams(-1,-1));tab.web.onResume();
            }tab.web.loadUrl(url);
        }
        leaveAddressEdit();
        refreshToolbar();persistTabs();
    }
    private static final class SiteRequest {
        final BrowserTab tab;
        final String origin,document,scope;
        final long epoch;
        final android.webkit.PermissionRequest media;
        final android.webkit.GeolocationPermissions.Callback location;
        final String[] androidPermissions,webResources;
        final String description;
        final java.util.Set<BrowserSitePermissionIndex.Device> devices;
        SiteRequest(BrowserTab t,String o,android.webkit.PermissionRequest m,
                android.webkit.GeolocationPermissions.Callback l,String[] p,String[] w,String d){
            tab=t;origin=o;document=t.committedUrl;epoch=t.navigationEpoch;
            scope=siteDeviceOrigin(o);
            media=m;location=l;androidPermissions=p;webResources=w;description=d;
            java.util.EnumSet<BrowserSitePermissionIndex.Device> requested=java.util.EnumSet.noneOf(BrowserSitePermissionIndex.Device.class);
            if(l!=null)requested.add(BrowserSitePermissionIndex.Device.LOCATION);
            if(w!=null)for(String resource:w){
                if(android.webkit.PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(resource))requested.add(BrowserSitePermissionIndex.Device.MICROPHONE);
                else if(android.webkit.PermissionRequest.RESOURCE_VIDEO_CAPTURE.equals(resource))requested.add(BrowserSitePermissionIndex.Device.CAMERA);
            }
            devices=java.util.Collections.unmodifiableSet(requested);
        }
    }
    private static String siteDeviceOrigin(String url){
        try{return BrowserNavigationPolicy.isWeb(url)?ControlPasswordVault.exactOrigin(url):null;}
        catch(IllegalArgumentException invalid){return null;}
    }
    private boolean siteDeviceBlocked(String origin){
        if(origin==null)return true;
        try{return browserPrefs.getBoolean("site_device_block:"+origin,false);}
        catch(ClassCastException corrupt){return true;}
    }
    private SharedPreferences requestSitePrefs(BrowserTab tab){
        return namedIdentity(tab)?BrowserIdentityProfiles.permissions(this,tab.privateProfile):browserPrefs;
    }
    private boolean siteRequestResourcesAllowed(SiteRequest request){
        try{return BrowserSitePermissionIndex.allowsRequest(requestSitePrefs(request.tab).getAll(),request.scope,request.devices);}
        catch(RuntimeException unavailable){return false;}
    }
    // Device consent scoped to the named identity, never an Autofill/vault
    // site identity. The public verifiedActiveHttpsOrigin() still refuses
    // every nondefault profile, preserving its old credential boundary.
    private String namedIdentityHttpsOrigin(BrowserTab tab){
        try{
            if(!namedIdentity(tab)||BrowserIdentityProfiles.current(browserPrefs,tab.privateProfile)==null||
                current()!=tab||activeBrowser!=this||tab.web.getParent()!=viewport||
                !BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl())||tab.web.getCertificate()==null)return null;
            return ControlPasswordVault.exactOrigin(tab.committedUrl);
        }catch(Exception invalid){return null;}
    }
    private boolean siteResourceBlocked(String origin,BrowserSitePermissionIndex.Device device){
        try{return BrowserSitePermissionIndex.resourceBlocked(browserPrefs.getAll(),origin,device);}
        catch(RuntimeException unavailable){return true;}
    }
    private boolean visibleSite(SiteRequest request){
        BrowserTab tab=request.tab;
        boolean foreground=current()==tab&&activeBrowser==this&&!isFinishing()&&!isDestroyed()&&tab.web.getParent()==viewport;
        boolean originAllowed=namedIdentity(tab)?
            ControlSecurityPolicy.canRequestBrowserPermission(request.origin,namedIdentityHttpsOrigin(tab),foreground):
            !siteDeviceBlocked(request.scope)&&ControlSecurityPolicy.canRequestBrowserPermission(request.origin,verifiedActiveHttpsOrigin(),foreground);
        return originAllowed&&siteRequestResourcesAllowed(request)&&!tab.rendererRecovery&&
            BrowserNavigationPolicy.samePermissionDocument(request.document,currentCommittedPageLink(),request.epoch,tab.navigationEpoch);
    }
    private void requestMediaPermission(BrowserTab tab,android.webkit.PermissionRequest request){
        if(request==null)return;
        java.util.LinkedHashSet<String> permissions=new java.util.LinkedHashSet<>();
        java.util.LinkedHashSet<String> names=new java.util.LinkedHashSet<>();
        String[] resources=request.getResources();
        if(resources==null||resources.length==0){request.deny();return;}
        for(String resource:resources){
            if(android.webkit.PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(resource)){
                permissions.add(android.Manifest.permission.RECORD_AUDIO);names.add("microphone");
            }else if(android.webkit.PermissionRequest.RESOURCE_VIDEO_CAPTURE.equals(resource)){
                permissions.add(android.Manifest.permission.CAMERA);names.add("camera");
            }else{request.deny();return;}
        }
        if(request.getOrigin()==null){request.deny();return;}
        beginSiteRequest(new SiteRequest(tab,request.getOrigin().toString(),request,null,
            permissions.toArray(new String[0]),resources.clone(),String.join(" and ",names)));
    }
    private boolean locationBlocked(){
        return browserPrefs.getBoolean("block_site_location_v1",true);
    }
    private boolean locationBlocked(BrowserTab tab){
        if(!namedIdentity(tab))return tab.privateProfile!=null||locationBlocked();
        try{return BrowserIdentityProfiles.current(browserPrefs,tab.privateProfile)==null||
            requestSitePrefs(tab).getBoolean("block_site_location_v1",true);}
        catch(RuntimeException invalid){return true;}
    }
    private void requestLocationPermission(BrowserTab tab,String origin,android.webkit.GeolocationPermissions.Callback callback){
        if(callback==null)return;
        if(!namedIdentity(tab)){
            if(locationBlocked()||tab.privateProfile!=null){callback.invoke(origin,false,false);return;}
        }else if(locationBlocked(tab)){callback.invoke(origin,false,false);return;}
        beginSiteRequest(new SiteRequest(tab,origin,null,callback,new String[]{
            android.Manifest.permission.ACCESS_COARSE_LOCATION,android.Manifest.permission.ACCESS_FINE_LOCATION},new String[0],"location"));
    }
    private boolean androidAllows(SiteRequest request){
        if(request.location!=null)return ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_COARSE_LOCATION)||
            ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_FINE_LOCATION);
        for(String permission:request.androidPermissions)
            if(!ControlSecurityPolicy.browserPermissionGranted(this,permission))return false;
        return true;
    }
    private void answerSiteRequest(SiteRequest request,boolean allowed){
        if(request.location!=null&&locationBlocked(request.tab))allowed=false;
        try{
            if(request.media!=null){
                if(allowed)request.media.grant(request.webResources);else request.media.deny();
            }else if(request.location!=null)request.location.invoke(request.origin,allowed,false);
            if(allowed){
                if(request.location!=null)rememberSiteGrant(request,"Location");
                else for(String resource:request.webResources){
                    if(android.webkit.PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(resource))rememberSiteGrant(request,"Microphone");
                    else if(android.webkit.PermissionRequest.RESOURCE_VIDEO_CAPTURE.equals(resource))rememberSiteGrant(request,"Camera");
                }
            }
        }catch(Exception invalid){notice("Site permission request expired");}
    }
    private void rememberSiteGrant(SiteRequest request,String device){
        request.tab.siteGrants.add(device);
        request.tab.grantedDeviceOrigins.computeIfAbsent(request.scope,ignored->new java.util.LinkedHashSet<>()).add(device);
    }
    private void beginSiteRequest(SiteRequest request){
        // Never allow a hidden tab, cross-origin frame, insecure page or a
        // second request to take over an already visible consent dialog.
        if(pendingSiteRequest!=null||androidPermissionInFlight!=null||!hasWindowFocus()||!visibleSite(request)){answerSiteRequest(request,false);return;}
        String display;
        try{display=ControlPasswordVault.exactOrigin(request.origin);}catch(Exception invalid){answerSiteRequest(request,false);return;}
        pendingSiteRequest=request;
        siteRequestDialog=new AlertDialog.Builder(this).setTitle("Site permission")
            .setMessage(display+" requests access to your "+request.description+".\n\nAllow for this page only?")
            .setPositiveButton("Allow once",(d,w)->{
                if(pendingSiteRequest!=request)return;
                if(!visibleSite(request)){finishSiteRequest(request,false);return;}
                if(androidAllows(request)){finishSiteRequest(request,true);return;}
                androidPermissionInFlight=request;
                try{requestPermissions(request.androidPermissions,SITE_PERMISSION_CODE);}
                catch(Exception denied){androidPermissionInFlight=null;finishSiteRequest(request,false);}
            }).setNegativeButton("Deny",(d,w)->finishSiteRequest(request,false))
            .setOnCancelListener(d->finishSiteRequest(request,false)).create();
        siteRequestDialog.show();
    }
    private boolean clearSitePrompt(SiteRequest request){
        if(request==null||pendingSiteRequest!=request)return false;
        pendingSiteRequest=null;
        AlertDialog dialog=siteRequestDialog;siteRequestDialog=null;
        if(dialog!=null&&dialog.isShowing())dialog.dismiss();
        return true;
    }
    private void finishSiteRequest(boolean grant){finishSiteRequest(pendingSiteRequest,grant);}
    private void finishSiteRequest(SiteRequest request,boolean grant){
        if(clearSitePrompt(request))answerSiteRequest(request,grant&&visibleSite(request)&&androidAllows(request));
    }
    @Override public void onRequestPermissionsResult(int code,String[] permissions,int[] results){
        super.onRequestPermissionsResult(code,permissions,results);
        if(code==SITE_PERMISSION_CODE){
            SiteRequest completed=androidPermissionInFlight;androidPermissionInFlight=null;
            if(completed!=null&&pendingSiteRequest==completed)
                finishSiteRequest(completed,BrowserNavigationPolicy.permissionResultAllows(completed.androidPermissions,
                    permissions,results,android.content.pm.PackageManager.PERMISSION_GRANTED,
                    android.content.pm.PackageManager.PERMISSION_DENIED,completed.location!=null));
        }
    }
    private void showSitePermissions(){
        BrowserTab tab=current();
        String url=currentCommittedPageLink();
        if(tab==null||url==null){notice("Open a page to review its permissions.");return;}
        long epoch=tab.navigationEpoch;
        if(namedIdentity(tab)){showNamedSitePermissions(tab,url,epoch);return;}
        String origin=siteDeviceOrigin(url),host=Uri.parse(url).getHost();
        OwnerWorkspace page=new OwnerWorkspace(this,"Site permissions");
        page.add(page.body,page.text(origin!=null?origin:host==null?"Current page":host,20,DesignSystem.TEXT,true));
        page.heading("Page decisions");
        if(tab.privateProfile!=null)
            page.add(page.body,page.text("Private tabs cannot request device access.",14,DesignSystem.MUTED,false));
        else if(tab.siteGrants.isEmpty())
            page.add(page.body,page.text("No access granted to this page.",14,DesignSystem.MUTED,false));
        else for(String grant:tab.siteGrants){
            page.add(page.body,page.text(grant+" · Previously approved here, not a usage indicator",14,DesignSystem.TEXT,true));
            page.gap(8);
        }
        if(tab.privateProfile==null&&origin!=null){
            boolean blocked=siteDeviceBlocked(origin);
            page.heading("This secure origin");
            page.row("shield",blocked?"Remove all-device block":"Block device requests from this site",
                blocked?"Individual blocks and each owner approval still apply":"Block camera, microphone and location requests",()->{
                    page.dialog.dismiss();
                    if(!sameSiteReview(tab,url,epoch)){notice("The page changed. Review permissions again.");return;}
                    if(blocked){
                        if(browserPrefs.edit().remove("site_device_block:"+origin).commit())
                            notice("All-device block removed. Individual blocks still apply; no access granted.");
                        else notice("Site setting could not be saved.");
                    }else confirmSiteDeviceBlock(tab,url,epoch,origin);
                });
        }
        if(tab.privateProfile==null&&origin!=null){
            addSiteResourceControls(page,origin,()->sameSiteReview(tab,url,epoch),()->{
                if(sameSiteReview(tab,url,epoch))showSitePermissions();else showSitePermissionCenter();
            });
        }
        if(tab.privateProfile==null)page.row("settings","All site permissions","Review and revoke access without reopening a site",()->{
            page.dialog.dismiss();showSitePermissionCenter();
        });
        page.heading("Android permissions");
        page.add(page.body,page.text("These device settings allow the browser to ask. They do not grant access to this site.",13,DesignSystem.MUTED,false));
        page.gap(10);
        addBrowserPermission(page,"Microphone",ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.RECORD_AUDIO));
        addBrowserPermission(page,"Camera",ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.CAMERA));
        addBrowserPermission(page,"Location",tab.privateProfile!=null?"Off in private tabs":locationBlocked()?"Blocked by Browser":
            ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_COARSE_LOCATION)||
            ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_FINE_LOCATION)?"Allowed":"Not granted");
        page.row("settings","Android app settings","Change permission grants on this phone",()->{
            page.dialog.dismiss();
            startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())));
        });
        page.heading("End this page’s access");
        page.row("shield","Close this site","Close its tab and stop its active access",()->{
            page.dialog.dismiss();
            if(current()!=tab||tab.navigationEpoch!=epoch||!url.equals(currentCommittedPageLink())){
                notice("The page changed. Review permissions again.");return;
            }
            closeTab(tabs.indexOf(tab));
        });
        page.show();
    }
    private boolean namedSiteReview(BrowserTab tab,String document,long epoch){
        return namedIdentity(tab)&&BrowserIdentityProfiles.current(browserPrefs,tab.privateProfile)!=null&&
            current()==tab&&activeBrowser==this&&!isFinishing()&&!isDestroyed()&&
            BrowserNavigationPolicy.samePermissionDocument(document,currentCommittedPageLink(),epoch,tab.navigationEpoch);
    }
    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> namedGrantHolders(String profile,String origin,String device){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> holders=new java.util.LinkedHashMap<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))for(BrowserTab tab:browser.tabs){
            if(!profile.equals(tab.privateProfile))continue;
            boolean granted=origin==null?tab.siteGrants.contains(device):
                tab.grantedDeviceOrigins.containsKey(origin)&&(device==null||tab.grantedDeviceOrigins.get(origin).contains(device));
            if(granted)holders.computeIfAbsent(browser,ignored->new ArrayList<>()).add(tab);
        }return holders;
    }
    private void showNamedSitePermissions(BrowserTab tab,String document,long epoch){
        if(!namedSiteReview(tab,document,epoch))return;
        String profile=tab.privateProfile,origin=siteDeviceOrigin(document);
        SharedPreferences policy=requestSitePrefs(tab);
        OwnerWorkspace page=new OwnerWorkspace(this,"Identity site permissions");
        page.add(page.body,page.text(identityLabel(tab)+" · "+(origin==null?"Secure origin unavailable":origin),18,DesignSystem.TEXT,true));
        page.add(page.body,page.text("Decisions apply only to this named identity. Android permission and a new visible-page approval still apply; no grant is stored permanently.",13,DesignSystem.MUTED,false));
        page.heading("Previously granted on this page");
        if(tab.siteGrants.isEmpty())page.add(page.body,page.text("No device access granted here.",14,DesignSystem.MUTED,false));
        else for(String grant:tab.siteGrants)page.add(page.body,page.text(grant+" · Previously approved here, not a usage indicator",14,DesignSystem.TEXT,false));
        if(origin!=null){
            page.heading("This identity and origin");
            for(BrowserSitePermissionIndex.Device device:BrowserSitePermissionIndex.Device.values()){
                boolean blocked=BrowserSitePermissionIndex.resourceBlocked(policy.getAll(),origin,device);
                page.row("shield",device.label+" · "+(blocked?"Blocked":device==BrowserSitePermissionIndex.Device.LOCATION&&locationBlocked(tab)?"Identity location requests off":"May request once"),
                    blocked?"Remove only this identity’s block":"Block only this device and secure origin",()->{
                        page.dialog.dismiss();if(!namedSiteReview(tab,document,epoch))return;
                        confirmNamedDevicePolicy(tab,document,epoch,origin,device,blocked);
                    });
            }
        }
        page.heading("Identity location policy");
        boolean locationOff=locationBlocked(tab);
        page.row("shield",locationOff?"Allow sites to request location":"Block location requests",
            locationOff?"Each request still needs Android and page approval":"Close this identity’s previous location grants",()->{
                page.dialog.dismiss();confirmNamedLocation(tab,document,epoch,locationOff);
            });
        page.heading("End this page’s access");
        page.row("shield","Close this identity tab","End this tab’s previous grants; keep identity sign-in",()->{
            page.dialog.dismiss();if(namedSiteReview(tab,document,epoch))closeTab(tabs.indexOf(tab));
        });
        page.show();
    }
    private void confirmNamedDevicePolicy(BrowserTab tab,String document,long epoch,String origin,
            BrowserSitePermissionIndex.Device device,boolean expectedBlocked){
        String profile=tab.privateProfile;SharedPreferences policy=requestSitePrefs(tab);
        var reviewed=namedGrantHolders(profile,origin,device.label);int count=reviewed.values().stream().mapToInt(List::size).sum();
        new AlertDialog.Builder(this).setTitle(expectedBlocked?"Remove individual identity block?":"Block identity device requests?")
            .setMessage(origin+" · "+device.label+" in "+identityLabel(tab)+(expectedBlocked?
                "\nRemoving this block grants no access.":"\nClose "+count+" previously approved tab(s) of this identity only. Unsaved work may be lost."))
            .setNegativeButton("Cancel",null).setPositiveButton(expectedBlocked?"Remove block":"Block device",(d,w)->{
                if(!namedSiteReview(tab,document,epoch)||expectedBlocked!=BrowserSitePermissionIndex.resourceBlocked(policy.getAll(),origin,device)||
                    !reviewed.equals(namedGrantHolders(profile,origin,device.label))){notice("Identity or grant holders changed. Review again.");return;}
                String key=BrowserSitePermissionIndex.resourceKey(origin,device);
                if(expectedBlocked){
                    if(!policy.edit().remove(key).commit()){policy.edit().putBoolean(key,true).commit();notice("The identity block remains.");return;}
                }else{
                    if(!policy.edit().putBoolean(key,true).commit()){notice("Identity block could not be confirmed.");return;}
                    for(BrowserActivity browser:new ArrayList<>(openBrowsers)){SiteRequest pending=browser.pendingSiteRequest;
                        if(pending!=null&&profile.equals(pending.tab.privateProfile)&&origin.equals(pending.scope)&&pending.devices.contains(device))browser.finishSiteRequest(pending,false);}
                    boolean closed=true;for(var owner:reviewed.entrySet())if(!owner.getKey().retireSiteGrantTabs(owner.getValue()))closed=false;
                    if(!closed){notice("Future requests blocked; some reviewed grants could not be retired.");return;}
                }
                notice(expectedBlocked?"Identity block removed. No access granted.":"This identity’s site-device requests blocked.");
                if(namedSiteReview(tab,document,epoch))showNamedSitePermissions(tab,document,epoch);
            }).show();
    }
    private void confirmNamedLocation(BrowserTab tab,String document,long epoch,boolean expectedOff){
        String profile=tab.privateProfile;SharedPreferences policy=requestSitePrefs(tab);
        var reviewed=namedGrantHolders(profile,null,"Location");int count=reviewed.values().stream().mapToInt(List::size).sum();
        new AlertDialog.Builder(this).setTitle(expectedOff?"Allow identity location requests?":"Block identity location requests?")
            .setMessage(expectedOff?"Sites in "+identityLabel(tab)+" may ask once. Android permission and explicit page approval are still required.":
                "Block requests in "+identityLabel(tab)+" and close "+count+" previously location-approved identity tab(s). Normal and other identities are unchanged.")
            .setNegativeButton("Cancel",null).setPositiveButton(expectedOff?"Allow requests":"Block requests",(d,w)->{
                if(!namedSiteReview(tab,document,epoch)||locationBlocked(tab)!=expectedOff||!reviewed.equals(namedGrantHolders(profile,null,"Location"))){notice("Identity or location grants changed. Review again.");return;}
                if(!policy.edit().putBoolean("block_site_location_v1",!expectedOff).commit()){
                    policy.edit().putBoolean("block_site_location_v1",true).commit();notice("Identity location policy could not be confirmed.");return;
                }
                if(!expectedOff)for(BrowserActivity browser:new ArrayList<>(openBrowsers)){
                    SiteRequest pending=browser.pendingSiteRequest;
                    if(pending!=null&&profile.equals(pending.tab.privateProfile)&&pending.location!=null)browser.finishSiteRequest(pending,false);
                }
                boolean applied=true;
                for(var owner:identityTabs(profile).entrySet())for(BrowserTab identityTab:owner.getValue())
                    try{identityTab.web.getSettings().setGeolocationEnabled(expectedOff);}catch(RuntimeException unavailable){applied=false;}
                if(!expectedOff)for(var owner:reviewed.entrySet())if(!owner.getKey().retireSiteGrantTabs(owner.getValue()))applied=false;
                notice(applied?(expectedOff?"Identity sites may request location; no access granted.":"Identity location requests blocked."):"Identity policy saved; some view updates remain unconfirmed.");
                if(namedSiteReview(tab,document,epoch))showNamedSitePermissions(tab,document,epoch);
            }).show();
    }
    /** A local view over the existing Browser exceptions and live grant
     * holders. No new permission store or persistent private-site history. */
    private java.util.SortedSet<String> permissionCenterOrigins(){
        java.util.SortedSet<String> origins=BrowserSitePermissionIndex.blockedOrigins(browserPrefs.getAll(),
            origin->origin.equals(siteDeviceOrigin(origin)));
        for(BrowserActivity browser:new ArrayList<>(openBrowsers)){
            for(BrowserTab tab:browser.tabs){
                if(tab.privateProfile!=null)continue;
                String visibleOrigin=siteDeviceOrigin(tab.committedUrl);
                if(visibleOrigin!=null)origins.add(visibleOrigin);
                for(String origin:tab.grantedDeviceOrigins.keySet())if(origin.equals(siteDeviceOrigin(origin)))origins.add(origin);
            }
        }
        return origins;
    }
    private boolean permissionCenterActive(){
        BrowserTab current=current();
        return activeBrowser==this&&!isFinishing()&&!isDestroyed()&&current!=null&&current.privateProfile==null;
    }
    private void showSitePermissionCenter(){
        if(!permissionCenterActive())return;
        OwnerWorkspace page=new OwnerWorkspace(this,"Site permissions");
        page.add(page.body,page.text("Site permissions are requested for a visible, verified HTTPS page only. Allow once does not create permanent access.",14,DesignSystem.MUTED,false));
        page.heading("Sites");
        try{
            java.util.SortedSet<String> origins=permissionCenterOrigins();
            if(origins.isEmpty())page.add(page.body,page.text("No blocked sites or open regular-site permission records.",14,DesignSystem.MUTED,false));
            for(String origin:origins){
                int holders=siteGrantHolders(origin).values().stream().mapToInt(List::size).sum();
                long deviceBlocks=java.util.Arrays.stream(BrowserSitePermissionIndex.Device.values()).filter(device->siteResourceBlocked(origin,device)).count();
                String state=(siteDeviceBlocked(origin)?"All device requests blocked":deviceBlocks>0?
                    deviceBlocks+" device type(s) blocked; others may ask":"May request each time")+
                    (holders==0?" · No retained grant holders":" · "+holders+(holders==1?" previously granted tab":" previously granted tabs"));
                page.row("shield",origin,state,()->{page.dialog.dismiss();showSiteOriginPermissionCenter(origin);});
            }
        }catch(RuntimeException unavailable){
            page.add(page.body,page.text("Site settings could not be read. No policy was changed.",14,DesignSystem.MUTED,false));
        }
        page.heading("Android permissions");
        page.add(page.body,page.text("These grants allow Browser to ask; they are not permissions for individual websites.",13,DesignSystem.MUTED,false));
        addBrowserPermission(page,"Microphone",ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.RECORD_AUDIO));
        addBrowserPermission(page,"Camera",ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.CAMERA));
        addBrowserPermission(page,"Location",locationBlocked()?"Blocked by Browser":
            ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_COARSE_LOCATION)||
            ControlSecurityPolicy.browserPermissionGranted(this,android.Manifest.permission.ACCESS_FINE_LOCATION)?"Allowed":"Not granted");
        page.row("settings","Android app settings","Change phone permission grants",()->{
            page.dialog.dismiss();startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())));
        });
        page.topAction("Refresh",()->{page.dialog.dismiss();showSitePermissionCenter();});
        page.show();
    }
    private boolean reviewPermissionCenterOrigin(String origin){
        if(!permissionCenterActive()||origin==null||!origin.equals(siteDeviceOrigin(origin)))return false;
        try{return permissionCenterOrigins().contains(origin);}
        catch(RuntimeException unavailable){return false;}
    }
    private void showSiteOriginPermissionCenter(String origin){
        if(!reviewPermissionCenterOrigin(origin)){notice("The site permission record changed. Review it again.");showSitePermissionCenter();return;}
        OwnerWorkspace page=new OwnerWorkspace(this,"Site permission");
        page.add(page.body,page.text(origin,20,DesignSystem.TEXT,true));
        boolean blocked=siteDeviceBlocked(origin);
        page.heading("Standing policy");
        page.add(page.body,page.text(blocked?"Device requests blocked":"No permanent grant. This site may ask each time.",14,DesignSystem.TEXT,false));
        page.row("shield",blocked?"Remove all-device block":"Block future device requests",
            blocked?"Individual device blocks still apply":"Block camera, microphone and location requests",()->{
                if(!reviewPermissionCenterOrigin(origin)||siteDeviceBlocked(origin)!=blocked){
                    page.dialog.dismiss();notice("The site policy changed. Review it again.");showSitePermissionCenter();return;
                }
                page.dialog.dismiss();
                if(blocked){
                    if(browserPrefs.edit().remove("site_device_block:"+origin).commit())notice("All-device block removed. Individual blocks still apply; no access granted.");
                    else notice("Site setting could not be saved.");
                    showSitePermissionCenter();
                }else confirmSiteDeviceBlock(origin,()->reviewPermissionCenterOrigin(origin)&&!siteDeviceBlocked(origin),this::showSitePermissionCenter);
            });
        addSiteResourceControls(page,origin,()->reviewPermissionCenterOrigin(origin),()->{
            if(reviewPermissionCenterOrigin(origin))showSiteOriginPermissionCenter(origin);else showSitePermissionCenter();
        });
        page.heading("Previous page grants");
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> holders=siteGrantHolders(origin);
        java.util.Map<String,Integer> devices=new java.util.TreeMap<>();
        for(List<BrowserTab> list:holders.values())for(BrowserTab tab:list)
            for(String device:tab.grantedDeviceOrigins.get(origin))devices.merge(device,1,Integer::sum);
        if(devices.isEmpty())page.add(page.body,page.text("No retained grant holders.",14,DesignSystem.MUTED,false));
        else{
            page.add(page.body,page.text("These tabs previously received Allow once. This is not a hardware usage indicator; the permission is not retained after the tab is closed.",13,DesignSystem.MUTED,false));
            for(java.util.Map.Entry<String,Integer> item:devices.entrySet())
                addBrowserPermission(page,item.getKey(),item.getValue()+(item.getValue()==1?" previously approved tab":" previously approved tabs"));
            page.row("shield","End previous page access","Close the corresponding tabs without permanently blocking the site",()->{
                page.dialog.dismiss();confirmSiteGrantRetirement(origin,holders);
            });
        }
        page.topAction("Back",()->{page.dialog.dismiss();showSitePermissionCenter();});
        page.show();
    }
    private void confirmSiteGrantRetirement(String origin,java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed){
        int count=reviewed.values().stream().mapToInt(List::size).sum();
        if(count==0||!reviewPermissionCenterOrigin(origin)||!reviewed.equals(siteGrantHolders(origin))){
            notice("The grants changed. Review permissions again.");showSitePermissionCenter();return;
        }
        new AlertDialog.Builder(this).setTitle("End previous access?")
            .setMessage(origin+" · Close "+count+(count==1?" previously granted tab.":" previously granted tabs.")+
                " Unsaved work may be lost. Future requests will still follow the site's policy.")
            .setPositiveButton("Close tabs",(dialog,which)->{
                if(!reviewPermissionCenterOrigin(origin)||!reviewed.equals(siteGrantHolders(origin))){
                    notice("The grants changed. Review permissions again.");showSitePermissionCenter();return;
                }
                boolean retired=true;
                for(java.util.Map.Entry<BrowserActivity,java.util.List<BrowserTab>> holder:reviewed.entrySet())
                    if(!holder.getKey().retireSiteGrantTabs(holder.getValue()))retired=false;
                notice(retired?"Previously granted tabs closed.":"Some previously granted tabs could not be retired.");
                showSitePermissionCenter();
            }).setNegativeButton("Cancel",(d,w)->showSitePermissionCenter()).show();
    }
    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> regularWebsiteDataTabs(){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed=new java.util.LinkedHashMap<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))
            for(BrowserTab tab:browser.tabs)if(tab.privateProfile==null)
                reviewed.computeIfAbsent(browser,ignored->new ArrayList<>()).add(tab);
        return reviewed;
    }
    private static boolean websiteDataSaveInFlight(){
        if(BrowserDownloadReceipts.ACTIVE.get())return true;
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))
            if(browser.downloadReadbackInFlight.get())return true;
        return false;
    }
    private void confirmClearNormalWebsiteData(){
        if(!permissionCenterActive())return;
        if(normalWebsiteDataClearing){notice("Waiting for WebView to finish clearing website data.");return;}
        if(!BrowserWebsiteDataClear.supported()){
            notice("This WebView cannot fully clear website data. Update Android System WebView.");return;
        }
        if(websiteDataSaveInFlight()){
            notice("Finish the Browser download or saved-file check before clearing website data.");return;
        }
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed=regularWebsiteDataTabs();
        int count=reviewed.values().stream().mapToInt(List::size).sum();
        new AlertDialog.Builder(this).setTitle("Clear all normal website data?")
            .setMessage("Remove normal Browser cookies, website storage, service workers and network cache. Sites can require a new sign-in; remote sessions are not revoked. "+
                count+(count==1?" regular tab will close.":" regular tabs will close.")+
                " Unsaved work may be lost. Private and named identity profiles, saved passwords, bookmarks, browsing history and saved downloads stay intact.")
            .setPositiveButton("Clear website data",(dialog,which)->{
                if(!permissionCenterActive()||normalWebsiteDataClearing||
                   !reviewed.equals(regularWebsiteDataTabs())||websiteDataSaveInFlight()){
                    notice("Open tabs or downloads changed. Review before clearing website data again.");return;
                }
                if(!BrowserWebsiteDataClear.supported()){
                    notice("Full website-data deletion is no longer available.");return;
                }
                normalWebsiteDataClearing=true;long operation=++normalWebsiteDataClearSequence;
                try{
                    // Close the owner-reviewed normal tabs before invoking
                    // the default-profile wipe; an old document must not
                    // recreate its session while storage is being cleared.
                    for(java.util.Map.Entry<BrowserActivity,java.util.List<BrowserTab>> holder:reviewed.entrySet()){
                        if(!holder.getKey().retireSiteGrantTabs(holder.getValue())){
                            normalWebsiteDataClearing=false;
                            notice("Some reviewed tabs could not be retired. Website data was not cleared.");return;
                        }
                    }
                    BrowserWebsiteDataClear.clearDefaultProfile(()->{
                        if(!normalWebsiteDataClearing||operation!=normalWebsiteDataClearSequence)return;
                        normalWebsiteDataClearing=false;
                        if(activeBrowser!=null&&!activeBrowser.isDestroyed())activeBrowser.notice(
                            "WebView completed clearing normal website data. Saved logins, bookmarks and downloads were kept.");
                    });
                    if(normalWebsiteDataClearing)notice("Clearing normal website data. You can continue when WebView confirms completion.");
                }catch(RuntimeException unavailable){
                    normalWebsiteDataClearing=false;
                    notice("Website-data deletion could not be confirmed. Existing tabs may have closed.");
                }
            }).setNegativeButton("Cancel",null).show();
    }
    private boolean sameSiteReview(BrowserTab tab,String url,long epoch){
        return current()==tab&&activeBrowser==this&&tab.privateProfile==null&&!isFinishing()&&!isDestroyed()&&
            BrowserNavigationPolicy.samePermissionDocument(url,currentCommittedPageLink(),epoch,tab.navigationEpoch);
    }
    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> siteGrantHolders(String origin){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> holders=new java.util.LinkedHashMap<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers)){
            for(BrowserTab tab:browser.tabs){
                if(tab.privateProfile==null&&tab.grantedDeviceOrigins.containsKey(origin))
                    holders.computeIfAbsent(browser,ignored->new ArrayList<>()).add(tab);
            }
        }
        return holders;
    }
    private static java.util.Map<BrowserActivity,java.util.List<BrowserTab>> siteResourceHolders(
            String origin,BrowserSitePermissionIndex.Device device){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> holders=new java.util.LinkedHashMap<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))for(BrowserTab tab:browser.tabs){
            if(tab.privateProfile!=null)continue;
            java.util.Set<String> granted=tab.grantedDeviceOrigins.get(origin);
            if(granted!=null&&granted.contains(device.label))
                holders.computeIfAbsent(browser,ignored->new ArrayList<>()).add(tab);
        }
        return holders;
    }
    private void addSiteResourceControls(OwnerWorkspace page,String origin,java.util.function.BooleanSupplier stillReviewed,Runnable onReturn){
        page.heading("Individual device permissions");
        boolean blanket=siteDeviceBlocked(origin);
        for(BrowserSitePermissionIndex.Device device:BrowserSitePermissionIndex.Device.values()){
            boolean blocked=siteResourceBlocked(origin,device);
            String state=blanket?(blocked?"All-device and individual blocks":"Blocked by all-device setting"):
                blocked?"Requests blocked by this site setting":device==BrowserSitePermissionIndex.Device.LOCATION&&locationBlocked()?
                    "Browser location is off; no site access granted":"May request approval once";
            page.row("shield",device.label+" · "+state,blocked?"Remove individual block; does not grant access":
                "Block this device for this site only",()->{
                    page.dialog.dismiss();
                    if(!stillReviewed.getAsBoolean()||siteResourceBlocked(origin,device)!=blocked||siteDeviceBlocked(origin)!=blanket){
                        notice("The site policy changed. Review it again.");onReturn.run();return;
                    }
                    if(blocked){
                        new AlertDialog.Builder(this).setTitle("Remove "+device.label.toLowerCase(java.util.Locale.ROOT)+" block?")
                            .setMessage(origin+"\nOnly this individual site block is removed. Existing all-device policy, Android permissions and each future owner approval still apply.")
                            .setPositiveButton("Remove block",(d,w)->{
                                if(!stillReviewed.getAsBoolean()||!siteResourceBlocked(origin,device)||siteDeviceBlocked(origin)!=blanket){
                                    notice("The site policy changed. Review it again.");onReturn.run();return;
                                }
                                String key=BrowserSitePermissionIndex.resourceKey(origin,device);
                                if(browserPrefs.edit().remove(key).commit())notice("Individual block removed. No device access was granted.");
                                else{
                                    // Restore an effective denial in memory, even
                                    // when Android's preference commit failed.
                                    browserPrefs.edit().putBoolean(key,true).commit();
                                    notice("Change could not be saved; the individual block remains.");
                                }
                                onReturn.run();
                            }).setNegativeButton("Cancel",(d,w)->onReturn.run()).show();
                    }else confirmSiteResourceChange(origin,device,true,stillReviewed,onReturn);
                });
            java.util.Map<BrowserActivity,java.util.List<BrowserTab>> holders=siteResourceHolders(origin,device);
            int count=holders.values().stream().mapToInt(List::size).sum();
            if(count>0)page.row("shield","End "+device.label.toLowerCase(java.util.Locale.ROOT)+" page access",
                count+(count==1?" previously approved tab":" previously approved tabs"),()->{
                    page.dialog.dismiss();confirmSiteResourceChange(origin,device,false,stillReviewed,onReturn);
                });
        }
    }
    private void confirmSiteResourceChange(String origin,BrowserSitePermissionIndex.Device device,boolean block,
            java.util.function.BooleanSupplier stillReviewed,Runnable onReturn){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed=siteResourceHolders(origin,device);
        int count=reviewed.values().stream().mapToInt(List::size).sum();
        boolean expectedBlock=siteResourceBlocked(origin,device);
        if(!stillReviewed.getAsBoolean()||(block?expectedBlock:count==0)){
            notice("The site or its grants changed. Review permissions again.");onReturn.run();return;
        }
        String label=device.label.toLowerCase(java.util.Locale.ROOT);
        new AlertDialog.Builder(this).setTitle(block?"Block "+label+" requests?":"End previous "+label+" access?")
            .setMessage(origin+"\n"+(block?"This site cannot request "+label+". Other device permissions are unchanged.":
                "Future requests remain subject to the existing site policy.")+
                (count>0?"\nClose "+count+(count==1?" tab":" tabs")+" that previously received "+label+" access. Unsaved work may be lost.":""))
            .setPositiveButton(block?"Block device":"Close reviewed tabs",(d,w)->{
                if(!stillReviewed.getAsBoolean()||siteResourceBlocked(origin,device)!=expectedBlock||
                    !reviewed.equals(siteResourceHolders(origin,device))){
                    notice("Site policy or grant holders changed. Review permissions again.");onReturn.run();return;
                }
                if(block){
                    if(!browserPrefs.edit().putBoolean(BrowserSitePermissionIndex.resourceKey(origin,device),true).commit()){
                        notice("Individual block could not be confirmed as saved.");onReturn.run();return;
                    }
                    for(BrowserActivity browser:new ArrayList<>(openBrowsers)){
                        SiteRequest pending=browser.pendingSiteRequest;
                        if(pending!=null&&pending.tab.privateProfile==null&&origin.equals(pending.scope)&&pending.devices.contains(device))
                            browser.finishSiteRequest(pending,false);
                    }
                }
                boolean retired=true;
                for(java.util.Map.Entry<BrowserActivity,java.util.List<BrowserTab>> holder:reviewed.entrySet())
                    if(!holder.getKey().retireSiteGrantTabs(holder.getValue()))retired=false;
                notice(!retired?(block?"Future requests blocked; some reviewed tabs could not be retired.":
                    "Some reviewed tabs could not be retired."):block?"Individual site requests blocked.":"Reviewed device-grant tabs closed.");
                onReturn.run();
            }).setNegativeButton("Cancel",(d,w)->onReturn.run()).show();
    }
    private void confirmSiteDeviceBlock(BrowserTab tab,String url,long epoch,String origin){
        confirmSiteDeviceBlock(origin,()->sameSiteReview(tab,url,epoch)&&!siteDeviceBlocked(origin),()->{});
    }
    private void confirmSiteDeviceBlock(String origin,java.util.function.BooleanSupplier stillReviewed,Runnable onReturn){
        java.util.Map<BrowserActivity,java.util.List<BrowserTab>> reviewed=siteGrantHolders(origin);
        int count=reviewed.values().stream().mapToInt(java.util.List::size).sum();
        new AlertDialog.Builder(this).setTitle("Block device access for this site?")
            .setMessage(origin+" will not be able to request your camera, microphone or location."+
                (count==0?"":" "+count+(count==1?" tab has":" tabs have")+" previously received access and will close. Unsaved work may be lost."))
            .setPositiveButton("Block site",(dialog,which)->{
                if(!stillReviewed.getAsBoolean()||!reviewed.equals(siteGrantHolders(origin))){
                    notice("The site or its grants changed. Review permissions again.");onReturn.run();return;
                }
                if(!browserPrefs.edit().putBoolean("site_device_block:"+origin,true).commit()){
                    notice("Site block could not be saved.");onReturn.run();return;
                }
                for(BrowserActivity browser:new ArrayList<>(openBrowsers)){
                    SiteRequest pending=browser.pendingSiteRequest;
                    if(pending!=null&&pending.tab.privateProfile==null&&origin.equals(pending.scope))browser.finishSiteRequest(pending,false);
                }
                boolean retired=true;
                for(java.util.Map.Entry<BrowserActivity,java.util.List<BrowserTab>> holder:reviewed.entrySet())
                    if(!holder.getKey().retireSiteGrantTabs(holder.getValue()))retired=false;
                notice(retired?"Site requests blocked.":"Future requests blocked; some previously granted tabs could not be retired.");
                onReturn.run();
            }).setNegativeButton("Cancel",(d,w)->onReturn.run()).show();
    }
    private boolean retireSiteGrantTabs(java.util.List<BrowserTab> reviewed){
        BrowserTab selected=current();
        boolean retired=true;
        for(BrowserTab granted:reviewed){
            if(!tabs.contains(granted))continue;
            try{removeTabView(granted);}
            catch(RuntimeException unavailable){retired=false;}
        }
        active=tabs.indexOf(selected);
        if(active<0){
            leaveAddressEdit();
            viewport.removeAllViews();
            // The currently focused owner goes to local Browser Home. A
            // hidden Activity must not start any navigation during revocation.
            if(activeBrowser==this&&!isFinishing()&&!isDestroyed()){
                try{newTab();}
                catch(RuntimeException unavailable){retired=false;}
            }
        }
        refreshTabs();persistTabs();return retired;
    }
    private void addBrowserPermission(OwnerWorkspace page,String label,boolean allowed){
        addBrowserPermission(page,label,allowed?"Allowed":"Not granted");
    }
    private void addBrowserPermission(OwnerWorkspace page,String label,String state){
        page.add(page.body,page.text(label+" · "+state,14,DesignSystem.TEXT,false));
        page.gap(7);
    }

    private static final class ScriptDialogRequest {
        final BrowserTab tab;
        final long epoch;
        final String document;
        final android.webkit.JsResult result;
        final int kind;
        final boolean provisional;
        AlertDialog dialog;
        EditText prompt;
        ScriptDialogRequest(BrowserTab tab,String document,android.webkit.JsResult result,int kind,boolean provisional){
            this.tab=tab;epoch=tab.navigationEpoch;this.document=document;this.result=result;this.kind=kind;this.provisional=provisional;
        }
    }
    private boolean scriptDialogCurrent(ScriptDialogRequest request){
        return browserResumed&&current()==request.tab&&activeBrowser==this&&!isFinishing()&&!isDestroyed()&&
            tabs.contains(request.tab)&&request.tab.navigationEpoch==request.epoch&&
            request.tab.web.getParent()==viewport&&(request.document.equals(currentCommittedPageLink())||
            request.provisional&&BrowserNavigationPolicy.sameDocument(request.document,request.tab.pageUrl)&&
                BrowserNavigationPolicy.sameDocument(request.document,request.tab.web.getUrl()));
    }
    private static void cancelScriptResult(android.webkit.JsResult result){
        if(result!=null)try{result.cancel();}
        catch(RuntimeException expired){android.util.Log.w("ControlBrowser","Script dialog result expired");}
    }
    private boolean reviewScriptDialog(BrowserTab tab,WebView web,String source,String message,String initial,
            android.webkit.JsResult result,int kind){
        if(result==null)return false;
        String document=currentCommittedPageLink();
        boolean provisional=false;
        // A normal on-load alert may pause rendering before the first
        // commit callback. For that case require the exact admitted current
        // navigation and native WebView URL, not an unrelated frame.
        if(document==null&&current()==tab&&web==tab.web&&BrowserNavigationPolicy.isWeb(source)&&
            BrowserNavigationPolicy.sameDocument(source,tab.pageUrl)&&BrowserNavigationPolicy.sameDocument(source,web.getUrl())){
            document=source;provisional=true;
        }
        if(current()!=tab||web!=tab.web||tab.web.getParent()!=viewport||activeBrowser!=this||
            !browserResumed||!hasWindowFocus()||isFinishing()||isDestroyed()||document==null||
            !BrowserNavigationPolicy.isWeb(source)||pendingScriptDialog!=null||
            (tab.privateProfile==null&&normalWebsiteDataClearing)){
            tab.scriptDialogBlocks.incrementAndGet();cancelScriptResult(result);return true;
        }
        boolean shielded=protection.isEnabled()&&!protection.isAllowedSite(document);
        if(!tab.scriptDialogs.admit(shielded)){
            tab.scriptDialogBlocks.incrementAndGet();cancelScriptResult(result);
            if(tab.scriptDialogs.firstSuppression())notice("Repeated page dialogs blocked. Change this page's dialog setting in Shields.");
            return true;
        }
        ScriptDialogRequest request=new ScriptDialogRequest(tab,document,result,kind,provisional);
        pendingScriptDialog=request;
        Uri uri=Uri.parse(source);
        String site=uri.getScheme()+"://"+uri.getHost()+(uri.getPort()>=0?":"+uri.getPort():"");
        // Keep native chrome explicit. Message/default text is website
        // supplied and is not retained in history, logs or credentials.
        AlertDialog.Builder builder=new AlertDialog.Builder(this)
            .setTitle((kind==0?"Website alert":kind==1?"Website confirmation":"Website input")+" · "+site)
            .setMessage(message==null?"":message)
            .setPositiveButton("OK",(d,w)->finishScriptDialog(request,true))
            .setNegativeButton("Cancel",(d,w)->finishScriptDialog(request,false))
            .setNeutralButton("Block more",(d,w)->{
                if(scriptDialogCurrent(request))tab.scriptDialogs.setMode(BrowserScriptDialogGate.Mode.BLOCK_PAGE);
                finishScriptDialog(request,false);
            }).setOnCancelListener(d->finishScriptDialog(request,false));
        if(kind==2){
            EditText input=new EditText(this);input.setSingleLine(true);input.setText(initial==null?"":initial);
            input.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);
            input.setSaveEnabled(false);input.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
            request.prompt=input;builder.setView(input);
        }
        request.dialog=builder.create();
        if(kind==2&&request.dialog.getWindow()!=null)
            request.dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        request.dialog.setOnDismissListener(d->finishScriptDialog(request,false));
        try{request.dialog.show();}
        catch(RuntimeException unavailable){finishScriptDialog(request,false);}
        return true;
    }
    private void finishScriptDialog(ScriptDialogRequest request,boolean approve){
        if(request==null||pendingScriptDialog!=request)return;
        pendingScriptDialog=null;boolean accepted=approve&&scriptDialogCurrent(request);
        String value=accepted&&request.prompt!=null?request.prompt.getText().toString():null;
        if(request.prompt!=null){request.prompt.setText("");request.prompt=null;}
        if(request.dialog!=null&&request.dialog.isShowing())request.dialog.dismiss();
        if(!accepted){cancelScriptResult(request.result);return;}
        try{
            if(request.kind==2&&request.result instanceof android.webkit.JsPromptResult prompt)prompt.confirm(value==null?"":value);
            else request.result.confirm();
        }catch(RuntimeException expired){android.util.Log.w("ControlBrowser","Script dialog result expired");}
    }
    private void cancelScriptDialogFor(BrowserTab tab){
        if(pendingScriptDialog!=null&&pendingScriptDialog.tab==tab)finishScriptDialog(pendingScriptDialog,false);
    }
    private void choosePageDialogMode(BrowserTab tab,String document,long epoch){
        if(current()!=tab||tab.navigationEpoch!=epoch||!document.equals(currentCommittedPageLink()))return;
        BrowserScriptDialogGate.Mode[] modes=BrowserScriptDialogGate.Mode.values();
        new AlertDialog.Builder(this).setTitle("Script dialogs for this page")
            .setSingleChoiceItems(new String[]{"Automatic spam protection","Allow repeated dialogs until navigation","Block page dialogs until navigation"},
                tab.scriptDialogs.mode().ordinal(),(dialog,index)->{
                    dialog.dismiss();
                    if(current()==tab&&tab.navigationEpoch==epoch&&document.equals(currentCommittedPageLink()))
                        tab.scriptDialogs.setMode(modes[index]);
                    else notice("The page changed. Review Shields again.");
                    showProtectionDetails();
                }).setNegativeButton("Cancel",null).show();
    }

    private static final class FileUploadRequest {
        final BrowserTab tab;
        final long epoch;
        final String document;
        final BrowserUploadAccept accept;
        final boolean multiple;
        android.webkit.ValueCallback<Uri[]> callback;
        AlertDialog review;
        boolean pickerStarted,validated;
        int requestCode;
        Uri[] ready;
        FileUploadRequest(BrowserTab tab,String document,BrowserUploadAccept accept,boolean multiple,
                android.webkit.ValueCallback<Uri[]> callback){
            this.tab=tab;this.epoch=tab.navigationEpoch;this.document=document;this.accept=accept;
            this.multiple=multiple;this.callback=callback;
        }
    }
    private boolean fileUploadDocumentMatches(FileUploadRequest request){
        return !isFinishing()&&!isDestroyed()&&current()==request.tab&&tabs.contains(request.tab)&&
            request.tab.navigationEpoch==request.epoch&&request.tab.web.getParent()==viewport&&
            request.document.equals(currentCommittedPageLink())&&
            (request.tab.privateProfile!=null||!normalWebsiteDataClearing);
    }
    private static void answerFileUpload(android.webkit.ValueCallback<Uri[]> callback,Uri[] result){
        if(callback!=null)try{callback.onReceiveValue(result);}
        catch(RuntimeException expired){android.util.Log.w("ControlBrowser","File selection callback expired");}
    }
    private boolean reviewFileUpload(BrowserTab tab,WebView web,android.webkit.ValueCallback<Uri[]> callback,
            WebChromeClient.FileChooserParams parameters){
        if(callback==null)return false;
        String document=currentCommittedPageLink();
        if(parameters==null||pendingFileUpload!=null||filePickerInFlight!=null||!browserResumed||!hasWindowFocus()||
            current()!=tab||web!=tab.web||tab.web.getParent()!=viewport||activeBrowser!=this||document==null||
            (tab.privateProfile==null&&normalWebsiteDataClearing)){
            answerFileUpload(callback,null);return true;
        }
        int mode=parameters.getMode();
        if(mode!=WebChromeClient.FileChooserParams.MODE_OPEN&&mode!=WebChromeClient.FileChooserParams.MODE_OPEN_MULTIPLE){
            notice("This form is not requesting a file attachment.");answerFileUpload(callback,null);return true;
        }
        FileUploadRequest request=new FileUploadRequest(tab,document,BrowserUploadAccept.parse(parameters.getAcceptTypes()),
            mode==WebChromeClient.FileChooserParams.MODE_OPEN_MULTIPLE,callback);
        pendingFileUpload=request;
        Uri page=Uri.parse(document);
        String site=page.getScheme()+"://"+page.getHost()+(page.getPort()>=0?":"+page.getPort():"");
        request.review=new AlertDialog.Builder(this).setTitle("Choose files for this page?")
            .setMessage(site+"\nThe website or an embedded form can receive only the files you select. It may upload them immediately."+
                ("https".equalsIgnoreCase(page.getScheme())?"":"\nThis page is not encrypted. Files may be exposed in transit.")+
                (parameters.isCaptureEnabled()?"\nSelect an existing file in Android; Browser will not automatically activate a camera.":""))
            .setPositiveButton("Choose files",(dialog,which)->startFileUploadPicker(request))
            .setNegativeButton("Cancel",(d,w)->finishFileUpload(request,null))
            .setOnCancelListener(d->finishFileUpload(request,null)).create();
        request.review.setOnDismissListener(d->{if(!request.pickerStarted)finishFileUpload(request,null);});
        request.review.show();
        return true;
    }
    private void startFileUploadPicker(FileUploadRequest request){
        if(pendingFileUpload!=request||!fileUploadDocumentMatches(request)||activeBrowser!=this||!browserResumed){
            finishFileUpload(request,null);return;
        }
        request.requestCode=nextFileUploadCode;
        nextFileUploadCode=nextFileUploadCode==FILE_UPLOAD_LAST_CODE?FILE_UPLOAD_FIRST_CODE:nextFileUploadCode+1;
        request.pickerStarted=true;filePickerInFlight=request;
        try{startActivityForResult(BrowserFileUpload.picker(request.accept,request.multiple),request.requestCode);}
        catch(RuntimeException unavailable){
            filePickerInFlight=null;finishFileUpload(request,null);notice("Android file picker unavailable.");
        }
    }
    private void finishFileUpload(FileUploadRequest request,Uri[] files){
        if(request==null||pendingFileUpload!=request)return;
        pendingFileUpload=null;
        android.webkit.ValueCallback<Uri[]> callback=request.callback;request.callback=null;request.ready=null;
        AlertDialog review=request.review;request.review=null;
        if(review!=null&&review.isShowing())review.dismiss();
        answerFileUpload(callback,files);
        // Keep filePickerInFlight until its own Activity result arrives.
        // A replaced tab must not send an old picker result to a new request.
    }
    private void cancelFileUploadFor(BrowserTab tab){
        FileUploadRequest request=pendingFileUpload;
        if(request!=null&&request.tab==tab)finishFileUpload(request,null);
    }
    private void receiveFileUploadResult(int requestCode,int resultCode,Intent data){
        FileUploadRequest request=filePickerInFlight;
        if(request==null||request.requestCode!=requestCode)return;
        filePickerInFlight=null;
        if(pendingFileUpload!=request)return;
        if(resultCode!=RESULT_OK||!fileUploadDocumentMatches(request)){
            finishFileUpload(request,null);return;
        }
        Uri[] selected=BrowserFileUpload.selection(data,request.multiple);
        if(selected==null){finishFileUpload(request,null);return;}
        try{filePickerMetadataIo.execute(()->{
            boolean accepted;
            try{accepted=BrowserFileUpload.readableAndAccepted(this,selected,request.accept);}
            catch(RuntimeException unavailable){accepted=false;}
            boolean admissible=accepted;
            runOnUiThread(()->{
                if(pendingFileUpload!=request)return;
                if(!admissible||!fileUploadDocumentMatches(request)){
                    finishFileUpload(request,null);
                    if(!admissible&&!isFinishing()&&!isDestroyed())notice("Selected files did not match the page's accepted types or read permission.");
                    return;
                }
                request.ready=selected;request.validated=true;deliverFileUploadIfReady();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){finishFileUpload(request,null);}
    }
    private void deliverFileUploadIfReady(){
        FileUploadRequest request=pendingFileUpload;
        if(request==null||!request.validated||!browserResumed||activeBrowser!=this||!hasWindowFocus())return;
        finishFileUpload(request,fileUploadDocumentMatches(request)?request.ready:null);
    }

    private static final class OfflineArchiveRequest {
        final BrowserTab tab;
        final long epoch;
        final String document;
        final java.io.File stage;
        final java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        boolean capturePending,workerPending,pickerStarted;
        int exportCode;
        BrowserMhtmlArchive.Capture capture;
        OfflineArchiveRequest(BrowserTab tab,String document,java.io.File stage){
            this.tab=tab;epoch=tab.navigationEpoch;this.document=document;this.stage=stage;
        }
    }
    private boolean offlineSourceMatches(BrowserTab tab,long epoch,String document){
        return !isFinishing()&&!isDestroyed()&&activeBrowser==this&&current()==tab&&tabs.contains(tab)&&
            tab.privateProfile==null&&!normalWebsiteDataClearing&&tab.navigationEpoch==epoch&&
            tab.web.getParent()==viewport&&document.equals(currentCommittedPageLink());
    }
    private void reviewOfflineArchive(){
        BrowserTab tab=current();String document=currentCommittedPageLink();
        if(tab==null||document==null||tab.privateProfile!=null||!offlineSourceMatches(tab,tab.navigationEpoch,document))return;
        if(pendingOfflineArchive!=null||downloadReadbackInFlight.get()){
            notice("Finish the current Browser save or file check first.");return;
        }
        long epoch=tab.navigationEpoch;
        new AlertDialog.Builder(this).setTitle("Save an offline copy?")
            .setMessage(entryHost(document)+"\nCapture the current page and resources available to WebView as a WebArchive. "+
                "The archive can include signed-in or personal page content and is not encrypted. Choose a trusted local destination. "+
                "Some interactive or remote content may not work offline.")
            .setPositiveButton("Save offline page",(d,w)->{
                if(!offlineSourceMatches(tab,epoch,document)){notice("The page changed. Review it again before saving.");return;}
                beginOfflineArchive(tab,document);
            }).setNegativeButton("Cancel",null).show();
    }
    private void beginOfflineArchive(BrowserTab tab,String document){
        if(pendingOfflineArchive!=null||!downloadReadbackInFlight.compareAndSet(false,true)){
            notice("Another Browser save or file check is in progress.");return;
        }
        OfflineArchiveRequest request=null;
        try{
            request=new OfflineArchiveRequest(tab,document,BrowserOfflineArchive.stage(this));
            pendingOfflineArchive=request;
            OfflineArchiveRequest captured=request;captured.capturePending=true;
            tab.web.saveWebArchive(captured.stage.getAbsolutePath(),false,returned->receiveOfflineCapture(captured,returned));
        }catch(Exception unavailable){
            if(request!=null){request.capturePending=false;finishOfflineArchive(request);}
            else downloadReadbackInFlight.set(false);
            notice("WebView could not start the offline page capture.");
        }
    }
    private void receiveOfflineCapture(OfflineArchiveRequest request,String returned){
        request.capturePending=false;
        if(pendingOfflineArchive!=request||request.cancelled.get()){
            BrowserOfflineArchive.discard(request.stage);return;
        }
        if(returned==null||!offlineSourceMatches(request.tab,request.epoch,request.document)){
            finishOfflineArchive(request);notice("The offline capture failed or its source page changed.");return;
        }
        request.workerPending=true;
        try{downloadReadbackIo.execute(()->{
            BrowserMhtmlArchive.Capture capture=null;
            try{capture=BrowserMhtmlArchive.verify(request.stage,returned,request.document,request.cancelled::get);}
            catch(Exception unavailable){/* An unconfirmed archive must never reach the destination picker. */}
            BrowserMhtmlArchive.Capture verified=capture;
            runOnUiThread(()->{
                request.workerPending=false;
                if(pendingOfflineArchive!=request||request.cancelled.get()){
                    BrowserOfflineArchive.discard(request.stage);return;
                }
                if(verified==null||!offlineSourceMatches(request.tab,request.epoch,request.document)){
                    finishOfflineArchive(request);notice("The offline archive could not be verified or its page changed.");return;
                }
                request.capture=verified;launchOfflinePickerIfReady();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){request.workerPending=false;finishOfflineArchive(request);}
    }
    private void launchOfflinePickerIfReady(){
        OfflineArchiveRequest request=pendingOfflineArchive;
        if(request==null||request.capture==null||request.pickerStarted||request.workerPending||
            !browserResumed||!hasWindowFocus())return;
        if(!offlineSourceMatches(request.tab,request.epoch,request.document)){
            finishOfflineArchive(request);notice("The page changed before the offline archive destination was chosen.");return;
        }
        String host=entryHost(request.document).replaceAll("[^a-zA-Z0-9._-]","_");
        String filename=(host.isBlank()?"page":host)+"-"+java.time.LocalDateTime.now()
            .format(java.time.format.DateTimeFormatter.ofPattern("yyyyMMdd-HHmmss",java.util.Locale.ROOT))+".mhtml";
        request.exportCode=nextOfflineExportCode;
        nextOfflineExportCode=nextOfflineExportCode==OFFLINE_EXPORT_LAST_CODE?OFFLINE_EXPORT_FIRST_CODE:nextOfflineExportCode+1;
        request.pickerStarted=true;
        try{startActivityForResult(BrowserOfflineArchive.destination(filename),request.exportCode);}
        catch(RuntimeException unavailable){finishOfflineArchive(request);notice("Android document picker unavailable.");}
    }
    private void receiveOfflineExport(int requestCode,int resultCode,Intent data){
        OfflineArchiveRequest request=pendingOfflineArchive;
        if(request==null||!request.pickerStarted||request.exportCode!=requestCode||request.capture==null||request.workerPending)return;
        if(resultCode!=RESULT_OK||data==null||data.getData()==null){finishOfflineArchive(request);return;}
        Uri destination=data.getData();
        if(!"content".equals(destination.getScheme())){finishOfflineArchive(request);notice("Choose an Android document destination.");return;}
        request.workerPending=true;
        try{downloadReadbackIo.execute(()->{
            BrowserDownloadContract.DestinationEvidence evidence=null;
            try{evidence=BrowserOfflineArchive.export(this,destination,request.capture,request.cancelled::get);}
            catch(Exception unavailable){/* The selected file may be incomplete; never claim it was saved. */}
            BrowserDownloadContract.DestinationEvidence receipt=evidence;
            runOnUiThread(()->{
                request.workerPending=false;
                if(pendingOfflineArchive!=request||request.cancelled.get()){
                    BrowserOfflineArchive.discard(request.stage);return;
                }
                finishOfflineArchive(request);
                if(isFinishing()||isDestroyed())return;
                if(receipt==null){notice("Offline archive export could not be verified. The selected file may be incomplete.");return;}
                new AlertDialog.Builder(this).setTitle("Offline page saved")
                    .setMessage(entryHost(request.document)+"\n"+java.text.NumberFormat.getIntegerInstance().format(receipt.bytes)+
                        " bytes saved and read-back verified.\nSHA-256: "+receipt.sha256+
                        "\n\nOpen the .mhtml file with a compatible offline viewer. Captured bytes do not guarantee every embedded or interactive resource is available.")
                    .setPositiveButton("Done",null).show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){request.workerPending=false;finishOfflineArchive(request);}
    }
    private void cancelOfflineCaptureFor(BrowserTab tab){
        cancelBlobDownloadFor(tab);
        OfflineArchiveRequest request=pendingOfflineArchive;
        if(request!=null&&request.tab==tab&&!request.pickerStarted){
            finishOfflineArchive(request);
            if(!isFinishing()&&!isDestroyed())notice("Offline capture cancelled because the page changed.");
        }
    }
    private void finishOfflineArchive(OfflineArchiveRequest request){
        if(request==null||pendingOfflineArchive!=request)return;
        pendingOfflineArchive=null;request.cancelled.set(true);downloadReadbackInFlight.set(false);
        // Only our private staging file is deleted. A late WebView/worker
        // response also discards it, never a user-selected destination.
        BrowserOfflineArchive.discard(request.stage);
    }

    private static final class BlobDownloadRequest {
        final BrowserTab tab;
        final long epoch;
        final String document,url,name,key;
        final java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        String mime;
        long size=-1,offset,deadline;
        int expectedChunk,exportCode;
        boolean pickerStarted,workerPending,sealed,reviewShown,exportApproved;
        String observedWarning="";
        BrowserBlobDownload.Stage stage;
        AlertDialog progress;
        BlobDownloadRequest(BrowserTab tab,String doc,String url,String name,String mime){
            this.tab=tab;epoch=tab.navigationEpoch;document=doc;this.url=url;this.name=name;this.mime=mime;
            key="asterion_blob_"+java.util.UUID.randomUUID().toString().replace("-","");
        }
    }
    private boolean blobSourceMatches(BlobDownloadRequest r){
        return r!=null&&!isFinishing()&&!isDestroyed()&&activeBrowser==this&&current()==r.tab&&tabs.contains(r.tab)&&
            r.tab.navigationEpoch==r.epoch&&r.tab.web.getParent()==viewport&&
            (r.tab.privateProfile!=null||!normalWebsiteDataClearing)&&r.document.equals(currentCommittedPageLink());
    }
    private boolean activeBlob(BlobDownloadRequest r){
        return pendingBlobDownload==r&&!r.cancelled.get()&&blobSourceMatches(r);
    }
    private void reviewBlobDownload(BrowserTab tab,String url,String disposition,String mime,long size){
        String document=currentCommittedPageLink();
        if(document==null||!BrowserBlobDownload.sameOriginBlob(url,document)){
            notice("This browser-generated file is not from the current page.");return;
        }
        if(downloadReadbackInFlight.get()||pendingBlobDownload!=null){
            notice("Finish the current Browser save or file check first.");return;
        }
        String filename=browserDownloadName(disposition==null?"download":url,disposition,mime);
        BlobDownloadRequest r=new BlobDownloadRequest(tab,document,url,filename,mime);
        String warning=BrowserDownloadRisk.offered(filename,mime);
        new AlertDialog.Builder(this).setTitle("Save generated file?")
            .setMessage(filename+"\n"+entryHost(document)+(size>=0?" · "+size+" bytes":"")+
                "\n\nRead the selected file from this page, then choose a local destination."+
                (tab.privateProfile!=null?" The final saved file remains outside this isolated profile.":"")+
                (warning.isEmpty()?"":"\n\n"+warning))
            .setPositiveButton("Read file",(d,w)->{
                if(!blobSourceMatches(r)||!downloadReadbackInFlight.compareAndSet(false,true)){
                    notice("The page changed or another save is active.");return;
                }
                beginBlobDownload(r);
            }).setNegativeButton("Cancel",null).show();
    }
    private void beginBlobDownload(BlobDownloadRequest r){
        pendingBlobDownload=r;
        r.progress=new AlertDialog.Builder(this).setTitle("Reading "+r.name)
            .setMessage("Opening the selected browser-generated file…")
            .setNegativeButton("Cancel",(d,w)->finishBlobDownload(r,null)).create();
        r.progress.setOnCancelListener(d->finishBlobDownload(r,null));
        r.progress.show();
        r.deadline=android.os.SystemClock.elapsedRealtime()+60000;
        blobWatchdog(r);
        blobEvaluate(r,BrowserBlobDownload.beginScript(r.key,r.url,BrowserBlobDownload.origin(r.document)),
            value->{if(!"true".equals(value))finishBlobDownload(r,"The selected file is no longer available.");else pollBlob(r);});
    }
    private void blobWatchdog(BlobDownloadRequest r){
        blobHandler.postDelayed(()->{
            if(pendingBlobDownload!=r||r.pickerStarted||r.sealed)return;
            if(!activeBlob(r)||!r.workerPending&&android.os.SystemClock.elapsedRealtime()>r.deadline){
                finishBlobDownload(r,"Generated file capture stopped before completion.");return;
            }
            blobWatchdog(r);
        },1000);
    }
    private void blobEvaluate(BlobDownloadRequest r,String fixedScript,java.util.function.Consumer<String> continuation){
        if(!activeBlob(r)){finishBlobDownload(r,"The source page changed.");return;}
        try{r.tab.web.evaluateJavascript(fixedScript,value->{
            if(!activeBlob(r)){finishBlobDownload(r,"The source page changed.");return;}
            continuation.accept(value);
        });}catch(RuntimeException unavailable){finishBlobDownload(r,"Could not read the generated file.");}
    }
    private void pollBlob(BlobDownloadRequest r){
        blobEvaluate(r,BrowserBlobDownload.statusScript(r.key),value->{
            try{
                Object result=new org.json.JSONTokener(value==null?"null":value).nextValue();
                if(!(result instanceof String encoded))throw new java.io.IOException("No page result");
                JSONObject data=new JSONObject(encoded);String state=data.getString("status");
                if("loading".equals(state)){blobHandler.postDelayed(()->pollBlob(r),100);return;}
                if("ready".equals(state)&&r.size<0){
                    long size=data.getLong("size");
                    if(size<0||size>9007199254740991L)throw new java.io.IOException("Invalid Blob extent");
                    r.size=size;r.mime=BrowserBlobDownload.mime(data.optString("mime",r.mime));
                    r.deadline=android.os.SystemClock.elapsedRealtime()+60000;
                    r.workerPending=true;
                    downloadReadbackIo.execute(()->{
                        BrowserBlobDownload.Stage stage=null;
                        try{stage=new BrowserBlobDownload.Stage(getCacheDir(),size);}catch(Exception unavailable){}
                        BrowserBlobDownload.Stage opened=stage;
                        runOnUiThread(()->{
                            r.workerPending=false;
                            if(!activeBlob(r)||opened==null){closeBlobStage(opened);finishBlobDownload(r,"Local staging unavailable or source changed.");return;}
                            r.stage=opened;nextBlobChunk(r);
                        });
                    });return;
                }
                if("chunk".equals(state)&&r.stage!=null&&r.expectedChunk>0&&data.getLong("offset")==r.offset){
                    String chunk=data.getString("data");int count=r.expectedChunk;long offset=r.offset;
                    r.workerPending=true;
                    downloadReadbackIo.execute(()->{
                        boolean written=false;
                        try{if(!r.cancelled.get()){r.stage.append(offset,chunk,count);written=true;}}catch(Exception invalid){}
                        boolean ok=written;
                        runOnUiThread(()->{
                            r.workerPending=false;
                            if(!ok||!activeBlob(r)){finishBlobDownload(r,"The generated file changed or was incomplete.");return;}
                            r.offset+=count;r.expectedChunk=0;
                            r.deadline=android.os.SystemClock.elapsedRealtime()+60000;
                            if(r.progress!=null&&r.progress.isShowing())r.progress.setMessage(r.offset+" / "+r.size+" bytes");
                            nextBlobChunk(r);
                        });
                    });return;
                }
                throw new java.io.IOException("Unexpected Blob response");
            }catch(Exception invalid){finishBlobDownload(r,"Could not read the complete generated file.");}
        });
    }
    private void nextBlobChunk(BlobDownloadRequest r){
        if(!activeBlob(r)){finishBlobDownload(r,"The source page changed.");return;}
        if(r.offset==r.size){
            r.workerPending=true;
            try{downloadReadbackIo.execute(()->{
                boolean verified=false;String warning="";
                try{
                    r.stage.seal(r.cancelled::get);
                    warning=BrowserDownloadRisk.observed(r.name,r.mime,r.stage.kind());
                    verified=true;
                }catch(Exception invalid){}
                boolean ok=verified;String observed=warning;
                runOnUiThread(()->{
                    r.workerPending=false;
                    if(!ok||!activeBlob(r)){finishBlobDownload(r,"Generated file staging could not be verified.");return;}
                    r.sealed=true;r.observedWarning=observed;clearBlobPageState(r);
                    if(r.progress!=null){r.progress.dismiss();r.progress=null;}
                    launchBlobPickerIfReady();
                });
            });}catch(RuntimeException unavailable){finishBlobDownload(r,"Could not verify generated file.");}
            return;
        }
        int count=(int)Math.min(BrowserBlobDownload.CHUNK,r.size-r.offset);
        r.expectedChunk=count;
        blobEvaluate(r,BrowserBlobDownload.chunkScript(r.key,r.offset,count),
            value->{if(!"true".equals(value))finishBlobDownload(r,"The file could not supply its next bytes.");else pollBlob(r);});
    }
    private void launchBlobPickerIfReady(){
        BlobDownloadRequest r=pendingBlobDownload;
        if(r==null||!r.sealed||r.pickerStarted||r.workerPending||!browserResumed||!hasWindowFocus())return;
        if(!activeBlob(r)){finishBlobDownload(r,"The source page changed before export.");return;}
        if(!r.exportApproved){
            if(r.reviewShown)return;
            r.reviewShown=true;
            new AlertDialog.Builder(this).setTitle("Choose destination?")
                .setMessage(r.name+"\n"+r.size+" verified staged bytes · "+r.mime+
                    (r.observedWarning.isEmpty()?"":"\n\n"+r.observedWarning)+
                    "\n\nChoose a trusted local document destination.")
                .setPositiveButton("Choose file",(d,w)->{
                    if(!activeBlob(r)){finishBlobDownload(r,"The source page changed.");return;}
                    r.exportApproved=true;
                    blobHandler.post(()->launchBlobPickerIfReady());
                }).setNegativeButton("Cancel",(d,w)->finishBlobDownload(r,null))
                .setOnCancelListener(d->finishBlobDownload(r,null)).show();
            return;
        }
        r.exportCode=nextBlobExportCode;nextBlobExportCode=nextBlobExportCode==BLOB_EXPORT_LAST_CODE?
            BLOB_EXPORT_FIRST_CODE:nextBlobExportCode+1;
        r.pickerStarted=true;
        try{startActivityForResult(BrowserBlobDownload.destination(r.name,r.mime),r.exportCode);}
        catch(RuntimeException unavailable){finishBlobDownload(r,"Android document picker unavailable.");}
    }
    private void receiveBlobExport(int requestCode,int resultCode,Intent data){
        BlobDownloadRequest r=pendingBlobDownload;
        if(r==null||!r.pickerStarted||r.exportCode!=requestCode||!r.sealed||r.workerPending)return;
        if(resultCode!=RESULT_OK||data==null||data.getData()==null){finishBlobDownload(r,null);return;}
        // onActivityResult may precede onResume; onStart restores activeBrowser.
        if(!activeBlob(r)||!"content".equals(data.getData().getScheme())){
            finishBlobDownload(r,"The source page or document destination changed.");return;
        }
        Uri destination=data.getData();r.workerPending=true;
        try{downloadReadbackIo.execute(()->{
            BrowserDownloadContract.DestinationEvidence receipt=null;
            try{receipt=r.stage.export(this,destination,r.cancelled::get);}catch(Exception unavailable){}
            BrowserDownloadContract.DestinationEvidence verified=receipt;
            runOnUiThread(()->{
                r.workerPending=false;
                if(pendingBlobDownload!=r)return;
                finishBlobDownload(r,null);
                if(isFinishing()||isDestroyed())return;
                if(verified==null){notice("Generated file export not verified. The selected file may be incomplete.");return;}
                new AlertDialog.Builder(this).setTitle("Generated file saved")
                    .setMessage(r.name+"\n"+verified.bytes+" bytes saved and read-back verified.\nSHA-256: "+verified.sha256)
                    .setPositiveButton("Done",null).show();
            });
        });}catch(RuntimeException unavailable){finishBlobDownload(r,"Generated file export could not start.");}
    }
    private void clearBlobPageState(BlobDownloadRequest r){
        if(blobSourceMatches(r))try{r.tab.web.evaluateJavascript(BrowserBlobDownload.clearScript(r.key),null);}
        catch(RuntimeException ignored){}
    }
    private void closeBlobStage(BrowserBlobDownload.Stage stage){
        if(stage==null)return;
        // This close must survive the Activity's download executor shutdown.
        // Cancellation is set first; do not block the UI behind an active copy.
        Thread retire=new Thread(()->{try{stage.close();}catch(Exception ignored){}},"browser-blob-close");
        retire.setDaemon(true);retire.start();
    }
    private void cancelBlobDownloadFor(BrowserTab tab){
        BlobDownloadRequest r=pendingBlobDownload;
        if(r!=null&&r.tab==tab)finishBlobDownload(r,r.pickerStarted&&r.workerPending?
            "Generated file save cancelled. The selected file may be incomplete.":
            "Generated file save cancelled because its page changed.");
    }
    private void finishBlobDownload(BlobDownloadRequest r,String message){
        if(r==null||pendingBlobDownload!=r)return;
        pendingBlobDownload=null;r.cancelled.set(true);clearBlobPageState(r);
        if(r.progress!=null){r.progress.dismiss();r.progress=null;}
        closeBlobStage(r.stage);downloadReadbackInFlight.set(false);
        if(message!=null&&!isFinishing()&&!isDestroyed())notice(message);
    }

    private boolean selectedDownloadStillCurrent(BrowserTab tab,long epoch,long selection,String document){
        return current()==tab&&tab.navigationEpoch==epoch&&tab.downloadSelection==selection&&
            activeBrowser==this&&!isFinishing()&&!isDestroyed()&&document.equals(currentCommittedPageLink());
    }
    private boolean offerSelectedPageDownload(BrowserTab tab){
        if(current()!=tab||tab.web.getParent()!=viewport||activeBrowser!=this||isFinishing()||isDestroyed())return false;
        String document=currentCommittedPageLink();
        if(document==null)return false;
        WebView.HitTestResult hit=tab.web.getHitTestResult();
        if(hit==null)return false;
        int kind=hit.getType();String pressed=hit.getExtra();
        long epoch=tab.navigationEpoch,selection=++tab.downloadSelection;
        if(kind==WebView.HitTestResult.SRC_ANCHOR_TYPE||kind==WebView.HitTestResult.IMAGE_TYPE){
            List<BrowserPageDownloadTarget.Item> items=BrowserPageDownloadTarget.direct(
                pressed,kind==WebView.HitTestResult.IMAGE_TYPE);
            if(items.isEmpty())return false;
            showSelectedPageDownloads(tab,epoch,selection,document,items);return true;
        }
        if(kind!=WebView.HitTestResult.SRC_IMAGE_ANCHOR_TYPE)return false;
        // A linked image has two independent URLs. Never mistake its href
        // for its source. Accept the asynchronous answer only if it agrees
        // with the exact native hit and the same visible document/selection.
        if(pressed==null||pressed.isEmpty())return false;
        Handler response=new Handler(Looper.getMainLooper()){
            @Override public void handleMessage(android.os.Message message){
                if(!selectedDownloadStillCurrent(tab,epoch,selection,document))return;
                Bundle node=message.getData();
                List<BrowserPageDownloadTarget.Item> items=BrowserPageDownloadTarget.linkedImage(
                    pressed,node.getString("url"),node.getString("src"));
                if(items.isEmpty())notice("The selected image and link could not be resolved. Long-press again.");
                else showSelectedPageDownloads(tab,epoch,selection,document,items);
            }
        };
        try{tab.web.requestFocusNodeHref(response.obtainMessage());return true;}
        catch(RuntimeException unavailable){return false;}
    }
    private void showSelectedPageDownloads(BrowserTab tab,long epoch,long selection,String document,
            List<BrowserPageDownloadTarget.Item> items){
        if(!selectedDownloadStillCurrent(tab,epoch,selection,document))return;
        if(items.size()==1){reviewSelectedPageDownload(tab,epoch,selection,document,items.get(0));return;}
        ArrayList<String> labels=new ArrayList<>();
        for(BrowserPageDownloadTarget.Item item:items)
            labels.add((item.image()?"Save image":"Download linked file")+" · "+entryHost(item.url()));
        new AlertDialog.Builder(this).setTitle("Save selected item").setItems(labels.toArray(new String[0]),(dialog,index)->
            reviewSelectedPageDownload(tab,epoch,selection,document,items.get(index)))
            .setNegativeButton("Cancel",null).show();
    }
    private void reviewSelectedPageDownload(BrowserTab tab,long epoch,long selection,String document,
            BrowserPageDownloadTarget.Item item){
        if(!selectedDownloadStillCurrent(tab,epoch,selection,document)){
            notice("The page or selection changed. Long-press again.");return;
        }
        // The existing one-shot download consent, session-origin check,
        // Android Downloads and signed Nexus handoff remain authoritative.
        String extension=android.webkit.MimeTypeMap.getFileExtensionFromUrl(item.url());
        String mime=extension==null||extension.isEmpty()?null:android.webkit.MimeTypeMap.getSingleton()
            .getMimeTypeFromExtension(extension.toLowerCase(java.util.Locale.ROOT));
        if(item.image()&&mime!=null&&!mime.startsWith("image/"))mime=null;
        confirmDownload(item.url(),tab.web.getSettings().getUserAgentString(),null,mime,-1,tab.privateProfile!=null);
    }

    /** Owner-requested page-wide direct download discovery; every IPC
     * window remains pinned to the same committed/live tab and document. */
    private record PageBatchScope(BrowserTab tab,long epoch,long selection,String document){}
    private boolean pageBatchCurrent(PageBatchScope scope){return selectedDownloadStillCurrent(scope.tab(),scope.epoch(),scope.selection(),scope.document());}
    private void choosePageBatchDownloads(){
        BrowserTab tab=current();String document=currentCommittedPageLink();
        if(tab==null||document==null||downloadReadbackInFlight.get()){notice("Open a committed page and finish any current file operation.");return;}
        PageBatchScope scope=new PageBatchScope(tab,tab.navigationEpoch,++tab.downloadSelection,document);
        scanPageBatch(scope,items->showPageBatchPicker(scope,items));
    }
    private void scanPageBatch(PageBatchScope scope,java.util.function.Consumer<java.util.List<BrowserPageDownloadBatch.Item>> ready){
        if(!pageBatchCurrent(scope)){notice("The page changed. Open the download picker again.");return;}
        AlertDialog scan=new AlertDialog.Builder(this).setTitle("Inspect visible page links")
            .setMessage("Reading this rendered page; nothing is being downloaded.")
            .setNegativeButton("Cancel",null).create();scan.show();
        java.util.LinkedHashMap<String,BrowserPageDownloadBatch.Item> found=new java.util.LinkedHashMap<>();
        class Pages{
            int total=-1,unavailable;
            void next(int from){
                if(!scan.isShowing())return;
                if(!pageBatchCurrent(scope)){scan.dismiss();notice("The page changed. Reopen the download picker.");return;}
                try{scope.tab().web.evaluateJavascript(BrowserPageDownloadBatch.script(from),raw->{
                    if(!scan.isShowing())return;
                    try{
                        if(!pageBatchCurrent(scope))throw new SecurityException();
                        var page=BrowserPageDownloadBatch.decode(raw,scope.document(),from);
                        if(total>=0&&total!=page.total())throw new SecurityException("Rendered page changed during discovery");
                        total=page.total();unavailable+=page.unavailable();
                        for(var item:page.items()){
                            var prior=found.get(item.url());
                            // A linked image can also be the same direct
                            // file URL; offer one transfer, not duplicates.
                            if(prior==null||"link".equals(prior.kind())&&!"link".equals(item.kind()))found.put(item.url(),item);
                        }
                        scan.setMessage(page.next()+" / "+total+" rendered link and media nodes inspected; "+found.size()+" distinct direct candidates.");
                        if(page.next()<page.total()){scope.tab().web.post(()->next(page.next()));return;}
                        scan.dismiss();if(!pageBatchCurrent(scope))return;
                        if(found.isEmpty()){notice("No eligible direct link, loaded image, media or subtitle was observed.");return;}
                        ready.accept(java.util.List.copyOf(found.values()));
                    }catch(Exception changed){scan.dismiss();notice("The rendered page changed or its source list could not be verified. Select again.");}
                });}catch(RuntimeException unavailable){scan.dismiss();notice("Current page source reading unavailable.");}
            }
        }
        new Pages().next(0);
    }
    private void showPageBatchPicker(PageBatchScope scope,java.util.List<BrowserPageDownloadBatch.Item> items){
        if(!pageBatchCurrent(scope))return;
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(16),dp(10),dp(16),dp(10));
        EditText filter=new EditText(this);filter.setSingleLine(true);filter.setHint("Filter images, files, media or links");form.addView(filter);
        TextView count=label("",12,DesignSystem.MUTED,false);form.addView(count);
        android.widget.ListView list=new android.widget.ListView(this);
        list.setChoiceMode(android.widget.ListView.CHOICE_MODE_MULTIPLE);form.addView(list,new LinearLayout.LayoutParams(-1,dp(300)));
        java.util.LinkedHashSet<String> selected=new java.util.LinkedHashSet<>();
        ArrayList<BrowserPageDownloadBatch.Item> visible=new ArrayList<>();
        Runnable render=()->{
            visible.clear();ArrayList<String> labels=new ArrayList<>();
            for(var item:items)if(item.matches(filter.getText().toString())){visible.add(item);labels.add(item.display());}
            list.setAdapter(new android.widget.ArrayAdapter<>(this,android.R.layout.simple_list_item_multiple_choice,labels));
            list.clearChoices();for(int i=0;i<visible.size();i++)list.setItemChecked(i,selected.contains(visible.get(i).url()));
            count.setText(selected.size()+" selected · "+visible.size()+" shown of "+items.size()+" direct candidates. Hidden or unavailable assets omitted.");
        };
        list.setOnItemClickListener((parent,view,position,id)->{
            if(position<0||position>=visible.size())return;
            String url=visible.get(position).url();if(list.isItemChecked(position))selected.add(url);else selected.remove(url);
            count.setText(selected.size()+" selected · "+visible.size()+" shown of "+items.size()+" direct candidates. Hidden or unavailable assets omitted.");
        });
        LinearLayout bulk=DesignSystem.horizontal(this);
        bulk.addView(control("Select shown",()->{for(var item:visible)selected.add(item.url());render.run();}),new LinearLayout.LayoutParams(0,-2,1));
        bulk.addView(control("Clear selection",()->{selected.clear();render.run();}),new LinearLayout.LayoutParams(0,-2,1));form.addView(bulk);
        filter.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence t,int a,int c,int f){}
            public void onTextChanged(CharSequence t,int a,int b,int c){render.run();}
            public void afterTextChanged(android.text.Editable t){}
        });
        render.run();
        AlertDialog picker=new AlertDialog.Builder(this).setTitle("Choose page downloads")
            .setView(form).setNegativeButton("Cancel",null).setPositiveButton("Review selected",null).show();
        picker.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!pageBatchCurrent(scope)){picker.dismiss();notice("The page changed. Select again.");return;}
            if(selected.isEmpty()){count.setText("Select at least one visible direct candidate.");return;}
            java.util.LinkedHashSet<String> chosen=new java.util.LinkedHashSet<>(selected);
            picker.dismiss();
            // The DOM may have changed without a top-level navigation. Only
            // the owner's exact selected URLs still witnessed in the current
            // rendered page can reach the final review.
            scanPageBatch(scope,current->{
                ArrayList<BrowserPageDownloadBatch.Item> renewed=new ArrayList<>();
                for(var item:current)if(chosen.contains(item.url()))renewed.add(item);
                if(renewed.size()!=chosen.size()){notice("One or more selected sources disappeared from the page. Select again.");return;}
                reviewPageBatch(scope,renewed);
            });
        });
    }
    private record PageBatchPlan(BrowserPageDownloadBatch.Item item,String filename,String mime,String origin,String cookieDigest){}
    private final class PageBatchRun{
        final PageBatchScope scope;final java.util.List<PageBatchPlan> plans;final BrowserDownloadRouteClient.Review route;
        final boolean privateSave;final String agent;final AlertDialog progress;
        final java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        final java.util.ArrayList<String> results=new java.util.ArrayList<>();
        final Handler pageGuard=new Handler(Looper.getMainLooper());
        boolean finished;
        int next,saved,queued,failed;
        PageBatchRun(PageBatchScope scope,java.util.List<PageBatchPlan> plans,BrowserDownloadRouteClient.Review route,boolean privateSave,String agent,AlertDialog progress){
            this.scope=scope;this.plans=plans;this.route=route;this.privateSave=privateSave;this.agent=agent;this.progress=progress;
        }
    }
    private String batchCookieDigest(String url)throws Exception{
        String value=CookieManager.getInstance().getCookie(url);
        if(value==null||value.isBlank())return null;
        if(value.length()>32768||value.indexOf('\r')>=0||value.indexOf('\n')>=0)throw new SecurityException("Site session unavailable");
        return BrowserResearchText.sha(value);
    }
    private static String distinctBatchName(String name,String token,int index){
        String suffix="-"+token+"-"+index;int dot=name.lastIndexOf('.');
        String ext=dot>0&&name.length()-dot<=20?name.substring(dot):"",base=ext.isEmpty()?name:name.substring(0,dot);
        return BrowserResearchText.completePrefix(base,Math.max(1,120-suffix.length()-ext.length()))+suffix+ext;
    }
    private void reviewPageBatch(PageBatchScope scope,java.util.List<BrowserPageDownloadBatch.Item> items){
        if(!pageBatchCurrent(scope)||downloadReadbackInFlight.get())return;
        BrowserDownloadRouteClient.Review route=BrowserDownloadRouteClient.read(this);
        if(route==null){notice("Current IP protection cannot be verified. No batch started.");reviewDownloadProtection();return;}
        boolean privateSave=scope.tab().privateProfile!=null;
        String activeOrigin=privateSave?"":verifiedActiveHttpsOrigin();
        String token=java.util.UUID.randomUUID().toString().substring(0,8);
        ArrayList<PageBatchPlan> plans=new ArrayList<>();StringBuilder review=new StringBuilder();int sessions=0;
        try{
            for(var item:items){
                String origin=BrowserDownloadContract.httpsOriginOf(item.url()),cookie=null;
                if(activeOrigin!=null&&!activeOrigin.isEmpty()&&activeOrigin.equals(origin))cookie=batchCookieDigest(item.url());
                if(cookie==null)origin="";else sessions++;
                String extension=android.webkit.MimeTypeMap.getFileExtensionFromUrl(item.url());
                String mime=extension==null||extension.isEmpty()?null:android.webkit.MimeTypeMap.getSingleton().getMimeTypeFromExtension(extension.toLowerCase(java.util.Locale.ROOT));
                String filename=distinctBatchName(browserDownloadName(item.url(),null,mime),token,plans.size()+1);
                plans.add(new PageBatchPlan(item,filename,mime,origin,cookie));
                String risk=BrowserDownloadRisk.offered(filename,mime);
                review.append("\n\n").append(filename).append("\n").append(item.displayUrl())
                    .append(cookie==null?" · no Browser sign-in":" · reviewed same-site session");
                if(!risk.isEmpty())review.append("\n").append(risk);
            }
        }catch(Exception changed){notice("Site session or selected source unavailable. No batch started.");return;}
        String policy=route.protectedRoute()?"Each file is saved and verified on this exact Control IP protection route.":
            "Public files use Android Downloads without Browser sign-in; reviewed same-site session files are saved and verified directly. Android queued jobs cannot be tied to a later protection activation.";
        TextView text=label(plans.size()+" direct files · "+sessions+" using the original same-site session. "+policy+
            "\nOnly the selected direct URLs are requested; no provider extraction or hidden media recovery. Files may be inaccessible or pages rather than a downloadable asset."+
            (privateSave?" Saved files remain outside this isolated profile.":"")+
            "\nCancel stops future dispatch and the current foreground save; already queued Android jobs remain in Downloads."+review,14,DesignSystem.TEXT,false);
        text.setPadding(dp(16),dp(10),dp(16),dp(10));text.setTextIsSelectable(true);
        ScrollView scroll=new ScrollView(this);scroll.addView(text);
        new AlertDialog.Builder(this).setTitle("Authorize selected page downloads?").setView(scroll).setNegativeButton("Cancel",null)
            .setPositiveButton("Start batch",(d,w)->{
                if(!pageBatchCurrent(scope)||!BrowserDownloadRouteClient.matches(this,route)||!downloadReadbackInFlight.compareAndSet(false,true)){
                    notice("Original page, IP protection or file operation changed. No batch started.");return;}
                AlertDialog progress=new AlertDialog.Builder(this).setTitle("Saving selected files").setMessage("Starting first reviewed file…")
                    .setNegativeButton("Cancel",null).create();
                PageBatchRun run=new PageBatchRun(scope,java.util.List.copyOf(plans),route,privateSave,scope.tab().web.getSettings().getUserAgentString(),progress);
                progress.setOnDismissListener(ignored->run.cancelled.set(true));progress.show();
                run.pageGuard.post(new Runnable(){public void run(){
                    if(run.finished)return;
                    if(!run.progress.isShowing()||!pageBatchCurrent(run.scope))run.cancelled.set(true);
                    else run.pageGuard.postDelayed(this,250);
                }});
                nextPageBatch(run);
            }).show();
    }
    private boolean pageBatchDispatchCurrent(PageBatchRun run)throws Exception{
        if(run.cancelled.get()||!BrowserDownloadRouteClient.matches(getApplicationContext(),run.route))return false;
        java.util.concurrent.FutureTask<Boolean> current=new java.util.concurrent.FutureTask<>(()->!run.cancelled.get()&&pageBatchCurrent(run.scope));
        runOnUiThread(current);
        return current.get(3,java.util.concurrent.TimeUnit.SECONDS);
    }
    private void nextPageBatch(PageBatchRun run){
        if(run.cancelled.get()||!pageBatchCurrent(run.scope)||!BrowserDownloadRouteClient.matches(this,run.route)||run.next>=run.plans.size()){
            finishPageBatch(run);return;
        }
        PageBatchPlan plan=run.plans.get(run.next++);int index=run.next;
        run.progress.setMessage("File "+index+" of "+run.plans.size()+": "+plan.filename());
        try{downloadReadbackIo.execute(()->{
            String result;int disposition=0;
            try{
                if(!pageBatchDispatchCurrent(run))throw new java.util.concurrent.CancellationException();
                if(run.route.protectedRoute()||!plan.origin().isEmpty()){
                    BrowserOriginDownload.Saved saved=BrowserOriginDownload.save(getApplicationContext(),plan.item().url(),plan.origin(),plan.filename(),run.agent,plan.mime(),
                        run.route,run.privateSave,run.cancelled::get,(actual,expected,r,reopening)->runOnUiThread(()->{
                            if(!run.cancelled.get()&&run.progress.isShowing())run.progress.setMessage("File "+index+" of "+run.plans.size()+": "+plan.filename()+"\n"+
                                (reopening?"Resuming exact bytes · ":"")+actual+(expected>=0?" / "+expected:"")+" bytes");
                        }),plan.cookieDigest());
                    disposition=1;result="Verified "+saved.bytes()+" bytes";
                }else{
                    DownloadManager manager=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
                    if(manager==null)throw new IllegalStateException("Android Downloads unavailable");
                    DownloadManager.Request request=new DownloadManager.Request(Uri.parse(plan.item().url()));
                    request.setTitle(plan.filename());request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,plan.filename());
                    request.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                    if(plan.mime()!=null&&!plan.mime().isBlank())request.setMimeType(plan.mime());
                    if(run.agent!=null&&!run.agent.isBlank())request.addRequestHeader("User-Agent",run.agent);
                    if(!pageBatchDispatchCurrent(run)||!BrowserDownloadRouteClient.matches(getApplicationContext(),run.route))throw new java.util.concurrent.CancellationException();
                    long id=manager.enqueue(request);disposition=2;
                    result=!run.privateSave&&!rememberDownload(id,entryHost(plan.item().url()))?"Queued; Browser history unconfirmed":"Queued in Android Downloads (not yet verified)";
                }
            }catch(java.util.concurrent.CancellationException stopped){run.cancelled.set(true);result="Cancelled or reviewed page/route changed";}
            catch(BrowserOriginDownload.SaveFailure failed){result=failed.getMessage();}
            catch(Exception unavailable){result="File could not be saved or queued";}
            final int settled=disposition;final String outcome=result;
            runOnUiThread(()->{
                if(settled==1)run.saved++;else if(settled==2)run.queued++;else run.failed++;
                run.results.add(plan.filename()+": "+outcome);
                nextPageBatch(run);
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){run.failed++;run.results.add(plan.filename()+": Worker unavailable");finishPageBatch(run);}
    }
    private void finishPageBatch(PageBatchRun run){
        if(run.finished)return;run.finished=true;run.pageGuard.removeCallbacksAndMessages(null);
        boolean stopped=run.cancelled.get()||run.next<run.plans.size();
        run.cancelled.set(true);if(run.progress.isShowing())run.progress.dismiss();downloadReadbackInFlight.set(false);
        if(isFinishing()||isDestroyed())return;
        String summary=run.saved+" verified saves · "+run.queued+" Android queued · "+run.failed+" unconfirmed/failed · "+
            (run.plans.size()-run.next)+" not started.";
        TextView text=label(summary+"\n"+(stopped?"Batch stopped. Already queued Android jobs may continue.":"Batch dispatch finished.")+
            "\n\n"+String.join("\n",run.results),14,DesignSystem.TEXT,false);
        text.setPadding(dp(16),dp(10),dp(16),dp(10));text.setTextIsSelectable(true);
        ScrollView scroll=new ScrollView(this);scroll.addView(text);
        new AlertDialog.Builder(this).setTitle("Selected download results").setView(scroll).setPositiveButton("Close",null).show();
    }

    private static String browserDownloadName(String url,String disposition,String mime){
        String name=android.webkit.URLUtil.guessFileName(url,disposition,mime).replaceAll("[^\\p{L}\\p{N}._ -]","_");
        if(name.isBlank()||name.equals(".")||name.equals(".."))name="download";
        return name.length()>120?name.substring(name.length()-120):name;
    }
    private static boolean hasBrowserDownloadSession(String url){
        try{String cookie=CookieManager.getInstance().getCookie(url);return cookie!=null&&!cookie.isBlank();}
        catch(RuntimeException unavailable){return false;}
    }
    private void confirmDownload(String url, String agent, String disposition, String mime, long length,boolean privateDownload) {
        if(!BrowserNavigationPolicy.isWeb(url)){notice("Download URL is not supported");return;}
        Uri uri=Uri.parse(url);
        String host=uri.getHost()==null?"website":uri.getHost();
        String filename=browserDownloadName(url,disposition,mime);
        String size=length>=0?(" · "+(length/1024)+" KB"):"";
        String warning=BrowserDownloadRisk.offered(filename,mime);
        BrowserTab originTab=current();
        long epoch=originTab==null?-1:originTab.navigationEpoch;
        String origin=privateDownload?"":BrowserDownloadContract.httpsOriginOf(url);
        boolean signedIn=!origin.isEmpty()&&origin.equals(verifiedActiveHttpsOrigin())&&
            originTab!=null&&hasBrowserDownloadSession(url);
        BrowserDownloadRouteClient.Review route=BrowserDownloadRouteClient.read(this);
        String routeDescription=route==null?
            "Current download protection could not be verified. No ordinary download will be started.":
            route.protectedRoute()?"Save in Browser on this verified local protection route; a route change stops the save.":
            "No Control public-IP protection is currently requested.";
        // A single visible offer can choose exactly one route. Navigation can
        // change underneath a modal dialog, including during Nexus discovery.
        java.util.function.BooleanSupplier stillCurrent=()->originTab!=null&&originTab==current()&&
            originTab.navigationEpoch==epoch&&originTab.web.getParent()==viewport&&activeBrowser==this&&
            !isFinishing()&&!isDestroyed()&&(!signedIn||origin.equals(verifiedActiveHttpsOrigin()));
        java.util.concurrent.atomic.AtomicBoolean answered=new java.util.concurrent.atomic.AtomicBoolean();
        java.util.function.BooleanSupplier claimReview=()->{
            if(!answered.compareAndSet(false,true))return false;
            if(stillCurrent.getAsBoolean())return true;
            notice("The page changed. Start the download again from its page.");
            return false;
        };
        AlertDialog.Builder downloadDialog=new AlertDialog.Builder(this)
            .setTitle("Save download?")
            .setMessage(filename+"\n"+host+size+"\n\n"+routeDescription+"\n\n"+(signedIn?
                "Save using this site’s signed-in session. The session won’t be forwarded to another site.":
                route!=null&&route.protectedRoute()?"Save without sharing Browser sign-in.":
                "Save with Android Downloads without sharing Browser sign-in, when no Control protection is requested.")+
                (privateDownload?" The saved file remains outside this isolated profile.":"")+
                (warning.isEmpty()?"":"\n\n"+warning))
            .setPositiveButton(route==null?"Review IP protection":"Save", (dialog,which)->{
                if(!claimReview.getAsBoolean())return;
                if(route==null){reviewDownloadProtection();return;}
                if(!BrowserDownloadRouteClient.matches(this,route)){
                    notice("IP protection is unavailable or changed. Review the download again.");return;
                }
                if(signedIn||route.protectedRoute()){
                    saveVerifiedBrowserDownload(url,signedIn?origin:"",filename,agent,mime,route,privateDownload);return;
                }
                try {
                    DownloadManager.Request req=new DownloadManager.Request(uri);
                    req.setTitle(filename);
                    req.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,filename);
                    req.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                    if(mime!=null&&!mime.isBlank()) req.setMimeType(mime);
                    if(agent!=null&&!agent.isBlank())req.addRequestHeader("User-Agent",agent);
                    DownloadManager manager=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
                    if(manager==null)throw new IllegalStateException("Android download service unavailable");
                    // Android's queued DownloadManager cannot bind a job to
                    // a reviewed VPN generation. Keep it ordinary-only.
                    if(!BrowserDownloadRouteClient.matches(this,route)){
                        notice("IP protection changed. No Android download was queued.");return;
                    }
                    long downloadId=manager.enqueue(req);
                    if(!privateDownload&&!rememberDownload(downloadId,host))
                        notice("Android queued the file, but Browser history could not be saved.");
                    else notice("Download queued in Android Downloads");
                }catch(Exception e){notice("Download could not be queued.");}
            }).setNegativeButton("Cancel",(d,w)->answered.set(true))
            .setOnDismissListener(d->answered.set(true));
        if(!privateDownload&&BrowserDownloadContract.supportedUrl(url))downloadDialog.setNeutralButton("Send to Nexus",
            (dialog,which)->{if(claimReview.getAsBoolean())new BrowserDownloadPanel(this).choose(url,stillCurrent);});
        downloadDialog.show();
    }
    private void reviewDownloadProtection(){
        startActivity(new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true));
    }
    private void saveVerifiedBrowserDownload(String url,String origin,String filename,String agent,String mime,
            BrowserDownloadRouteClient.Review route,boolean privateDownload){
        if(!downloadReadbackInFlight.compareAndSet(false,true)){notice("Another Browser save or file check is in progress.");return;}
        java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Saving "+filename)
            .setMessage(route.protectedRoute()?"Downloading on the reviewed IP protection route and checking saved bytes…":
                "Downloading from the signed-in site and checking saved bytes…")
            .setNegativeButton("Cancel",(d,w)->cancelled.set(true)).create();
        progress.setOnDismissListener(d->cancelled.set(true));
        progress.show();
        try{downloadReadbackIo.execute(()->{
            BrowserOriginDownload.Saved saved=null;
            String problem="The site or destination could not complete the download.";
            java.util.concurrent.atomic.AtomicInteger resumed=new java.util.concurrent.atomic.AtomicInteger();
            try{saved=BrowserOriginDownload.save(getApplicationContext(),url,origin,filename,agent,mime,route,privateDownload,cancelled::get,
                (actual,expected,continuations,reopening)->{
                    resumed.set(continuations);
                    String text=reopening?"Resuming the exact original file on its reviewed route…":
                        expected>=0&&actual==expected?"All expected bytes received; verifying saved file…":
                        continuations>0?"Receiving resumed bytes…":"Receiving file…";
                    String count=actual+(expected>=0?" / "+expected:"")+" bytes"+(continuations>0?" · "+continuations+" continuation(s)":"");
                    runOnUiThread(()->{if(!cancelled.get()&&!isFinishing()&&!isDestroyed()&&progress.isShowing())progress.setMessage(text+"\n"+count);});
                });}
            catch(java.util.concurrent.CancellationException stopped){return;}
            catch(BrowserOriginDownload.SaveFailure failure){problem=failure.getMessage();}
            catch(Exception unavailable){}
            finally{downloadReadbackInFlight.set(false);}
            final BrowserOriginDownload.Saved receipt=saved;
            final String failure=problem;
            runOnUiThread(()->{
                if(isFinishing()||isDestroyed()||!progress.isShowing())return;
                progress.dismiss();
                if(receipt==null){notice(failure);return;}
                new AlertDialog.Builder(this).setTitle("Saved to Downloads")
                    .setMessage(filename+"\n"+receipt.bytes()+" bytes matched the saved file before publication."+
                        (resumed.get()>0?"\nContinued the exact original byte stream "+resumed.get()+" time(s) on the reviewed route.":""))
                    .setNeutralButton("Review file",(d,w)->reviewBrowserSavedFile(filename,
                        signedInSavedSource(receipt.uri(),receipt.bytes(),receipt.sha256()),null))
                    .setPositiveButton("Done",null).show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){
            downloadReadbackInFlight.set(false);progress.dismiss();notice("The download could not start.");
        }
    }
    private boolean rememberDownload(long id,String host){
        try{BrowserManagedDownloadJournal.remember(browserPrefs,id,host,System.currentTimeMillis());return true;}
        catch(Exception unavailable){return false;}
    }
    private void showDownloadProgress(){
        DownloadManager manager=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
        if(manager==null){notice("Android Download Manager unavailable");return;}
        LinearLayout pane=DesignSystem.vertical(this);
        pane.setPadding(dp(18),dp(16),dp(18),dp(14));
        TextView info=label("Checking Android Downloads...",12,DesignSystem.TEXT,false);
        ScrollView receipts=new ScrollView(this);
        receipts.addView(info);
        add(pane,receipts);
        receipts.getLayoutParams().height=Math.min(dp(325),getResources().getDisplayMetrics().heightPixels/3);
        List<SavedBrowserDownload> completed=new ArrayList<>(),cancelable=new ArrayList<>(),retryable=new ArrayList<>();
        TextView cancel=control("Cancel an active download",()->chooseDownloadCancellation(manager,cancelable));
        cancel.setEnabled(false);add(pane,cancel);
        TextView retry=control("Retry a failed download",()->chooseDownloadRetry(manager,retryable));
        retry.setEnabled(false);add(pane,retry);
        TextView open=control("Open or preview a saved file",()->chooseDownloadReadback(manager,completed,true));
        TextView verify=control("Verify a saved file",()->chooseDownloadReadback(manager,completed,false));
        open.setEnabled(false);verify.setEnabled(false);
        add(pane,open);add(pane,verify);
        add(pane,control("Verified Browser saves",this::showSignedInSaves));
        AlertDialog dialog=new AlertDialog.Builder(this)
            .setTitle("Browser downloads")
            .setView(pane)
            .setNeutralButton("System Downloads",(d,w)->{
                try{startActivity(new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS));}
                catch(Exception error){notice("Android Downloads unavailable");}
            })
            .setNegativeButton("Specialist transfers",(d,w)->new BrowserDownloadPanel(this).show())
            .setPositiveButton("Close",null).create();
        Handler updater=new Handler(Looper.getMainLooper());
        final Runnable[] runner=new Runnable[1];
        runner[0]=()->{
            if(!dialog.isShowing())return;
            completed.clear();cancelable.clear();retryable.clear();retry.setEnabled(false);cancel.setEnabled(false);open.setEnabled(false);verify.setEnabled(false);
            try{
                JSONArray saved=new JSONArray(browserPrefs.getString("downloads","[]"));
                List<Long> ids=new ArrayList<>();
                List<String> hosts=new ArrayList<>();
                StringBuilder cancelledRows=new StringBuilder();
                for(int i=0;i<saved.length()&&i<40;i++){
                    JSONObject entry=saved.optJSONObject(i);
                    if(entry!=null&&entry.optLong("id",0)>0){
                        if(entry.optLong("cancelled_ms",0)>0){
                            if(cancelledRows.length()>0)cancelledRows.append("\n\n");
                            cancelledRows.append(entry.optString("host","Download")).append(" • Cancelled by owner");
                        }else{
                            ids.add(entry.optLong("id"));
                            hosts.add(entry.optString("host","Download"));
                        }
                    }
                }
                if(ids.isEmpty()){info.setText(cancelledRows.length()==0?"No browser downloads queued.":cancelledRows.toString());}
                else{
                    long[] filters=new long[ids.size()];
                    for(int i=0;i<ids.size();i++)filters[i]=ids.get(i);
                    StringBuilder rows=new StringBuilder();
                    int displayed=0;
                    try(Cursor cursor=manager.query(
                            new DownloadManager.Query().setFilterById(filters))){
                        if(cursor!=null)while(cursor.moveToNext()){
                            long id=cursor.getLong(cursor.getColumnIndexOrThrow(
                                DownloadManager.COLUMN_ID));
                            int ix=ids.indexOf(id);
                            if(ix<0)continue;
                            int status=cursor.getInt(cursor.getColumnIndexOrThrow(
                                DownloadManager.COLUMN_STATUS));
                            long received=cursor.getLong(cursor.getColumnIndexOrThrow(
                                DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR));
                            long total=cursor.getLong(cursor.getColumnIndexOrThrow(
                                DownloadManager.COLUMN_TOTAL_SIZE_BYTES));
                            String state=status==DownloadManager.STATUS_SUCCESSFUL?"Android reports saved":
                                status==DownloadManager.STATUS_FAILED?"Failed":
                                status==DownloadManager.STATUS_RUNNING?"Downloading":
                                status==DownloadManager.STATUS_PAUSED?"Paused":"Pending";
                            if(rows.length()>0)rows.append("\n\n");
                            rows.append(hosts.get(ix)).append(" • ").append(state);
                            if(status==DownloadManager.STATUS_FAILED||status==DownloadManager.STATUS_PAUSED){
                                int reason=cursor.getInt(cursor.getColumnIndexOrThrow(DownloadManager.COLUMN_REASON));
                                rows.append(" (Android reason ").append(reason).append(")");
                                if(status==DownloadManager.STATUS_PAUSED)rows.append(" • Android manages resumption");
                                if(status==DownloadManager.STATUS_FAILED&&BrowserManagedDownloadRetry.recoverable(reason)){
                                    try{
                                        BrowserManagedDownloadJournal.retryIdentity(browserPrefs,id);
                                        String original=cursor.getString(cursor.getColumnIndexOrThrow(DownloadManager.COLUMN_URI));
                                        if(BrowserManagedDownloadRetry.publicSource(original,hosts.get(ix)))
                                            retryable.add(new SavedBrowserDownload(id,hosts.get(ix),
                                                cursor.getString(cursor.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE))));
                                    }catch(Exception notAdmitted){rows.append(" • Check Android Downloads for any earlier retry");}
                                }
                            }
                            if(total>0){
                                rows.append("\n").append(received/1024).append(" / ")
                                    .append(total/1024).append(" KB");
                                if(status==DownloadManager.STATUS_RUNNING)
                                    rows.append(" • ").append(received*100/total).append("%");
                            }
                            String name=cursor.getString(cursor.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE));
                            if(status==DownloadManager.STATUS_SUCCESSFUL)
                                completed.add(new SavedBrowserDownload(id,hosts.get(ix),name));
                            else if(activeDownloadStatus(status))
                                cancelable.add(new SavedBrowserDownload(id,hosts.get(ix),name));
                            displayed++;
                        }
                    }
                    open.setEnabled(!completed.isEmpty());verify.setEnabled(!completed.isEmpty());cancel.setEnabled(!cancelable.isEmpty());retry.setEnabled(!retryable.isEmpty());
                    if(displayed==0&&cancelledRows.length()==0)rows.append("No matching Android download receipts.");
                    if(cancelledRows.length()>0){if(rows.length()>0)rows.append("\n\n");rows.append(cancelledRows);}
                    info.setText(rows.toString());
                }
            }catch(Exception failure){info.setText("Android download status unavailable: "+
                failure.getClass().getSimpleName());}
            updater.postDelayed(runner[0],1100);
        };
        dialog.setOnDismissListener(d->updater.removeCallbacks(runner[0]));
        dialog.show();
        updater.post(runner[0]);
    }

    private record DownloadRetryReview(BrowserManagedDownloadJournal.CancelIdentity original,
            String url,String title,String mime,int reason){}
    private DownloadRetryReview reviewDownloadRetry(DownloadManager manager,long id)throws Exception{
        BrowserManagedDownloadJournal.CancelIdentity original=BrowserManagedDownloadJournal.retryIdentity(browserPrefs,id);
        try(Cursor row=manager.query(new DownloadManager.Query().setFilterById(id))){
            if(row==null||!row.moveToFirst()||row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_ID))!=id||
                row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS))!=DownloadManager.STATUS_FAILED)
                throw new java.io.IOException("No matching failed Android download.");
            int reason=row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_REASON));
            String url=row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_URI));
            String name=row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_TITLE));
            String mime=row.getString(row.getColumnIndexOrThrow(DownloadManager.COLUMN_MEDIA_TYPE));
            if(row.moveToNext()||!BrowserManagedDownloadRetry.recoverable(reason)||
                !BrowserManagedDownloadRetry.publicSource(url,original.host()))
                throw new java.io.IOException("Retry from the original webpage instead.");
            return new DownloadRetryReview(original,url,name,mime,reason);
        }
    }
    private void chooseDownloadRetry(DownloadManager manager,List<SavedBrowserDownload> recent){
        List<SavedBrowserDownload> choices=new ArrayList<>(recent);
        if(choices.isEmpty()){notice("No recoverable failed public downloads.");return;}
        CharSequence[] labels=choices.stream().map(SavedBrowserDownload::label).toArray(CharSequence[]::new);
        new AlertDialog.Builder(this).setTitle("Choose download to retry").setItems(labels,(d,which)->{
            if(which<0||which>=choices.size())return;
            try{
                DownloadRetryReview review=reviewDownloadRetry(manager,choices.get(which).id);
                // DownloadManager cannot bind a queued retry to a specific
                // protected network. Keep the requested route intact and
                // recommend the existing signed Nexus routing workflow.
                if(!BrowserDownloadRouteClient.ordinary(this)){
                    notice("Privacy protection is requested or active. Reopen the source and use the protected transfer workflow.");return;
                }
                String filename=BrowserManagedDownloadRetry.newFilename(review.title(),
                    java.util.UUID.randomUUID().toString());
                new AlertDialog.Builder(this).setTitle("Retry download?")
                    .setMessage(review.original().host()+"\n"+filename+"\n\nStart a new ordinary Android download without Browser sign-in. The original receipt and any existing file remain untouched.")
                    .setPositiveButton("Start again",(a,b)->retryManagedDownload(manager,review,filename))
                    .setNegativeButton("Cancel",null).show();
            }catch(Exception unavailable){notice("Retry is no longer available. Reopen its original webpage.");}
        }).setNegativeButton("Cancel",null).show();
    }
    private void retryManagedDownload(DownloadManager manager,DownloadRetryReview review,String filename){
        boolean reserved=false;
        try{
            if(activeBrowser!=this||isFinishing()||isDestroyed()||
                !BrowserDownloadRouteClient.ordinary(this)||
                !review.equals(reviewDownloadRetry(manager,review.original().id()))){
                notice("The download or privacy route changed. Review it again.");return;
            }
            DownloadManager.Request request=new DownloadManager.Request(Uri.parse(review.url()));
            request.setTitle(filename);
            request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,filename);
            request.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
            if(review.mime()!=null&&!review.mime().isBlank())request.setMimeType(review.mime());
            // No cookie, Referer, opaque session header or original private
            // profile is replayed. A new filename cannot overwrite old output.
            BrowserManagedDownloadJournal.reserveRetry(browserPrefs,review.original(),System.currentTimeMillis());
            reserved=true;
            if(!BrowserDownloadRouteClient.ordinary(this)){
                BrowserManagedDownloadJournal.releaseUndispatchedRetry(browserPrefs,review.original());
                notice("Privacy route changed. No retry was queued. Reopen the original webpage.");return;
            }
            long id=manager.enqueue(request);
            BrowserManagedDownloadJournal.retainRetry(browserPrefs,review.original(),id,System.currentTimeMillis());
            notice("New download queued. Original receipt retained.");
        }catch(Exception unavailable){
            notice(reserved?"Retry could not be reconciled. Check Android Downloads before starting again.":
                "Could not prepare retry. Reopen the original webpage.");
        }
    }

    private static boolean activeDownloadStatus(int status){
        return status==DownloadManager.STATUS_PENDING||status==DownloadManager.STATUS_RUNNING||status==DownloadManager.STATUS_PAUSED;
    }
    private static BrowserManagedDownloadCancellation.Status cancellationStatus(DownloadManager manager,long id){
        try(Cursor row=manager.query(new DownloadManager.Query().setFilterById(id))){
            if(row==null)return BrowserManagedDownloadCancellation.Status.UNKNOWN;
            if(!row.moveToFirst())return BrowserManagedDownloadCancellation.Status.ABSENT;
            if(row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_ID))!=id)return BrowserManagedDownloadCancellation.Status.UNKNOWN;
            int status=row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));
            if(row.moveToNext())return BrowserManagedDownloadCancellation.Status.UNKNOWN;
            return activeDownloadStatus(status)?BrowserManagedDownloadCancellation.Status.ACTIVE:
                (status==DownloadManager.STATUS_SUCCESSFUL||status==DownloadManager.STATUS_FAILED?
                    BrowserManagedDownloadCancellation.Status.TERMINAL:BrowserManagedDownloadCancellation.Status.UNKNOWN);
        }
    }
    private void chooseDownloadCancellation(DownloadManager manager,List<SavedBrowserDownload> recent){
        List<SavedBrowserDownload> choices=new ArrayList<>(recent);
        if(choices.isEmpty()){notice("No active Browser download to cancel");return;}
        CharSequence[] labels=new CharSequence[choices.size()];
        for(int i=0;i<choices.size();i++)labels[i]=choices.get(i).label();
        new AlertDialog.Builder(this).setTitle("Choose download to cancel")
            .setItems(labels,(d,which)->{
                if(which<0||which>=choices.size())return;
                SavedBrowserDownload selected=choices.get(which);
                try{
                    BrowserManagedDownloadJournal.CancelIdentity review=BrowserManagedDownloadJournal.cancelIdentity(browserPrefs,selected.id);
                    if(!selected.host.equals(review.host())||cancellationStatus(manager,selected.id)!=BrowserManagedDownloadCancellation.Status.ACTIVE){
                        notice("This download is no longer active.");return;
                    }
                    new AlertDialog.Builder(this).setTitle("Cancel download?")
                        .setMessage(selected.label()+"\n\nAndroid removes the partial file when cancelling. "
                            +"If the download finishes at the exact moment you cancel, Android may remove that file too. "
                            +"A download already reported as complete will not be removed.")
                        .setPositiveButton("Cancel download",(confirmation,w)->cancelManagedDownload(manager,review))
                        .setNegativeButton("Keep downloading",null).show();
                }catch(Exception unavailable){notice("Download is no longer available for cancellation.");}
            }).setNegativeButton("Close",null).show();
    }
    private void cancelManagedDownload(DownloadManager manager,BrowserManagedDownloadJournal.CancelIdentity review){
        if(isFinishing()||isDestroyed())return;
        try{downloadReadbackIo.execute(()->{
            String message="Android cancellation could not be confirmed.";
            try{
                var result=BrowserManagedDownloadCancellation.cancel(review.id(),
                    ()->review.equals(BrowserManagedDownloadJournal.cancelIdentity(browserPrefs,review.id())),
                    new BrowserManagedDownloadCancellation.Provider(){
                        public BrowserManagedDownloadCancellation.Status status(long id){return cancellationStatus(manager,id);}
                        public int remove(long id){return manager.remove(id);}
                    });
                if(result==BrowserManagedDownloadCancellation.Result.NO_LONGER_ACTIVE)
                    message="Download is no longer active. Nothing was removed.";
                else if(result==BrowserManagedDownloadCancellation.Result.CANCELLED){
                    message="Download cancelled by Android; Browser receipt could not be saved.";
                    BrowserManagedDownloadJournal.retainCancellation(browserPrefs,review,System.currentTimeMillis());
                    message="Download cancelled.";
                }
            }catch(Exception unavailable){/* No retry: removal may already have occurred. */}
            String outcome=message;
            runOnUiThread(()->{if(!isFinishing()&&!isDestroyed())notice(outcome);});
        });}catch(java.util.concurrent.RejectedExecutionException stopped){notice("Download cancellation could not start.");}
    }

    private void showSignedInSaves(){
        OwnerWorkspace page=new OwnerWorkspace(this,"Verified Browser saves");
        TextView info=page.text("Opening local download receipts…",14,DesignSystem.MUTED,false);
        page.add(page.body,info);page.show();
        try{downloadReadbackIo.execute(()->{
            List<BrowserDownloadReceipts.Row> rows;
            try{
                if(BrowserDownloadReceipts.ACTIVE.compareAndSet(false,true)){
                    try{BrowserDownloadReceipts.recover(getApplicationContext());}
                    finally{BrowserDownloadReceipts.ACTIVE.set(false);}
                }
                rows=BrowserDownloadReceipts.saved(getApplicationContext());
            }catch(Exception unavailable){
                runOnUiThread(()->{if(page.dialog.isShowing())info.setText("Could not reconcile saved files. Check Android Downloads before retrying.");});
                return;
            }
            runOnUiThread(()->{
                if(!page.dialog.isShowing()||isDestroyed()||isFinishing())return;
                info.setText(rows.isEmpty()?"No verified Browser save receipts.":"Open a saved file or compare it against the bytes Browser received.");
                for(BrowserDownloadReceipts.Row row:rows)
                    page.row("storage",row.name(),row.bytes()+" bytes · Review saved file",()->reviewBrowserSavedFile(
                        row.name(),signedInSavedSource(row),()->verifySignedInSave(row)));
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){info.setText("Saved file receipts unavailable.");}
    }
    private void verifySignedInSave(BrowserDownloadReceipts.Row row){
        if(!downloadReadbackInFlight.compareAndSet(false,true)){notice("Another Browser save or verification is in progress.");return;}
        java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Verifying saved file")
            .setMessage(row.name()).setNegativeButton("Cancel",(d,w)->cancelled.set(true)).create();
        progress.setOnDismissListener(d->cancelled.set(true));progress.show();
        try{downloadReadbackIo.execute(()->{
            boolean matches=false;
            try{BrowserDownloadReceipts.verify(getApplicationContext(),row,cancelled::get);matches=true;}
            catch(java.util.concurrent.CancellationException stopped){return;}
            catch(Exception unavailable){}
            finally{downloadReadbackInFlight.set(false);}
            final boolean verified=matches;
            runOnUiThread(()->{
                if(!progress.isShowing()||isFinishing()||isDestroyed())return;
                progress.dismiss();
                new AlertDialog.Builder(this).setTitle(verified?"Saved file verified":"Saved file not verified")
                    .setMessage(verified?"The saved bytes match the original Browser transfer.":"The file is missing, unavailable, or no longer matches the original Browser transfer.")
                    .setPositiveButton("Close",null).show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){
            downloadReadbackInFlight.set(false);progress.dismiss();notice("The saved file check could not start.");
        }
    }

    private static final class SavedBrowserDownload {
        final long id;
        final String host,title;
        SavedBrowserDownload(long id,String host,String title){
            this.id=id;this.host=host;this.title=title;
        }
        String label(){return (title==null||title.isBlank()?"Saved file":title)+" • "+host;}
    }
    private static final class DownloadReadbackIdentity {
        final Uri uri;
        final long received,reported;
        DownloadReadbackIdentity(Uri uri,long received,long reported){this.uri=uri;this.received=received;this.reported=reported;}
        boolean same(DownloadReadbackIdentity later){
            return uri.equals(later.uri)&&received==later.received&&reported==later.reported;
        }
    }
    private static DownloadReadbackIdentity completedDownloadIdentity(DownloadManager manager,long id)throws java.io.IOException{
        try(Cursor row=manager.query(new DownloadManager.Query().setFilterById(id))){
            if(row==null||!row.moveToFirst()||row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_ID))!=id||
                row.getInt(row.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS))!=DownloadManager.STATUS_SUCCESSFUL)
                throw new java.io.IOException("Download is no longer available as a saved file");
            Uri location=manager.getUriForDownloadedFile(id);
            if(location==null||!"content".equals(location.getScheme()))throw new java.io.IOException("No readable Android download destination");
            return new DownloadReadbackIdentity(location,
                row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR)),
                row.getLong(row.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES)));
        }
    }
    private void chooseDownloadReadback(DownloadManager manager,List<SavedBrowserDownload> recent,boolean inspect){
        List<SavedBrowserDownload> choices=new ArrayList<>(recent);
        if(choices.isEmpty()){notice("No saved browser file is available");return;}
        CharSequence[] labels=new CharSequence[choices.size()];
        for(int i=0;i<choices.size();i++)labels[i]=choices.get(i).label();
        new AlertDialog.Builder(this).setTitle(inspect?"Open a saved browser file":"Verify a saved browser file")
            .setItems(labels,(d,which)->{
                if(which<0||which>=choices.size())return;
                SavedBrowserDownload download=choices.get(which);
                if(inspect)reviewBrowserSavedFile(download.label(),managedSavedSource(manager,download.id),
                    ()->verifyBrowserDownload(manager,download));
                else verifyBrowserDownload(manager,download);
            }).setNegativeButton("Cancel",null).show();
    }
    private BrowserSavedFileReview.Source managedSavedSource(DownloadManager manager,long id){
        return new BrowserSavedFileReview.Source(){
            @Override public BrowserSavedFileReview.Identity identity()throws Exception{
                DownloadReadbackIdentity receipt=completedDownloadIdentity(manager,id);
                long expected=BrowserDownloadContract.completedLength(receipt.received,receipt.reported);
                BrowserDownloadContract.DestinationEvidence prior=BrowserManagedDownloadJournal.read(
                    browserPrefs,id,receipt.uri.toString(),expected);
                return new BrowserSavedFileReview.Identity(receipt.uri,
                    BrowserSavedFileReview.mime(manager.getMimeTypeForDownloadedFile(id)),
                    prior==null?expected:prior.bytes,prior==null?null:prior.sha256);
            }
            @Override public android.os.ParcelFileDescriptor open()throws Exception{return manager.openDownloadedFile(id);}
        };
    }
    private BrowserSavedFileReview.Source signedInSavedSource(BrowserDownloadReceipts.Row row){
        return signedInSavedSource(row.uri(),row.bytes(),row.sha256());
    }
    private BrowserSavedFileReview.Source signedInSavedSource(Uri uri,long bytes,String sha256){
        return new BrowserSavedFileReview.Source(){
            @Override public BrowserSavedFileReview.Identity identity()throws Exception{
                BrowserDownloadReceipts.Destination file=BrowserDownloadReceipts.identity(getApplicationContext(),uri);
                if(file==null||file.pending()||sha256==null)throw new java.io.IOException("No matching published saved file.");
                return new BrowserSavedFileReview.Identity(uri,
                    BrowserSavedFileReview.mime(getContentResolver().getType(uri)),bytes,sha256);
            }
            @Override public android.os.ParcelFileDescriptor open()throws Exception{
                return getContentResolver().openFileDescriptor(uri,"r");
            }
        };
    }
    private void reviewBrowserSavedFile(String title,BrowserSavedFileReview.Source source,Runnable verification){
        OwnerWorkspace page=new OwnerWorkspace(this,"Saved browser file");
        TextView info=page.text("Opening the local file…",14,DesignSystem.MUTED,false);
        page.add(page.body,page.text(title,20,DesignSystem.TEXT,true));page.gap(8);page.add(page.body,info);
        java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        page.dialog.setOnDismissListener(ignored->cancelled.set(true));
        page.show();
        if(!page.dialog.isShowing())return;
        try{downloadReadbackIo.execute(()->{
            if(cancelled.get())return;
            BrowserSavedFileReview.Reviewed result;
            try{result=BrowserSavedFileReview.inspect(source,cancelled::get);}
            catch(Exception unavailable){
                runOnUiThread(()->{if(page.dialog.isShowing())
                    info.setText("The saved file is missing, changed, or not readable.");});
                return;
            }
            runOnUiThread(()->{
                if(!page.dialog.isShowing()||isFinishing()||isDestroyed()){
                    if(result.preview()!=null)result.preview().recycle();
                    return;
                }
                info.setText(android.text.format.Formatter.formatFileSize(this,result.stat().st_size)+
                    " · "+(result.preview()!=null?"Local image preview":"Local file, no inline preview"));
                String filename=title.contains(" • ")?title.substring(0,title.lastIndexOf(" • ")):title;
                String warning=BrowserDownloadRisk.observed(filename,result.identity().mime(),result.kind());
                if(!warning.isEmpty())page.add(page.body,page.text(warning,14,DesignSystem.WARNING,false));
                else page.add(page.body,page.text("Local file type reviewed; no malware scan was performed.",12,DesignSystem.MUTED,false));
                if(result.preview()!=null){
                    android.widget.ImageView image=new android.widget.ImageView(this);
                    image.setImageBitmap(result.preview());image.setAdjustViewBounds(true);
                    image.setMaxHeight(dp(430));image.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
                    image.setContentDescription("Preview of "+title);page.add(page.body,image);
                    page.dialog.setOnDismissListener(ignored->{
                        cancelled.set(true);image.setImageDrawable(null);
                    });
                }
                page.heading("Actions");
                page.row("arrow","Open with another app","Give the selected Android app read access to this file",
                    ()->openReviewedBrowserFile(page,source,result,cancelled::get));
                page.row("storage","Save a verified copy…","Choose a new local file; reopen it and compare its bytes",
                    ()->chooseSavedCopy(title,source,result));
                if(verification!=null)page.row("shield","Verify saved file","Read and check the saved bytes",
                    ()->{page.dialog.dismiss();verification.run();});
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){info.setText("The saved file could not be opened.");}
    }
    private void chooseSavedCopy(String title,BrowserSavedFileReview.Source source,BrowserSavedFileReview.Reviewed reviewed){
        if(pendingSavedCopy!=null||downloadReadbackInFlight.get()){notice("Finish the current file operation first.");return;}
        Intent choose=new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType(reviewed.identity().mime()).putExtra(Intent.EXTRA_LOCAL_ONLY,true);
        // The managed-download review title also includes the website as a
        // display label. Don't add that site to the exported filename.
        int divider=title.lastIndexOf(" • ");
        String name=divider>=0?title.substring(0,divider):title;
        choose.putExtra(Intent.EXTRA_TITLE,name.isBlank()?"download":name);
        pendingSavedCopy=new CopyChoice(source,reviewed);
        try{startActivityForResult(choose,SAVED_COPY_CODE);}
        catch(Exception unavailable){pendingSavedCopy=null;notice("No local document picker is available.");}
    }
    private void finishSavedCopy(int resultCode,Intent data){
        CopyChoice choice=pendingSavedCopy;pendingSavedCopy=null;
        if(resultCode!=RESULT_OK)return;
        Uri target=data==null?null:data.getData();
        if(choice==null||target==null||!"content".equals(target.getScheme())||
            !android.provider.DocumentsContract.isDocumentUri(this,target)){
            notice("File choice expired or unavailable. Nothing was copied.");return;
        }
        if(!downloadReadbackInFlight.compareAndSet(false,true)){notice("File operation busy. Nothing was copied.");return;}
        java.util.concurrent.atomic.AtomicBoolean stopped=new java.util.concurrent.atomic.AtomicBoolean();
        AlertDialog status=new AlertDialog.Builder(this).setTitle("Copying and verifying")
            .setMessage("The chosen local file will be reopened and compared with the saved Browser file.")
            .setCancelable(false).setNegativeButton("Stop",(dialog,which)->{
                stopped.set(true);notice("Copy not confirmed. Check the chosen file before retrying.");
            }).create();
        status.show();
        try{downloadReadbackIo.execute(()->{
            BrowserDownloadContract.DestinationEvidence check=null;
            try{check=BrowserSavedFileReview.copyToDocument(getContentResolver(),target,choice.source(),choice.reviewed(),stopped::get);}
            catch(Exception unavailable){/* Writing may already have started. Never retry or delete here. */}
            finally{downloadReadbackInFlight.set(false);}
            final BrowserDownloadContract.DestinationEvidence verified=check;
            runOnUiThread(()->{
                if(!status.isShowing()||stopped.get()||isDestroyed()||isFinishing())return;
                status.dismiss();
                if(verified==null){
                    new AlertDialog.Builder(this).setTitle("Copy not verified").setMessage(
                        "Choose a new, empty local file. If writing started, the chosen file may be incomplete. The Browser original was not changed.")
                        .setPositiveButton("Close",null).show();return;
                }
                new AlertDialog.Builder(this).setTitle("Copy reopened and verified")
                    .setMessage(verified.bytes+" bytes match the saved Browser file.\n\nSHA-256\n"+verified.sha256)
                    .setNeutralButton("Copy SHA-256",(dialog,which)->copy("Copy SHA-256",verified.sha256))
                    .setPositiveButton("Close",null).show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException closed){
            downloadReadbackInFlight.set(false);status.dismiss();notice("The copy could not start.");
        }
    }
    private void openReviewedBrowserFile(OwnerWorkspace page,BrowserSavedFileReview.Source source,
            BrowserSavedFileReview.Reviewed reviewed,java.util.function.BooleanSupplier cancelled){
        if(!downloadReadbackInFlight.compareAndSet(false,true)){notice("Another Browser file operation is running.");return;}
        try{downloadReadbackIo.execute(()->{
            Uri destination=null;
            try{destination=BrowserSavedFileReview.reviewHandoff(source,reviewed,cancelled);}
            catch(Exception changed){}
            finally{downloadReadbackInFlight.set(false);}
            final Uri checked=destination;
            runOnUiThread(()->{
                if(!page.dialog.isShowing()||isFinishing()||isDestroyed())return;
                if(checked==null){notice("The saved file changed or is no longer available. Review it again.");return;}
                try{
                    Intent view=new Intent(Intent.ACTION_VIEW).setDataAndType(checked,reviewed.identity().mime());
                    view.setClipData(ClipData.newRawUri("Saved Browser file",checked));
                    view.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    startActivity(Intent.createChooser(view,"Open saved browser file"));
                }catch(Exception unavailable){notice("No supported app could open this file.");}
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){
            downloadReadbackInFlight.set(false);notice("The saved file could not be reopened.");
        }
    }
    private static android.system.StructStat regularDownloadFile(android.os.ParcelFileDescriptor descriptor)throws Exception{
        android.system.StructStat stat=android.system.Os.fstat(descriptor.getFileDescriptor());
        if(!android.system.OsConstants.S_ISREG(stat.st_mode))throw new java.io.IOException("Destination is not a stable regular file");
        return stat;
    }
    private static boolean sameDownloadFile(android.system.StructStat first,android.system.StructStat later){
        return first.st_dev==later.st_dev&&first.st_ino==later.st_ino&&first.st_size==later.st_size&&
            first.st_mtime==later.st_mtime&&first.st_ctime==later.st_ctime;
    }
    private void verifyBrowserDownload(DownloadManager manager,SavedBrowserDownload download){
        if(!downloadReadbackInFlight.compareAndSet(false,true)){notice("Another saved file check is still closing");return;}
        java.util.concurrent.atomic.AtomicBoolean cancelled=new java.util.concurrent.atomic.AtomicBoolean();
        AlertDialog progress=new AlertDialog.Builder(this).setTitle("Verifying saved file")
            .setMessage("Reading the downloaded file from its Android destination…")
            .setNegativeButton("Cancel",(d,w)->cancelled.set(true)).create();
        progress.setOnDismissListener(d->cancelled.set(true));
        progress.show();
        try{downloadReadbackIo.execute(()->{
            BrowserDownloadContract.DestinationEvidence evidence=null;
            boolean firstCheck=false;
            long expected=-1;
            String failure="";
            try{
                if(cancelled.get())return;
                DownloadReadbackIdentity before=completedDownloadIdentity(manager,download.id);
                expected=BrowserDownloadContract.completedLength(before.received,before.reported);
                BrowserDownloadContract.DestinationEvidence prior=BrowserManagedDownloadJournal.read(
                    browserPrefs,download.id,before.uri.toString(),expected);
                android.os.ParcelFileDescriptor descriptor=manager.openDownloadedFile(download.id);
                if(descriptor==null)throw new java.io.IOException("Android could not open the saved file");
                try(java.io.InputStream input=new android.os.ParcelFileDescriptor.AutoCloseInputStream(descriptor)){
                    android.system.StructStat first=regularDownloadFile(descriptor);
                    evidence=BrowserDownloadContract.readDestination(input,prior==null?expected:prior.bytes,cancelled::get);
                    if(prior!=null&&!prior.sha256.equals(evidence.sha256))
                        throw new java.io.IOException("Saved bytes differ from the earlier Browser check.");
                    if(first.st_size!=evidence.bytes||!sameDownloadFile(first,regularDownloadFile(descriptor))||
                        !before.same(completedDownloadIdentity(manager,download.id)))
                        throw new java.io.IOException("Saved file or download receipt changed during readback");
                    try(android.os.ParcelFileDescriptor reopened=manager.openDownloadedFile(download.id)){
                        if(reopened==null||!sameDownloadFile(first,regularDownloadFile(reopened)))
                            throw new java.io.IOException("Android now points to a different saved file");
                    }
                    if(cancelled.get())return;
                    firstCheck=BrowserManagedDownloadJournal.compareOrRetain(browserPrefs,
                        download.id,before.uri.toString(),evidence);
                }
            }catch(java.util.concurrent.CancellationException stopped){return;}
            catch(java.io.FileNotFoundException missing){failure="The saved file is missing or Android cannot reopen it";}
            catch(java.io.IOException error){failure=error.getMessage();}
            catch(Exception unavailable){failure="Android did not make the saved file available for verification";}
            finally{downloadReadbackInFlight.set(false);}
            final BrowserDownloadContract.DestinationEvidence result=evidence;
            final String reason=failure==null?"Could not read the saved file":failure;
            final long reportedLength=expected;
            final boolean recorded=firstCheck;
            runOnUiThread(()->{
                if(cancelled.get()||isFinishing()||isDestroyed()||!progress.isShowing())return;
                progress.dismiss();
                if(!reason.isEmpty()||result==null){
                    new AlertDialog.Builder(this).setTitle("Saved file not verified")
                        .setMessage(reason.isEmpty()?"Could not read the saved file":reason).setPositiveButton("Close",null).show();
                    return;
                }
                String lengthCheck=reportedLength>=0?"Matches Android’s reported byte count.":"Android did not report an expected byte count.";
                new AlertDialog.Builder(this).setTitle(recorded?"Saved file checksum recorded":"Saved file matches earlier check")
                    .setMessage(download.label()+"\n\n"+result.bytes+" bytes · "+lengthCheck+"\n\nSHA-256\n"+result.sha256+
                        "\n\n"+(recorded?"Browser will use this checksum to detect local changes. ":
                            "The reopened file matches Browser’s first saved-file check. ")+"No original-source checksum was supplied.")
                    .setNeutralButton("Copy SHA-256",(d,w)->copy("Saved file SHA-256",result.sha256))
                    .setPositiveButton("Close",null).show();
            });
        });}catch(java.util.concurrent.RejectedExecutionException stopped){
            downloadReadbackInFlight.set(false);progress.dismiss();notice("The saved file check could not start.");
        }
    }

    private void extractVisiblePage(){captureVisiblePage(false);}
    private void pinResearchPage(){captureVisiblePage(true);}
    private void captureVisiblePage(boolean pin) {
        BrowserTab tab=current();
        if(tab==null)return;
        String expected=tab.committedUrl;
        if(!BrowserNavigationPolicy.sameDocument(expected,tab.web.getUrl())){notice("Wait for a committed website page.");return;}
        if(pin&&tab.privateProfile!=null){notice("Private browsing pages cannot be pinned persistently.");return;}
        // A reload can replace the reviewed document without changing its
        // URL. A pin must still belong to this navigation at both callbacks.
        long captureEpoch=tab.navigationEpoch;
        String js="(function(){const visible=document.body?document.body.innerText:'';return JSON.stringify({url:location.href,title:document.title,"+
            "text:visible.slice(0,32000),original_utf16_length:visible.length," +
            "captured_utc:new Date().toISOString(),method:'visible_dom_text'});})()";
        tab.web.evaluateJavascript(js, encoded -> {
            try {
                String json=new JSONArray("["+encoded+"]").getString(0);
                JSONObject record=new JSONObject(json);
                if(isFinishing()||isDestroyed()||current()!=tab||(pin&&tab.navigationEpoch!=captureEpoch)||
                    !BrowserNavigationPolicy.sameDocument(expected,tab.committedUrl)||
                    !expected.equals(tab.web.getUrl())||!expected.equals(record.optString("url"))){
                    notice("Page changed during capture; retry.");return;
                }
                String raw=record.optString("text","");
                Object extent=record.opt("original_utf16_length");
                if(!(extent instanceof Integer||extent instanceof Long))throw new IllegalArgumentException("Invalid DOM extent");
                long observed=((Number)extent).longValue();
                String text=BrowserResearchText.visiblePrefix(raw,observed);
                if(text.isBlank()){notice("This page has no extractable visible text");return;}
                if(pin){
                    String safe=BrowserNavigationPolicy.sessionUrl(expected);
                    if(BrowserNavigationPolicy.HOME.equals(safe))throw new IllegalArgumentException("Invalid capture URL");
                    String title=record.optString("title","Page").replaceAll("[\\p{Cntrl}\\p{Zl}\\p{Zp}]"," ").strip();
                    title=BrowserResearchText.completePrefix(title,120);
                    if(title.isEmpty())title="Page";
                    String capture=BrowserResearchText.capture(safe,title,raw,observed,System.currentTimeMillis());
                    final String label=title;
                    new AlertDialog.Builder(this).setTitle("Pin page to research board")
                        .setMessage("Recorded URL: "+BrowserResearchText.recordedUrl(safe)+"\n\n"+BrowserResearchText.completePrefix(text,500)+
                            "\n\n"+BrowserResearchText.coverage(text.length(),observed)+
                            " An encrypted local copy will be retained. Website text may contain private information. Query and fragment are excluded from the recorded URL.")
                        .setPositiveButton("Pin source",(d,w)->{
                            if(!isFinishing()&&!isDestroyed()&&current()==tab&&tab.navigationEpoch==captureEpoch&&
                                expected.equals(tab.committedUrl)&&expected.equals(tab.web.getUrl()))
                                startActivity(new Intent(this,BrowserResearchActivity.class).putExtra("capture",capture).putExtra("source_name",label));
                            else notice("Page changed; capture not pinned.");
                        }).setNegativeButton("Cancel",null).show();
                    return;
                }
                byte[] digest=MessageDigest.getInstance("SHA-256").digest(
                    text.getBytes(StandardCharsets.UTF_8));
                StringBuilder hash=new StringBuilder();
                for(byte b:digest)hash.append(String.format("%02x",b & 255));
                record.put("text",text);
                record.put("captured_utf16_length",text.length());
                record.put("truncated",text.length()<observed);
                record.put("content_sha256",hash.toString());
                String preview=BrowserResearchText.completePrefix(text,3500);
                new AlertDialog.Builder(this).setTitle(record.optString("title","Page text"))
                    .setMessage(preview+"\n\n"+BrowserResearchText.coverage(text.length(),observed)+"\n"+
                        "SHA-256: "+hash)
                    .setPositiveButton("Copy text",(d,w)->copy("Page text",text,tab.privateProfile!=null))
                    .setNeutralButton("Copy evidence",(d,w)->copy("Page evidence",record.toString(),
                        tab.privateProfile!=null||START.equals(safeSessionUrl(expected))))
                    .setNegativeButton("Close",null).show();
            }catch(Exception err){notice("Page extraction unavailable: "+err.getClass().getSimpleName());}
        });
    }
    /** Persist tab paths without query strings that can contain login tokens. */
    private String providerName(){
        String name=browserPrefs.getString("search_provider","Google");
        switch(name){
            case "Brave":case "Bing":case "DuckDuckGo":case "Google":return name;
            default:return "Google";
        }
    }
    private String searchPrefix(){
        switch(providerName()){
            case "Brave":return "https://search.brave.com/search?q=";
            case "Bing":return "https://www.bing.com/search?q=";
            case "DuckDuckGo":return "https://duckduckgo.com/?q=";
            default:return "https://www.google.com/search?q=";
        }
    }
    private void chooseSearchProvider(){
        final String[] names={"Google","Brave","Bing","DuckDuckGo"};
        new AlertDialog.Builder(this).setTitle("Search engine")
            .setSingleChoiceItems(names,java.util.Arrays.asList(names)
                .indexOf(providerName()),(dialog,which)->{
                if(which<0||which>=names.length)return;
                browserPrefs.edit().putString("search_provider",names[which]).apply();
                invalidateHomePreviews();
                dialog.dismiss();
                refreshToolbar();
                if(current()!=null&&START.equals(current().pageUrl))showTab(active);
            }).setNegativeButton("Cancel",null).show();
    }
    /** Scrollable native actions organized by purpose; no flat index dispatch.
     * Each row exposes an existing real operation and its current relevant state.
     */
    private LinearLayout browserActionPanel(){
        LinearLayout panel=DesignSystem.vertical(this);
        panel.setPadding(dp(16),dp(8),dp(16),dp(12));
        return panel;
    }
    private void actionHeading(LinearLayout panel,String title){
        TextView heading=DesignSystem.eyebrow(this,title);
        heading.setPadding(dp(4),dp(16),0,dp(8));add(panel,heading);
    }
    private View browserAction(String icon,String title,String subtitle,Runnable action){
        LinearLayout row=DesignSystem.horizontal(this);
        row.setMinimumHeight(dp(64));row.setPadding(dp(12),dp(11),dp(12),dp(11));
        DesignSystem.clickable(row,this,DesignSystem.SURFACE,DesignSystem.EDGE,15);
        DesignSystem.Icon graphic=new DesignSystem.Icon(this,icon,DesignSystem.PURPLE);
        row.addView(graphic,new LinearLayout.LayoutParams(dp(24),dp(24)));
        LinearLayout details=DesignSystem.vertical(this);
        details.setPadding(dp(12),0,dp(8),0);
        TextView heading=label(title,15,DesignSystem.TEXT,true);add(details,heading);
        if(subtitle!=null&&!subtitle.isBlank()){
            TextView desc=label(subtitle,12,DesignSystem.MUTED,false);
            desc.setMaxLines(2);desc.setEllipsize(android.text.TextUtils.TruncateAt.END);
            desc.setPadding(0,dp(4),0,0);add(details,desc);
        }
        row.addView(details,new LinearLayout.LayoutParams(0,-2,1));
        DesignSystem.Icon arrow=new DesignSystem.Icon(this,"arrow",DesignSystem.MUTED);
        row.addView(arrow,new LinearLayout.LayoutParams(dp(19),dp(19)));
        row.setFocusable(true);row.setContentDescription(title+(subtitle==null?"":", "+subtitle));
        row.setOnClickListener(v->action.run());
        return row;
    }
    private void addAction(LinearLayout panel,String icon,String title,String sub,Runnable action){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin=dp(7);panel.addView(browserAction(icon,title,sub,action),lp);
    }
    private void menuAction(LinearLayout panel,AlertDialog dialog,String icon,String title,String sub,Runnable action){
        LinearLayout row=DesignSystem.horizontal(this);row.setGravity(Gravity.CENTER_VERTICAL);
        row.setMinimumHeight(dp(52));row.setPadding(dp(8),dp(6),dp(8),dp(6));
        DesignSystem.clickable(row,this,DesignSystem.SURFACE,0,9);
        DesignSystem.Icon graphic=new DesignSystem.Icon(this,icon,DesignSystem.MUTED);
        row.addView(graphic,new LinearLayout.LayoutParams(dp(22),dp(22)));
        LinearLayout words=DesignSystem.vertical(this);words.setPadding(dp(12),0,0,0);
        add(words,label(title,15,DesignSystem.TEXT,true));
        if(sub!=null&&!sub.isBlank()){
            TextView detail=label(sub,12,DesignSystem.MUTED,false);detail.setMaxLines(2);add(words,detail);
        }
        row.addView(words,new LinearLayout.LayoutParams(0,-2,1));
        row.setFocusable(true);row.setContentDescription(title+(sub==null?"":", "+sub));
        row.setOnClickListener(v->{dialog.dismiss();action.run();});add(panel,row);
    }
    private void applyViewportMode(BrowserTab t){
        WebSettings settings=t.web.getSettings();
        String agent=t.desktop?"Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36":t.mobileUserAgent;
        if(!agent.equals(settings.getUserAgentString()))settings.setUserAgentString(agent);
        settings.setUseWideViewPort(t.desktop);settings.setLoadWithOverviewMode(t.desktop);
    }
    private void toggleDesktopSite(){
        BrowserTab t=current();if(t==null)return;
        t.desktop=!t.desktop;
        if(t.failure!=null){notice(t.desktop?"Desktop viewport selected for the next page":"Mobile viewport selected for the next page");return;}
        applyViewportMode(t);
        notice(t.desktop?"Desktop viewport enabled":"Mobile viewport enabled");
        if(!START.equals(t.pageUrl))reloadCurrentPage();
    }
    private enum BrowserActionSection { MAIN, PAGE, LIBRARY, SETTINGS, RESEARCH }
    private void showBrowserMenu(){
        if(!isFinishing()&&!isDestroyed())new BrowserActions().show();
    }

    /** One contextual menu with real operations. Page, library, settings
     * and research are views of the same sheet, not separate command lists. */
    private final class BrowserActions{
        final android.app.Dialog dialog=new android.app.Dialog(BrowserActivity.this);
        final LinearLayout sheet=DesignSystem.vertical(BrowserActivity.this);
        final LinearLayout panel=browserActionPanel();
        final ScrollView scroll=new ScrollView(BrowserActivity.this);
        final LinearLayout header=DesignSystem.horizontal(BrowserActivity.this);
        final BrowserTab tab=current();
        final boolean privateTab=tab!=null&&tab.privateProfile!=null;
        BrowserActions(){
            dialog.requestWindowFeature(android.view.Window.FEATURE_NO_TITLE);
            dialog.setCanceledOnTouchOutside(true);
            sheet.setBackground(DesignSystem.shape(BrowserActivity.this,DesignSystem.SURFACE,DesignSystem.EDGE,20));
            header.setGravity(Gravity.CENTER_VERTICAL);header.setPadding(dp(16),dp(7),dp(8),dp(2));
            add(sheet,header);scroll.addView(panel);scroll.setFillViewport(false);
            sheet.addView(scroll,new LinearLayout.LayoutParams(-1,-2));
            dialog.setContentView(sheet);
        }
        void show(){
            render(BrowserActionSection.MAIN);
            dialog.show();
            android.view.Window window=dialog.getWindow();
            if(window==null)return;
            window.setBackgroundDrawableResource(android.R.color.transparent);
            window.setGravity(Gravity.BOTTOM|Gravity.CENTER_HORIZONTAL);
            window.setLayout(Math.min(getResources().getDisplayMetrics().widthPixels,dp(560)),-2);
            window.addFlags(android.view.WindowManager.LayoutParams.FLAG_DIM_BEHIND);
            window.setDimAmount(.36f);
            fitContents();
        }
        void fitContents(){
            scroll.getLayoutParams().height=-2;
            scroll.requestLayout();
            scroll.post(()->{if(dialog.isShowing()){
                int cap=Math.max(dp(96),Math.min(dp(540),getResources().getDisplayMetrics().heightPixels*2/3));
                scroll.getLayoutParams().height=Math.min(panel.getMeasuredHeight(),cap);
                scroll.requestLayout();
            }});
        }
        TextView headerAction(String title,Runnable run){
            TextView target=control(title,run);
            target.setMinimumHeight(dp(48));target.setMinimumWidth(dp(48));target.setFocusable(true);
            return target;
        }
        boolean dismissIfTabChanged(){
            // The renderer may have been replaced while a submenu was open.
            // Never consult its retired WebView or apply its choices elsewhere.
            if(current()==tab)return false;
            dialog.dismiss();
            notice("The tab changed. Open the menu again.");
            return true;
        }
        void render(BrowserActionSection section){
            if(dismissIfTabChanged())return;
            panel.removeAllViews();header.removeAllViews();
            String title=switch(section){
                case PAGE -> "This page";
                case LIBRARY -> "Your library";
                case SETTINGS -> "Browser settings";
                case RESEARCH -> "Research";
                default -> "Browser actions";
            };
            if(section!=BrowserActionSection.MAIN)header.addView(headerAction("Back",()->render(BrowserActionSection.MAIN)));
            TextView heading=label(title,20,DesignSystem.TEXT,true);
            heading.setAccessibilityHeading(true);heading.setPadding(dp(8),0,dp(8),0);
            header.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
            header.addView(headerAction("Done",dialog::dismiss));
            String url=currentCommittedPageLink();
            if(section==BrowserActionSection.MAIN)main(url);
            else if(section==BrowserActionSection.PAGE)pageActions(url);
            else if(section==BrowserActionSection.LIBRARY)libraryActions();
            else if(section==BrowserActionSection.SETTINGS)settings(url);
            else research(url);
            scroll.scrollTo(0,0);
            if(dialog.isShowing())fitContents();
        }
        void run(String icon,String name,String detail,Runnable action){
            addAction(panel,icon,name,detail,()->{
                if(dismissIfTabChanged())return;
                dialog.dismiss();action.run();
            });
        }
        void page(String icon,String name,String detail,String url,Runnable action){
            long epoch=tab.navigationEpoch;
            run(icon,name,detail,()->{
                if(current()!=tab||tab.navigationEpoch!=epoch||!url.equals(currentCommittedPageLink())){
                    notice("The page changed. Open the menu again.");return;
                }
                action.run();
            });
        }
        void main(String url){
            if(url!=null){
                String site=Uri.parse(url).getHost();
                actionHeading(panel,namedIdentity(tab)?identityLabel(tab):privateTab?"Private page":"This page");
                addAction(panel,"globe","Page actions",site,()->render(BrowserActionSection.PAGE));
            }
            if(tab!=null&&tab.web.canGoForward()){
                long epoch=tab.navigationEpoch;
                run("arrow","Forward",null,()->{
                    if(current()==tab&&tab.navigationEpoch==epoch&&tab.web.canGoForward())traverseHistory(tab,1);
                });
            }
            actionHeading(panel,"Tabs and library");
            if(namedIdentity(tab))run("shield","New identity tab",identityLabel(tab),()->newIdentityTab(tab.privateProfile));
            else run(privateTab?"shield":"globe",privateTab?"New private tab":"New tab",null,
                privateTab?BrowserActivity.this::newPrivateTab:BrowserActivity.this::newTab);
            run("shield","Site identities","Separate site sign-ins",BrowserActivity.this::showBrowserIdentities);
            if(!privateTab){
                run("shield","New private tab",null,BrowserActivity.this::newPrivateTab);
                addAction(panel,"storage","Your library","Bookmarks, history and downloads",()->render(BrowserActionSection.LIBRARY));
            }
            actionHeading(panel,"Privacy and settings");
            run("shield","Shields",protection.isEnabled()?
                (protection.isAllowedSite(url)?"Off on this site":protection.preparing()?"Preparing…":
                    protection.limited()?"Limited":"On"):"Off",
                BrowserActivity.this::showProtectionDetails);
            addAction(panel,"activity","Research",url==null?null:"Use this page as a source",()->render(BrowserActionSection.RESEARCH));
            addAction(panel,"settings","Browser settings",null,()->render(BrowserActionSection.SETTINGS));
        }
        void pageActions(String url){
            if(url==null){add(panel,label("Open a committed page to view its actions.",14,DesignSystem.MUTED,false));return;}
            actionHeading(panel,"Save or share");
            page("copy","Copy link",Uri.parse(url).getHost(),url,BrowserActivity.this::copyCurrentPageLink);
            page("storage","Download visible files…","Select direct links, images and media",url,BrowserActivity.this::choosePageBatchDownloads);
            if(!privateTab){
                page("storage","Save bookmark",null,url,BrowserActivity.this::bookmarkCurrent);
                page("storage","Save offline page","Export a WebArchive of this page",url,BrowserActivity.this::reviewOfflineArchive);
            }
            actionHeading(panel,"Page settings");
            page("monitor",tab.desktop?"Use mobile layout":"Use desktop layout",null,url,BrowserActivity.this::toggleDesktopSite);
            page("shield","Site permissions",Uri.parse(url).getHost(),url,BrowserActivity.this::showSitePermissions);
            if(!privateTab&&verifiedActiveHttpsOrigin()!=null)
                page("shield","Encrypted vault",null,url,BrowserActivity.this::showVault);
        }
        void libraryActions(){
            if(privateTab)return;
            run("storage","Bookmarks",null,BrowserActivity.this::showSavedPages);
            run("activity","History",null,()->showEntryList("history","Recent history"));
            run("storage","Downloads","Long-press a link or image to save it",BrowserActivity.this::showDownloadProgress);
        }
        void settings(String url){
            actionHeading(panel,"Browsing");
            run("globe","Search engine",providerName(),BrowserActivity.this::chooseSearchProvider);
            if(!privateTab)
                run("settings","Start page appearance",homeWallpaper==null?"Default background":"Custom background",
                    BrowserActivity.this::showHomeAppearance);
            actionHeading(panel,"Privacy");
            if(!privateTab)run("shield","Third-party cookies",normalCookiePreferenceStatus(),
                BrowserActivity.this::showThirdPartyCookiePreference);
            run("globe","Website location",locationBlocked()?"Blocked":"Sites may ask",BrowserActivity.this::showLocationPrivacy);
            if(!privateTab)run("shield","All site permissions","Review blocked sites and prior grants",
                BrowserActivity.this::showSitePermissionCenter);
            if(!privateTab)run("shield","Clear website data","Remove normal-site cookies, storage and cache",
                BrowserActivity.this::confirmClearNormalWebsiteData);
            if(!privateTab)run("shield","Passwords & Sessions","Find and manage saved logins",BrowserActivity.this::showPasswordCenter);
            run("globe","Hide IP · Tor",null,BrowserActivity.this::showTorOptions);
        }
        void research(String url){
            if(url!=null){
                actionHeading(panel,"This page");
                page("copy","Extract visible page",null,url,BrowserActivity.this::extractVisiblePage);
                if(!privateTab)page("storage","Pin research source",null,url,BrowserActivity.this::pinResearchPage);
            }
            actionHeading(panel,"Workspace");
            if(!privateTab)run("activity","Research board",null,()->startActivity(new Intent(BrowserActivity.this,BrowserResearchActivity.class)));
            run("activity","Assistant",null,()->startActivity(new Intent(BrowserActivity.this,AssistantActivity.class)));
        }
    }
    private String normalCookiePreferenceStatus(){
        boolean allowed=BrowserThirdPartyCookies.requested(browserPrefs);
        BrowserTab tab=current();
        Boolean actual=tab==null||tab.privateProfile!=null?null:BrowserThirdPartyCookies.actual(tab.web);
        if(actual==null)return "WebView policy unavailable";
        if(actual!=allowed)return "Preference not applied";
        return allowed?"Allowed in normal tabs":"Blocked in normal tabs";
    }
    private void showThirdPartyCookiePreference(){
        if(!permissionCenterActive())return;
        boolean allowed=BrowserThirdPartyCookies.requested(browserPrefs);
        String requested=allowed?"Allowed":"Blocked";
        new AlertDialog.Builder(this).setTitle("Third-party cookies")
            .setMessage("Normal Browser preference: "+requested+"\nCurrent tab: "+normalCookiePreferenceStatus()+
                "\n\nBlocking helps prevent cross-site cookie tracking. Allowing may be needed for some embedded sign-in or other website features."+
                " This changes the cookie policy for regular tabs only, without clearing cookies, reloading pages, changing private profiles or disabling Shields.")
            .setPositiveButton(allowed?"Block cookies":"Allow cookies",(dialog,which)->applyNormalCookiePreference(allowed,!allowed))
            .setNeutralButton("Reapply "+(allowed?"allow":"block"),(dialog,which)->applyNormalCookiePreference(allowed,allowed))
            .setNegativeButton("Cancel",null).show();
    }
    private void applyNormalCookiePreference(boolean previous,boolean allow){
        if(!permissionCenterActive()||BrowserThirdPartyCookies.requested(browserPrefs)!=previous){
            notice("The Browser preference changed. Review third-party cookies again.");return;
        }
        ArrayList<WebView> regularViews=new ArrayList<>();
        for(BrowserActivity browser:new ArrayList<>(openBrowsers))
            for(BrowserTab tab:browser.tabs)if(tab.privateProfile==null)regularViews.add(tab.web);
        BrowserThirdPartyCookies.Change result=BrowserThirdPartyCookies.configure(browserPrefs,regularViews,allow);
        if(result.saved())notice(allow?"Third-party cookies allowed in normal tabs.":"Third-party cookies blocked in normal tabs.");
        else notice(result.restored()?"Cookie preference could not be changed. Previous settings kept.":
            "Cookie preference could not be changed completely. Reopen Browser before relying on its cookie policy.");
    }
    private void showLocationPrivacy(){
        OwnerWorkspace page=new OwnerWorkspace(this,"Website location");
        boolean blocked=locationBlocked();
        page.add(page.body,page.text(blocked?"Websites cannot request your device location.":
            "Regular sites may request location. Each request still requires your approval.",16,DesignSystem.TEXT,true));
        page.gap(10);
        page.add(page.body,page.text("This controls Browser location permission only. Sites can still infer location from your IP or account. Private tabs always block device location.",13,DesignSystem.MUTED,false));
        page.heading("Preference");
        page.row("shield",blocked?"Let regular sites ask":"Block device location",
            blocked?"Keep individual site approval":"Close any tab that already has active location access",()->{
                if(!blocked&&tabs.stream().anyMatch(tab->tab.privateProfile==null&&tab.siteGrants.contains("Location"))){
                    new AlertDialog.Builder(this).setTitle("End active site location access?")
                        .setMessage("Browser will close tabs that were allowed to read your location. Unsaved work in those tabs may be lost.")
                        .setPositiveButton("Block and close those tabs",(d,w)->{
                            page.dialog.dismiss();setLocationBlocked(true);
                        }).setNegativeButton("Keep tabs",null).show();
                }else{page.dialog.dismiss();setLocationBlocked(!blocked);}
            });
        page.heading("Public IP");
        page.row("globe","Public IP and exit country","Open connection settings without closing this tab",()->{
            page.dialog.dismiss();
            startActivity(new Intent(this,MainActivity.class).putExtra("open_public_ip_settings",true));
        });
        page.show();
    }
    private void setLocationBlocked(boolean blocked){
        if(!browserPrefs.edit().putBoolean("block_site_location_v1",blocked).commit()){
            notice("Location preference could not be saved");return;
        }
        if(blocked&&pendingSiteRequest!=null&&pendingSiteRequest.tab.privateProfile==null&&pendingSiteRequest.location!=null)finishSiteRequest(false);
        for(BrowserTab tab:new ArrayList<>(tabs)){
            if(namedIdentity(tab))continue;
            if(blocked&&tab.siteGrants.contains("Location")){
                int index=tabs.indexOf(tab);if(index>=0)closeTab(index);
            }else tab.web.getSettings().setGeolocationEnabled(!blocked&&tab.privateProfile==null);
        }
        notice(blocked?"Device location blocked for websites.":"Regular sites can request location; private tabs still block it.");
    }
    private void refreshStartEntryChrome(BrowserTab tab){
        if(homeSearchIcon==null||site==null||addressAction==null||addressCancel==null)return;
        boolean home=tab!=null&&!tab.rendererRecovery&&tab.failure==null&&START.equals(tab.pageUrl);
        if(!addressSurfaceKnown||addressOnHome!=home){
            addressSurfaceKnown=true;addressOnHome=home;
            address.setBackground(home?null:DesignSystem.shape(this,DesignSystem.SURFACE2,0,20));
        }
        boolean editing=address.hasFocus();
        homeSearchIcon.setVisibility(home&&!editing?View.VISIBLE:View.GONE);
        site.setVisibility(!home&&!editing?View.VISIBLE:View.GONE);
        addressCancel.setVisibility(editing?View.VISIBLE:View.GONE);
        // A new tab has no site or document to reload. Keep the actual edit
        // control; only a focused field needs its explicit submit action.
        addressAction.setVisibility(home&&!editing?View.GONE:View.VISIBLE);
    }
    private void focusSearch(){
        address.requestFocus();
        android.view.inputmethod.InputMethodManager keyboard=(android.view.inputmethod.InputMethodManager)getSystemService(INPUT_METHOD_SERVICE);
        if(keyboard!=null)keyboard.showSoftInput(address,android.view.inputmethod.InputMethodManager.SHOW_IMPLICIT);
    }
    private void attachAddressToPage(){
        if(addressBar==null||addressBar.getParent()==root)return;
        if(addressBar.getParent()!=null)((android.view.ViewGroup)addressBar.getParent()).removeView(addressBar);
        addressBar.setBackgroundColor(DesignSystem.SURFACE);
        root.addView(addressBar,0,new LinearLayout.LayoutParams(-1,-2));
    }
    private View createNativeHome(){
        final BrowserTab owner=current();
        boolean privateHome=owner!=null&&owner.privateProfile!=null;
        boolean wallpaper=!privateHome&&homeWallpaper!=null;
        FrameLayout surface=new FrameLayout(this);
        boolean night=(getResources().getConfiguration().uiMode&android.content.res.Configuration.UI_MODE_NIGHT_MASK)==
            android.content.res.Configuration.UI_MODE_NIGHT_YES;
        int wash=night?(privateHome?0xFF2D233C:0xFF202939):(privateHome?0xFFF0E8FA:0xFFE6EBF8);
        surface.setBackground(new android.graphics.drawable.GradientDrawable(
            android.graphics.drawable.GradientDrawable.Orientation.TOP_BOTTOM,new int[]{wash,DesignSystem.BG,DesignSystem.BG}));
        if(wallpaper){
            android.widget.ImageView art=new android.widget.ImageView(this);art.setScaleType(android.widget.ImageView.ScaleType.CENTER_CROP);art.setImageBitmap(homeWallpaper);
            art.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);surface.addView(art,new FrameLayout.LayoutParams(-1,-1));
            // 72% black keeps white labels readable even on a pure-white photo.
            View scrim=new View(this);scrim.setBackgroundColor(0xB8000000);surface.addView(scrim,new FrameLayout.LayoutParams(-1,-1));
        }
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);surface.addView(scroll,new FrameLayout.LayoutParams(-1,-1));
        LinearLayout body=DesignSystem.vertical(this);
        int width=getResources().getConfiguration().screenWidthDp;
        body.setPadding(dp(20),dp(14),dp(20),dp(26));
        scroll.addView(body,new FrameLayout.LayoutParams(width>680?dp(680):-1,-2,Gravity.TOP|Gravity.CENTER_HORIZONTAL));
        int ink=wallpaper?Color.WHITE:DesignSystem.TEXT,secondary=wallpaper?Color.WHITE:DesignSystem.MUTED;

        LinearLayout top=DesignSystem.horizontal(this);
        top.addView(new DesignSystem.AsterionMark(this),new LinearLayout.LayoutParams(dp(26),dp(26)));
        TextView brand=label("Asterion Browser",15,ink,true);brand.setPaddingRelative(dp(8),0,dp(8),0);
        top.addView(brand,new LinearLayout.LayoutParams(0,-2,1));
        if(!privateHome)top.addView(iconButton("settings","Start page appearance",homeTap(body,owner,this::showHomeAppearance)),
            new LinearLayout.LayoutParams(dp(48),dp(48)));
        add(body,top);

        TextView heading=label(namedIdentity(owner)?identityLabel(owner):privateHome?"Private tab":"New tab",36,ink,true);
        heading.setLetterSpacing(-0.035f);heading.setAccessibilityHeading(true);
        heading.setPadding(0,dp(getResources().getConfiguration().screenHeightDp<540?12:28),0,dp(6));
        add(body,heading);
        TextView context=label(namedIdentity(owner)?"Separate retained site identity; no shared history.":privateHome?"This tab stays out of your history.":"Search with "+providerName(),14,secondary,false);
        context.setPadding(0,0,0,dp(17));add(body,context);
        // Move the one real editor. Never create an imitation search box, load
        // a remote start page, or feed ordinary bookmarks into a private home.
        if(addressBar.getParent()!=null)((android.view.ViewGroup)addressBar.getParent()).removeView(addressBar);
        addressBar.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,DesignSystem.EDGE,22));
        add(body,addressBar);

        boolean stacked=width>0&&width/Math.max(1f,getResources().getConfiguration().fontScale)<340;
        LinearLayout tools=stacked?DesignSystem.vertical(this):DesignSystem.horizontal(this);
        LinearLayout.LayoutParams toolsLp=new LinearLayout.LayoutParams(-1,-2);toolsLp.topMargin=dp(12);body.addView(tools,toolsLp);
        if(!privateHome)addHomeTool(tools,stacked,"tabs","New private tab",homeTap(body,owner,this::newPrivateTab));
        addHomeTool(tools,stacked,"shield","Ad blocking",homeTap(body,owner,this::showProtectionDetails));

        if(privateHome){
            TextView detail=label(namedIdentity(owner)?"This identity keeps its own site storage after its tabs close. Shared vault, history, research and Normal sign-in downloads are not used. Downloads and network activity can still leave a record.":
                "Private tabs use separate site storage and aren't restored when you reopen the browser. Downloads and network activity can still leave a record.",14,secondary,false);
            detail.setPadding(0,dp(18),0,dp(8));add(body,detail);
        }else{
            add(body,homeSection("Your library",ink));
            LinearLayout library=DesignSystem.vertical(this);library.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE,0,16));
            add(body,library);
            add(library,homeLink("bookmark","Bookmarks",homeTap(body,owner,this::showSavedPages)));
            add(library,homeLink("history","History",homeTap(body,owner,()->showEntryList("history","Recent history"))));
            add(library,homeLink("download","Downloads",homeTap(body,owner,this::showDownloadProgress)));
            add(body,homeSection("Shortcuts",ink));
            addShortcutGrid(body,wallpaper);
        }
        if(!privateHome)homePreviewNeedsRebuild=false;
        return surface;
    }
    private Runnable homeTap(View view,BrowserTab owner,Runnable action){
        return ()->{
            if(view.isAttachedToWindow()&&owner!=null&&owner==current()&&START.equals(owner.pageUrl)&&
               !owner.rendererRecovery&&!isFinishing()&&!isDestroyed())action.run();
        };
    }
    private TextView homeSection(String title,int ink){
        TextView text=label(title,18,ink,true);text.setAccessibilityHeading(true);
        text.setPadding(0,dp(22),0,dp(8));return text;
    }
    private LinearLayout homeLink(String symbol,String title,Runnable action){
        LinearLayout row=DesignSystem.horizontal(this);row.setMinimumHeight(dp(50));
        row.setPaddingRelative(dp(12),dp(8),dp(10),dp(8));
        DesignSystem.clickable(row,this,DesignSystem.SURFACE,0,16);
        row.addView(browserGlyph(symbol,DesignSystem.PURPLE),new LinearLayout.LayoutParams(dp(22),dp(22)));
        TextView caption=label(title,15,DesignSystem.TEXT,true);caption.setPaddingRelative(dp(9),0,dp(4),0);
        row.addView(caption,new LinearLayout.LayoutParams(0,-2,1));
        row.setContentDescription(title);row.setFocusable(true);row.setOnClickListener(v->action.run());
        return row;
    }
    private void addHomeTool(LinearLayout parent,boolean stacked,String symbol,String title,Runnable action){
        LinearLayout.LayoutParams lp=stacked?new LinearLayout.LayoutParams(-1,-2):new LinearLayout.LayoutParams(0,-2,1);
        if(parent.getChildCount()>0){if(stacked)lp.topMargin=dp(6);else lp.setMarginStart(dp(8));}
        parent.addView(homeLink(symbol,title,action),lp);
    }
    private void addShortcutGrid(LinearLayout body,boolean wallpaper){
        final BrowserTab owner=current();
        int width=Math.min(680,Math.max(240,getResources().getConfiguration().screenWidthDp))-40;
        int columns=Math.max(1,Math.min(6,(int)(width/(82*Math.max(1f,getResources().getConfiguration().fontScale)))));
        LinearLayout grid=DesignSystem.vertical(this);LinearLayout.LayoutParams gp=new LinearLayout.LayoutParams(-1,-2);body.addView(grid,gp);
        int shown=0;LinearLayout row=null;
        try{
            JSONArray entries=storedPages("bookmarks");
            for(int i=0;i<entries.length()&&shown<columns*3-1;i++){
                JSONObject entry=entries.optJSONObject(i);if(entry==null)continue;
                String url=safeSessionUrl(entry.optString("url",START));if(START.equals(url))continue;
                if(shown%columns==0){row=DesignSystem.horizontal(this);row.setGravity(Gravity.TOP);add(grid,row);}
                String title=entryTitle(entry,url);
                android.graphics.Bitmap image=decodeBookmarkIcon(entry.optString("icon_png",""));
                View tile=shortcutTile(title,image,wallpaper,homeTap(body,owner,()->openSavedPage(url)));
                tile.setContentDescription(title+", "+url);tile.setOnLongClickListener(v->{homeTap(body,owner,()->editBookmark(url,title)).run();return true;});
                row.addView(tile,new LinearLayout.LayoutParams(0,-2,1));shown++;
            }
        }catch(Exception invalid){notice("Bookmarks unavailable");}
        if(shown==0){
            add(grid,homeLink("plus","Add your first shortcut",homeTap(body,owner,this::addHomeBookmark)));
            return;
        }
        if(shown%columns==0){row=DesignSystem.horizontal(this);row.setGravity(Gravity.TOP);add(grid,row);}
        row.addView(shortcutTile("Add link",null,wallpaper,homeTap(body,owner,this::addHomeBookmark)),new LinearLayout.LayoutParams(0,-2,1));shown++;
        if(shown%columns!=0)for(int i=shown%columns;i<columns;i++)row.addView(new View(this),new LinearLayout.LayoutParams(0,1,1));
    }
    private View shortcutTile(String name,android.graphics.Bitmap favicon,boolean wallpaper,Runnable action){
        LinearLayout tile=DesignSystem.vertical(this);tile.setGravity(Gravity.CENTER_HORIZONTAL);tile.setPadding(dp(3),dp(7),dp(3),dp(7));tile.setMinimumHeight(dp(90));
        FrameLayout art=new FrameLayout(this);art.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,15));
        tile.addView(art,new LinearLayout.LayoutParams(dp(52),dp(52)));
        if(favicon!=null){
            android.widget.ImageView image=new android.widget.ImageView(this);image.setImageBitmap(favicon);image.setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
            art.addView(image,new FrameLayout.LayoutParams(dp(36),dp(36),Gravity.CENTER));
        }else{
            art.addView(browserGlyph(name.equals("Add link")?"plus":"globe",DesignSystem.PURPLE),
                new FrameLayout.LayoutParams(dp(24),dp(24),Gravity.CENTER));
        }
        TextView caption=label(name,12,wallpaper?Color.WHITE:DesignSystem.TEXT,false);caption.setGravity(Gravity.CENTER);caption.setMaxLines(1);
        caption.setEllipsize(android.text.TextUtils.TruncateAt.END);caption.setPadding(0,dp(8),0,0);add(tile,caption);
        tile.setFocusable(true);tile.setOnClickListener(v->action.run());tile.setContentDescription(name);return tile;
    }
    private android.graphics.Bitmap decodeBookmarkIcon(String encoded){
        if(encoded.isEmpty()||encoded.length()>16384)return null;
        try{
            byte[] raw=android.util.Base64.decode(encoded,android.util.Base64.NO_WRAP);
            android.graphics.BitmapFactory.Options bounds=new android.graphics.BitmapFactory.Options();bounds.inJustDecodeBounds=true;
            android.graphics.BitmapFactory.decodeByteArray(raw,0,raw.length,bounds);
            if(bounds.outWidth<1||bounds.outWidth>64||bounds.outHeight<1||bounds.outHeight>64)return null;
            return android.graphics.BitmapFactory.decodeByteArray(raw,0,raw.length);
        }catch(RuntimeException invalid){return null;}
    }
    private String currentBookmarkIcon(BrowserTab tab,String url){
        if(tab==null||tab.privateProfile!=null||!url.equals(tab.committedUrl)||!url.equals(tab.web.getUrl()))return "";
        android.graphics.Bitmap original=tab.web.getFavicon();if(original==null||original.isRecycled())return "";
        try{
            android.graphics.Bitmap scaled=android.graphics.Bitmap.createScaledBitmap(original,48,48,true);
            java.io.ByteArrayOutputStream data=new java.io.ByteArrayOutputStream();
            if(!scaled.compress(android.graphics.Bitmap.CompressFormat.PNG,100,data))return "";
            String encoded=android.util.Base64.encodeToString(data.toByteArray(),android.util.Base64.NO_WRAP);
            return encoded.length()<=16384?encoded:"";
        }catch(RuntimeException unavailable){return "";}
    }
    private void rememberBookmarkIcon(BrowserTab tab){
        String url=tab.committedUrl;if(url==null||START.equals(safeSessionUrl(url)))return;
        String encoded=currentBookmarkIcon(tab,url);if(encoded.isEmpty())return;
        try{
            JSONArray entries=storedPages("bookmarks");
            for(int i=0;i<entries.length();i++){
                JSONObject entry=entries.optJSONObject(i);
                if(entry!=null&&url.equals(entry.optString("url"))&&!encoded.equals(entry.optString("icon_png",""))){
                    entry.put("icon_png",encoded);browserPrefs.edit().putString("bookmarks",entries.toString()).apply();
                    invalidateHomePreviews();return;
                }
            }
        }catch(Exception unavailable){}
    }
    private android.util.AtomicFile wallpaperFile(){return new android.util.AtomicFile(new java.io.File(getFilesDir(),"browser_home_wallpaper.jpg"));}
    private void setHomeWallpaper(android.graphics.Bitmap image){
        if(homeWallpaper==image)return;
        homeWallpaper=image;
        invalidateHomePreviews();
        refreshHomeAppearance();
    }
    private void refreshHomeAppearance(){
        // Rebuilding Home moves the shared address field. Leave it mounted
        // during input; createNativeHome clears the dirty flag on redraw.
        BrowserTab tab=current();
        if(homePreviewNeedsRebuild&&tab!=null&&tab.privateProfile==null&&!tab.rendererRecovery&&
            START.equals(tab.pageUrl)&&!isFinishing()&&!isDestroyed()&&!address.hasFocus())showTab(active);
    }
    private void loadHomeWallpaper(){
        appearanceIo.execute(()->{
            android.graphics.Bitmap image=null;
            try(java.io.FileInputStream stream=wallpaperFile().openRead()){image=android.graphics.BitmapFactory.decodeStream(stream);}
            catch(Exception unavailable){}
            final android.graphics.Bitmap selected=image;
            runOnUiThread(()->{
                if(isDestroyed()||isFinishing())return;
                setHomeWallpaper(selected);
            });
        });
    }
    private void showHomeAppearance(){
        if(current()!=null&&current().privateProfile!=null)return;
        LinearLayout panel=browserActionPanel();AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Start page appearance").setView(panel).setNegativeButton("Close",null).create();
        menuAction(panel,dialog,"storage","Choose a local image","Stored only in Browser's private app storage",()->{
            Intent picker=new Intent(Intent.ACTION_OPEN_DOCUMENT);picker.addCategory(Intent.CATEGORY_OPENABLE);picker.setType("image/*");
            try{startActivityForResult(picker,HOME_WALLPAPER_CODE);}catch(Exception unavailable){notice("Photo selection unavailable");}
        });
        if(homeWallpaper!=null)menuAction(panel,dialog,"settings","Restore default background",null,()->appearanceIo.execute(()->{
            wallpaperFile().delete();runOnUiThread(()->{
                if(isDestroyed()||isFinishing())return;
                setHomeWallpaper(null);
            });
        }));
        dialog.show();
    }
    private void importHomeWallpaper(Uri uri){
        if(!"content".equals(uri.getScheme())){notice("Select a local image");return;}
        appearanceIo.execute(()->{
            android.graphics.Bitmap chosen=null;
            try{
                byte[] raw;
                try(java.io.InputStream input=getContentResolver().openInputStream(uri)){
                    if(input==null)throw new java.io.IOException("No image stream");
                    raw=input.readNBytes(16*1024*1024+1);
                }
                if(raw.length==0||raw.length>16*1024*1024)throw new java.io.IOException("Image exceeds 16 MiB");
                android.graphics.BitmapFactory.Options options=new android.graphics.BitmapFactory.Options();options.inJustDecodeBounds=true;
                android.graphics.BitmapFactory.decodeByteArray(raw,0,raw.length,options);
                if(options.outWidth<1||options.outHeight<1||(long)options.outWidth*options.outHeight>80_000_000L)throw new java.io.IOException("Image dimensions unsupported");
                int sample=1;while(options.outWidth/sample>2048||options.outHeight/sample>2048)sample*=2;
                options.inJustDecodeBounds=false;options.inSampleSize=sample;
                chosen=android.graphics.BitmapFactory.decodeByteArray(raw,0,raw.length,options);
                if(chosen==null)throw new java.io.IOException("Image could not be decoded");
                android.util.AtomicFile file=wallpaperFile();java.io.FileOutputStream out=file.startWrite();
                try{if(!chosen.compress(android.graphics.Bitmap.CompressFormat.JPEG,88,out))throw new java.io.IOException("Could not encode image");file.finishWrite(out);}
                catch(Exception failure){file.failWrite(out);throw failure;}
                android.graphics.Bitmap selected=chosen;
                runOnUiThread(()->{
                    if(isDestroyed()||isFinishing())return;
                    setHomeWallpaper(selected);
                    notice("Start page background saved");
                });
            }catch(Exception failure){runOnUiThread(()->{if(!isDestroyed())notice("Background could not be saved: "+failure.getMessage());});}
        });
    }
    private String entryHost(String url){
        String host=Uri.parse(url).getHost();return host==null?"Saved page":host;
    }
    private String entryTitle(JSONObject entry,String url){
        String title=entry.optString("title","").strip();
        return title.isEmpty()?entryHost(url):title;
    }
    private String entrySubtitle(JSONObject entry,String url,String key){
        long stamp=entry.optLong("at",0);
        String note=entry.optInt("url_format",0)<2?" · Legacy address, verify destination":"";
        return url+("history".equals(key)&&stamp>0?" · "+
            android.text.format.DateUtils.getRelativeTimeSpanString(stamp,System.currentTimeMillis(),
                android.text.format.DateUtils.MINUTE_IN_MILLIS):"")+note;
    }
    private JSONArray storedPages(String key)throws Exception{
        return new JSONArray(browserPrefs.getString(key,"[]"));
    }
    private static String safeSessionUrl(String value){
        return BrowserNavigationPolicy.sessionUrl(value);
    }
    private void persistTabs(){
        if(interruptedRestore)return;
        JSONArray saved=new JSONArray(),recovery=new JSONArray(),groups=new JSONArray(),incidents=new JSONArray();
        for(BrowserTab tab:tabs)if(tab.privateProfile==null){
            saved.put(safeSessionUrl(tab.completedRestoreUrl));recovery.put(tab.manualCheckpoint);groups.put(tab.group);
            incidents.put(tab.manualCheckpoint&&tab.rendererIncidentPending);
        }
        browserPrefs.edit().putString("tabs",saved.toString()).putString("renderer_recovery",recovery.toString())
            .putString("renderer_incident_pending",incidents.toString())
            .putString("regular_groups",groups.toString()).putInt("active",normalActiveIndex()).apply();
    }
    private int normalActiveIndex(){
        BrowserTab selected=regularSelectionOrder.isEmpty()?null:regularSelectionOrder.get(regularSelectionOrder.size()-1);
        return Math.max(0,normalTabIndex(selected));
    }
    private int normalTabIndex(BrowserTab selected){
        int index=0;
        for(BrowserTab tab:tabs)if(tab.privateProfile==null){
            if(tab==selected)return index;
            index++;
        }
        return -1;
    }
    // Activity recreation only. Positions refer to the regular-only URL
    // list, never the full tab strip or a persisted browsing history.
    private ArrayList<Integer> regularSelectionSlots(){
        ArrayList<Integer> slots=new ArrayList<>();
        for(BrowserTab tab:regularSelectionOrder){
            int index=normalTabIndex(tab);
            if(index>=0)slots.add(index);
        }
        return slots;
    }
    private void restoreRegularSelection(List<?> slots,int selected){
        if(slots==null||slots.size()<2||slots.size()>tabs.size()||
            !Integer.valueOf(selected).equals(slots.get(slots.size()-1)))return;
        ArrayList<BrowserTab> earlier=new ArrayList<>();
        for(Object value:slots){
            if(!(value instanceof Integer index)||index<0||index>=tabs.size())return;
            BrowserTab tab=tabs.get(index);
            if(tab.privateProfile!=null||earlier.contains(tab))return;
            earlier.add(tab);
        }
        regularSelectionOrder.addAll(earlier);
    }
    // Temporary regular-tab layout choices travel with the Activity only.
    // Validate the entire vector before assigning a mode to any position.
    private void restoreDesktopLayouts(List<?> modes){
        if(modes==null||modes.size()!=tabs.size())return;
        for(Object value:modes)if(!(value instanceof Integer mode)||(mode!=0&&mode!=1))return;
        for(int i=0;i<tabs.size();i++){
            BrowserTab tab=tabs.get(i);
            if(tab.privateProfile==null)tab.desktop=Integer.valueOf(1).equals(modes.get(i));
        }
    }
    private void restorePersistedTabs(){
        try{
            JSONArray stored=new JSONArray(browserPrefs.getString("tabs","[]"));
            JSONArray recovery=null;
            boolean hasRecovery=browserPrefs.contains("renderer_recovery");
            if(hasRecovery){
                try{recovery=new JSONArray(browserPrefs.getString("renderer_recovery","[]"));}
                catch(org.json.JSONException|ClassCastException corrupt){/* Ambiguous data cannot authorize replay. */}
            }
            for(int i=0;i<stored.length()&&tabs.size()<MAX_TABS;i++){
                if(!restoreInitialTab(stored.optString(i,START),BrowserNavigationPolicy.diskRecovery(hasRecovery,stored.length(),
                    recovery==null?0:recovery.length(),recovery==null?null:recovery.opt(i))))return;
            }
            if(tabs.size()==stored.length()&&browserPrefs.contains("renderer_incident_pending")){
                try{
                    JSONArray incidents=new JSONArray(browserPrefs.getString("renderer_incident_pending","[]"));
                    boolean aligned=incidents.length()==tabs.size();
                    for(int i=0;i<incidents.length();i++)if(!(incidents.opt(i) instanceof Boolean))aligned=false;
                    if(aligned)for(int i=0;i<tabs.size();i++)
                        tabs.get(i).rendererIncidentPending=BrowserRendererEvidence.restorePending(tabs.get(i).manualCheckpoint,tabs.size(),incidents.length(),incidents.opt(i),false);
                }catch(org.json.JSONException|ClassCastException unreadable){/* No exact provenance; no renderer attribution. */}
            }
            if(tabs.size()==stored.length()&&browserPrefs.contains("regular_groups")){
                try{
                    JSONArray groups=new JSONArray(browserPrefs.getString("regular_groups","[]"));
                    List<Object> values=new ArrayList<>();for(int i=0;i<groups.length();i++)values.add(groups.opt(i));
                    restoreTabGroups(values);
                }catch(org.json.JSONException|ClassCastException unreadable){/* Keep the restored tabs ungrouped. */}
            }
            if(!tabs.isEmpty()){
                // Remember the previous selection even if a reviewed search
                // takes its place. The other restored tabs remain deferred.
                int previous=Math.max(0,Math.min(tabs.size()-1,browserPrefs.getInt("active",0)));
                regularSelectionOrder.add(tabs.get(previous));
            }
        }catch(Exception ignored){}
    }
    private void restoreTabGroups(List<?> values){
        List<String> restored=BrowserTabGroups.restore(values,tabs.size());
        if(restored==null)return;
        for(BrowserTab tab:tabs)if(tab.privateProfile!=null)return;
        for(int i=0;i<tabs.size();i++)tabs.get(i).group=restored.get(i);
    }
    // An unavailable WebView during startup must not turn a restored
    // prefix (or a new Home tab) into the owner's entire saved session.
    private boolean interruptedRestore;
    private boolean restoreInitialTab(String url,boolean manual){
        try{restoreTab(url,manual);return true;}
        catch(RuntimeException unavailable){
            return stopInterruptedStart("Could not reopen all tabs. Saved session kept. Reopen Browser to retry.");
        }
    }
    private boolean addInitialTab(String url){
        try{addTab(url);return true;}
        catch(RuntimeException unavailable){
            return stopInterruptedStart("The first tab could not open. Reopen Browser to retry.");
        }
    }
    private boolean stopInterruptedStart(String message){
        interruptedRestore=true;
        notice(message);
        finish();
        return false;
    }
    private String currentCommittedPageLink(){
        BrowserTab tab=current();
        if(tab==null||tab.failure!=null||tab.web.getParent()!=viewport||
            !BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl()))return null;
        return tab.committedUrl;
    }
    private void copyCurrentPageLink(){
        BrowserTab tab=current();
        String url=currentCommittedPageLink();
        if(tab==null||url==null){notice("Wait for the current page to load before copying its link");return;}
        boolean sensitive=tab.privateProfile!=null||START.equals(safeSessionUrl(url));
        if(writeClipboard("Current page",url,sensitive))notice("Current page link copied");
    }
    private void rememberCommittedPage(BrowserTab tab){
        if(tab.privateProfile!=null||!tab.visitPending||tab.failure!=null||
            !BrowserNavigationPolicy.sameDocument(tab.committedUrl,tab.web.getUrl()))return;
        tab.visitPending=false;
        // A preview captured between first paint and completion can still
        // show a loading screen at this exact URL. Recapture only when this
        // tab is visible again, never from a sibling's active viewport.
        tab.preview=null;tab.previewUrl=null;
        String observedRecovery=BrowserRendererEvidence.completedReason(tab.rendererIncidentPending&&tab.manualCheckpoint,
            tab.completedRestoreUrl,tab.committedUrl);
        tab.completedRestoreUrl=safeSessionUrl(tab.committedUrl);
        tab.manualCheckpoint=false;tab.rendererIncidentPending=false;
        if(!observedRecovery.isEmpty())ControlEventJournal.write(this,"browser_renderer_recovery","webview_renderer","completed",observedRecovery,0);
        tab.historyVisitKey=rememberPage(tab.committedUrl,tab.title.forPage(tab.committedUrl,tab.committedUrl));
    }
    /** A repeated callback can refine the metadata of an existing visit,
     * but must never recreate a removed visit, reorder it or make it newer. */
    private void updateExistingVisitTitle(BrowserTab tab,String title){
        String visitKey=tab.historyVisitKey;
        if(tab.privateProfile!=null||visitKey==null||title==null||title.isBlank())return;
        // Reconfirm the document before editing a saved visit, even when
        // a matching live callback has independently refreshed the tab.
        String current;
        try{current=tab.web.getUrl();}catch(RuntimeException unavailable){return;}
        if(!BrowserNavigationPolicy.sameDocument(tab.committedUrl,current))return;
        String url=safeSessionUrl(tab.committedUrl);
        if(START.equals(url))return;
        try{
            JSONArray history=storedPages("history");
            for(int i=0;i<history.length()&&i<180;i++){
                JSONObject row=history.optJSONObject(i);
                if(row!=null&&url.equals(row.optString("url"))&&visitKey.equals(row.optString("visit_key"))){
                    if(!title.equals(row.optString("title"))){
                        row.put("title",title);
                        browserPrefs.edit().putString("history",history.toString()).apply();
                    }
                    return;
                }
            }
        }catch(Exception ignored){}
    }
    private String rememberPage(String url,String title){
        String safe=safeSessionUrl(url);
        if(safe.equals(START)||safe.isEmpty())return null;
        try{
            JSONArray old=new JSONArray(browserPrefs.getString("history","[]"));
            JSONArray now=new JSONArray();
            String key=UUID.randomUUID().toString();
            JSONObject fresh=new JSONObject().put("url",safe)
                .put("title",title).put("at",System.currentTimeMillis()).put("url_format",2).put("visit_key",key);
            now.put(fresh);
            for(int i=0;i<old.length()&&now.length()<180;i++){
                JSONObject entry=old.optJSONObject(i);
                if(entry!=null&&!safe.equals(entry.optString("url")))now.put(entry);
            }
            browserPrefs.edit().putString("history",now.toString()).apply();
            return key;
        }catch(Exception ignored){return null;}
    }
    private void addHomeBookmark(){
        addHomeBookmark(null,()->{});
    }
    private void addHomeBookmark(AlertDialog library,Runnable onSaved){
        LinearLayout fields=DesignSystem.vertical(this);fields.setPadding(dp(20),dp(8),dp(20),0);
        EditText name=new EditText(this);name.setSingleLine(true);name.setHint("Name (optional)");add(fields,name);
        EditText link=new EditText(this);link.setSingleLine(true);link.setHint("https://example.com");link.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_VARIATION_URI);add(fields,link);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Add shortcut").setView(fields).setPositiveButton("Save",null).setNegativeButton("Cancel",null).create();
        if(library!=null)dialog.setOnDismissListener(ignored->{
            BrowserTab tab=current();
            if(tab==null||tab.privateProfile!=null)library.dismiss();
        });
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{
            BrowserTab tab=current();
            if(!dialog.isShowing()||tab==null||tab.privateProfile!=null||(library!=null&&!library.isShowing())){
                dialog.dismiss();return;
            }
            String raw=link.getText().toString().trim();if(!raw.contains("://"))raw="https://"+raw;
            String url=safeSessionUrl(raw);if(url.equals(START)){link.setError("This address is invalid, sensitive or not safely restorable. Use a public page link.");return;}
            String title=name.getText().toString().trim();if(title.isEmpty())title=Uri.parse(url).getHost();
            if(saveBookmark(url,title)){dialog.dismiss();showTab(active);onSaved.run();}
        }));dialog.show();
    }
    private void bookmarkCurrent(){
        BrowserTab tab=current();
        if(tab==null)return;
        if(tab.privateProfile!=null){notice("Private pages are not saved to the library");return;}
        String url=currentCommittedPageLink();
        if(url==null){notice("Wait for the current page to load before saving it");return;}
        saveBookmark(url,tab.title.forPage(url,entryHost(url)));
    }
    private boolean saveBookmark(String raw,String title){
        String url=safeSessionUrl(raw);
        if(url.equals(START)){notice("This link cannot be safely saved without changing its destination");return false;}
        try{
            JSONArray previous=new JSONArray(browserPrefs.getString("bookmarks","[]"));
            // Unlike history, bookmarks are owner-managed. Adding a shortcut
            // must not rename an existing one or silently evict the oldest.
            final int limit=100;
            for(int i=0;i<previous.length()&&i<limit;i++){
                JSONObject entry=previous.optJSONObject(i);
                if(entry!=null&&url.equals(entry.opt("url"))){
                    notice("This address is already in Bookmarks. Use Edit to change it.");return false;
                }
            }
            if(previous.length()>=limit){
                notice("You can save up to "+limit+" bookmarks. Remove one before adding another.");return false;
            }
            JSONArray next=new JSONArray();
            JSONObject bookmark=new JSONObject().put("url",url).put("title",title).put("url_format",2);
            String icon=currentBookmarkIcon(current(),url);
            if(!icon.isEmpty())bookmark.put("icon_png",icon);
            next.put(bookmark);
            for(int i=0;i<previous.length();i++)next.put(previous.opt(i));
            String encoded=next.toString();
            if(encoded==null||!browserPrefs.edit().putString("bookmarks",encoded).commit()){
                notice("Unable to persist bookmark");return false;
            }
            invalidateHomePreviews();
            notice("Bookmark saved");return true;
        }catch(Exception error){notice("Unable to save bookmark");return false;}
    }
    private void showSavedPages(){
        if(current()!=null&&current().privateProfile!=null){notice("Switch to a regular tab to use the browsing library");return;}
        showEntryList("bookmarks","Saved bookmarks");
    }
    private void showEntryList(String key,String heading){
        BrowserTab libraryTab=current();
        if(libraryTab==null)return;
        if(libraryTab.privateProfile!=null){notice("Private tabs cannot open the persistent library");return;}
        final boolean bookmarks="bookmarks".equals(key);
        LinearLayout panel=browserActionPanel();
        LinearLayout filters=DesignSystem.horizontal(this);
        TextView saved=control("Bookmarks",()->{}),history=control("History",()->{});
        saved.setTextColor(bookmarks?DesignSystem.PURPLE:DesignSystem.MUTED);
        history.setTextColor(!bookmarks?DesignSystem.PURPLE:DesignSystem.MUTED);
        LinearLayout.LayoutParams left=new LinearLayout.LayoutParams(0,dp(48),1);left.rightMargin=dp(6);
        filters.addView(saved,left);filters.addView(history,new LinearLayout.LayoutParams(0,dp(48),1));add(panel,filters);
        EditText search=new EditText(this);
        search.setSingleLine(true);search.setHint("Search titles or addresses");search.setTextSize(15);
        search.setTextColor(DesignSystem.TEXT);search.setHintTextColor(DesignSystem.MUTED);
        search.setPadding(dp(12),0,dp(12),0);search.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,14));
        search.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);search.setSaveEnabled(false);
        LinearLayout.LayoutParams queryLp=new LinearLayout.LayoutParams(-1,dp(48));queryLp.topMargin=dp(10);queryLp.bottomMargin=dp(10);panel.addView(search,queryLp);
        TextView count=label("",12,DesignSystem.MUTED,false);count.setPadding(0,dp(2),0,dp(8));add(panel,count);
        ScrollView scroll=new ScrollView(this);LinearLayout rows=DesignSystem.vertical(this);scroll.addView(rows);
        panel.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        AlertDialog.Builder builder=new AlertDialog.Builder(this).setTitle("Browsing library").setView(panel).setNegativeButton("Close",null);
        if(bookmarks){
            builder.setPositiveButton("Add link",null);
            BrowserTab reviewed=current();
            String page=currentCommittedPageLink();
            if(reviewed!=null&&reviewed.privateProfile==null&&!START.equals(safeSessionUrl(page))){
                long epoch=reviewed.navigationEpoch;
                builder.setNeutralButton("Save page",(d,w)->{
                    if(current()!=reviewed||reviewed.navigationEpoch!=epoch||!page.equals(currentCommittedPageLink())){
                        notice("The page changed. Open Bookmarks again.");return;
                    }
                    bookmarkCurrent();
                });
            }
        }else builder.setPositiveButton("Clear history",null);
        AlertDialog dialog=builder.create();
        saved.setOnClickListener(v->{if(!bookmarks){dialog.dismiss();showEntryList("bookmarks","Saved bookmarks");}});
        history.setOnClickListener(v->{if(bookmarks){dialog.dismiss();showEntryList("history","Recent history");}});
        Runnable render=new Runnable(){
            @Override public void run(){
                rows.removeAllViews();
                try{
                    JSONArray entries=storedPages(key);
                    BrowserNavigationPolicy.SavedPageFilter filter=new BrowserNavigationPolicy.SavedPageFilter(search.getText().toString());
                    int matched=0;
                    for(int i=0;i<entries.length();i++){
                        JSONObject entry=entries.optJSONObject(i);if(entry==null)continue;
                        String url=filter.matchingUrl(entry.optString("url",START),entry.optString("title",""));
                        if(START.equals(url))continue;
                        String name=entryTitle(entry,url);
                        matched++;
                        LinearLayout item=DesignSystem.horizontal(BrowserActivity.this);
                        View open=browserAction("globe",name,entrySubtitle(entry,url,key),()->{
                            if(!dialog.isShowing()||isFinishing()||isDestroyed())return;
                            dialog.dismiss();
                            // A reviewed search or renderer recovery can replace the
                            // selected tab while this list is open. Never redirect it.
                            if(current()!=libraryTab){notice("The tab changed. Reopen Bookmarks or History.");return;}
                            openSavedPage(url);
                        });
                        item.addView(open,new LinearLayout.LayoutParams(0,-2,1));
                        TextView manage=control(bookmarks?"Edit":"Remove",()->{
                            if(bookmarks)editBookmarkFromLibrary(url,name,dialog,search,scroll,this);
                            else confirmRemoveSavedPage(key,url,name,entry,()->{
                                if(!dialog.isShowing())return;
                                if(current()!=null&&current().privateProfile!=null)dialog.dismiss();else run();
                            });
                        });
                        manage.setContentDescription(bookmarks?"Edit "+name:"Remove "+name+", "+url);
                        LinearLayout.LayoutParams actionLp=new LinearLayout.LayoutParams(-2,dp(48));actionLp.leftMargin=dp(6);item.addView(manage,actionLp);
                        LinearLayout.LayoutParams itemLp=new LinearLayout.LayoutParams(-1,-2);itemLp.bottomMargin=dp(7);rows.addView(item,itemLp);
                    }
                    count.setText(matched+(matched==1?" page":" pages"));
                    if(matched==0){
                        TextView no=label(filter.empty()?"No pages saved here.":"No matching pages.",14,DesignSystem.MUTED,false);
                        no.setPadding(0,dp(14),0,dp(14));add(rows,no);
                    }
                }catch(Exception invalid){count.setText("Library unavailable");}
            }
        };
        search.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){render.run();}
            public void afterTextChanged(android.text.Editable s){}
        });
        render.run();
        dialog.show();
        // Keep the filtered list mounted behind the editor or confirmation.
        // A builder listener would dismiss it even if the user cancels.
        if(!bookmarks)dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->
            confirmClearBrowserHistory(dialog,render));
        else dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->
            addHomeBookmark(dialog,bookmarkLibraryRefresh(dialog,search,scroll,render)));
        if(dialog.getWindow()!=null){
            // Keep the search and close actions visible in portrait or landscape.
            android.util.DisplayMetrics metrics=getResources().getDisplayMetrics();
            dialog.getWindow().setLayout(Math.min(metrics.widthPixels-dp(20),dp(620)),
                Math.min(metrics.heightPixels-dp(64),dp(680)));
            dialog.getWindow().setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE|
                android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
        }
        panel.setFocusableInTouchMode(true);panel.requestFocus();
    }
    private void confirmClearBrowserHistory(AlertDialog library,Runnable refresh){
        new AlertDialog.Builder(this).setTitle("Clear all browsing history?")
            .setMessage("This removes all saved Asterion Browser history, including pages outside the current filter. Bookmarks and signed Control sessions are preserved.")
            .setPositiveButton("Clear",(d,w)->{
                if(!library.isShowing())return;
                BrowserTab tab=current();
                if(tab==null||tab.privateProfile!=null){
                    library.dismiss();notice("Reopen History in a regular tab.");return;
                }
                if(browserPrefs.edit().remove("history").commit()){
                    notice("History cleared");if(START.equals(tab.pageUrl))showTab(active);
                    refresh.run();
                }else notice("Unable to clear history");
            }).setNegativeButton("Cancel",null).setOnDismissListener(d->{
                BrowserTab tab=current();
                if(tab==null||tab.privateProfile!=null)library.dismiss();
            }).show();
    }
    private void confirmRemoveSavedPage(String key,String url,String name,JSONObject reviewed,Runnable refresh){
        boolean history="history".equals(key);
        new AlertDialog.Builder(this).setTitle(history?"Remove history entry?":"Remove bookmark?")
            .setMessage(name+"\n"+url).setPositiveButton("Remove",(d,w)->{
                try{
                    if(current()!=null&&current().privateProfile!=null){notice("Switch to a regular tab first.");return;}
                    JSONArray old=storedPages(key),next=new JSONArray();
                    int selected=history?selectedHistoryVisit(old,reviewed,url):selectedBookmark(old,url,name);
                    if(selected<0){
                        notice(history?"This visit changed. Nothing was removed.":
                            "This bookmark changed or has a duplicate address. Nothing was removed.");
                        return;
                    }
                    for(int i=0;i<old.length();i++)if(i!=selected)next.put(old.opt(i));
                    String encoded=next.toString();
                    if(encoded==null||!browserPrefs.edit().putString(key,encoded).commit())throw new IllegalStateException();
                    if(!history)invalidateHomePreviews();
                    notice("Page removed");if(current()!=null&&START.equals(current().pageUrl))showTab(active);
                }catch(Exception invalid){notice("Unable to remove page");}
                finally{refresh.run();}
            }).setNegativeButton("Cancel",(d,w)->{if(!history)refresh.run();}).show();
    }
    // Bookmarks have no visit key. Recheck the exact address and title
    // shown in the confirmation; icon refreshes and row moves are harmless.
    private int selectedBookmark(JSONArray current,String url,String name){
        int found=-1;
        for(int i=0;i<current.length();i++){
            JSONObject row=current.optJSONObject(i);
            if(row==null||!url.equals(row.opt("url")))continue;
            if(found>=0||!name.equals(entryTitle(row,url)))return -1;
            found=i;
        }
        return found;
    }
    // A repeat visit may replace the displayed row while confirmation is
    // open. Never delete its replacement. A legacy row without a visit key
    // must still match its original snapshot, and the match must be unique.
    private static int selectedHistoryVisit(JSONArray current,JSONObject reviewed,String url){
        if(reviewed==null||!url.equals(reviewed.opt("url")))return -1;
        String key=reviewed.opt("visit_key") instanceof String value&&!value.isBlank()?value:null;
        String snapshot=key==null?reviewed.toString():null;
        int found=-1;
        for(int i=0;i<current.length();i++){
            JSONObject row=current.optJSONObject(i);
            if(row==null||!url.equals(row.opt("url")))continue;
            boolean same=key!=null?key.equals(row.opt("visit_key")):snapshot!=null&&snapshot.equals(row.toString());
            if(!same)continue;
            if(found>=0)return -1;
            found=i;
        }
        return found;
    }
    private void editBookmark(String original,String name){
        editBookmark(original,name,null);
    }
    private void editBookmark(String original,String name,Runnable resumeList){
        if(current()!=null&&current().privateProfile!=null)return;
        Runnable refresh=resumeList==null?()->showEntryList("bookmarks","Saved bookmarks"):resumeList;
        LinearLayout fields=browserActionPanel();
        add(fields,label("Bookmark name",13,DesignSystem.MUTED,true));
        EditText title=new EditText(this);title.setSingleLine(true);title.setText(name);add(fields,title);
        add(fields,label("Exact destination",13,DesignSystem.MUTED,true));
        EditText link=new EditText(this);link.setSingleLine(true);link.setText(original);
        link.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);add(fields,link);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Edit bookmark").setView(fields)
            .setPositiveButton("Save",null).setNeutralButton("Remove",(d,w)->confirmRemoveSavedPage(
                "bookmarks",original,name,null,refresh))
            .setNegativeButton("Cancel",(d,w)->refresh.run()).create();
        if(resumeList!=null)dialog.setOnCancelListener(ignored->resumeList.run());
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(w->{
            String raw=link.getText().toString().strip();
            if(current()!=null&&current().privateProfile!=null){notice("Switch to a regular tab first.");return;}
            String url=safeSessionUrl(raw);
            if(START.equals(url)){link.setError("Use a valid, safely restorable public link.");return;}
            try{
                JSONArray entries=storedPages("bookmarks");
                int selected=-1;
                // Check the whole current list before changing a single row.
                // Editing one bookmark never grants permission to replace another.
                for(int i=0;i<entries.length();i++){
                    JSONObject entry=entries.optJSONObject(i);if(entry==null)continue;
                    String saved=entry.optString("url");
                    if(original.equals(saved)){
                        if(selected>=0){notice("More than one bookmark has this address. Nothing was changed.");return;}
                        selected=i;
                    }else if(url.equals(saved)){
                        link.setError("This address is already bookmarked. Choose a different destination.");return;
                    }
                }
                if(selected<0){notice("Original bookmark no longer exists");return;}
                JSONObject entry=entries.getJSONObject(selected);
                if(!name.equals(entryTitle(entry,original))){notice("The bookmark changed. Reopen it before editing.");return;}
                String newTitle=title.getText().toString().strip();
                if(newTitle.isEmpty())newTitle=entryHost(url);
                // A rename preserves the existing icon and legacy address warning.
                // A new destination must not inherit the previous site's icon.
                if(original.equals(url))entry.put("title",newTitle);
                else entries.put(selected,new JSONObject().put("url",url).put("title",newTitle).put("url_format",2));
                String encoded=entries.toString();
                if(encoded==null||!browserPrefs.edit().putString("bookmarks",encoded).commit())throw new IllegalStateException();
                dialog.dismiss();notice("Bookmark updated");
                invalidateHomePreviews();
                if(current()!=null&&START.equals(current().pageUrl))showTab(active);
                refresh.run();
            }catch(Exception invalid){notice("Unable to update bookmark");}
        }));
        dialog.show();
    }
    private void editBookmarkFromLibrary(String url,String name,AlertDialog library,EditText search,
            ScrollView scroll,Runnable redraw){
        editBookmark(url,name,bookmarkLibraryRefresh(library,search,scroll,redraw));
    }
    /** The filter belongs only to this dialog, never to the browser
     * session or to a later library window. */
    private Runnable bookmarkLibraryRefresh(AlertDialog library,EditText search,ScrollView scroll,Runnable redraw){
        String filter=search.getText().toString();
        int anchor=search.getSelectionStart(),extent=search.getSelectionEnd(),position=scroll.getScrollY();
        boolean focused=search.hasFocus();
        return ()->{
            if(!library.isShowing())return;
            if(current()!=null&&current().privateProfile!=null){library.dismiss();return;}
            redraw.run();
            scroll.post(()->{
                if(!library.isShowing()||!filter.contentEquals(search.getText()))return;
                if(current()!=null&&current().privateProfile!=null){library.dismiss();return;}
                if(focused)search.requestFocus();
                if(anchor>=0&&extent>=0)search.setSelection(Math.min(anchor,search.length()),Math.min(extent,search.length()));
                scroll.scrollTo(0,position);
            });
        };
    }
    /** Policy changes must reach existing documents, not just future reloads.
     * Do not reload other tabs (or repeat an outstanding form submission). */
    private void refreshOpenTabShields(){
        for(BrowserTab tab:tabs){
            if(tab.committedUrl!=null)
                protection.applyCosmetic(tab.web,tab.committedUrl);
        }
    }
    private void showProtectionDetails(){
        BrowserTab tab=current();
        final String currentUrl=tab!=null&&tab.committedUrl!=null&&tab.committedUrl.equals(tab.web.getUrl())?
            tab.committedUrl:START;
        final boolean privateSite=tab!=null&&tab.privateProfile!=null;
        OwnerWorkspace page=new OwnerWorkspace(this,"Browser shields");
        Runnable render=()->{
            page.body.removeAllViews();
            boolean on=protection.isEnabled(),full=protection.subscriptionsLoaded(),allowed=protection.isAllowedSite(currentUrl);
            LinearLayout hero=DesignSystem.card(this);
            boolean loading=protection.preparing();
            String state=!on?"Protection off":allowed?"Ads allowed here":loading?"Preparing protection":
                protection.limited()?"Limited protection":"Protection active";
            page.add(hero,page.text(state,24,on&&!protection.limited()&&!loading&&!allowed?DesignSystem.TEAL:DesignSystem.WARNING,true));
            TextView detail=page.text(!on?"Turn on Shields to block ads and trackers while you browse.":
                allowed?"Protection stays on for other sites.":
                loading?"Opening the filters on your device…":
                !full?"Only basic ad blocking is available. Tap Update to try again.":
                protection.usingBundle()?"Using filters included with the app. No download needed.":
                "Using saved filters. Updates run automatically.",13,DesignSystem.MUTED,false);
            detail.setPadding(0,dp(9),0,0);page.add(hero,detail);page.add(page.body,hero);
            page.heading("Current tab");
            page.add(page.body,page.text((tab==null?0:tab.blocked.get())+" blocked requests",19,DesignSystem.TEXT,true));
            page.gap(7);page.add(page.body,page.text((tab==null?0:tab.popups.get())+" blocked popups",15,DesignSystem.TEXT,false));
            page.gap(7);page.add(page.body,page.text((tab==null?0:tab.scriptDialogBlocks.get())+" blocked script dialogs",15,DesignSystem.TEXT,false));
            if(full&&!loading){
                page.heading("Ad and tracker filters");
                page.add(page.body,page.text(java.text.NumberFormat.getIntegerInstance().format(protection.subscriptionRules())+
                    " network filters available",15,DesignSystem.TEXT,true));
                if(protection.proceduralRules()>0)page.add(page.body,page.text(
                    java.text.NumberFormat.getIntegerInstance().format(protection.proceduralRules())+
                    " supported site-specific text-hiding rules available; not counted as blocked network requests.",12,DesignSystem.MUTED,false));
                if(protection.lastUpdated()>0){
                    page.gap(6);page.add(page.body,page.text("Updated "+java.text.DateFormat.getDateInstance().format(
                        new java.util.Date(protection.lastUpdated())),13,DesignSystem.MUTED,false));
                }
                if(protection.recoveredSubscriptions())page.add(page.body,page.text("Using a previous copy while we check for updates.",13,DesignSystem.WARNING,false));
            }
            if(!protection.updateError().isEmpty())page.add(page.body,page.text(protection.updateError(),12,DesignSystem.WARNING,false));
            page.heading("Controls");
            page.row("shield",on?"Turn shield off":"Turn shield on","Refresh to apply this to everything already on the page",()->{
                protection.setEnabled(!protection.isEnabled());
            });
            if(!privateSite&&BrowserNavigationPolicy.isWeb(currentUrl))page.row("globe",allowed?"Protect this site":"Allow ads on this site","Other sites won’t change",()->{
                if(current()!=tab||!currentUrl.equals(tab.committedUrl)||!currentUrl.equals(tab.web.getUrl())){
                    page.dialog.dismiss();notice("The page changed. Open Shields again for the current site.");return;
                }
                try{protection.allowSite(currentUrl,!protection.isAllowedSite(currentUrl));}
                catch(Exception error){notice("Site exception unavailable");}
            });
            if(tab!=null&&BrowserNavigationPolicy.isWeb(currentUrl)){
                long reviewEpoch=tab.navigationEpoch;
                String mode=switch(tab.scriptDialogs.mode()){
                    case AUTOMATIC -> "Automatic spam protection";
                    case ALLOW_PAGE -> "Allow repeated dialogs until navigation";
                    case BLOCK_PAGE -> "Block dialogs until navigation";
                };
                page.row("shield","Page dialogs",mode,()->{
                    page.dialog.dismiss();choosePageDialogMode(tab,currentUrl,reviewEpoch);
                });
            }
            if(!privateSite&&BrowserNavigationPolicy.isWeb(currentUrl)){
                boolean scripted=protection.scriptedPopupAllowed(currentUrl);
                page.row("globe",scripted?"Block scripted popups":"Allow scripted popups",
                    "For legitimate sign-in or new-window buttons on this site; automatic popups remain blocked",()->{
                    if(current()!=tab||!currentUrl.equals(tab.committedUrl)||!currentUrl.equals(tab.web.getUrl())){
                        page.dialog.dismiss();notice("The page changed. Open Shields again.");return;
                    }
                    protection.allowScriptedPopup(currentUrl,!scripted);
                });
                page.heading("Custom site rules");
                if(!protection.ownerSiteRulesReadable()){
                    page.add(page.body,page.text("Saved custom rules could not be read. They have not been overwritten.",13,DesignSystem.WARNING,false));
                }else{
                    page.row("shield","Manage custom rules",protection.ownerSiteRules(currentUrl).size()+" exact-host resource rules on this site",()->{
                        if(current()!=tab||!currentUrl.equals(tab.committedUrl)||!currentUrl.equals(tab.web.getUrl())){
                            page.dialog.dismiss();notice("The page changed. Open Shields again for the current site.");return;
                        }
                        showOwnerSiteRules(tab,currentUrl);
                    });
                }
            }
            if(!loading&&protection.isUpdating())
                page.add(page.body,page.text("Checking for updates…",13,DesignSystem.PURPLE,true));
            page.gap(10);page.add(page.body,page.text("Shields protects this browser, not other apps. Some ads can still appear, including ads built into videos.",12,DesignSystem.MUTED,false));
            page.row("info","About these filters","EasyList, EasyPrivacy and HaGeZi",()->
                new AlertDialog.Builder(this).setTitle("Filter credits")
                    .setMessage(BrowserFilterBundle.CREDIT).setPositiveButton("Close",null).show());
        };
        page.topAction("Update",()->{
            if(protection.preparing()){notice("Opening your saved filters…");return;}
            if(protection.isUpdating()){notice("Filter update in progress");return;}
            protection.refresh(true,(ok,msg)->{if(!isFinishing()&&!isDestroyed())notice(msg);});
        });
        Runnable pageObserver=()->{if(page.dialog.isShowing()&&!isFinishing()&&!isDestroyed())render.run();};
        page.dialog.setOnDismissListener(ignored->protection.removeObserver(pageObserver));
        render.run();page.show();
        if(page.dialog.isShowing())protection.addObserver(pageObserver);
    }

    /** Owner-created, exact resource-host overrides in the existing shield.
     * Never write private-tab history or allow a stale page to mutate rules. */
    private void showOwnerSiteRules(BrowserTab tab,String boundPage){
        OwnerWorkspace rulesPage=new OwnerWorkspace(this,"Custom site rules");
        Runnable[] render={null};
        java.util.function.BooleanSupplier valid=()->current()==tab&&tab.privateProfile==null&&
            boundPage.equals(tab.committedUrl)&&boundPage.equals(tab.web.getUrl());
        java.util.function.BiConsumer<String,Integer> change=(destination,decision)->{
            if(!valid.getAsBoolean()){rulesPage.dialog.dismiss();notice("The page changed. Open Shields again.");return;}
            try{
                protection.changeOwnerSiteRule(boundPage,destination,decision);
                render[0].run();notice("Rule saved. Refresh the site to apply it to loaded resources.");
            }catch(RuntimeException problem){notice(problem.getMessage()==null?"Could not save rule":problem.getMessage());}
        };
        render[0]=()->{
            rulesPage.body.removeAllViews();
            rulesPage.add(rulesPage.body,rulesPage.text("Only "+android.net.Uri.parse(boundPage).getHost(),17,DesignSystem.TEXT,true));
            rulesPage.add(rulesPage.body,rulesPage.text("Exact destination hostnames only. Other sites and subdomains are unchanged. Existing site-wide allowance takes priority. Allow rules override subscription resource blocks, not Android or popup permissions.",13,DesignSystem.MUTED,false));
            if(!protection.isEnabled()||protection.isAllowedSite(boundPage))
                rulesPage.add(rulesPage.body,rulesPage.text("Shields are off for this page. Saved custom rules are paused.",13,DesignSystem.WARNING,false));
            rulesPage.heading("Add or replace a rule");
            EditText input=new EditText(this);input.setSingleLine(true);input.setHint("ads.example.com");
            input.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_VARIATION_URI);
            input.setFilters(new android.text.InputFilter[]{new android.text.InputFilter.LengthFilter(253)});
            rulesPage.add(rulesPage.body,input);
            LinearLayout actions=DesignSystem.horizontal(this);
            actions.addView(rulesPage.action("Block host",()->change.accept(input.getText().toString().trim(),BrowserOwnerSiteRules.BLOCK)),new LinearLayout.LayoutParams(0,-2,1));
            actions.addView(rulesPage.action("Allow host",()->change.accept(input.getText().toString().trim(),BrowserOwnerSiteRules.ALLOW)),new LinearLayout.LayoutParams(0,-2,1));
            rulesPage.add(rulesPage.body,actions);
            rulesPage.heading("Saved rules");
            List<BrowserOwnerSiteRules.Rule> saved=protection.ownerSiteRules(boundPage);
            if(saved.isEmpty())rulesPage.add(rulesPage.body,rulesPage.text("No custom rules yet",14,DesignSystem.MUTED,false));
            for(BrowserOwnerSiteRules.Rule rule:saved){
                String decision=rule.decision()==BrowserOwnerSiteRules.BLOCK?"Blocked":"Allowed";
                rulesPage.row("shield",rule.destination(),decision+" • Tap to remove",()->{
                    new AlertDialog.Builder(this).setTitle("Remove custom rule?")
                        .setMessage(rule.destination()+" will return to subscription filtering.")
                        .setNegativeButton("Cancel",null).setPositiveButton("Remove",(d,w)->change.accept(rule.destination(),BrowserOwnerSiteRules.INHERIT)).show();
                });
            }
        };
        if(!valid.getAsBoolean())return;
        render[0].run();rulesPage.show();
    }

    /** Password vault is a purely local native screen, never AI or JavaScript. */
    private void requestVaultAuth(int policy,String origin){
        if(pendingVaultPolicy!=null){notice("Device confirmation is already open");return;}
        KeyguardManager manager=getSystemService(KeyguardManager.class);
        if(manager==null||!manager.isDeviceSecure()){
            notice("Set an Android device screen lock to use vault authentication");return;
        }
        Intent confirm=manager.createConfirmDeviceCredentialIntent(
            "Asterion Vault","Confirm your Android device credential to unlock or change vault protection.");
        if(confirm==null){notice("Android device confirmation unavailable");return;}
        pendingVaultPolicy=policy;pendingVaultOrigin=origin;
        try{startActivityForResult(confirm,VAULT_AUTH_CODE);}
        catch(Exception failure){pendingVaultPolicy=null;pendingVaultOrigin=null;notice("Could not open Android confirmation");}
    }
    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);
        if(requestCode>=BLOB_EXPORT_FIRST_CODE&&requestCode<=BLOB_EXPORT_LAST_CODE){
            receiveBlobExport(requestCode,resultCode,data);return;
        }
        if(requestCode>=OFFLINE_EXPORT_FIRST_CODE&&requestCode<=OFFLINE_EXPORT_LAST_CODE){
            receiveOfflineExport(requestCode,resultCode,data);return;
        }
        if(requestCode>=FILE_UPLOAD_FIRST_CODE&&requestCode<=FILE_UPLOAD_LAST_CODE){
            receiveFileUploadResult(requestCode,resultCode,data);return;
        }
        if(requestCode==SAVED_COPY_CODE){finishSavedCopy(resultCode,data);return;}
        if(requestCode==HOME_WALLPAPER_CODE){if(resultCode==RESULT_OK&&data!=null&&data.getData()!=null&&current()!=null&&current().privateProfile==null)importHomeWallpaper(data.getData());return;}
        if(requestCode==VAULT_EXPORT_FILE||requestCode==VAULT_IMPORT_FILE){
            pendingArchive=null;
            if(resultCode!=RESULT_OK||data==null||data.getData()==null)return;
            Uri selected=data.getData();
            if(!"content".equals(selected.getScheme())){notice("Document provider required");return;}
            KeyguardManager manager=getSystemService(KeyguardManager.class);
            if(manager==null||!manager.isDeviceSecure()){notice("Set an Android device lock first");return;}
            Intent confirm=manager.createConfirmDeviceCredentialIntent("Asterion Vault","Confirm access to the encrypted portable archive.");
            if(confirm==null){notice("Android device confirmation unavailable");return;}
            pendingArchive=selected;archiveExport=requestCode==VAULT_EXPORT_FILE;
            try{startActivityForResult(confirm,VAULT_ARCHIVE_AUTH);}
            catch(Exception unavailable){pendingArchive=null;notice("Could not open credential confirmation");}
            return;
        }
        if(requestCode==VAULT_ARCHIVE_AUTH){
            Uri selected=pendingArchive;pendingArchive=null;
            if(selected==null||resultCode!=RESULT_OK||isFinishing())return;
            try{
                ControlPasswordVault.confirmDeviceAuth(this,-1);
                archivePassphrase(selected,archiveExport);
            }catch(Exception failure){notice("Archive authorization unavailable");}
            return;
        }
        if(requestCode!=VAULT_AUTH_CODE)return;
        Integer policy=pendingVaultPolicy;String origin=pendingVaultOrigin;
        pendingVaultPolicy=null;pendingVaultOrigin=null;
        if(policy==null||resultCode!=RESULT_OK){notice("Vault confirmation cancelled");return;}
        try{
            ControlPasswordVault.confirmDeviceAuth(this,policy);
            if(VAULT_MANAGER_SCOPE.equals(origin))showPasswordCenter();
            else if(origin!=null&&origin.equals(verifiedActiveHttpsOrigin()))showVault();
            else notice("Vault policy confirmed. Open a verified HTTPS login to use it.");
        }catch(Exception failure){notice("Vault confirmation could not be applied");}
    }
    private void showVaultProtection(String origin){
        int[] values={0,1,5,15};
        int selected=0;
        for(int i=0;i<values.length;i++)if(values[i]==ControlPasswordVault.authTimeout(this))selected=i;
        new AlertDialog.Builder(this).setTitle("Vault device authentication")
            .setSingleChoiceItems(new String[]{"Off","After 1 minute","After 5 minutes","After 15 minutes"},selected,
                (dialog,which)->{dialog.dismiss();requestVaultAuth(values[which],origin);})
            .setNegativeButton("Cancel",null).show();
    }
    private void consumePasswordCenterRequest(){
        Intent incoming=getIntent();
        if(incoming==null||!incoming.getBooleanExtra(EXTRA_OPEN_PASSWORDS,false))return;
        incoming.removeExtra(EXTRA_OPEN_PASSWORDS);
        showPasswordCenter();
    }
    private boolean passwordCenterOwnerVisible(){
        BrowserTab tab=current();
        return !isFinishing()&&!isDestroyed()&&activeBrowser==this&&tab!=null&&tab.privateProfile==null;
    }
    private void showPasswordCenter(){
        if(!passwordCenterOwnerVisible())return;
        if(!ControlPasswordVault.canAccess(this)){
            new AlertDialog.Builder(this).setTitle("Passwords & Sessions")
                .setMessage("Confirm your Android device credential to review saved logins.")
                .setPositiveButton("Unlock",(d,w)->requestVaultAuth(-1,VAULT_MANAGER_SCOPE))
                .setNegativeButton("Cancel",null).show();return;
        }
        try{vaultArchiveIo.execute(()->{
            try{
                List<ControlPasswordVault.AccountSummary> rows=ControlPasswordVault.reviewAccounts(this);
                runOnUiThread(()->{
                    if(passwordCenterOwnerVisible()&&ControlPasswordVault.canAccess(this))renderPasswordCenter(rows);
                });
            }catch(Exception unavailable){runOnUiThread(()->{
                if(passwordCenterOwnerVisible())notice("Saved logins could not be reviewed. No records were changed.");
            });}
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("Password manager unavailable");}
    }
    private void renderPasswordCenter(List<ControlPasswordVault.AccountSummary> rows){
        OwnerWorkspace page=new OwnerWorkspace(this,"Passwords & Sessions");
        if(page.dialog.getWindow()!=null)page.dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        page.add(page.body,page.text("Manage website and verified signed-app logins in the existing encrypted vault. Removing or editing a saved login does not change remote passwords or sign-in sessions.",13,DesignSystem.MUTED,false));
        page.heading("Find saved logins");
        EditText query=new EditText(this);query.setSingleLine(true);query.setHint("Search site, app or account");
        query.setSaveEnabled(false);query.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        page.add(page.body,query);
        // Keep the search field and policy controls attached while replacing
        // only the filtered account rows; the vault returned no passwords.
        LinearLayout matches=DesignSystem.vertical(this);page.add(page.body,matches);
        Runnable render=()->{
            if(!passwordCenterOwnerVisible()||!ControlPasswordVault.canAccess(this)){
                matches.removeAllViews();page.dialog.dismiss();return;
            }
            matches.removeAllViews();
            String term=query.getText().toString().strip().toLowerCase(java.util.Locale.ROOT);
            int found=0;
            for(ControlPasswordVault.AccountSummary row:rows){
                if(!row.origin().toLowerCase(java.util.Locale.ROOT).contains(term)&&
                    !row.username().toLowerCase(java.util.Locale.ROOT).contains(term))continue;
                found++;
                TextView account=page.action(ControlAppCredentialIdentity.label(row.origin())+"\n"+row.username(),()->{
                    page.dialog.dismiss();reviewPasswordAccount(row);
                });
                account.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);matches.addView(account,new LinearLayout.LayoutParams(-1,-2));
                String risk=row.weakness().isEmpty()?"No obvious weakness found":row.weakness();
                if(row.reused())risk+=" · Password reused in this vault";
                TextView note=label(risk,12,row.reused()||!row.weakness().isEmpty()?DesignSystem.PURPLE:DesignSystem.MUTED,false);
                note.setPadding(dp(8),dp(2),dp(8),dp(10));matches.addView(note);
            }
            if(found==0)matches.addView(label(rows.isEmpty()?"No logins saved yet.":"No matching accounts.",14,DesignSystem.MUTED,false));
        };
        query.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){render.run();}
            public void afterTextChanged(android.text.Editable s){}
        });
        page.heading("Signed app logins");
        page.row("devices","Add app login","Save for one exact installed app and its current signer set",()->{
            page.dialog.dismiss();chooseAppVaultLogin();
        });
        page.row("shield","App-specific Autofill approvals","Review or revoke each signed app independently",()->{
            page.dialog.dismiss();showAppVaultApprovals(rows);
        });
        page.heading("Vault & session settings");
        page.row("shield","Device authentication and timeout",null,()->{
            page.dialog.dismiss();showVaultProtection(VAULT_MANAGER_SCOPE);
        });
        page.row("shield","Enable Android Autofill",null,()->{page.dialog.dismiss();enableSystemAutofill();});
        page.row("shield","Android passkeys and credential providers",null,()->{page.dialog.dismiss();openCredentialProviderSettings();});
        page.row("shield","Clear normal-site sessions","Remove local website data; saved logins remain",()->{
            page.dialog.dismiss();confirmClearNormalWebsiteData();
        });
        page.row("storage","Encrypted vault import / export",null,()->{page.dialog.dismiss();showVaultArchive();});
        page.row("shield","Lock vault now",null,()->{
            page.dialog.dismiss();if(ControlPasswordVault.authTimeout(this)>0)ControlPasswordVault.lock();
            else notice("Enable device authentication first");
        });
        page.add(page.body,page.text("Local warning checks are limited to obvious weakness and reuse. No breach database was checked and no password was transmitted.",12,DesignSystem.MUTED,false));
        page.topAction("Refresh",()->{page.dialog.dismiss();showPasswordCenter();});
        render.run();page.show();guardPasswordDialog(page.dialog);
    }
    private void chooseAppVaultLogin(){
        if(!managePasswordAccountAllowed())return;
        try{
            java.util.Map<String,String> installed=AppCatalog.launchable(this);
            List<String> packages=new ArrayList<>(),labels=new ArrayList<>();
            for(var entry:installed.entrySet()){
                if(getPackageName().equals(entry.getKey()))continue;
                packages.add(entry.getKey());labels.add(entry.getValue()+"\n"+entry.getKey());
            }
            if(packages.isEmpty()){notice("No other installed launcher apps are visible");showPasswordCenter();return;}
            AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Choose an installed app")
                .setItems(labels.toArray(new String[0]),(d,which)->{
                    if(!managePasswordAccountAllowed()||which<0||which>=packages.size())return;
                    try{
                        ControlAppCredentialIdentity.Identity app=ControlAppCredentialIdentity.installed(this,packages.get(which));
                        showNewVaultAccount(app.key(),()->managePasswordAccountAllowed()&&ControlAppCredentialIdentity.current(this,app),
                            app,this::showPasswordCenter);
                    }catch(Exception unavailable){notice("Installed app signing identity could not be verified");showPasswordCenter();}
                }).setNegativeButton("Back",(d,w)->showPasswordCenter()).create();
            if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
            dialog.show();guardPasswordDialog(dialog);
        }catch(Exception unavailable){notice("Installed app list unavailable");showPasswordCenter();}
    }
    private void showAppVaultApprovals(List<ControlPasswordVault.AccountSummary> rows){
        if(!managePasswordAccountAllowed())return;
        List<ControlAppCredentialIdentity.Identity> apps=new ArrayList<>();List<String> labels=new ArrayList<>();
        for(var row:rows){
            ControlAppCredentialIdentity.Identity app=ControlAppCredentialIdentity.parse(row.origin());
            if(app==null||apps.contains(app))continue;
            apps.add(app);
            boolean retained=ControlPasswordVault.appApprovalRetained(this,app);
            labels.add(app.packageName()+"\n"+(retained?"Autofill approved for saved signer":"Autofill not approved")+
                (ControlAppCredentialIdentity.current(this,app)?"":" · Installed signer unavailable or changed"));
        }
        if(apps.isEmpty()){notice("No signed app logins saved yet");showPasswordCenter();return;}
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("App-specific Autofill")
            .setItems(labels.toArray(new String[0]),(d,which)->{
                if(!managePasswordAccountAllowed()||which<0||which>=apps.size())return;
                ControlAppCredentialIdentity.Identity app=apps.get(which);
                boolean approved=ControlPasswordVault.appApprovalRetained(this,app);
                if(!approved&&!ControlAppCredentialIdentity.current(this,app)){
                    notice("This saved signer is no longer available. Autofill was not enabled.");showPasswordCenter();return;
                }
                AlertDialog review=new AlertDialog.Builder(this).setTitle(approved?"Disable app Autofill?":"Allow this signed app?")
                    .setMessage(app.packageName()+"\nSigner-set SHA-256: "+app.signerSet()+"\n\n"+
                        (approved?"Keep the encrypted saved logins, but stop offering them through Android Autofill for this signer.":
                        "Only native login fields in this exact signed app can receive its own saved credentials through your Android Autofill provider. Website and other app passwords remain separate."))
                    .setPositiveButton(approved?"Disable":"Allow",(confirm,w)->{
                        if(!managePasswordAccountAllowed())return;
                        try{ControlPasswordVault.setAppAutofill(this,app,!approved);
                            notice(approved?"App Autofill disabled":"Signed app Autofill approved");}
                        catch(Exception unavailable){notice("App Autofill approval could not be changed.");}
                        showPasswordCenter();
                    }).setNegativeButton("Cancel",(d2,w)->showPasswordCenter()).create();
                if(review.getWindow()!=null)review.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
                review.show();guardPasswordDialog(review);
            }).setNegativeButton("Back",(d,w)->showPasswordCenter()).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();guardPasswordDialog(dialog);
    }
    // A visible metadata/editor surface must not outlive the configured
    // authentication lease or remain open when the Browser leaves foreground.
    private void guardPasswordDialog(android.app.Dialog dialog){
        guardPasswordDialog(dialog,this::managePasswordAccountAllowed);
    }
    private void guardPasswordDialog(android.app.Dialog dialog,java.util.function.BooleanSupplier valid){
        Handler handler=new Handler(Looper.getMainLooper());
        Runnable check=new Runnable(){
            @Override public void run(){
                if(!dialog.isShowing())return;
                if(!valid.getAsBoolean()){dialog.dismiss();return;}
                handler.postDelayed(this,1000);
            }
        };
        handler.postDelayed(check,1000);
    }
    private boolean managePasswordAccountAllowed(){
        return passwordCenterOwnerVisible()&&ControlPasswordVault.canAccess(this);
    }
    private void reviewPasswordAccount(ControlPasswordVault.AccountSummary row){
        reviewPasswordAccount(row,this::managePasswordAccountAllowed,this::showPasswordCenter);
    }
    private void reviewPasswordAccount(ControlPasswordVault.AccountSummary row,
            java.util.function.BooleanSupplier valid,Runnable resume){
        if(!valid.getAsBoolean()){notice("Vault authorization expired");return;}
        LinearLayout details=DesignSystem.vertical(this);details.setPadding(dp(20),dp(10),dp(20),dp(10));
        add(details,label(row.origin()+"\n"+row.username(),15,DesignSystem.TEXT,true));
        add(details,label("Change only this saved vault record, or remove it. Website and app sessions are unaffected.",
            13,DesignSystem.MUTED,false));
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Saved login").setView(details)
            .setNegativeButton("Back",(d,w)->resume.run()).create();
        add(details,control("Change saved username",()->{
            dialog.dismiss();editReviewedUsername(row,valid,resume);
        }));
        add(details,control("Edit saved password",()->{
            dialog.dismiss();editReviewedPassword(row,valid,resume);
        }));
        add(details,control("Remove saved login",()->{
            dialog.dismiss();confirmRemoveReviewedPassword(row,valid,resume);
        }));
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void editReviewedUsername(ControlPasswordVault.AccountSummary row,
            java.util.function.BooleanSupplier valid,Runnable resume){
        if(!valid.getAsBoolean()){notice("Vault authorization expired");return;}
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(22),dp(8),dp(22),dp(8));
        add(form,label("Exact saved scope: "+row.origin()+"\nOnly the account identifier changes. The saved password stays encrypted; no website or app is contacted.",
            13,DesignSystem.MUTED,false));
        EditText username=new EditText(this);username.setSingleLine(true);username.setHint("Corrected username or email");
        username.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS);
        username.setImeOptions(android.view.inputmethod.EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING);
        username.setSaveEnabled(false);username.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        username.setText(row.username());username.setSelection(username.length());add(form,username);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Change saved username").setView(form)
            .setPositiveButton("Save",null).setNegativeButton("Cancel",(d,w)->resume.run()).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnDismissListener(d->username.setText(""));
        dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!valid.getAsBoolean()){dialog.dismiss();notice("The page or vault authorization changed.");return;}
            String next=username.getText().toString();
            if(next.isBlank()||next.length()>256){username.setError("Enter a username or email");return;}
            try{
                ControlPasswordVault.RenameResult result=ControlPasswordVault.renameReviewed(this,row,next);
                if(result==ControlPasswordVault.RenameResult.TARGET_EXISTS){
                    username.setError("That account already exists here. No login was overwritten.");return;
                }
                if(result==ControlPasswordVault.RenameResult.UNCHANGED){
                    username.setError("Enter a different account identifier.");return;
                }
                dialog.dismiss();
                notice(result==ControlPasswordVault.RenameResult.RENAMED?"Saved username changed. Password and sign-in sessions unchanged.":
                    "The saved login changed. Review it again.");
                if(valid.getAsBoolean())resume.run();
            }catch(Exception unavailable){
                dialog.dismiss();notice("Username change could not be confirmed. Refresh the vault.");
                if(valid.getAsBoolean())resume.run();
            }
        }));
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void confirmRemoveReviewedPassword(ControlPasswordVault.AccountSummary row,
            java.util.function.BooleanSupplier valid,Runnable resume){
        if(!valid.getAsBoolean())return;
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Remove saved login?")
            .setMessage(row.origin()+"\n"+row.username()+"\nExisting sign-in sessions will not be signed out.")
            .setPositiveButton("Remove",(d,w)->{
                if(!valid.getAsBoolean())return;
                try{notice(ControlPasswordVault.removeReviewed(this,row)?"Saved login removed":"The saved login changed. Review it again.");}
                catch(Exception unavailable){notice("The saved login could not be removed");}
                resume.run();
            }).setNegativeButton("Cancel",(d,w)->resume.run()).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void editReviewedPassword(ControlPasswordVault.AccountSummary row,
            java.util.function.BooleanSupplier valid,Runnable resume){
        if(!valid.getAsBoolean())return;
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(22),dp(8),dp(22),dp(8));
        EditText password=new EditText(this);password.setSingleLine(true);password.setHint("New saved password");
        password.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);
        password.setSaveEnabled(false);password.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);add(form,password);
        add(form,control("Generate strong password",()->password.setText(ControlPasswordVault.generatePassword())));
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Edit saved login • "+row.origin())
            .setView(form).setPositiveButton("Save",null).setNegativeButton("Cancel",(d,w)->resume.run()).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnDismissListener(d->password.setText(""));
        dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!valid.getAsBoolean()){dialog.dismiss();notice("Vault authorization expired");return;}
            String value=password.getText().toString();
            if(value.isBlank()||value.length()>4096){password.setError("Enter a password");return;}
            try{
                notice(ControlPasswordVault.replaceReviewed(this,row,value)?"Saved password updated":"The saved login changed. Review it again.");
            }catch(Exception unavailable){notice("The saved password could not be changed");}
            dialog.dismiss();resume.run();
        }));
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void showVault(){
        BrowserTab tab=current();
        if(tab==null){notice("Open an HTTPS website first");return;}
        String url=tab.web.getUrl();
        final String origin;
        try{origin=verifiedActiveHttpsOrigin();if(origin==null)throw new SecurityException("No verified visible HTTPS document");}
        catch(Exception error){
            new AlertDialog.Builder(this).setTitle("Encrypted password vault")
                .setMessage("Website passwords can only be saved and filled for a verified HTTPS origin. Open a secure login page; signed app logins are reviewed in Passwords & Sessions.")
                .setPositiveButton("Close",null).show();
            return;
        }
        if(!ControlPasswordVault.canAccess(this)){
            new AlertDialog.Builder(this).setTitle("Vault locked")
                .setMessage("Confirm your Android device credential. Website sessions remain intact.")
                .setPositiveButton("Unlock",(d,w)->requestVaultAuth(-1,origin))
                .setNeutralButton("Protection",(d,w)->showVaultProtection(origin))
                .setNegativeButton("Cancel",null).show();return;
        }
        String document=tab.committedUrl;
        long epoch=tab.navigationEpoch;
        java.util.function.BooleanSupplier valid=()->managePasswordAccountAllowed()&&current()==tab&&
            tab.navigationEpoch==epoch&&document.equals(tab.committedUrl)&&origin.equals(verifiedActiveHttpsOrigin());
        try{vaultArchiveIo.execute(()->{
            try{
                List<ControlPasswordVault.AccountSummary> accounts=new ArrayList<>();
                for(var row:ControlPasswordVault.reviewAccounts(this))if(origin.equals(row.origin()))accounts.add(row);
                runOnUiThread(()->{
                    if(valid.getAsBoolean())showSiteVaultAccounts(origin,accounts,valid);
                });
            }catch(Exception unavailable){runOnUiThread(()->{if(valid.getAsBoolean())notice("Saved site logins could not be reviewed");});}
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){notice("Encrypted vault unavailable");}
    }
    private void showSiteVaultAccounts(String origin,List<ControlPasswordVault.AccountSummary> accounts,
            java.util.function.BooleanSupplier valid){
        if(!valid.getAsBoolean())return;
        String[] actions=new String[accounts.size()+7];
        for(int i=0;i<accounts.size();i++)actions[i]="Saved account • "+accounts.get(i).username();
        actions[accounts.size()]="Add HTTPS login";
        actions[accounts.size()+1]="Enable Android Autofill";
        actions[accounts.size()+2]="Device authentication and timeout";
        actions[accounts.size()+3]="Lock vault now";
        actions[accounts.size()+4]="Android passkeys and credential providers";
        actions[accounts.size()+5]="Encrypted vault import / export";
        actions[accounts.size()+6]="All passwords and sessions";
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Encrypted Vault • "+origin)
            .setMessage("One Android Keystore-encrypted vault. Existing authorized website cookies are kept. Passwords are never sent to AI, Windows or logs.")
            .setItems(actions,(d,choice)->{
                if(!valid.getAsBoolean()){notice("The page or vault authorization changed. Reopen Vault.");return;}
                if(choice<accounts.size()){
                    reviewPasswordAccount(accounts.get(choice),valid,()->{if(valid.getAsBoolean())showVault();});
                }else if(choice==accounts.size())addVaultAccount(origin,valid);
                else if(choice==accounts.size()+1)enableSystemAutofill();
                else if(choice==accounts.size()+2)showVaultProtection(origin);
                else if(choice==accounts.size()+4)openCredentialProviderSettings();
                else if(choice==accounts.size()+5)showVaultArchive();
                else if(choice==accounts.size()+6)showPasswordCenter();
                else if(ControlPasswordVault.authTimeout(this)>0){
                    ControlPasswordVault.lock();notice("Vault locked");
                }else notice("Enable device authentication first");
            }).setNegativeButton("Close",null).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void addVaultAccount(String origin,java.util.function.BooleanSupplier valid){
        showNewVaultAccount(origin,valid,null,this::showVault);
    }
    private void showNewVaultAccount(String origin,java.util.function.BooleanSupplier valid,
            ControlAppCredentialIdentity.Identity app,Runnable resume){
        if(!valid.getAsBoolean())return;
        LinearLayout form=DesignSystem.vertical(this);
        form.setPadding(dp(24),dp(8),dp(24),dp(8));
        android.widget.CheckBox optIn=null;
        if(app!=null){
            add(form,label(app.packageName()+"\nSigner-set SHA-256: "+app.signerSet(),13,DesignSystem.MUTED,false));
            add(form,label("This login stays separate from website credentials. No app is opened or signed in.",13,DesignSystem.MUTED,false));
            optIn=new android.widget.CheckBox(this);optIn.setText("Allow native Android Autofill for this exact signed app");
            optIn.setChecked(false);optIn.setSaveEnabled(false);add(form,optIn);
        }
        final android.widget.CheckBox approval=optIn;
        EditText username=new EditText(this);
        username.setSingleLine(true);
        username.setHint("Username or email");
        username.setInputType(InputType.TYPE_CLASS_TEXT |
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS);
        add(form,username);
        EditText password=new EditText(this);
        password.setSingleLine(true);
        password.setHint("Password");
        password.setInputType(InputType.TYPE_CLASS_TEXT |
            InputType.TYPE_TEXT_VARIATION_PASSWORD);
        password.setSaveEnabled(false);
        password.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        username.setSaveEnabled(false);
        username.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        add(form,password);
        android.widget.Button generate=new android.widget.Button(this);
        generate.setText("Generate strong password");
        generate.setOnClickListener(v->password.setText(ControlPasswordVault.generatePassword()));
        add(form,generate);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Save login • "+ControlAppCredentialIdentity.label(origin))
            .setView(form).setPositiveButton("Save",null).setNegativeButton("Cancel",null).create();
        if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.setOnDismissListener(d->{password.setText("");username.setText("");});
        dialog.setOnShowListener(d->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(!valid.getAsBoolean()){dialog.dismiss();notice("The page or vault authorization changed.");return;}
            String user=username.getText().toString(),secret=password.getText().toString();
            if(user.isBlank()||user.length()>256){username.setError("Enter a username or email");return;}
            if(secret.isBlank()||secret.length()>4096){password.setError("Enter a password");return;}
            try{
                boolean saved=app==null?ControlPasswordVault.addNew(this,origin,user,secret):
                    ControlPasswordVault.addAppNew(this,app,user,secret,approval!=null&&approval.isChecked());
                if(!saved){
                    username.setError("This login already exists. Edit the existing saved account instead.");return;
                }
                notice(app==null?"Encrypted login saved for this site":"Encrypted signed-app login saved");dialog.dismiss();
                if(valid.getAsBoolean())resume.run();
            }catch(Exception failure){notice("Unable to save login");}
        }));
        dialog.show();guardPasswordDialog(dialog,valid);
    }
    private void showVaultArchive(){
        if(archiveBusy||pendingArchive!=null){notice("Archive operation already active");return;}
        new AlertDialog.Builder(this).setTitle("Encrypted portable vault")
            .setItems(new String[]{"Export encrypted archive","Import without overwriting existing logins"},(d,index)->{
                try{
                    Intent picker;
                    if(index==0){
                        picker=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/octet-stream");
                        picker.putExtra(Intent.EXTRA_TITLE,"asterion-vault.astvault");
                    }else picker=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*");
                    picker.addCategory(Intent.CATEGORY_OPENABLE);
                    startActivityForResult(picker,index==0?VAULT_EXPORT_FILE:VAULT_IMPORT_FILE);
                }catch(Exception failure){notice("Document provider unavailable");}
            }).setNegativeButton("Cancel",null).show();
    }
    private EditText archiveSecret(String hint){
        EditText field=new EditText(this);field.setHint(hint);field.setSingleLine(true);
        field.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);
        field.setSaveEnabled(false);field.setImportantForAutofill(View.IMPORTANT_FOR_AUTOFILL_NO);
        return field;
    }
    private void archivePassphrase(Uri uri,boolean export){
        LinearLayout form=DesignSystem.vertical(this);form.setPadding(dp(24),dp(8),dp(24),dp(8));
        add(form,label(export?"Use a unique passphrase of at least 12 characters. The selected provider receives only encrypted bytes; a cancelled export may leave an empty file.":"Only authenticated Asterion archive files are accepted. Existing logins will not be overwritten.",13,DesignSystem.MUTED,false));
        EditText secret=archiveSecret("Archive passphrase");add(form,secret);
        EditText repeat=archiveSecret("Confirm passphrase");if(export)add(form,repeat);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(export?"Encrypt vault archive":"Decrypt and merge vault")
            .setView(form).setNegativeButton("Cancel",null).setPositiveButton(export?"Export":"Import",null).create();
        long approvedAt=android.os.SystemClock.elapsedRealtime();
        dialog.setOnDismissListener(d->{secret.setText("");repeat.setText("");});
        dialog.show();
        dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
        dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(v->{
            if(android.os.SystemClock.elapsedRealtime()-approvedAt>120000||
                !ControlPasswordVault.canAccess(this)){dialog.dismiss();notice("Archive authorization expired; select the file again");return;}
            char[] pass=new char[secret.length()];
            secret.getText().getChars(0,secret.length(),pass,0);
            char[] second=new char[repeat.length()];repeat.getText().getChars(0,repeat.length(),second,0);
            boolean valid=pass.length>=12&&pass.length<=256&&(!export||java.util.Arrays.equals(pass,second));
            java.util.Arrays.fill(second,'\0');
            if(!valid){java.util.Arrays.fill(pass,'\0');secret.setError("Use 12–256 characters"+(export?" and matching confirmation":""));return;}
            if(archiveBusy){java.util.Arrays.fill(pass,'\0');return;}
            archiveBusy=true;dialog.dismiss();
            vaultArchiveIo.execute(()->{
                String outcome;
                try{
                    if(export){
                        byte[] sealed=ControlPasswordVault.exportEncrypted(this,pass);
                        try(java.io.OutputStream out=getContentResolver().openOutputStream(uri,"wt")){
                            if(out==null)throw new java.io.IOException("no_output_stream");
                            out.write(sealed);out.flush();
                        }
                        try(java.io.InputStream in=getContentResolver().openInputStream(uri)){
                            if(in==null||!MessageDigest.isEqual(sealed,in.readNBytes(sealed.length+1)))
                                throw new java.io.IOException("archive_readback_mismatch");
                        }
                        outcome="Encrypted archive saved and byte-verified. Keep its passphrase separately.";
                    }else{
                        byte[] sealed;
                        try(java.io.InputStream in=getContentResolver().openInputStream(uri)){
                            if(in==null)throw new java.io.IOException("no_input_stream");
                            sealed=in.readNBytes(VaultArchive.MAX_BYTES+1);
                        }
                        int[] counts=ControlPasswordVault.importEncrypted(this,sealed,pass);
                        outcome="Imported "+counts[0]+" new logins; "+counts[1]+" existing logins preserved.";
                    }
                }catch(Exception failure){
                    outcome=export?"Archive export not verified; selected file may be incomplete.":"Archive could not be authenticated or merge could not be confirmed.";
                }finally{java.util.Arrays.fill(pass,'\0');}
                String report=outcome;runOnUiThread(()->{
                    archiveBusy=false;if(!isFinishing()&&!isDestroyed())
                        new AlertDialog.Builder(this).setTitle("Encrypted vault archive").setMessage(report).setPositiveButton("Close",null).show();
                });
            });
        });
    }

    private void openCredentialProviderSettings(){
        new AlertDialog.Builder(this).setTitle("Android passkeys")
            .setMessage("Manage passkeys through the Android credential provider. In-app third-party website passkeys require provider approval and have not been verified for Asterion Control. No passkeys are copied into the Control vault.")
            .setPositiveButton("Open Android settings",(d,w)->{
                try{
                    startActivity(new Intent("android.settings.CREDENTIAL_PROVIDER"));
                }catch(Exception unsupported){notice("Credential provider settings unavailable on this device.");}
            }).setNegativeButton("Cancel",null).show();
    }
    private void enableSystemAutofill(){
        try{
            Intent request=new Intent(Settings.ACTION_REQUEST_SET_AUTOFILL_SERVICE);
            request.setData(Uri.parse("package:"+getPackageName()));
            startActivity(request);
        }catch(Exception error){
            notice("Android Autofill settings are unavailable on this device");
        }
    }

    private void copy(String label,String value){copy(label,value,false);}
    private void copy(String label,String value,boolean sensitive){
        if(writeClipboard(label,value,sensitive))notice("Copied "+label);
    }
    private boolean writeClipboard(String label,String value,boolean sensitive){
        ClipboardManager cb=(ClipboardManager)getSystemService(Context.CLIPBOARD_SERVICE);
        if(cb==null){notice("Clipboard unavailable");return false;}
        ClipData clip=ClipData.newPlainText(label,value);
        // Suppress OS clipboard previews of private copies and URLs that
        // cannot safely be retained in normal session/history records.
        if(sensitive&&Build.VERSION.SDK_INT>=33){
            android.os.PersistableBundle extras=new android.os.PersistableBundle();
            extras.putBoolean("android.content.extra.IS_SENSITIVE",true);
            clip.getDescription().setExtras(extras);
        }
        cb.setPrimaryClip(clip);
        return true;
    }
    @Override public void onBackPressed() {
        if(fullscreenMedia.end())return;
        BrowserTab tab=current();
        if(address.hasFocus()&&tab!=null&&addressEditingTab==tab){
            cancelAddressEdit();return;
        }
        if(tab!=null&&tab.web.canGoBack())traverseHistory(tab,-1);
        else super.onBackPressed();
    }
    @Override protected void onStart(){
        super.onStart();
        if(interruptedRestore)return;
        activeBrowser=this;
        if(current()==null){
            if(tabs.isEmpty())newTab();
            else{
                BrowserTab previous=regularSelectionOrder.isEmpty()?null:regularSelectionOrder.get(regularSelectionOrder.size()-1);
                showTab(Math.max(0,tabs.indexOf(previous)));
            }
        }
    }
    @Override protected void onStop() {
        if(pendingBlobDownload!=null&&!pendingBlobDownload.pickerStarted)
            finishBlobDownload(pendingBlobDownload,null);
        finishScriptDialog(pendingScriptDialog,false);
        fullscreenMedia.end();
        finishSiteRequest(false);
        if(activeBrowser==this)activeBrowser=null;
        persistTabs();
        flushRegularCookies();BrowserIdentityProfiles.flushLive();
        super.onStop();
    }
    @Override protected void onResume(){
        super.onResume();browserResumed=true;
        consumePasswordCenterRequest();
        deliverFileUploadIfReady();
        launchOfflinePickerIfReady();launchBlobPickerIfReady();
    }
    @Override public void onWindowFocusChanged(boolean focused){
        super.onWindowFocusChanged(focused);
        if(focused){deliverFileUploadIfReady();launchOfflinePickerIfReady();launchBlobPickerIfReady();}
    }
    @Override protected void onPause(){
        browserResumed=false;
        FileUploadRequest request=pendingFileUpload;
        if(request!=null&&!request.pickerStarted)finishFileUpload(request,null);
        super.onPause();
    }
    private static void flushRegularCookies(){
        // Cookie-store availability is independent of page completion and
        // Activity shutdown. Neither callback should retry a navigation.
        try{CookieManager.getInstance().flush();}
        catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Cookie flush unavailable");}
    }
    @Override protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        if(interruptedRestore)return;
        ArrayList<String> urls=new ArrayList<>(),groups=new ArrayList<>();
        ArrayList<Integer> recovery=new ArrayList<>(),desktop=new ArrayList<>(),incidents=new ArrayList<>();
        for(BrowserTab tab:tabs)if(tab.privateProfile==null){
            urls.add(safeSessionUrl(tab.completedRestoreUrl));recovery.add(tab.manualCheckpoint?1:0);
            incidents.add(tab.manualCheckpoint&&tab.rendererIncidentPending?1:0);
            desktop.add(tab.desktop?1:0);groups.add(tab.group);
        }
        out.putStringArrayList("urls",urls);
        out.putStringArrayList("regular_groups",groups);
        out.putIntegerArrayList("renderer_recovery",recovery);
        out.putIntegerArrayList("renderer_incident_pending",incidents);
        if(desktop.contains(1))out.putIntegerArrayList("regular_desktop",desktop);
        ArrayList<Integer> order=regularSelectionSlots();
        if(order.size()>1)out.putIntegerArrayList("regular_selection",order);
        out.putInt("current",normalActiveIndex());
    }
    @Override protected void onDestroy() {
        finishBlobDownload(pendingBlobDownload,null);
        finishOfflineArchive(pendingOfflineArchive);
        finishScriptDialog(pendingScriptDialog,false);
        finishFileUpload(pendingFileUpload,null);filePickerInFlight=null;
        filePickerMetadataIo.shutdownNow();
        fullscreenMedia.end();
        openBrowsers.remove(this);
        protection.removeObserver(shieldObserver);
        finishSiteRequest(false);
        // Detach the entire UI session before WebView teardown can dispatch
        // a late popup close, page finish or renderer callback into it.
        ArrayList<BrowserTab> retiring=new ArrayList<>(tabs);
        tabs.clear();regularSelectionOrder.clear();active=-1;
        for(BrowserTab tab:retiring) {
            if(tab.web.getParent()!=null)
                ((android.view.ViewGroup)tab.web.getParent()).removeView(tab.web);
            protection.invalidateCosmetic(tab.web);
            workerShield.detach(tab.web,tab.privateProfile);
            try{tab.web.stopLoading();}
            catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Tab stop unavailable during teardown");}
            try{tab.web.destroy();}
            catch(RuntimeException unavailable){android.util.Log.w("ControlBrowser","Tab cleanup unavailable during teardown");}
            finally{releasePrivate(tab);}
        }
        pendingArchive=null;pendingSavedCopy=null;
        vaultArchiveIo.shutdown();appearanceIo.shutdownNow();downloadReadbackIo.shutdownNow();homeWallpaper=null;
        super.onDestroy();
    }
    private void releasePrivate(BrowserTab tab){
        if(tab.privateProfile==null)return;
        try{
            if(namedIdentity(tab))BrowserIdentityProfiles.released(tab.privateProfile);
            else BrowserPrivateProfiles.released(tab.privateProfile,()->{});
        }catch(RuntimeException failure){if(!isFinishing())notice(namedIdentity(tab)?"Identity view cleanup unconfirmed.":"Private cleanup pending next Browser process start");}
    }
    private BrowserWorkerShield workerShield;
    private static final class BrowserTab {
        final WebView web;
        final BrowserNavigationPolicy.AddressDraft addressDraft=new BrowserNavigationPolicy.AddressDraft();
        volatile String pageUrl="";
        final AtomicInteger blocked=new AtomicInteger(0);
        final AtomicInteger popups=new AtomicInteger(0);
        final AtomicInteger scriptDialogBlocks=new AtomicInteger(0);
        final BrowserScriptDialogGate scriptDialogs=new BrowserScriptDialogGate();
        final BrowserNavigationPolicy.DocumentTitle title=new BrowserNavigationPolicy.DocumentTitle();
        final String mobileUserAgent,privateProfile;
        boolean desktop,popup;
        String group="";
        String popupLinkedDestination;
        // A child may outlive its opener. Do not retain a closed WebView.
        java.lang.ref.WeakReference<BrowserTab> popupOpener;
        BrowserNavigationPolicy.PopupStart popupStart; // ephemeral; never restored
        final java.util.Set<String> siteGrants=new java.util.LinkedHashSet<>();
        final java.util.Map<String,java.util.Set<String>> grantedDeviceOrigins=new java.util.LinkedHashMap<>();
        volatile String committedUrl; // worker interception reads the accepted document off the UI thread
        String previewUrl,historyVisitKey;
        final BrowserNavigationPolicy.NavigationFailures failures=new BrowserNavigationPolicy.NavigationFailures();
        BrowserNavigationPolicy.NavigationFailure failure;
        String failedUrl(){return failure==null?null:failure.url;}
        long navigationEpoch,downloadSelection;
        android.graphics.Bitmap preview;
        String savedUrl=START,priorSavedUrl=START;
        String completedRestoreUrl=START,priorCompletedRestoreUrl=START;
        // The visible recovery UI goes away on navigation, but its saved
        // URL must still require manual reopen until a page completes or
        // the owner returns Home. Roll the flag back with that URL.
        boolean manualCheckpoint,priorManualCheckpoint,rendererIncidentPending,priorRendererIncidentPending;
        boolean restorePending,visitPending,rendererRecovery;
        BrowserTab(WebView view,String profile){web=view;privateProfile=profile;mobileUserAgent=view.getSettings().getUserAgentString();}
    }
}
