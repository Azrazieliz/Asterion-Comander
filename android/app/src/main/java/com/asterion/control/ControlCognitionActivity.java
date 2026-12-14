package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.EditText;
import android.widget.HorizontalScrollView;
import android.widget.LinearLayout;
import android.widget.ImageView;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.atomic.AtomicBoolean;

/** Phone-native view of real persistent cognitive work. Computation and authority remain in the shared runtime. */
public final class ControlCognitionActivity extends Activity {
    private static final int IMPORT_SOURCE=0x2000,EXPORT_RESULT=7132;
    private final Handler ui=new Handler(Looper.getMainLooper());
    private final ExecutorService reads=Executors.newSingleThreadExecutor();
    private final AtomicBoolean refreshing=new AtomicBoolean();
    private final ElysiumOverlayService.Observation observation=new ElysiumOverlayService.Observation();
    private final java.util.concurrent.atomic.AtomicReference<VisualTrial> visualTrial=new java.util.concurrent.atomic.AtomicReference<>();
    private AlertDialog visualDialog;
    private LinearLayout visualContent;
    private Runnable visualLeaseCheck;
    private final java.util.concurrent.atomic.AtomicLong refreshEpoch=new java.util.concurrent.atomic.AtomicLong();
    private final Runnable observer=this::refresh;
    private final java.util.LinkedHashMap<AlertDialog,WorkEvidence> evidenceDialogs=new java.util.LinkedHashMap<>();
    private ControlCognitionRuntime runtime;
    private LinearLayout root,body,tabs,memoryResults;
    private TextView nativeBadge,subtitle,notice;
    private ElysiumPresenceView presence;
    private final ElysiumCharacterPicker characters=new ElysiumCharacterPicker(this,this::characterChanged,this::showNotice);
    private ImageView characterHero;
    private LinearLayout characterPanel;
    private ElysiumManifestation.Controller embodiment;
    private final ElysiumManifestation.Listener characterPresence=current->{if(this.alive&&this.started)characterChanged();};
    private AlertDialog characterTransform;
    private NativeVoiceTurnPanel nativeVoicePanel;
    private ElysiumPresenceView.Frame presenceFrame=ElysiumPresenceView.project(null);
    private WorkRows workRows;
    private SeekBar presenceSize;
    private ElysiumPlacement.SizeEdit sizeEdit;
    private boolean deferredPresence;
    private JSONObject state=new JSONObject();
    private JSONArray memoryMatches;
    // Keep an explicit (even blank) lookup across coalesced observer refreshes.
    private boolean memorySearchPending;
    private long memoryPageEpoch;
    private EditText memoryQuery;
    // Only Search submits editor text. Redraws, navigation and lifecycle save the draft separately.
    private volatile MemoryInput memoryInput=new MemoryInput("",null);
    private volatile String memoryProject="*";
    private String tab="Work";
    private int memoryVisible=MemoryPage.VISIBLE,tasksVisible=40,memoryLimit=MemoryPage.BATCH;
    private volatile boolean alive;
    private boolean observing,started,resumed;
    private PendingExport pendingExport;
    private final SharedPreferences.OnSharedPreferenceChangeListener presencePreference=(prefs,key)->ui.post(()->{
        if(!alive||!started)return;
        if("scale".equals(key))syncPresenceSize(prefs);
        if("quiet".equals(key)||"visible".equals(key)){bindPresence();if("Presence".equals(tab))renderBody();}
    });
    private interface RequestWork {JSONObject run() throws Exception;}
    private interface Response {void accept(JSONObject result);}

    @Override public void onCreate(Bundle saved){
        super.onCreate(saved);alive=true;
        if(saved!=null){
            // Preserve only the high-water mark, never ownership of a retired selection.
            restoredImportFloor=nextImportRequest=Math.max(IMPORT_SOURCE,saved.getInt("nextSourcePicker",IMPORT_SOURCE));
            tab=saved.getString("tab","Work");memoryProject=saved.getString("memoryProject","*");
            memoryInput=new MemoryInput(saved.getString("query",""),saved.getString("memoryDraft",null));
        }
        DesignSystem.configure(this);getWindow().setStatusBarColor(DesignSystem.BG);getWindow().setNavigationBarColor(DesignSystem.BG);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        root=DesignSystem.vertical(this);root.setBackgroundColor(DesignSystem.BG);
        root.setOnApplyWindowInsetsListener((v,insets)->{
            if(android.os.Build.VERSION.SDK_INT>=30){
                android.graphics.Insets bars=insets.getInsets(WindowInsets.Type.systemBars()|WindowInsets.Type.displayCutout()),keyboard=insets.getInsets(WindowInsets.Type.ime());
                root.setPadding(bars.left,bars.top,bars.right,Math.max(bars.bottom,keyboard.bottom));
            }else root.setPadding(insets.getSystemWindowInsetLeft(),insets.getSystemWindowInsetTop(),insets.getSystemWindowInsetRight(),insets.getSystemWindowInsetBottom());return insets;
        });
        LinearLayout header=DesignSystem.horizontal(this);header.setPadding(dp(12),dp(8),dp(16),dp(8));
        TextView back=button("‹",this::finish);back.setTextSize(30);back.setContentDescription("Return to conversation");header.addView(back,lp(48,48));
        LinearLayout headings=DesignSystem.vertical(this);headings.addView(text("Control",24,DesignSystem.TEXT,true));
        subtitle=text("Native intelligence workspace",12,DesignSystem.MUTED,false);headings.addView(subtitle);header.addView(headings,new LinearLayout.LayoutParams(0,-2,1));
        nativeBadge=DesignSystem.pill(this,"Connecting",DesignSystem.MUTED);header.addView(nativeBadge);root.addView(header);
        LinearLayout hero=DesignSystem.horizontal(this);hero.setPadding(dp(22),dp(4),dp(22),dp(8));
        presence=new ElysiumManifestationView(this,ElysiumPresenceView.Surface.WORKSPACE);embodiment=new ElysiumManifestation.Controller(this,(ElysiumManifestationView)presence);presence.setOnClickListener(v->select("Presence"));hero.addView(presence,lp(74,108));
        characterHero=new ImageView(this);characterHero.setVisibility(View.GONE);
        characterHero.setSaveEnabled(false);characterHero.setScaleType(ImageView.ScaleType.FIT_CENTER);
        characterHero.setOnClickListener(v->select("Presence"));characterHero.setFocusable(true);
        hero.addView(characterHero,lp(74,108));
        LinearLayout identity=DesignSystem.vertical(this);identity.setPadding(dp(14),0,0,0);identity.addView(text("Elysium",20,DesignSystem.TEXT,true));
        identity.addView(text("One presence across conversations and ongoing work",13,DesignSystem.MUTED,false));hero.addView(identity,new LinearLayout.LayoutParams(0,-2,1));root.addView(hero);
        HorizontalScrollView nav=new HorizontalScrollView(this);nav.setHorizontalScrollBarEnabled(false);tabs=DesignSystem.horizontal(this);tabs.setPadding(dp(18),0,dp(18),dp(10));nav.addView(tabs);root.addView(nav);
        notice=text("",13,DesignSystem.WARNING,false);notice.setPadding(dp(22),dp(6),dp(22),dp(12));notice.setVisibility(View.GONE);root.addView(notice);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);scroll.setClipToPadding(false);body=DesignSystem.vertical(this);body.setPadding(dp(18),dp(4),dp(18),dp(24));scroll.addView(body);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));setContentView(root);
        getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).registerOnSharedPreferenceChangeListener(presencePreference);
        try{runtime=ControlCognitionRuntime.get(this);}catch(RuntimeException unavailable){showNotice("Cognitive state could not be opened. Existing Control operations remain available.");}
        characters.presenceActions(new ElysiumCharacterPicker.PresenceActions(){
            private ElysiumManifestation owner(){return ElysiumManifestation.get(ControlCognitionActivity.this);}
            public String use(Uri uri,ElysiumCharacter.Selected selected,boolean persistable)throws Exception{return owner().select(uri,selected,persistable);}
            public boolean configured(){return owner().snapshot().configured();}
            public String label(){ElysiumManifestation.Snapshot state=owner().snapshot();return !state.unavailable().isEmpty()?state.unavailable():state.binding()==null?"Select a Character":state.binding().selected.displayName();}
            public boolean canPlay(){ElysiumManifestation.Snapshot state=owner().snapshot();return state.binding()!=null&&state.unavailable().isEmpty()&&state.binding().selected.timeline().selected()!=null;}
            public boolean playing(){return owner().snapshot().playing();}
            public void clear(){owner().clear();}public void play(){owner().play();}public void stop(){owner().stopMotion();}
        });
        characters.librarySource(new ElysiumCharacterPicker.LibrarySource(){
            public void choose(){startActivityForResult(new Intent(ControlCognitionActivity.this,NexusLibraryActivity.class),NexusLibraryActivity.REQUEST_PICK);}
            public boolean readable(Uri uri){return NexusLibraryClient.hasLiveRead(ControlCognitionActivity.this,uri);}
            public String revision(Uri uri)throws Exception{return NexusLibraryClient.descriptor(ControlCognitionActivity.this,uri).getString("revision");}
        });
        renderTabs();renderBody();
    }
    @Override protected void onStart(){
        super.onStart();started=true;characters.start();if(embodiment!=null)embodiment.start();ElysiumManifestation.get(this).attach(characterPresence);
        // A stopped workspace discards its children. Restore the shell even
        // when the runtime is unavailable or its reader has not returned.
        if(body.getChildCount()==0)renderBody();
        bindPresence();
        if(runtime==null){bindNativeStatus();return;}
        long ticket=refreshEpoch.incrementAndGet();
        pendingForeground=ticket;
        if(!observing){runtime.attach();runtime.addObserver(observer);observing=true;}
        // Attach posts availability notifications. Read the latest state once
        // after that turn; every change during an actual read still invalidates it.
        ui.post(()->{
            if(!alive||!started||pendingForeground!=ticket)return;
            pendingForeground=-1;refresh();
        });
    }
    @Override protected void onResume(){super.onResume();resumed=true;observation.start();bindPresence();if(workRows!=null)refresh();}
    @Override protected void onPause(){resumed=false;closeNativeVoicePanel();stopVisualInterpretation();observation.stop();super.onPause();}
    @Override protected void onStop(){
        started=false;resumed=false;stopVisualInterpretation();pendingForeground=-1;observation.stop();ElysiumManifestation.get(this).detach(characterPresence);if(embodiment!=null)embodiment.stop();characters.stop();syncCharacterHero();memorySearchPending=false;refreshEpoch.incrementAndGet();rememberMemoryDraft();
        if(runtime!=null&&observing){runtime.removeObserver(observer);runtime.detach();observing=false;}
        closeDependencies();workRows=null;presenceFrame=ElysiumPresenceView.project(null);subtitle.setText(presenceFrame.headline());
        state=new JSONObject();bindNativeStatus();memoryMatches=null;memoryUnavailable=false;for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet()))dialog.dismiss();evidenceDialogs.clear();
        releasePresenceSize();
        if(body!=null)body.removeAllViews();memoryQuery=null;memoryResults=null;super.onStop();
    }
    @Override protected void onSaveInstanceState(Bundle out){
        rememberMemoryDraft();
        out.putInt("nextSourcePicker",nextImportRequest);
        out.putString("tab",tab);out.putString("query",memoryInput.submitted());out.putString("memoryProject",memoryProject);
        if(!memoryInput.draft().equals(memoryInput.submitted()))out.putString("memoryDraft",memoryInput.draft());
        super.onSaveInstanceState(out);
    }
    @Override protected void onDestroy(){
        readingImport=false;
        alive=false;resumed=false;closeNativeVoicePanel();stopVisualInterpretation();observation.stop();characters.destroy();ElysiumManifestation.get(this).detach(characterPresence);if(embodiment!=null)embodiment.close();if(runtime!=null&&observing){runtime.removeObserver(observer);runtime.detach();}
        getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).unregisterOnSharedPreferenceChangeListener(presencePreference);
        reads.shutdownNow();ui.removeCallbacksAndMessages(null);pendingExport=null;super.onDestroy();
    }
    private int dp(float value){return DesignSystem.dp(this,value);}
    private LinearLayout.LayoutParams lp(int width,int height){return new LinearLayout.LayoutParams(width<0?width:dp(width),height<0?height:dp(height));}
    private TextView text(String value,int sp,int color,boolean bold){return DesignSystem.text(this,value,sp,color,bold);}
    private TextView button(String title,Runnable run){return actionButton(title,view->run.run());}
    private TextView actionButton(String title,View.OnClickListener action){
        TextView v=text(title,14,DesignSystem.PURPLE,true);v.setGravity(Gravity.CENTER);v.setMinHeight(dp(48));v.setMinWidth(dp(48));v.setPadding(dp(12),dp(9),dp(12),dp(9));
        v.setFocusable(true);v.setContentDescription(title);DesignSystem.clickable(v,this,DesignSystem.SURFACE2,0,14);v.setOnClickListener(action);return v;
    }
    private void gap(LinearLayout target,int height){target.addView(new View(this),lp(1,height));}
    private void card(LinearLayout item){card(body,item);}
    private void card(LinearLayout parent,LinearLayout item){LinearLayout.LayoutParams params=lp(-1,-2);params.bottomMargin=dp(12);parent.addView(item,params);}
    private LinearLayout card(String title,String description){LinearLayout c=DesignSystem.card(this);c.addView(text(title,18,DesignSystem.TEXT,true));if(description!=null&&!description.isBlank()){gap(c,8);c.addView(text(description,14,DesignSystem.MUTED,false));}return c;}
    private void showNotice(String message){if(!alive)return;notice.setText(message);notice.setVisibility(message==null||message.isBlank()?View.GONE:View.VISIBLE);}
    private void toast(String message){if(alive)Toast.makeText(this,message,Toast.LENGTH_SHORT).show();}
    record MemoryInput(String submitted,String draft) {
        // Older saved states and unchanged inputs have only a submitted query.
        MemoryInput {if(draft==null)draft=submitted;}
        MemoryInput edit(CharSequence text){return new MemoryInput(submitted,text.toString());}
        MemoryInput submit(){return new MemoryInput(draft,draft);}
    }
    private void rememberMemoryDraft(){if(memoryQuery!=null)memoryInput=memoryInput.edit(memoryQuery.getText());}
    private void closeNativeVoicePanel(){NativeVoiceTurnPanel old=nativeVoicePanel;nativeVoicePanel=null;if(old!=null)old.close();}
    private void select(String selection){
        if(!"Presence".equals(selection))closeNativeVoicePanel();
        if(!"Work".equals(selection))stopVisualInterpretation();
        // A delayed Work submission can navigate during a Character edit.
        // Retire that unconfirmed action synchronously, not the selected view.
        if(characterTransform!=null&&!"Presence".equals(selection)){
            AlertDialog old=characterTransform;
            characterTransform=null;
            old.dismiss();
        }
        tab=selection;renderTabs();renderBody();
    }
    private void renderTabs(){
        tabs.removeAllViews();for(String name:new String[]{"Work","Memory","Presence","Capabilities"}){
            TextView item=button(name,()->select(name));boolean selected=name.equals(tab);item.setSelected(selected);item.setTextColor(selected?DesignSystem.TEXT:DesignSystem.MUTED);
            item.setBackground(DesignSystem.shape(this,selected?DesignSystem.SURFACE2:Color.TRANSPARENT,selected?DesignSystem.EDGE:0,18));LinearLayout.LayoutParams p=lp(-2,48);p.rightMargin=dp(6);tabs.addView(item,p);
        }
    }
    /** Freeze every input to a read before queuing it. Lifecycle and observer
     * invalidations advance the epoch even when a read is already in flight. */
    record MemoryRead(long epoch,String query,String project,int limit,boolean manual) {
        enum Binding { HIDDEN, RETRY, WORKSPACE, ROWS, UNCHANGED }

        boolean lookup(){return manual||!query.isBlank();}

        enum Rows { LOADING, SEARCHING, UNAVAILABLE, EMPTY, OUT_OF_SCOPE, NO_MATCH, READY }

        Rows rows(boolean connected,boolean failed,JSONArray snapshot,JSONArray matches){
            if(!connected)return Rows.UNAVAILABLE;
            if(manual&&matches==null)return Rows.SEARCHING;
            if(failed)return Rows.UNAVAILABLE;
            // A filtered query may only bind its own receipt, never the unfiltered snapshot.
            if(!query.isBlank()&&matches==null)return Rows.SEARCHING;
            JSONArray visible=matches==null?snapshot:matches;
            if(visible==null)return Rows.LOADING;
            if(visible.length()!=0)return Rows.READY;
            if(!query.isBlank())return Rows.NO_MATCH;
            return "*".equals(project)?Rows.EMPTY:Rows.OUT_OF_SCOPE;
        }

        Binding binding(MemoryRead current,boolean visible,boolean editing,boolean invalidate){
            if(!visible)return Binding.HIDDEN;
            if(!equals(current))return Binding.RETRY;
            if(!editing)return Binding.WORKSPACE;
            return manual||invalidate?Binding.ROWS:Binding.UNCHANGED;
        }

        JSONObject request() throws org.json.JSONException {
            return new JSONObject().put("operation","memory.recall").put("query",query)
                .put("project",project).put("limit",limit);
        }
        private static boolean missing(JSONObject oldKeys,JSONObject newKeys) {
            if(oldKeys==null||oldKeys.length()==0)return false;
            if(newKeys==null||oldKeys.length()>newKeys.length())return true;
            for(java.util.Iterator<String> it=oldKeys.keys();it.hasNext();)if(!newKeys.has(it.next()))return true;
            return false;
        }
        static boolean evidenceRemoved(JSONObject before,JSONObject after) {
            if(before==after)return false;
            return missing(before.optJSONObject("sources"),after.optJSONObject("sources"))
                ||missing(before.optJSONObject("records"),after.optJSONObject("records"))
                ||missing(after.optJSONObject("tombstones"),before.optJSONObject("tombstones"));
        }
    }

    private MemoryRead memoryRead(){return new MemoryRead(refreshEpoch.get(),memoryInput.submitted(),memoryProject,memoryLimit,memorySearchPending);}
    // Keep read health independent of the shared notice, which other actions can replace.
    private boolean memoryUnavailable;
    private static long memoryRevision(JSONObject snapshot){
        Object revision=snapshot.opt("revision");
        return revision instanceof Long||revision instanceof Integer?((Number)revision).longValue():-1;
    }
    enum NativeStatus {
        AVAILABLE("Native available"),UNAVAILABLE("Native unavailable"),UNKNOWN("Native unknown");
        final String label;
        NativeStatus(String label){this.label=label;}
        static NativeStatus from(JSONObject snapshot){
            JSONObject nativeState=snapshot==null||snapshot.has("error")?null:snapshot.optJSONObject("native");
            Object receipt=nativeState==null?null:nativeState.opt("available");
            return Boolean.TRUE.equals(receipt)?AVAILABLE:Boolean.FALSE.equals(receipt)?UNAVAILABLE:UNKNOWN;
        }
    }
    private void bindNativeStatus(){
        NativeStatus status=NativeStatus.from(state);
        nativeBadge.setText(status.label);
        nativeBadge.setTextColor(status==NativeStatus.AVAILABLE?DesignSystem.TEAL:
            status==NativeStatus.UNAVAILABLE?DesignSystem.WARNING:DesignSystem.MUTED);
    }
    private long pendingForeground=-1;
    private static final String STATE_ERROR="Current cognitive state could not be read.";
    private static final String SEARCH_ERROR="The memory search could not be completed.";
    private void refresh(){refresh(false);}

    private void refresh(boolean searchOnly){
        if(!alive||!started||runtime==null||pendingForeground>=0)return;
        refreshEpoch.incrementAndGet();
        if(!refreshing.compareAndSet(false,true))return;
        final MemoryRead read=memoryRead();
        final JSONObject previous=state;
        try{reads.execute(()->{
            JSONObject next=null;JSONArray matches=null;String error="";
            try{
                // A manual lookup need not load the encrypted working set twice.
                next=searchOnly?previous:runtime.snapshot();
                if(!searchOnly&&(next==null||next.has("error"))){
                    next=null;
                    error=STATE_ERROR;
                    matches=new JSONArray();
                }else if(read.lookup()){
                    JSONObject result=runtime.execute(read.request());
                    if(result==null||result.has("error")||(result.has("ok")&&!result.optBoolean("ok"))){
                        matches=new JSONArray();
                        error=SEARCH_ERROR;
                    }else{
                        matches=memoryRows(result);
                        if(matches==null)error=SEARCH_ERROR;
                    }
                }
            }catch(Exception failure){
                error=searchOnly||next!=null?SEARCH_ERROR:STATE_ERROR;
                matches=new JSONArray();
            }
            final JSONObject captured=next==null?new JSONObject():next;
            JSONArray tasks=captured.optJSONArray("tasks");
            final WorkRows rows=new WorkRows(tasks==null?0:tasks.length());
            rows.links.collect(tasks);
            final ElysiumPresenceView.Frame frame=ElysiumPresenceView.projectWorkspace(captured,(index,status)->{
                rows.visit(index,status,tasks.optJSONObject(index));
            });
            final JSONArray capturedMatches=matches;
            final String issue=error;
            final boolean memoryFailed=!issue.isEmpty()||(matches==null&&captured.optJSONArray("memory")==null);
            final boolean removed=next==null||MemoryRead.evidenceRemoved(previous,captured);
            final boolean memoryChanged=memoryRevision(previous)!=memoryRevision(captured);
            ui.post(()->{
                refreshing.set(false);
                // This is an already-read snapshot, not another full-state
                // read in the native cancellation or display lease monitor.
                if(!searchOnly)invalidateVisualWork(captured);
                boolean invalidate=removed||memoryChanged||memoryFailed||memoryUnavailable||workRows==null;
                MemoryRead.Binding binding=read.binding(memoryRead(),alive&&started,
                    memoryQuery!=null&&memoryQuery.hasFocus(),invalidate);
                if(binding==MemoryRead.Binding.HIDDEN)return;
                // A failed obsolete read must also release a coalesced refresh.
                if(binding==MemoryRead.Binding.RETRY){refresh();return;}
                boolean samePage="Memory".equals(tab)&&memoryQuery!=null&&!invalidate&&!read.lookup()&&memoryMatches==null&&memoryRevision(captured)>=0;
                memorySearchPending=false;
                // Retire the bytes but reserve this picker until its callback is consumed.
                if(pendingExport!=null&&pendingExport.owner()!=null&&!pendingExport.owner().current(captured))
                    pendingExport=PendingExport.WITHDRAWN;
                if(!evidenceDialogs.isEmpty())for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet())){
                    WorkEvidence work=evidenceDialogs.get(dialog);
                    if(removed||(work!=null&&previous!=captured&&!work.current(previous,captured))){
                        // Do not wait for Android's deferred onDismiss before retiring callbacks.
                        evidenceDialogs.remove(dialog);dialog.dismiss();
                    }
                }
                state=captured;memoryMatches=capturedMatches;memoryUnavailable=memoryFailed;
                CharSequence message=notice.getText();
                if(read.manual()||!issue.isEmpty()||STATE_ERROR.contentEquals(message)||SEARCH_ERROR.contentEquals(message))
                    showNotice(issue);
                bindNativeStatus();
                workRows=rows;presenceFrame=frame;subtitle.setText(frame.headline());syncDependencies();
                bindPresence();
                if(samePage)refreshMemoryPage(previous,binding==MemoryRead.Binding.UNCHANGED);
                else if(binding==MemoryRead.Binding.WORKSPACE)renderBody();
                else if(binding==MemoryRead.Binding.ROWS)renderMemoryRows();
                if(read.epoch()!=refreshEpoch.get())refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){refreshing.set(false);}
    }
    /** Three newest-first ordering chains hold only row indices. The linked
     * endpoint index is bounded separately. Only the snapshot owns task data. */
    static final class WorkRows {
        final WorkLinks links=new WorkLinks();
        private final int[] older;
        private final int[] newest={-1,-1,-1};
        private int size,running;
        WorkRows(int length){older=new int[length];}
        void visit(int row,String status,JSONObject task){
            // Observe duplicate IDs even on withheld rows. A retired row
            // cannot be shown again as a card or through a dependency link.
            links.locate(row,task);
            if(WorkLinks.published(task))index(row,status);
        }
        void index(int row,String status){
            int group="running".equals(status)?0:terminal(status)?2:1;
            older[row]=newest[group];newest[group]=row;
            if(group==0)running++;
            size++;
        }
        int size(){return size;}
        int nextLimit(int shown){return shown+Math.min(40,size-shown);}
        int display(int limit,java.util.function.IntConsumer render){
            int shown=0;limit=Math.max(running,limit);
            for(int first:newest){
                for(int row=first;row>=0&&shown<limit;row=older[row]){
                    render.accept(row);shown++;
                }
            }
            return shown;
        }
    }
    /** Snapshot-local adjacency, never a request, result, objective or evidence cache.
     * Collect newest declared edges on the reader. Resolve endpoints in the existing
     * status pass, including duplicates outside the budget. No recursive traversal. */
    static final class WorkLinks {
        static final int LIMIT=4096,PAGE=8;
        private static final java.util.regex.Pattern ID=java.util.regex.Pattern.compile("[A-Za-z0-9._:-]{1,200}");
        static final class Node {
            int row=-1;
            final ArrayList<Node> inputs=new ArrayList<>(),outputs=new ArrayList<>();
            int size(){return inputs.size()+outputs.size();}
            Node at(int i){return i<inputs.size()?inputs.get(i):outputs.get(i-inputs.size());}
        }
        private final java.util.HashMap<String,Node> nodes=new java.util.HashMap<>();
        boolean limited;
        private static boolean published(JSONObject task){
            return task!=null&&!"revoked".equals(task.opt("operation"))
                &&(!task.has("deletionPending")||Boolean.FALSE.equals(task.opt("deletionPending")))
                &&(!task.has("withheld")||Boolean.FALSE.equals(task.opt("withheld")))
                &&(!task.has("redacted")||Boolean.FALSE.equals(task.opt("redacted")))
                &&(!task.has("deleted")||Boolean.FALSE.equals(task.opt("deleted")))
                &&(!task.has("hidden")||Boolean.FALSE.equals(task.opt("hidden")))
                &&(!task.has("revoked")||Boolean.FALSE.equals(task.opt("revoked")));
        }
        private static String key(Object id){
            return id instanceof String value&&value.length()<=200&&ID.matcher(value).matches()?value:null;
        }
        void collect(JSONArray tasks){
            int remaining=LIMIT;
            for(int i=tasks==null?-1:tasks.length()-1;i>=0;i--){
                JSONObject task=tasks.optJSONObject(i);
                if(!published(task))continue;
                JSONArray dependencies=task.optJSONArray("dependencies");
                if(dependencies==null||dependencies.length()==0)continue;
                String id=key(task.opt("id"));if(id==null)continue;
                java.util.HashSet<String> seen=new java.util.HashSet<>();
                for(int j=0;j<dependencies.length();j++){
                    if(remaining--==0){limited=true;return;}
                    String prerequisite=key(dependencies.opt(j));
                    Node from=nodes.computeIfAbsent(id,k->new Node());
                    if(prerequisite==null||prerequisite.equals(id)){
                        from.inputs.add(new Node());continue;
                    }
                    if(!seen.add(prerequisite))continue;
                    Node to=nodes.computeIfAbsent(prerequisite,k->new Node());
                    from.inputs.add(to);to.outputs.add(from);
                }
            }
        }
        void locate(int row,JSONObject task){
            if(nodes.isEmpty()||task==null||!(task.opt("id") instanceof String id)||id.length()>200)return;
            Node node=nodes.get(id);
            if(node!=null)node.row=node.row==-1&&published(task)?row:-2;
        }
        Node resolved(String id){
            Node node=id==null||id.length()>200?null:nodes.get(id);
            return node!=null&&node.row>=0?node:null;
        }
    }
    /** The scheduler withdraws work before memory cleanup can finish. Anchor
     * only an open dialog's row, not a second copy of the task or its results. */
    static final class WorkEvidence {
        private final int index;
        private final boolean preview;
        WorkEvidence(int index){this(index,false);}
        private WorkEvidence(int index,boolean preview){this.index=index;this.preview=preview;}
        WorkEvidence resultPreview(){return new WorkEvidence(index,true);}
        private JSONObject row(JSONObject state){
            JSONArray tasks=state.optJSONArray("tasks");
            return tasks==null?null:tasks.optJSONObject(index);
        }
        WorkOwner exportOwner(JSONObject state){
            if(!current(state,state))return null;
            JSONObject task=row(state);
            if(task.has("result")&&task.isNull("result"))return null;
            return new WorkOwner(this,receipt(state.optJSONObject("work"),"revision"),task.optString("id"),
                receipt(task,"createdAt"),task.optString("operation"),task.has("result"));
        }
        boolean current(JSONObject before,JSONObject after){
            if(index<0||before==null||after==null||after.has("error"))return false;
            long loaded=receipt(before.optJSONObject("work"),"revision");
            if(loaded<0||receipt(after.optJSONObject("work"),"revision")<loaded)return false;
            JSONObject a=row(before),b=row(after);
            if(!WorkLinks.published(a)||!WorkLinks.published(b))return false;
            // A result sheet describes the current outcome. A separate exact
            // evidence view is a snapshot, still subject to the same withdrawal
            // rules. Reconciliation can change the reason while staying blocked.
            if(preview&&(!(a.opt("status") instanceof String prior)||!prior.equals(b.opt("status"))
                ||!java.util.Objects.equals(a.opt("reason"),b.opt("reason"))
                ||!java.util.Objects.equals(a.opt("objectiveComplete"),b.opt("objectiveComplete"))))return false;
            String id=WorkLinks.key(a.opt("id"));
            long created=receipt(a,"createdAt");
            return id!=null&&id.equals(b.opt("id"))&&created>0&&created==receipt(b,"createdAt")
                &&a.opt("operation") instanceof String op&&!op.isBlank()&&op.equals(b.opt("operation"))
                &&(!a.has("result")||b.has("result"));
        }
    }
    // The picker can stop the Activity. Retain the selected task identity, never
    // the workspace, a dialog, or a second copy of its private task material.
    record WorkOwner(WorkEvidence work,long revision,String id,long created,String operation,boolean needsResult){
        boolean current(JSONObject snapshot){
            if(snapshot==null||snapshot.has("error")||receipt(snapshot.optJSONObject("work"),"revision")<revision)return false;
            JSONObject row=work.row(snapshot);
            return WorkLinks.published(row)&&id.equals(row.opt("id"))&&created==receipt(row,"createdAt")
                &&operation.equals(row.opt("operation"))&&(!needsResult||!row.isNull("result"));
        }
    }
    /** A transient use belongs to one acquired task result. Keep identity and
     * revision only; fetch the sealed model again from the current Work row. */
    record VisualWork(WorkOwner owner,String revision,long generation,int examples){
        static VisualWork from(WorkEvidence work,JSONObject snapshot){
            WorkOwner owner=work.exportOwner(snapshot);
            if(owner==null||!owner.needsResult())return null;
            JSONObject row=work.row(snapshot);
            JSONObject model=ControlVisualWorkPreview.acquiredModel(owner.operation(),row.optJSONObject("result"));
            if(model==null)return null;
            JSONObject state=model.optJSONObject("state");
            return new VisualWork(owner,model.optString("revision"),receipt(state,"generation"),state.optJSONArray("examples").length());
        }
        JSONObject model(JSONObject snapshot){
            if(!owner.current(snapshot))return null;
            JSONObject row=owner.work().row(snapshot);
            JSONObject model=ControlVisualWorkPreview.acquiredModel(owner.operation(),row.optJSONObject("result"));
            if(model==null||!revision.equals(model.opt("revision")))return null;
            JSONObject state=model.optJSONObject("state");
            return generation==receipt(state,"generation")&&examples==state.optJSONArray("examples").length()?model:null;
        }
        boolean same(VisualWork other){
            return other!=null&&owner.id().equals(other.owner.id())&&owner.created()==other.owner.created()
                &&owner.operation().equals(other.owner.operation())&&revision.equals(other.revision);
        }
    }
    /** A Stop remains set even when it races ahead of native prepare. This
     * object owns no acquired examples, screen contents or durable task. */
    static final class VisualTrial implements java.util.function.BooleanSupplier {
        final VisualWork work;
        final ControlCognitionRuntime host;
        final String invocation="visual-work-"+java.util.UUID.randomUUID();
        private final AtomicBoolean stopped=new AtomicBoolean(),returned=new AtomicBoolean();
        VisualTrial(VisualWork work,ControlCognitionRuntime host){this.work=work;this.host=host;}
        @Override public boolean getAsBoolean(){return stopped.get();}
        void returned(){returned.set(true);}
        void stop(){
            // The persistent flag must precede the signal: prepare may not
            // have happened yet, and a late prepare cannot grant a new run.
            if(stopped.compareAndSet(false,true)&&!returned.get()){
                try{host.cancelInvocation(invocation);}catch(RuntimeException|LinkageError unavailable){/* The persistent stop still wins. */}
            }
        }
    }
    record PendingExport(byte[] bytes,WorkOwner owner){
        static final PendingExport WITHDRAWN=new PendingExport(null,null);
        boolean write(java.util.function.Supplier<JSONObject> latest,java.util.function.BooleanSupplier active,
                      java.util.concurrent.Callable<OutputStream> open)throws Exception{
            // Opening "wt" alone can truncate a document. Validate before opening it.
            if(bytes==null||owner!=null&&(!active.getAsBoolean()||!owner.current(latest.get())||!active.getAsBoolean()))return false;
            try(OutputStream output=open.call()){
                if(output==null)throw new IllegalStateException("The selected destination is unavailable.");
                if(owner!=null&&!active.getAsBoolean())return false;
                output.write(bytes);output.flush();
            }
            return true;
        }
    }
    private static long receipt(JSONObject source,String field){
        Object value=source==null?null:source.opt(field);
        return value instanceof Integer||value instanceof Long?((Number)value).longValue():-1;
    }
    private static boolean terminal(String status){return "completed".equals(status)||"succeeded".equals(status)||"failed".equals(status)||"cancelled".equals(status)||"canceled".equals(status);}
    private void bindPresence(){
        if(presence!=null)presence.bindFrame(presenceFrame,
            getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE).getBoolean("quiet",false));
        syncCharacterHero();
    }
    private void releasePresenceSize(){
        characterPanel=null;
        if(presenceSize!=null){
            presenceSize.setOnSeekBarChangeListener(null);
            presenceSize.setOnFocusChangeListener(null);
        }
        presenceSize=null;sizeEdit=null;deferredPresence=false;
    }

    private void renderBody(){
        if(body==null)return;
        // An observer refresh must not detach the active touch or keyboard target.
        if("Presence".equals(tab)&&presenceSize!=null&&sizeControlActive(presenceSize)){
            deferredPresence=true;
            return;
        }
        rememberMemoryDraft();
        releasePresenceSize();
        body.removeAllViews();memoryQuery=null;memoryResults=null;
        switch(tab){case "Memory":renderMemory();break;case "Presence":renderPresence();break;case "Capabilities":renderCapabilities();break;default:renderWork();}
    }
    private void renderWork(){
        LinearLayout top=DesignSystem.horizontal(this);top.setPadding(dp(3),dp(8),dp(3),dp(14));top.addView(text("Ongoing work",20,DesignSystem.TEXT,true),new LinearLayout.LayoutParams(0,-2,1));top.addView(button("+ New work",this::newWork));body.addView(top);
        body.addView(button("Open conversation",()->startActivity(new Intent(this,AssistantActivity.class))),lp(-1,48));gap(body,14);
        WorkRows rows=workRows;
        if(rows==null){card(card(runtime==null?"Work status unavailable":"Loading work",null));return;}
        JSONArray tasks=state.optJSONArray("tasks");
        if(tasks==null||(tasks.length()>0&&rows.size()==0)){
            LinearLayout unavailable=card("Work status unavailable","The current task list could not be loaded.");
            if(runtime!=null){
                gap(unavailable,12);unavailable.addView(button("Refresh work",()->{
                    if(alive&&started&&rows==workRows&&"Work".equals(tab))refresh();
                }));
            }
            card(unavailable);return;
        }
        if(tasks.length()==0){LinearLayout empty=card("Room to think","Create a native computational task. Its state, evidence and results stay here across conversations.");gap(empty,12);empty.addView(button("Choose a task",this::newWork));card(empty);return;}
        if(rows.links.limited)body.addView(text("Partial dependency map. Open Evidence for each task’s recorded inputs.",13,DesignSystem.WARNING,false));
        int shown=rows.display(tasksVisible,index->renderTask(index,tasks.optJSONObject(index)));
        if(rows.size()>shown)body.addView(button("Show more work ("+(rows.size()-shown)+")",()->{
            if(!alive||!started||rows!=workRows||!"Work".equals(tab))return;
            tasksVisible=rows.nextLimit(shown);
            renderBody();
        }));
    }
    /** A blocked result is evidence, not necessarily resumable work. Review
     * remains available even when a control would be ignored or lose an
     * uncertain outcome that still needs reconciliation. */
    record TaskControls(String primary,String requested,boolean cancel){
        private static boolean nativePending(JSONObject task){
            // This is the scheduler's committed, replay-safe continuation
            // marker, not a result field or evidence of a verified proof.
            return Boolean.TRUE.equals(task.opt("cognitiveContinuationPending"))
                &&Boolean.FALSE.equals(task.opt("objectiveComplete"))
                &&Boolean.TRUE.equals(task.opt("replaySafe"))
                &&task.optString("operation").startsWith("cognition.");
        }
        static TaskControls from(JSONObject task){
            String status=task.optString("status"),reason=task.optString("reason");
            if(!(task.opt("id") instanceof String id)||id.isBlank()
                    ||!("queued".equals(status)||"running".equals(status)||"paused".equals(status)||"blocked".equals(status))
                    ||"reconciliation_required".equals(reason)||"durability_uncertain".equals(reason))
                return new TaskControls("","",false);
            String requested=task.optString("requestedControl");
            if(!requested.isBlank()||task.optBoolean("deletionPending"))
                return new TaskControls("",requested,!"cancel".equals(requested)&&!task.optBoolean("deletionPending"));
            // A saved, resumable slice is unfinished by definition. It still
            // accepts the same owner controls as the scheduler's live task.
            boolean incomplete=task.has("objectiveComplete")&&!task.optBoolean("objectiveComplete",true)
                &&!Boolean.TRUE.equals(task.opt("continuationPending"))&&!nativePending(task);
            boolean waiting="blocked".equals(status)&&(!"device_admission".equals(task.optString("blockKind"))
                ||"dependency_unsatisfied".equals(reason));
            String action=incomplete||waiting?"":"paused".equals(status)?"resume":"pause";
            return new TaskControls(action,"",true);
        }
        static String savedProofSteps(JSONObject task){
            String status=task.optString("status");
            if(!("queued".equals(status)||"running".equals(status)||"paused".equals(status)||"blocked".equals(status))
                    ||!"reasoning.deduce".equals(task.opt("operation"))
                    ||!Boolean.FALSE.equals(task.opt("objectiveComplete")))return "";
            JSONObject checkpoint=task.optJSONObject("checkpoint");
            JSONObject saved=checkpoint==null?null:checkpoint.optJSONObject("continuation");
            if(saved==null||!(task.opt("id") instanceof String id)||id.isBlank()||!id.equals(saved.opt("taskId"))
                    ||!"asterion.control.reasoning-continuation/1".equals(saved.opt("schema"))
                    ||!"reasoning.deduce".equals(saved.opt("operation")))return "";
            Object count=saved.opt("completedWork");
            if(!(count instanceof Integer||count instanceof Long))return "";
            long steps=((Number)count).longValue();
            JSONObject proof=saved.optJSONObject("kernelCheckpoint");
            JSONArray derivations=proof==null?null:proof.optJSONArray("derivations");
            // This sealed receipt is written only after native verification.
            // Count its saved derivations, not time worked or percent complete.
            if(steps<=0||derivations==null||steps!=derivations.length())return "";
            return steps+(steps==1?" verified proof step saved.":" verified proof steps saved.");
        }
        String note(JSONObject task){
            String status=task.optString("status"),reason=task.optString("reason");
            if("reconciliation_required".equals(reason))
                return "The outcome needs independent verification. Review the evidence before taking another action.";
            if("durability_uncertain".equals(reason))
                return "The final state could not be saved. Review the evidence before taking another action.";
            if("blocked".equals(status)&&"dependency_unsatisfied".equals(reason))
                return "A required task didn’t complete, so this task can’t proceed.";
            if("blocked".equals(status)&&"dependency_input_deleted".equals(reason))
                return "A required input was deleted. Start new work if you have a replacement you can use.";
            if("blocked".equals(status)&&"objective_completion_invalid".equals(reason))
                return "The task is blocked because its completion report was invalid.";
            if("blocked".equals(status)&&"reconciled_objective_incomplete".equals(reason))
                return "The operation is confirmed, but the objective is still incomplete.";
            if(nativePending(task)&&!task.optBoolean("deletionPending",false)){
                if("paused".equals(status)&&("owner_pause".equals(reason)||"checkpoint_paused".equals(reason)))
                    return "Work is saved. Resume to continue from this point.";
                if("queued".equals(status)&&"cognitive_checkpointed".equals(reason))
                    return "Work is saved. It will continue when resources are available.";
            }
            if(Boolean.TRUE.equals(task.opt("continuationPending"))){
                if("paused".equals(status)&&"checkpoint_paused".equals(reason))
                    return "Verified progress is saved. Resume to continue from it.";
                if("queued".equals(status)&&"reasoning_checkpointed".equals(reason))
                    return "Verified progress is saved. Work will continue when resources are available.";
            }

            // A returned computation can still leave the objective blocked. Its control receipt
            // is neither a pending request nor evidence that a pause or cancellation succeeded.
            String late="";
            if(("completed".equals(status)||"blocked".equals(status))&&task.optString("requestedControl").isBlank()){
                late=switch(task.optString("controlTooLate")){
                    case "pause" -> "The calculation returned before the pause request could take effect.";
                    case "cancel" -> "The calculation returned before cancellation could take effect.";
                    case "suspend" -> "The calculation returned before suspension could take effect.";
                    default -> "";
                };
            }
            String problem=task.optString("error");
            if(problem.isBlank()||"null".equals(problem))problem=task.optString("blocker");
            if(problem.isBlank()||"null".equals(problem)){
                // The status pill and a pending-control label already report these states.
                if(("queued".equals(status)&&"ready".equals(reason))
                        ||("completed".equals(status)&&"computation_returned".equals(reason)))return late;
                if("running".equals(status)){
                    if("running".equals(reason)||("pause".equals(requested)&&"pause_requested".equals(reason))
                            ||("cancel".equals(requested)&&"cancel_requested".equals(reason))
                            ||("suspend".equals(requested)&&"host_suspension_requested".equals(reason)))return "";
                    if("suspend".equals(requested)&&"device_suspension_requested".equals(reason))
                        reason=task.optString("suspensionReason",reason);
                }
                problem=reason;
            }
            if(problem.isBlank()||"null".equals(problem))return late;
            return late.isEmpty()?problem:late+"\n"+problem;
        }
    }
    private void renderTask(int index,JSONObject task){
        String id=task.optString("id"),status=task.optString("status","unknown"),objective=task.optString("objective",task.optString("title","Native task"));LinearLayout c=card(objective,"");LinearLayout row=DesignSystem.horizontal(this);
        int color=terminal(status)?("completed".equals(status)||"succeeded".equals(status)?DesignSystem.TEAL:DesignSystem.WARNING):"running".equals(status)?DesignSystem.PURPLE:DesignSystem.MUTED;row.addView(DesignSystem.pill(this,human(status),color));
        JSONObject request=task.optJSONObject("request");String operation=task.optString("operation",request==null?"":request.optString("operation",request.optString("op")));
        String language=ControlLanguageWorkPreview.label(operation);
        TextView type=text(language==null?operationLabel(operation):language,12,DesignSystem.MUTED,false);type.setPadding(dp(10),0,0,0);row.addView(type,new LinearLayout.LayoutParams(0,-2,1));gap(c,10);c.addView(row);
        TaskControls controls=TaskControls.from(task);
        String problem=controls.note(task);
        if(!problem.isBlank()){gap(c,10);c.addView(text(problem,14,DesignSystem.WARNING,false));}
        String steps=TaskControls.savedProofSteps(task);
        if(!steps.isEmpty()){gap(c,10);c.addView(text(steps,14,DesignSystem.MUTED,false));}
        JSONObject checkpoint=task.optJSONObject("checkpoint");
        if(checkpoint!=null){
            String detail=checkpoint.optString("message",checkpoint.optString("stage",""));
            JSONObject progress=checkpoint.optJSONObject("nativeProgress");
            if(ControlLawSearch.OP.equals(operation)&&progress!=null&&!task.optBoolean("objectiveComplete")){
                detail=human(progress.optString("phase","investigating"))+"  ·  "+progress.optLong("trials")+" trials"+
                    "  ·  "+progress.optInt("round")+" refinements  ·  "+progress.optInt("verifiedRows")+" native predictions checked";
            }
            if(!detail.isBlank()){gap(c,10);c.addView(text(detail,14,DesignSystem.MUTED,false));}
        }
        Object result=task.opt("result");if(result!=null&&result!=JSONObject.NULL){gap(c,12);TextView summary=text(workResultPreview(operation,task,1200),14,DesignSystem.TEXT,false);summary.setTextIsSelectable(true);c.addView(summary);}
        gap(c,12);HorizontalScrollView actionsScroll=new HorizontalScrollView(this);actionsScroll.setHorizontalScrollBarEnabled(false);LinearLayout actions=DesignSystem.horizontal(this);
        if(!controls.primary().isBlank())addAction(actions,human(controls.primary()),()->taskAction(id,controls.primary()));
        if(!controls.requested().isBlank()){
            TextView pending=text(human(controls.requested())+" requested",13,DesignSystem.MUTED,false);
            pending.setPadding(dp(8),0,dp(8),0);actions.addView(pending);
        }
        if(controls.cancel())addAction(actions,"Cancel",()->new AlertDialog.Builder(this).setTitle("Cancel this task?").setMessage("Completed evidence is retained. The task receives a cancellation request and releases its working resources when it reaches a safe checkpoint.")
            .setNegativeButton("Keep working",null).setPositiveButton("Cancel task",(d,w)->taskAction(id,"cancel")).show());
        dependencyAction(actions,task);
        WorkRows snapshot=workRows;
        if(result!=null&&result!=JSONObject.NULL)addAction(actions,"Open result",()->{
            if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)showResult(objective,result,new WorkEvidence(index),workResultPreview(operation,task,50000));
        });
        visualWorkActions(actions,index,snapshot);
        developmentWorkActions(actions,task,snapshot);
        if(ControlLawSearch.OP.equals(operation)&&"completed".equals(status)&&!task.optBoolean("workerActive")
                &&!task.optBoolean("deletionPending")&&result instanceof JSONObject study&&study.optBoolean("reusableForDevelopment"))
            addAction(actions,"Extend relationship",()->measurementStudy(task,snapshot));
        addAction(actions,"Evidence",()->{
            if(alive&&started&&"Work".equals(tab)&&snapshot==workRows)showEvidence(objective,task,new WorkEvidence(index));
        });
        actionsScroll.addView(actions);c.addView(actionsScroll);card(c);
    }
    private void addAction(LinearLayout row,String title,Runnable action){LinearLayout.LayoutParams p=lp(-2,48);p.rightMargin=dp(8);row.addView(button(title,action),p);}
    private void taskAction(String id,String action){perform(()->{runtime.taskAction(id,action);return new JSONObject().put("accepted",true);},r->{toast(human(action)+" requested");refresh();});}
    private void developmentAdvance(String id,JSONObject advance,WorkRows snapshot){
        if(!alive||!started||!"Work".equals(tab)||snapshot!=workRows)return;
        perform(()->runtime.execute(new JSONObject().put("operation","work.development.advance").put("id",id).put("advance",advance)),
            result->{toast("Investigation continued");refresh();});
    }
    private void developmentWorkActions(LinearLayout actions,JSONObject task,WorkRows snapshot){
        if(task.optBoolean("workerActive")||task.optBoolean("deletionPending")||!task.optString("requestedControl").isEmpty()
            ||!task.optBoolean("replaySafe",false)||"dependency_input_deleted".equals(task.optString("blockKind"))
            ||!java.util.Set.of("blocked","failed").contains(task.optString("status"))||!task.optString("operation").startsWith("cognition.development."))return;
        JSONObject envelope=task.optJSONObject("checkpoint"),saved=envelope==null?null:envelope.optJSONObject("nativeComputation");
        JSONObject cp=saved==null?null:saved.optJSONObject("checkpoint"),cursor=cp==null?null:cp.optJSONObject("state");
        if(cursor==null)return;String id=task.optString("id"),schema=cursor.optString("schema");
        if(schema.equals("asterion.control.cumulative-discovery/1")){
            if(cursor.optJSONObject("selected")!=null)addAction(actions,"Reuse discovered computation",()->{
                try{developmentAdvance(id,new JSONObject().put("action","reuse").put("candidateProgramDigest",cursor.getJSONObject("selected").getString("programDigest")),snapshot);}
                catch(Exception unavailable){showNotice("The selected computation is no longer available.");}
            });
            if(cursor.optJSONObject("induction")!=null)addAction(actions,"Inspect alternatives",()->{
                try{developmentAdvance(id,new JSONObject().put("action","hypotheses"),snapshot);}catch(Exception unavailable){showNotice("The investigation is no longer available.");}
            });
            if(cursor.optJSONObject("induction")!=null&&(cursor.optJSONObject("selected")==null||"failed".equals(task.optString("status"))
                ||task.optString("operation").endsWith(".hypotheses")))addAction(actions,"Continue saved search",()->{
                try{developmentAdvance(id,new JSONObject().put("action","continue"),snapshot);}catch(Exception unavailable){showNotice("The saved computation is no longer available.");}
            });
            JSONObject fragments=cursor.optJSONObject("fragments");
            if(fragments!=null&&fragments.length()>0)addAction(actions,"Continue discovery",()->{
                if(snapshot!=workRows||!alive||!started||!"Work".equals(tab))return;
                LinearLayout content=form();content.addView(text("Supply fresh fit observations for the next investigation. Existing executable mechanisms remain available under this task's original source and resource scope.",14,DesignSystem.MUTED,false));
                EditText objective=editor("Investigation identity",false),observations=editor("Fit observations JSON array",true);
                gap(content,12);content.addView(objective);gap(content,12);content.addView(observations);
                taskDialog("Continue mechanism discovery",content,"Continue",()->{
                    try{String next=objective.getText().toString().trim();if(next.isEmpty())throw new IllegalArgumentException("An investigation identity is required.");
                        developmentAdvance(id,new JSONObject().put("action","next").put("objectiveId",next)
                            .put("observations",new JSONArray(observations.getText().toString())).put("contract",cursor.getJSONObject("contract")),snapshot);}
                    catch(org.json.JSONException invalid){throw new IllegalArgumentException("Provide an array of attributed fit observations.");}
                });
            });
        }else if(schema.equals("asterion.control.development-comparison/1")&&cursor.optJSONObject("assessment")!=null){
            addAction(actions,"Investigate comparison",()->{try{developmentAdvance(id,new JSONObject().put("action","diagnose"),snapshot);}catch(Exception unavailable){showNotice("The comparison is no longer available.");}});
            JSONObject assessment=cursor.optJSONObject("assessment"),scope=cursor.optJSONObject("scope");
            JSONArray alternatives=assessment.optJSONArray("alternatives"),mechanisms=scope==null?null:scope.optJSONArray("mechanisms");
            if(alternatives==null||mechanisms==null)return;
            JSONObject baseline=null;for(int i=0;i<mechanisms.length();i++){JSONObject m=mechanisms.optJSONObject(i);if(m!=null&&m.optString("id").equals(scope.optString("baseline")))baseline=m;}
            if(baseline==null)return;final JSONObject frozenBaseline=baseline;
            java.util.ArrayList<String> ids=new java.util.ArrayList<>();for(int i=0;i<alternatives.length();i++){JSONObject row=alternatives.optJSONObject(i);if(row!=null&&Boolean.TRUE.equals(row.opt("candidateReviewRecommended")))ids.add(row.optString("id"));}
            if(!ids.isEmpty())addAction(actions,"Prepare successor review",()->{
                if(snapshot!=workRows||!alive||!started||!"Work".equals(tab))return;
                new AlertDialog.Builder(this).setTitle("Prepare a candidate review").setItems(ids.toArray(new String[0]),(dialog,which)->{
                    try{developmentAdvance(id,new JSONObject().put("action","review").put("candidateId",ids.get(which)).put("currentBaseline",frozenBaseline),snapshot);}
                    catch(Exception unavailable){showNotice("The frozen review inputs are no longer available.");}
                }).setNegativeButton("Cancel",null).show();
            });
        }else if(schema.equals("asterion.control.interaction-comparison/1")&&cursor.optJSONObject("summary")!=null){
            addAction(actions,"Investigate component interaction",()->{try{developmentAdvance(id,new JSONObject().put("action","investigate-interaction"),snapshot);}
                catch(Exception unavailable){showNotice("The matched comparison is no longer available.");}});
        }
    }
    private void dependencyAction(LinearLayout actions,JSONObject task){
        WorkRows snapshot=workRows;
        if(snapshot==null||!(task.opt("id") instanceof String id)||snapshot.links.resolved(id)==null)return;
        addAction(actions,"Dependencies",()->{
            if(!alive||!started||!"Work".equals(tab)||snapshot!=workRows||dependencyPanel!=null)return;
            DependencyPanel panel=new DependencyPanel(id);
            dependencyPanel=panel;panel.bind(false);
            if(dependencyPanel==panel)panel.dialog.show();
        });
    }
    private DependencyPanel dependencyPanel;
    private void syncDependencies(){if(dependencyPanel!=null)dependencyPanel.bind(true);}
    private void closeDependencies(){if(dependencyPanel!=null)dependencyPanel.close();}
    static String linkedTaskLabel(JSONObject task,int row){
        String status=switch(task.optString("status")){
            case "blocked" -> switch(task.optString("reason")){
                case "dependency_unsatisfied" -> "Blocked · Required task incomplete";
                case "dependency_input_deleted" -> "Blocked · Required input deleted";
                case "reconciliation_required" -> "Blocked · Independent review needed";
                case "durability_uncertain" -> "Blocked · Save unconfirmed · Review needed";
                default -> "Blocked";
            };
            case "queued","running","paused","completed","cancelled","failed","succeeded","canceled" -> human(task.optString("status"));
            default -> "Status unknown";
        };
        String title=task.opt("objective") instanceof String s&&!s.isBlank()?s:"Objective unavailable";
        if(title.length()>96)title=title.substring(0,Character.isHighSurrogate(title.charAt(95))?95:96)+"…";
        return status+" · Task "+(row+1)+" · "+title;
    }
    /** One read-only neighbourhood. Re-root in place; never stack dialogs,
     * follow retained inputs, or expose an unresolved identifier. */
    private final class DependencyPanel {
        final LinearLayout content=form();
        final ScrollView scroll=new ScrollView(ControlCognitionActivity.this);
        final AlertDialog dialog;
        String selected;
        int offset,generation;
        long createdAt,revision=-1;
        DependencyPanel(String id){
            selected=id;scroll.addView(content);
            dialog=new AlertDialog.Builder(ControlCognitionActivity.this).setTitle("Work dependencies")
                .setView(scroll).setPositiveButton("Close",null).create();
            dialog.setOnDismissListener(d->{if(dependencyPanel==this)dependencyPanel=null;});
        }
        void close(){
            if(dependencyPanel==this)dependencyPanel=null;
            content.removeAllViews();dialog.dismiss();
        }
        void follow(String id,int start,int ticket){
            if(dependencyPanel!=this||generation!=ticket||!dialog.isShowing())return;
            selected=id;offset=start;bind(false);scroll.scrollTo(0,0);
        }
        void bind(boolean refreshed){
            WorkRows snapshot=workRows;
            WorkLinks.Node node=snapshot==null?null:snapshot.links.resolved(selected);
            JSONArray tasks=state.optJSONArray("tasks");
            JSONObject task=tasks==null||node==null?null:tasks.optJSONObject(node.row);
            if(!alive||!started||!"Work".equals(tab)||task==null||!selected.equals(task.opt("id"))){close();return;}
            // An ID can be reused after deletion. Do not silently switch to a different
            // task, or assume continuity when the new snapshot lacks its creation receipt.
            long stamp=receipt(task,"createdAt"),loaded=receipt(state.optJSONObject("work"),"revision");
            if(refreshed&&(stamp<=0||stamp!=createdAt||loaded<revision)){close();return;}
            createdAt=stamp;revision=loaded;
            int ticket=++generation;
            content.removeAllViews();
            content.addView(text(revision<0?"Read-only · Loaded snapshot":"Read-only · Work snapshot "+revision,12,DesignSystem.MUTED,false));
            gap(content,8);content.addView(text(linkedTaskLabel(task,node.row),16,DesignSystem.TEXT,true));
            if(snapshot.links.limited){
                gap(content,8);content.addView(text("Partial view. Showing the newest declared connections.",13,DesignSystem.WARNING,false));
            }
            if(offset>=node.size())offset=0;
            int end=Math.min(node.size(),offset+WorkLinks.PAGE);
            gap(content,8);content.addView(text("Direct connections "+(offset+1)+"–"+end+" of "+node.size(),13,DesignSystem.MUTED,false));
            for(int i=offset;i<end;i++){
                boolean input=i<node.inputs.size();
                WorkLinks.Node other=node.at(i);
                JSONObject linked=other.row<0?null:tasks.optJSONObject(other.row);
                String role=input?"Depends on":"Required by";
                gap(content,8);
                if(linked==null||!(linked.opt("id") instanceof String id)){
                    content.addView(text(role+" · Task unavailable",14,DesignSystem.MUTED,false));continue;
                }
                if(input&&"blocked".equals(task.optString("status"))&&"dependency_unsatisfied".equals(task.optString("reason"))
                        &&id.equals(task.opt("blockedBy")))role="Blocked by";
                content.addView(button(role+" · "+linkedTaskLabel(linked,other.row),()->follow(id,0,ticket)));
            }
            if(offset>0){gap(content,8);content.addView(button("Previous connections",()->follow(selected,offset-WorkLinks.PAGE,ticket)));}
            if(end<node.size()){gap(content,8);content.addView(button("More connections",()->follow(selected,end,ticket)));}
        }
    }
    private void renderMemory(){
        body.addView(text("Memory with its sources",20,DesignSystem.TEXT,true));gap(body,8);body.addView(text("Useful knowledge, observations and decisions retain their provenance. Conversation deletion removes memory that depends exclusively on that conversation.",14,DesignSystem.MUTED,false));gap(body,14);
        body.addView(button(MemoryPage.label(memoryProject),this::chooseMemoryProject));gap(body,12);
        LinearLayout search=DesignSystem.horizontal(this);memoryQuery=editor("Search remembered knowledge",false);memoryQuery.setText(memoryInput.draft());search.addView(memoryQuery,new LinearLayout.LayoutParams(0,-2,1));search.addView(button("Search",()->searchMemory(true)));body.addView(search);gap(body,14);
        memoryResults=DesignSystem.vertical(this);
        body.addView(memoryResults);
        renderMemoryRows();
    }

    // Invalidate all deleted row views and callbacks while keeping the live
    // search field, composing text, cursor and focus intact.
    private void renderMemoryRows(){renderMemoryRows(null,null);}
    private void refreshMemoryPage(JSONObject previous,boolean editing){
        // A work-only notification must not close a visible source page. Detach
        // old rows and resolve the selection against the new snapshot.
        if(memoryResults!=null&&memoryResults.getTag() instanceof MemoryLinks.Position selected)
            renderMemoryRows(previous,selected);
        else if(!editing)renderBody();
    }
    private void renderMemoryRows(JSONObject previous,MemoryLinks.Position selected){
        if(memoryResults==null)return;
        memoryPageEpoch++;
        memoryResults.setTag(null);
        memoryResults.removeAllViews();
        JSONArray snapshot=state.optJSONArray("memory"),observations=MemoryPage.observations(state);
        MemoryRead.Rows rows=memoryRead().rows(runtime!=null,memoryUnavailable,
            snapshot!=null&&snapshot.length()==0&&observations!=null?observations:snapshot,memoryMatches);
        LinearLayout placeholder=switch(rows){
            case LOADING -> card("Loading memory",null);
            case SEARCHING -> card("Searching memory",null);
            case UNAVAILABLE -> card("Memory unavailable","The current records could not be read.");
            case EMPTY -> card("No retained knowledge yet","Imported sources and independently useful learned knowledge appear here when the runtime retains them.");
            case OUT_OF_SCOPE -> card("No knowledge in this scope","Select another project or import a source for this project.");
            case NO_MATCH -> card("No matching knowledge","Try an exact project name, decision or source phrase.");
            case READY -> null;
        };
        if(placeholder!=null){card(memoryResults,placeholder);return;}
        MemoryPage page=new MemoryPage(snapshot,observations,memoryMatches,memoryProject,memoryVisible);
        JSONArray scoped=page.rows;
        int[] positions=page.positions;
        if(scoped.length()==0)card(memoryResults,card("No knowledge in this scope","Select another project or import a source for this project."));
        RelatedEntries related=new RelatedEntries(scoped,positions);
        for(int i=0;i<Math.min(scoped.length(),memoryVisible);i++){
            JSONObject memory=scoped.optJSONObject(i);if(memory==null)continue;
            MemoryHeading heading=MemoryHeading.from(memory);String title=heading.title(),entry=heading.entry(i);
            LinearLayout c=card(title,memoryPreview(memory));
            gap(c,8);c.addView(text(heading.project(),12,DesignSystem.MUTED,false));
            String status=memory.optString("epistemic",memory.optString("status",memory.optString("kind","")));if(!status.isBlank()){gap(c,10);c.addView(DesignSystem.pill(this,(memory.optBoolean("active",true)?"":"Historical · ")+human(status),DesignSystem.MUTED));}
            JSONArray conflicts=memory.optJSONArray("conflicts");if(conflicts!=null&&conflicts.length()>0){gap(c,10);c.addView(text("Conflicting evidence is retained for review",13,DesignSystem.WARNING,false));}
            gap(c,10);HorizontalScrollView scroll=new HorizontalScrollView(this);LinearLayout actions=DesignSystem.horizontal(this);addAction(actions,"Sources & details",()->memoryDetails(title,memory));
            related.attach(i,c,actions,entry);
            JSONObject invocation=memory.optJSONObject("value");
            if(invocation!=null&&"evolution.invoke".equals(invocation.optString("operation")))addAction(actions,"Use mechanism",()->useMechanism(invocation));
            if(!memory.optString("id").isBlank())addAction(actions,"Forget",()->new AlertDialog.Builder(this).setTitle("Forget this knowledge?").setMessage(heading.forgetMessage())
                .setNegativeButton("Keep",null).setPositiveButton("Forget",(d,w)->perform(()->runtime.execute(new JSONObject().put("operation","memory.forget").put("id",memory.optString("id"))),result->{memoryMatches=null;toast("Knowledge forgotten");refresh();})).show());
            // TalkBack can traverse actions independently of their cards. Name
            // the current row without repeating its body or reading its sources.
            String target=entry+", "+MemoryHeading.brief(heading.project());
            for(int n=0;n<actions.getChildCount();n++){
                View action=actions.getChildAt(n);
                CharSequence label=action.getContentDescription();
                if(label!=null)action.setContentDescription(label+", "+target);
            }
            scroll.addView(actions);c.addView(scroll);card(memoryResults,c);
        }
        if(selected!=null&&selected.matches(previous,state,positions,related.links))
            related.open(selected.row(),selected.offset(),selected.reveal());
        bindMemoryPager(page);
    }
    /** Project only current, displayed memory rows. Exact source membership is a
     * relationship, not agreement, provenance expansion, or retention authority. */
    static final class MemoryLinks {
        static final int LIMIT=160,PATHS=16,REFERENCES=16,PAGE=8;
        private record Group(String project,String scope,String source){}
        // Only row numbers and a pending user reveal survive a passive redraw.
        // Never carry a source, ID, or label into the next snapshot.
        enum Reveal { NONE, SECTION, CARD }
        record Position(int row,int raw,int offset,Reveal reveal) {
            Position(int row,int raw,int offset){this(row,raw,offset,Reveal.NONE);}
            boolean matches(JSONObject before,JSONObject after,int[] positions,MemoryLinks fresh){
                if(row<0||row>=positions.length||raw<0||positions[row]!=raw||offset<0
                        ||offset%PAGE!=0||offset>=fresh.count(row)||before==null||after==null
                        ||memoryRevision(before)<0||memoryRevision(before)!=memoryRevision(after))return false;
                JSONArray old=before.optJSONArray("memory"),now=after.optJSONArray("memory");
                if(old==null||now==null)return false;
                JSONObject a=old.optJSONObject(raw),b=now.optJSONObject(raw);
                if(!current(a)||!current(b))return false;
                for(String field:new String[]{"id","fingerprint","project","scope"}){
                    String value=key(a.opt(field));
                    if(value==null||!value.equals(b.opt(field)))return false;
                }
                return true;
            }
        }
        private final java.util.BitSet[] peers;
        boolean limited;
        private static String key(Object value){
            return value instanceof String text&&text.length()<=256&&!text.isBlank()?text:null;
        }
        private static boolean disclosed(JSONObject value){
            return value!=null&&(!value.has("active")||Boolean.TRUE.equals(value.opt("active")))
                &&(!value.has("deletionPending")||Boolean.FALSE.equals(value.opt("deletionPending")))
                &&(!value.has("withheld")||Boolean.FALSE.equals(value.opt("withheld")))
                &&(!value.has("hidden")||Boolean.FALSE.equals(value.opt("hidden")))
                &&(!value.has("revoked")||Boolean.FALSE.equals(value.opt("revoked")))
                &&(!value.has("redacted")||Boolean.FALSE.equals(value.opt("redacted")))
                &&(!value.has("deleted")||Boolean.FALSE.equals(value.opt("deleted")));
        }
        private static boolean current(JSONObject row){
            return disclosed(row)&&Boolean.TRUE.equals(row.opt("active"))&&"memory".equals(row.opt("category"))
                &&!row.has("superseded_by")&&!row.has("inactive_reason");
        }
        private static boolean eligible(JSONObject source,String id,String project,String scope){
            if(!disclosed(source)||!id.equals(source.opt("id"))||!project.equals(source.opt("project"))
                    ||key(source.opt("content_identity"))==null)return false;
            if("knowledge".equals(source.opt("kind")))
                return Boolean.TRUE.equals(source.opt("independently_retained"))&&key(source.opt("retention_authority"))!=null;
            if(source.has("independently_retained")&&!Boolean.FALSE.equals(source.opt("independently_retained")))return false;
            if("conversation".equals(source.opt("kind"))){
                String conversation=key(source.opt("conversation_id"));
                return conversation!=null&&scope.equals("conversation:"+conversation);
            }
            if(source.has("conversation_id")&&!"".equals(source.opt("conversation_id")))return false;
            return "project".equals(source.opt("kind"))||"owner_decision".equals(source.opt("kind"))
                ||"task".equals(source.opt("kind"))||"device".equals(source.opt("kind"));
        }
        private java.util.Set<String> direct(JSONObject row){
            java.util.Set<String> result=new java.util.HashSet<>();
            JSONArray paths=row.optJSONArray("supports");
            if(paths==null)return result;
            if(paths.length()>PATHS)limited=true;
            int remaining=REFERENCES;
            for(int i=0;i<Math.min(paths.length(),PATHS);i++){
                JSONObject path=paths.optJSONObject(i);if(!disclosed(path))continue;
                JSONArray records=path.optJSONArray("record_ids"),sources=path.optJSONArray("source_ids");
                if(records==null||records.length()!=0||sources==null)continue; // No transitive proof inference.
                for(int j=0;j<sources.length();j++){
                    if(remaining--==0){limited=true;return result;}
                    String id=key(sources.opt(j));if(id!=null)result.add(id);
                }
            }
            return result;
        }
        MemoryLinks(JSONObject snapshot,JSONArray scoped,int visible,String project,boolean recall){
            int count=Math.max(0,Math.min(scoped.length(),visible));
            peers=new java.util.BitSet[Math.min(count,LIMIT)];
            JSONObject records=snapshot.optJSONObject("records"),sources=snapshot.optJSONObject("sources");
            if(count<2||records==null||sources==null||snapshot.has("error")||memoryRevision(snapshot)<0)return;
            limited=count>LIMIT;
            java.util.Map<Group,java.util.BitSet> groups=new java.util.HashMap<>();
            java.util.Map<String,Integer> seen=new java.util.HashMap<>();
            java.util.BitSet ambiguous=new java.util.BitSet();
            for(int i=0;i<peers.length;i++){
                JSONObject row=scoped.optJSONObject(i);if(!current(row))continue;
                String id=key(row.opt("id")),owner=key(row.opt("project")),scope=key(row.opt("scope"));
                if(id==null||owner==null||scope==null||!("*".equals(project)||project.equals(owner)||"General".equals(owner)))continue;
                Integer previous=seen.putIfAbsent(id,i);
                if(previous!=null){ambiguous.set(previous);continue;}
                JSONObject canonical=records.optJSONObject(id);
                String fingerprint=key(row.opt("fingerprint"));
                if(!current(canonical)||!id.equals(canonical.opt("id"))||!owner.equals(canonical.opt("project"))
                        ||!scope.equals(canonical.opt("scope"))||fingerprint==null||!fingerprint.equals(canonical.opt("fingerprint")))continue;
                java.util.Set<String> direct=direct(row);direct.retainAll(direct(canonical));
                for(String sid:direct){
                    JSONObject source=sources.optJSONObject(sid);if(!eligible(source,sid,owner,scope))continue;
                    if(recall){
                        JSONObject attached=row.optJSONObject("evidence");
                        JSONObject receipt=attached==null?null:attached.optJSONObject(sid);
                        if(!eligible(receipt,sid,owner,scope)||!source.opt("content_identity").equals(receipt.opt("content_identity"))
                                ||!java.util.Objects.equals(source.opt("kind"),receipt.opt("kind"))
                                ||!java.util.Objects.equals(source.opt("conversation_id"),receipt.opt("conversation_id"))
                                ||!java.util.Objects.equals(source.opt("independently_retained"),receipt.opt("independently_retained"))
                                ||!java.util.Objects.equals(source.opt("retention_authority"),receipt.opt("retention_authority")))continue;
                    }
                    groups.computeIfAbsent(new Group(owner,scope,sid),g->new java.util.BitSet()).set(i);
                }
            }
            // Discard all identifiers here. The view retains only bounded row positions.
            for(java.util.BitSet group:groups.values()){
                group.andNot(ambiguous);if(group.cardinality()<2)continue;
                for(int i=group.nextSetBit(0);i>=0;i=group.nextSetBit(i+1)){
                    if(peers[i]==null)peers[i]=new java.util.BitSet();
                    peers[i].or(group);peers[i].clear(i);
                }
            }
        }
        int size(){return peers.length;}
        int count(int row){return row<0||row>=peers.length||peers[row]==null?0:peers[row].cardinality();}
        int[] related(int row){return count(row)==0?new int[0]:peers[row].stream().toArray();}
    }
    private final class RelatedEntries {
        final MemoryLinks links;
        final LinearLayout owner=memoryResults;
        final long revision=memoryRevision(state);
        final String project=memoryProject,query=memoryInput.submitted();
        final LinearLayout[] cards;
        final String[] titles;
        int expanded=-1;
        LinearLayout panel;
        final int[] positions;
        RelatedEntries(JSONArray scoped,int[] positions){
            this.positions=positions;
            links=new MemoryLinks(state,scoped,memoryVisible,project,memoryMatches!=null);
            cards=new LinearLayout[links.size()];titles=new String[links.size()];
        }
        void attach(int index,LinearLayout card,LinearLayout actions,String entry){
            int count=links.count(index);if(count==0)return;
            cards[index]=card;
            titles[index]=entry;
            addAction(actions,"Shared source · "+count+(count==1?" entry":" entries"),()->open(index,-1));
        }
        boolean current(int index){
            return alive&&started&&"Memory".equals(tab)&&!memoryUnavailable&&!memorySearchPending
                &&memoryResults==owner&&cards[index]!=null&&cards[index].getParent()==owner
                &&project.equals(memoryProject)&&query.equals(memoryInput.submitted())&&revision==memoryRevision(state);
        }
        void open(int index,int offset){open(index,offset,offset==0?MemoryLinks.Reveal.CARD:MemoryLinks.Reveal.SECTION);}
        void open(int index,int offset,MemoryLinks.Reveal reveal){
            if(!current(index))return;
            owner.setTag(null);
            if(panel!=null){
                cards[expanded].removeView(panel);panel=null;
                if(expanded==index&&offset<0){expanded=-1;return;}
            }
            int[] neighbors=links.related(index);
            int start=Math.max(offset,0),end=Math.min(start+MemoryLinks.PAGE,neighbors.length);
            final LinearLayout section=DesignSystem.vertical(ControlCognitionActivity.this);
            if(memoryMatches==null&&query.isBlank())owner.setTag(new MemoryLinks.Position(index,positions[index],start,reveal));
            expanded=index;panel=section;gap(section,12);
            section.addView(text(titles[index],15,DesignSystem.TEXT,true));
            gap(section,6);section.addView(text("Displayed entries sharing a direct source in this project and scope. This does not imply agreement.",13,DesignSystem.MUTED,false));
            if(links.limited){gap(section,6);section.addView(text("Partial view. Some entries or evidence paths were not indexed.",13,DesignSystem.WARNING,false));}
            for(int i=start;i<end;i++){
                int next=neighbors[i];gap(section,8);
                section.addView(button(titles[next],()->{if(panel==section&&current(index))open(next,0);}));
            }
            if(start>0){gap(section,8);section.addView(button("Previous entries",()->{if(panel==section)open(index,start-MemoryLinks.PAGE);}));}
            if(end<neighbors.length){gap(section,8);section.addView(button("More entries",()->{if(panel==section)open(index,end);}));}
            // A plain post can run before a newly inserted section has a layout.
            if(reveal!=MemoryLinks.Reveal.NONE)section.addOnLayoutChangeListener(new View.OnLayoutChangeListener(){
                @Override public void onLayoutChange(View view,int l,int t,int r,int b,int oldL,int oldT,int oldR,int oldB){
                    if(r<=l||b<=t)return;
                    view.removeOnLayoutChangeListener(this);
                    section.post(()->{
                        if(panel!=section||!current(index))return;
                        if(owner.getTag() instanceof MemoryLinks.Position)
                            owner.setTag(new MemoryLinks.Position(index,positions[index],start));
                        LinearLayout target=reveal==MemoryLinks.Reveal.CARD?cards[index]:section;
                        target.requestRectangleOnScreen(new android.graphics.Rect(0,0,target.getWidth(),Math.min(target.getHeight(),dp(160))),false);
                        target.announceForAccessibility(titles[index]+", "+neighbors.length+(neighbors.length==1?" related entry":" related entries"));
                    });
                }
            });
            cards[index].addView(section);
        }
    }
    static String memoryPreview(JSONObject memory){return memoryPreview(memory,1000);}
    private static String memoryPreview(JSONObject memory,int limit){
        String content=memory.optString("text",memory.optString("content",""));
        // Cards and ordinary detail views must qualify the same typed result.
        // Do not infer generation from text that merely resembles JSON.
        boolean generated=Boolean.TRUE.equals(memory.opt("textGeneratedFromValue"));
        return memory.has("value")&&(generated||content.isBlank())?summary(memory.opt("value"),limit):memoryText(content,limit);
    }
    private static String memoryText(String content,int limit){
        if(content.length()>limit&&Character.isSurrogatePair(content.charAt(limit-1),content.charAt(limit)))limit--;
        return trim(content,limit);
    }
    // Recall covers both retained notes and observations. Browse precisely
    // those live categories too, without appending unrelated rows to a search.
    static final class MemoryPage {
        static final int VISIBLE=40,BATCH=100;
        final JSONArray rows=new JSONArray();
        final int[] positions;
        int total;
        static JSONArray observations(JSONObject snapshot){
            JSONObject world=snapshot.optJSONObject("world");
            return world==null?null:world.optJSONArray("records");
        }
        private static String owner(JSONObject row,String category){
            if(!MemoryLinks.disclosed(row)||!Boolean.TRUE.equals(row.opt("active"))||
                    row.has("superseded_by")||row.has("inactive_reason"))return null;
            Object kind=row.opt("category");
            if(category==null?!("memory".equals(kind)||"world".equals(kind)):!category.equals(kind))return null;
            return row.opt("project") instanceof String id&&!id.isBlank()&&!"*".equals(id)?id:null;
        }
        static String label(String id){return "*".equals(id)?"All projects":"Project · "+id;}
        static ArrayList<String> projects(JSONObject snapshot){
            java.util.TreeSet<String> names=new java.util.TreeSet<>();names.add("General");
            collect(names,snapshot.optJSONArray("memory"),"memory");
            collect(names,observations(snapshot),"world");
            ArrayList<String> choices=new ArrayList<>();choices.add("*");choices.addAll(names);return choices;
        }
        private static void collect(java.util.Set<String> names,JSONArray from,String category){
            if(from!=null)for(int i=0;i<from.length();i++){
                String name=owner(from.optJSONObject(i),category);if(name!=null)names.add(name);
            }
        }
        MemoryPage(JSONArray notes,JSONArray observed,JSONArray matches,String project,int visible){
            positions=new int[Math.max(0,Math.min(visible,MemoryLinks.LIMIT))];
            if(matches!=null)add(matches,null,project,visible);
            else{add(notes,"memory",project,visible);add(observed,"world",project,visible);}
        }
        private void add(JSONArray from,String category,String project,int visible){
            if(from==null)return;
            for(int i=0;i<from.length();i++){
                JSONObject row=from.optJSONObject(i);String id=owner(row,category);
                if(id==null||!("*".equals(project)||id.equals(project)||"General".equals(id)))continue;
                if(total++>=visible)continue; // Count the rest, but keep only the displayed rows.
                // Only note indices can be restored against the snapshot's memory array.
                if(rows.length()<positions.length)positions[rows.length()]="memory".equals(category)?i:-1;
                rows.put(row);
            }
        }
        int next(){return rows.length()+Math.min(VISIBLE,total-rows.length());}
    }
    private void resetMemoryPage(){
        memoryPageEpoch++;memoryVisible=MemoryPage.VISIBLE;memoryLimit=MemoryPage.BATCH;memoryMatches=null;
    }
    private void bindMemoryPager(MemoryPage page){
        // Keep only a ticket and sizes in the click listener, not old result rows.
        long ticket=memoryPageEpoch;
        if(page.total>memoryVisible){
            int next=page.next();
            memoryResults.addView(button("Show more knowledge ("+(page.total-memoryVisible)+")",()->advanceMemory(ticket,next,false)));
        }else if(memoryMatches!=null&&memoryMatches.length()==memoryLimit){
            int next=page.rows.length()+MemoryPage.VISIBLE;
            memoryResults.addView(button("Retrieve more matches",()->advanceMemory(ticket,next,true)));
        }
    }
    private void advanceMemory(long ticket,int next,boolean retrieve){
        if(ticket!=memoryPageEpoch||!alive||!started||!"Memory".equals(tab)||memoryResults==null
                ||memoryUnavailable||memorySearchPending||runtime==null)return;
        if(retrieve&&(memoryMatches==null||memoryMatches.length()!=memoryLimit))return;
        // The current results stay on screen during retrieval. Consume this
        // page exactly once, even if another tap was already queued.
        memoryPageEpoch++;memoryVisible=next;
        if(retrieve){memoryLimit+=MemoryPage.BATCH;searchMemory(false);}
        else renderBody();
    }
    private void chooseMemoryProject(){
        ArrayList<String> choices=MemoryPage.projects(state);
        String[] labels=new String[choices.size()];
        for(int i=0;i<labels.length;i++)labels[i]=MemoryPage.label(choices.get(i));
        track(new AlertDialog.Builder(this).setTitle("Memory scope").setItems(labels,(d,index)->{
            if(!alive||!started||!"Memory".equals(tab)||index<0||index>=choices.size())return;
            memoryProject=choices.get(index);resetMemoryPage();
            if(!memoryInput.submitted().isBlank())searchMemory(false);
            else{memorySearchPending=false;renderBody();}
        }).setNegativeButton("Cancel",null).create());
    }
    private void memoryDetails(String title,JSONObject memory){
        LinearLayout content=form();TextView value=text(memoryPreview(memory,12000),14,DesignSystem.TEXT,false);
        value.setTextIsSelectable(true);content.addView(value);
        gap(content,8);content.addView(text(MemoryHeading.from(memory).project(),12,DesignSystem.MUTED,false));
        gap(content,8);content.addView(text(human(memory.optString("epistemic","unknown"))+(memory.optBoolean("active",true)?"":" · historical"),12,DesignSystem.MUTED,false));
        JSONObject evidence=new JSONObject(),attached=memory.optJSONObject("evidence"),sources=state.optJSONObject("sources");
        try{
            if(attached!=null)for(java.util.Iterator<String> it=attached.keys();it.hasNext();){String key=it.next();evidence.put(key,attached.opt(key));}
            JSONArray supports=memory.optJSONArray("supports");if(supports!=null&&sources!=null)for(int i=0;i<supports.length();i++){
                JSONObject support=supports.optJSONObject(i);JSONArray ids=support==null?null:support.optJSONArray("source_ids");if(ids==null)continue;for(int j=0;j<ids.length();j++){String id=ids.optString(j);if(sources.has(id))evidence.put(id,sources.opt(id));}
            }
        }catch(org.json.JSONException impossible){throw new IllegalStateException(impossible);}
        if(evidence.length()>0){
            gap(content,12);content.addView(text("Original evidence",16,DesignSystem.TEXT,true));java.util.Iterator<String> keys=evidence.keys();
            while(keys.hasNext()){
                String key=keys.next();JSONObject source=evidence.optJSONObject(key);if(source==null)continue;gap(content,12);content.addView(text(source.optString("title",key),14,DesignSystem.TEXT,true));
                String uri=source.optString("uri"),revision=source.optString("revision",source.optString("sha256"));if(!uri.isBlank())content.addView(text(uri,12,DesignSystem.MUTED,false));if(!revision.isBlank())content.addView(text("Revision: "+revision,12,DesignSystem.MUTED,false));
                String retention=source.optString("retention_authority",source.optString("kind"));if(!retention.isBlank())content.addView(text("Retention: "+human(retention),12,DesignSystem.MUTED,false));
                String sourceText=memoryEvidenceText(key,memory,source,attached==null?null:attached.optJSONObject(key),
                    sources==null?null:sources.optJSONObject(key));
                if(!sourceText.isBlank()){TextView excerpt=text(sourceText,14,DesignSystem.TEXT,false);excerpt.setTextIsSelectable(true);content.addView(excerpt);}
                if(sources!=null&&sources.has(key)){
                    gap(content,8);content.addView(button("Delete source & dependent knowledge",()->new AlertDialog.Builder(this).setTitle("Delete this source?").setMessage("The original private source and representations supported exclusively by it will be removed. Independently supported knowledge remains.")
                        .setNegativeButton("Keep",null).setPositiveButton("Delete source",(d,w)->perform(()->runtime.execute(new JSONObject().put("operation","source.delete").put("id",key)),receipt->{for(AlertDialog dialog:new ArrayList<>(evidenceDialogs.keySet()))dialog.dismiss();memoryMatches=null;toast("Source deleted");refresh();})).show()));
                }
            }
        }
        gap(content,12);content.addView(button("Exact provenance evidence",()->showEvidence(title,memory)));ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle(title).setView(scroll).setPositiveButton("Close",null).create());
    }
    // Store-generated subjects are identity keys, not names. Keep the actual
    // subject and coordinates intact in the explicit provenance receipt.
    record MemoryHeading(String title,String project){
        private static final java.util.regex.Pattern NOTE=java.util.regex.Pattern.compile("note:[a-f0-9]{64}");
        // Use the already qualified title, even when an authored label
        // happens to begin with "note:" or "source:".
        private static String brief(String label){
            if(label.length()<=80)return label;
            return label.substring(0,Character.isHighSurrogate(label.charAt(79))?79:80)+"…";
        }
        String entry(int index){return "Entry "+(index+1)+" · "+brief(title);}
        String forgetMessage(){
            return project+"\n\nThis record and representations that depend exclusively on it will be removed. Separately governed original sources remain available.";
        }
        private static String field(JSONObject row,String key){return row.opt(key) instanceof String value?value:"";}
        static MemoryHeading from(JSONObject row){
            String project=field(row,"project");
            String label=project.isBlank()||"*".equals(project)?"Project unavailable":"Project · "+project;
            String title=field(row,"title");
            if(!title.isBlank())return new MemoryHeading(title,label);
            String subject=field(row,"subject"),predicate=field(row,"predicate");
            JSONObject span=row.optJSONObject("sourceSpan");
            boolean passage=span!=null&&subject.equals("source:"+span.opt("source_id")+":"+span.opt("start")+":"+span.opt("end"));
            if(passage)title="Cited passage";
            else if(!subject.isBlank()&&!NOTE.matcher(subject).matches())title=subject;
            else if(subject.isBlank()&&!field(row,"key").isBlank())title=field(row,"key");
            else title="world".equals(row.opt("category"))?"World knowledge":"Retained note";
            if(!predicate.isBlank()&&!"content".equals(predicate))title+=" · "+human(predicate);
            return new MemoryHeading(title,label);
        }
    }
    // The full snapshot supplies current metadata and source controls, not a
    // replacement for the narrower passage(s) selected through a support path.
    private static String memoryEvidenceText(String key,JSONObject memory,JSONObject source,JSONObject receipt,JSONObject current){
        JSONObject direct=memory.optJSONObject("sourceSpan");
        boolean cited=receipt!=null&&(receipt.has("text_is_passage")||
            (receipt.has("original_length")&&receipt.has("content_identity")&&receipt.has("sourceSpan")));
        if(!cited&&(direct==null||!key.equals(direct.opt("source_id")))){
            // A linked record may carry generated display text. A source
            // document, including owner-authored JSON, is never such a result.
            if(current==null&&source.has("category")&&Boolean.TRUE.equals(source.opt("textGeneratedFromValue")))
                return memoryPreview(source,8000);
            return memoryText(source.optString("text"),8000);
        }
        final String unavailable="Cited passage unavailable in this snapshot.";
        if(!MemoryLinks.disclosed(current)||!key.equals(current.opt("id"))
                ||!(current.opt("sha256") instanceof String digest)||digest.isBlank()
                ||!(current.opt("text") instanceof String original))return unavailable;
        if(cited&&(!MemoryLinks.disclosed(receipt)||!Boolean.TRUE.equals(receipt.opt("text_is_passage"))
                ||!key.equals(receipt.opt("id"))||!digest.equals(receipt.opt("sha256"))
                ||!(current.opt("content_identity") instanceof String identity)||identity.isBlank()
                ||!identity.equals(receipt.opt("content_identity"))
                ||evidenceOffset(receipt.opt("original_length"))!=original.length()))return unavailable;
        JSONArray parts=cited?receipt.optJSONArray("passages"):null;
        if(cited&&receipt.has("passages")&&(parts==null||parts.length()<2))return unavailable;
        StringBuilder out=new StringBuilder();
        int count=parts==null?1:parts.length();
        for(int i=0;i<count;i++){
            JSONObject part=parts==null?(cited?receipt:memory):parts.optJSONObject(i);
            JSONObject span=part==null?null:part.optJSONObject("sourceSpan");
            if(span==null||!key.equals(span.opt("source_id"))||!"UTF-16".equals(span.opt("offset_unit"))
                    ||!digest.equals(span.opt("source_sha256"))||!(part.opt("text") instanceof String text))return unavailable;
            int start=evidenceOffset(span.opt("start")),end=evidenceOffset(span.opt("end"));
            if(start<0||end<=start||end>original.length()||end-start!=text.length()
                    ||Character.isLowSurrogate(original.charAt(start))||Character.isHighSurrogate(original.charAt(end-1)))return unavailable;
            String heading=count==1?"Cited passage\n":(i==0?"":"\n\n")+"Passage "+(i+1)+" of "+count+"\n";
            int shown=Math.min(text.length(),8000-out.length()-heading.length());
            if(shown>0&&Character.isHighSurrogate(original.charAt(start+shown-1)))shown--;
            if(shown>0){
                if(!original.regionMatches(start,text,0,shown))return unavailable;
                out.append(heading).append(original,start,start+shown);
            }
            if(shown<text.length())return out+"\n… See exact provenance evidence for the remaining passages.";
        }
        return out.toString();
    }
    private static int evidenceOffset(Object raw){
        if(raw instanceof Integer n)return n;
        return raw instanceof Long n&&n>=0&&n<=Integer.MAX_VALUE?n.intValue():-1;
    }
    private void searchMemory(boolean submitDraft){
        if(!alive||runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        if(submitDraft){
            if(memoryQuery==null)return;
            rememberMemoryDraft();
            memoryInput=memoryInput.submit();
            resetMemoryPage();
        }
        memorySearchPending=true;
        if(memoryQuery!=null)memoryQuery.clearFocus();
        if(memoryMatches==null)renderMemoryRows();
        refresh(true);
    }
    private static JSONArray memoryRows(JSONObject response){
        JSONObject result=response.optJSONObject("result");JSONArray rows=response.optJSONArray("memories");if(rows==null)rows=response.optJSONArray("records");if(rows==null)rows=response.optJSONArray("matches");
        if(rows==null&&result!=null){rows=result.optJSONArray("memories");if(rows==null)rows=result.optJSONArray("records");if(rows==null)rows=result.optJSONArray("matches");}if(rows==null&&response.opt("result") instanceof JSONArray)rows=response.optJSONArray("result");return rows;
    }
    private void syncPresenceSize(SharedPreferences prefs){
        if(presenceSize==null||sizeEdit.tracking())return;
        int progress=ElysiumPlacement.percent(prefs.getFloat("scale",1));
        if(presenceSize.getProgress()!=progress)presenceSize.setProgress(progress);
        describeSize(presenceSize,progress);
    }

    private static void describeSize(SeekBar bar,int percent){
        if(android.os.Build.VERSION.SDK_INT>=30)bar.setStateDescription(percent+"%");
        else bar.setContentDescription("Elysium presence size, "+percent+"%");
    }

    private boolean sizeControlActive(SeekBar bar){
        return sizeEdit.tracking()||bar.hasFocus()||bar.isAccessibilityFocused();
    }

    private void finishSizeEdit(SeekBar bar){
        if(!deferredPresence)return;
        ui.post(()->{
            if(alive&&started&&deferredPresence&&presenceSize==bar&&!sizeControlActive(bar))renderBody();
        });
    }

    private SeekBar presenceSizeControl(SharedPreferences prefs){
        SeekBar scale=new SeekBar(this){
            @Override public void sendAccessibilityEvent(int type){
                super.sendAccessibilityEvent(type);
                if(type==android.view.accessibility.AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED)
                    finishSizeEdit(this);
            }
        };
        presenceSize=scale;sizeEdit=new ElysiumPlacement.SizeEdit();
        scale.setMin(ElysiumPlacement.MIN_PERCENT);scale.setMax(ElysiumPlacement.MAX_PERCENT);
        scale.setKeyProgressIncrement(1);
        scale.setContentDescription("Elysium presence size");
        syncPresenceSize(prefs);
        scale.setOnFocusChangeListener((bar,focused)->{if(!focused)finishSizeEdit(scale);});
        scale.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            @Override public void onStartTrackingTouch(SeekBar bar){
                if(bar==presenceSize)sizeEdit.start(prefs.getFloat("scale",1));
            }
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){
                if(bar!=presenceSize)return;
                describeSize(bar,progress);
                if(!user)return;
                float requested=ElysiumPlacement.scaleAt(progress);
                if(requested==prefs.getFloat("scale",1))return;
                prefs.edit().putFloat("scale",requested).apply();
                if(sizeEdit.written(requested))reportPresence("scale");
            }
            @Override public void onStopTrackingTouch(SeekBar bar){
                if(bar!=presenceSize)return;
                if(sizeEdit.stop(prefs.getFloat("scale",1)))reportPresence("scale");
                syncPresenceSize(prefs);
                finishSizeEdit(bar);
            }
        });
        return scale;
    }

    private void syncCharacterHero(){
        if(characterHero==null)return;
        ElysiumCharacter.Selected selected=characters.selected();
        boolean visible=!characters.presenceConfigured()&&selected!=null&&characters.image()!=null;
        characterHero.setImageBitmap(visible?characters.image():null);
        String focus=characters.companion()==null?"":characters.editingB()?"View B, ":"View A, ";
        characterHero.setContentDescription(visible?presence.getContentDescription()+" Character: "+focus
            +selected.displayName()+", "+characterViewLabel(selected)+".":null);
        characterHero.setVisibility(visible?View.VISIBLE:View.GONE);
        presence.setVisibility(visible?View.GONE:View.VISIBLE);
    }
    private void characterChanged(){
        if(!alive||!started)return;
        syncCharacterHero();
        bindCharacterPanel();
    }
    private boolean canChooseCharacterTransform(ElysiumCharacter.Selected expected){
        return alive&&started&&"Presence".equals(tab)&&!characters.busy()&&expected!=null
            &&expected==characters.selected()&&expected.mode()==ElysiumCharacter.MODEL
            &&(characterTransform==null||!characterTransform.isShowing());
    }
    private AlertDialog showCharacterTransform(String title,ScrollView content,String action,Runnable render){
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(content)
            .setNegativeButton("Cancel",null).setPositiveButton(action,(d,w)->{
                // A re-opened dialog can target the same selection. Only its
                // own visible confirmation may submit a new projection.
                if(!alive||!started||!"Presence".equals(tab)||characterTransform==null
                        ||characterTransform!=d||!characterTransform.isShowing())return;
                characterTransform=null;
                render.run();
            }).create();
        characterTransform=dialog;
        track(dialog);
        return dialog;
    }
    private void chooseCharacterSample(ElysiumCharacter.Selected expected){
        chooseCharacterSample(expected,false);
    }
    private void chooseCharacterSample(ElysiumCharacter.Selected expected,boolean exact){
        if(!canChooseCharacterTransform(expected))return;
        ElysiumCharacter.Timeline timeline=expected.timeline();
        java.util.ArrayList<ElysiumCharacter.Clip> choices=new java.util.ArrayList<>();
        for(ElysiumCharacter.Clip source:timeline.clips())if(!exact||source.keys()>0)choices.add(source);
        if(choices.isEmpty())return;
        LinearLayout form=form();
        TextView position=text("",16,DesignSystem.TEXT,true);
        TextView range=text("",14,DesignSystem.MUTED,false);
        SeekBar clip=new SeekBar(this),phase=new SeekBar(this);
        clip.setSaveEnabled(false);phase.setSaveEnabled(false);
        clip.setMax(choices.size()-1);clip.setKeyProgressIncrement(1);
        ElysiumCharacter.Clip current=timeline.selected();
        clip.setProgress(current==null?0:Math.max(0,choices.indexOf(current)));
        phase.setMax(exact?choices.get(clip.getProgress()).keys()-1:1000);
        if(exact)phase.setKeyProgressIncrement(1);
        phase.setProgress(exact?Math.max(0,timeline.key()):timeline.nearestPhase());
        if(choices.size()>1){
            form.addView(text("Source clip",14,DesignSystem.TEXT,true));
            form.addView(clip,lp(-1,48));
        }
        form.addView(position);form.addView(range);form.addView(phase,lp(-1,48));
        if(exact){
            // A touch slider has fewer physical positions than a dense source clock.
            form.addView(button("Previous key",()->phase.setProgress(Math.max(0,phase.getProgress()-1))));
            form.addView(button("Next key",()->phase.setProgress(Math.min(phase.getMax(),phase.getProgress()+1))));
        }
        form.addView(text(exact?"Choose a key by number. Its original timestamp is shown after rendering.":
                "This renders one frame from the file’s own timeline. It does not start playback.",13,DesignSystem.MUTED,false));
        Runnable describe=()->{
            ElysiumCharacter.Clip source=choices.get(clip.getProgress());
            String label=exact?source.keyLabel(phase.getProgress()):source.label(phase.getProgress());
            position.setText(label);range.setText(source.range());
            clip.setContentDescription("Source clip "+(source.index()+1)+", "+source.range());
            phase.setContentDescription((exact?"Source key: ":"Sample position: ")+label);
        };
        SeekBar.OnSeekBarChangeListener changed=new SeekBar.OnSeekBarChangeListener(){
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){
                if(exact&&bar==clip){
                    phase.setProgress(0);
                    phase.setMax(choices.get(progress).keys()-1);
                    phase.setKeyProgressIncrement(1);
                }
                describe.run();
            }
            @Override public void onStartTrackingTouch(SeekBar bar){}
            @Override public void onStopTrackingTouch(SeekBar bar){}
        };
        clip.setOnSeekBarChangeListener(changed);phase.setOnSeekBarChangeListener(changed);describe.run();
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        showCharacterTransform(exact?"Select source key":"Sample authored motion",scroll,"Render frame",()->{
            int index=choices.get(clip.getProgress()).index();
            if(exact)characters.selectKey(expected,index,phase.getProgress());
            else characters.sample(expected,index,phase.getProgress());
        });
    }
    private void chooseCharacterAngle(ElysiumCharacter.Selected expected){
        chooseCharacterAngle(expected,false);
    }
    private void chooseCharacterAngle(ElysiumCharacter.Selected expected,boolean compare){
        if(!canChooseCharacterTransform(expected)||compare&&characters.companion()!=null)return;
        LinearLayout form=form();
        TextView position=text("",16,DesignSystem.TEXT,true);
        SeekBar angle=new SeekBar(this);
        angle.setSaveEnabled(false);angle.setMax(23);angle.setKeyProgressIncrement(1);
        int present=Math.floorMod(expected.turn(),24);
        int reset=compare&&present==0?3:0;
        angle.setProgress(compare?reset:present);
        form.addView(position);form.addView(angle,lp(-1,48));
        form.addView(button("Reset to "+reset*15+"°",()->angle.setProgress(reset)));
        form.addView(text(compare?"Keep the current pose at "+present*15+"° in A. Choose a second angle for B, then adjust either view independently.":
                "Go directly to another angle without changing the model’s pose.",13,DesignSystem.MUTED,false));
        ScrollView scroll=new ScrollView(this);scroll.addView(form);
        AlertDialog dialog=showCharacterTransform(compare?"Compare another angle":"Choose view angle",scroll,
            compare?"Add view B":"Render view",()->{
                if(compare)characters.compare(expected,angle.getProgress());
                else characters.viewAt(expected,angle.getProgress());
            });
        Runnable describe=()->{
            boolean same=compare&&angle.getProgress()==present;
            String label=(compare?"View B angle: ":"View angle: ")+angle.getProgress()*15+"°"
                +(same?". Same as A. Choose a different angle.":"");
            position.setText(label);angle.setContentDescription(label);
            if(compare)dialog.getButton(AlertDialog.BUTTON_POSITIVE).setEnabled(!same);
        };
        angle.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener(){
            @Override public void onProgressChanged(SeekBar bar,int progress,boolean user){describe.run();}
            @Override public void onStartTrackingTouch(SeekBar bar){}
            @Override public void onStopTrackingTouch(SeekBar bar){}
        });
        describe.run();
    }
    private void bindCharacterAlternatives(LinearLayout panel,ElysiumCharacter.Selected selected){
        if(characters.busy()||selected==null||characters.selected()!=selected)return;
        boolean model=selected.mode()==ElysiumCharacter.MODEL;
        int other=model?ElysiumCharacter.PLATE:ElysiumCharacter.MODEL;
        if(!selected.has(other))return;
        if(!model&&characters.canResumePose()){
            gap(panel,8);panel.addView(button("Resume model pose",()->characters.resumePose(selected)));
        }
        gap(panel,8);panel.addView(button(model?"View canonical drawing":"View 3D model",()->characters.display(selected,other,0)));
    }
    private String characterViewLabel(ElysiumCharacter.Selected view){
        if(view.mode()==ElysiumCharacter.PLATE)return view.has(ElysiumCharacter.MODEL)
            ?"Canonical 2D drawing":"Canonical 2D view · 3D unavailable here";
        String kind="3D model · "+Math.floorMod(view.turn()*15,360)+"°";
        return view.timeline().selected()==null?kind:kind+" · "+view.timeline().label();
    }
    private void keepCharacterView(View action,ElysiumCharacter.Selected expected){
        if(!alive||!started||!"Presence".equals(tab)||!action.isShown()||characters.selected()!=expected
                ||characters.companion()==null||characters.busy())return;
        // The synchronous panel rebuild removes Keep. Hand off only the focus
        // that button held to the stable header showing the retained pose.
        boolean keyboard=action.hasFocus()&&!action.isInTouchMode();
        boolean reader=action.isAccessibilityFocused();
        characters.changeFocus(expected,true);
        if((!keyboard&&!reader)||characterHero==null||!characterHero.isShown()
                ||characters.companion()!=null||!expected.equals(characters.selected()))return;
        if(keyboard)characterHero.requestFocus();
        if(reader)characterHero.performAccessibilityAction(
            android.view.accessibility.AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS,null);
    }
    private void bindCharacterViews(LinearLayout panel,ElysiumCharacter.Selected selected){
        ElysiumCharacter.Selected other=characters.companion();
        boolean pair=other!=null;
        // Separate rows keep both cameras aligned even when a clock label or
        // an accessibility-sized action needs several lines on one side.
        LinearLayout headings=DesignSystem.horizontal(this);
        LinearLayout images=DesignSystem.horizontal(this);
        LinearLayout labels=DesignSystem.horizontal(this);
        for(int i=0;i<(pair?2:1);i++){
            boolean editing=!pair||characters.editingB()==(i==1);
            ElysiumCharacter.Selected view=editing?selected:other;
            String name=i==0?"A":"B";
            String label=characterViewLabel(view);
            if(pair){
                TextView heading=editing||characters.busy()?text((editing?"Editing ":"View ")+name,15,DesignSystem.TEXT,true)
                    :button("Edit "+name,()->characters.changeFocus(selected,false));
                headings.addView(heading,new LinearLayout.LayoutParams(0,-2,1));
            }
            ImageView image=new ImageView(this);
            image.setImageBitmap(editing?characters.image():characters.companionImage());
            image.setScaleType(ImageView.ScaleType.FIT_CENTER);
            image.setContentDescription((pair?"View "+name+", ":"")+view.displayName()+", "+label);
            image.setSaveEnabled(false);
            images.addView(image,new LinearLayout.LayoutParams(0,dp(pair?186:248),1));
            labels.addView(text(label,13,DesignSystem.MUTED,false),new LinearLayout.LayoutParams(0,-2,1));
        }
        gap(panel,8);
        if(pair)panel.addView(headings);
        panel.addView(images);panel.addView(labels);
        if(!characters.busy()){
            if(pair){
                gap(panel,8);
                panel.addView(actionButton("Keep "+(characters.editingB()?"B":"A")+" only",view->keepCharacterView(view,selected)));
            }else if(selected.mode()==ElysiumCharacter.MODEL){
                gap(panel,8);panel.addView(button("Compare another angle",()->chooseCharacterAngle(selected,true)));
            }
        }
    }
    private void bindCharacterPanel(){
        LinearLayout panel=characterPanel;
        if(panel==null)return;
        panel.removeAllViews();
        panel.addView(text("Character Knowledge",18,DesignSystem.TEXT,true));
        ElysiumCharacter.Selected selected=characters.selected();
        if(selected!=null){
            boolean model=selected.mode()==ElysiumCharacter.MODEL;
            gap(panel,8);panel.addView(text(selected.displayName(),16,DesignSystem.TEXT,true));
            ElysiumCharacter.Clip sampled=selected.timeline().selected();
            panel.addView(text("Revision "+selected.revision().substring(0,12),13,DesignSystem.MUTED,false));
            bindCharacterViews(panel,selected);
            if(!characters.busy()&&model){
                LinearLayout turns=DesignSystem.horizontal(this);
                turns.addView(button("Turn left",()->characters.display(selected,ElysiumCharacter.MODEL,-1)),new LinearLayout.LayoutParams(0,-2,1));
                turns.addView(button("Turn right",()->characters.display(selected,ElysiumCharacter.MODEL,1)),new LinearLayout.LayoutParams(0,-2,1));
                panel.addView(turns);
                gap(panel,8);panel.addView(button("Choose view angle",()->chooseCharacterAngle(selected)));
                gap(panel,8);
                if(selected.timeline().clips().isEmpty()){
                    panel.addView(text("No supported motion timeline in this model.",13,DesignSystem.MUTED,false));
                }else{
                    panel.addView(button("Sample authored motion",()->chooseCharacterSample(selected)));
                    if(selected.timeline().clips().stream().anyMatch(c->c.keys()>0)){
                        gap(panel,8);panel.addView(button("Select source key",()->chooseCharacterSample(selected,true)));
                    }
                    if(sampled!=null){
                        gap(panel,8);panel.addView(button("Play motion",()->characters.play(selected)));
                        gap(panel,8);panel.addView(button("Return to base view",()->characters.sample(selected,-1,0)));
                    }
                }
            }
            bindCharacterAlternatives(panel,selected);
            if(!characters.busy()&&characters.canAdopt()){
                gap(panel,10);panel.addView(button("Use as Elysium",()->characters.useAsPresence(selected)));
            }
        }
        if(characters.presenceConfigured()){
            gap(panel,10);panel.addView(text("Elysium uses: "+characters.presenceLabel(),14,DesignSystem.MUTED,false));
            if(characters.presencePlaying()){gap(panel,8);panel.addView(button("Stop presence motion",characters::stopPresenceMotion));}
            else if(characters.presenceCanPlay()){gap(panel,8);panel.addView(button("Play presence motion",characters::playPresence));}
            ElysiumManifestation.Snapshot visible=ElysiumManifestation.get(this).snapshot();
            if(embodiment!=null&&visible.binding()!=null&&visible.binding().selected.mode()==ElysiumCharacter.MODEL&&
                !visible.playing()&&visible.unavailable().isEmpty()){
                gap(panel,8);panel.addView(text("Rotate the visible signed model. This view stays local until you adopt it.",13,DesignSystem.MUTED,false));
                LinearLayout turns=DesignSystem.horizontal(this);
                turns.addView(button("Turn left",()->{if(!embodiment.rotate(-1))showNotice("Wait for an accessible signed model view.");}),new LinearLayout.LayoutParams(0,-2,1));
                turns.addView(button("Turn right",()->{if(!embodiment.rotate(1))showNotice("Wait for an accessible signed model view.");}),new LinearLayout.LayoutParams(0,-2,1));
                panel.addView(turns);
                gap(panel,8);panel.addView(button("Adopt visible model view",()->{
                    try{showNotice(embodiment.adoptView());}catch(Exception ended){showNotice("The model view is unavailable or still rendering.");}
                }));
            }
            gap(panel,8);panel.addView(button("Stop using Character",characters::clearPresence));
        }
        gap(panel,10);
        if(characters.busy()){
            panel.addView(text(characters.playing()?"Playing motion…":"Rendering the selected document…",14,DesignSystem.MUTED,false));
            if(characters.playing()){gap(panel,8);panel.addView(button("Stop motion",characters::stopMotion));}
            gap(panel,8);panel.addView(button("Cancel and clear",characters::clear));
        }else{
            panel.addView(text(selected==null?
                "Choose a K01 Character to preview. Use as Elysium applies the exact selected revision and representation to visible manifestations.":
                "Use as Elysium keeps this representation when document access permits. Character voice requires its separately authorized voice binding.",
                14,DesignSystem.MUTED,false));
            gap(panel,10);panel.addView(button(selected==null?"Choose Character file":"Choose another Character",characters::choose));
            if(characters.canChooseLibrary()){gap(panel,8);panel.addView(button("Choose from Nexus",characters::chooseLibrary));}
            if(selected!=null){gap(panel,8);panel.addView(button("Clear Character",characters::clear));}
        }
    }

    private void renderPresence(){
        characterPanel=DesignSystem.card(this);bindCharacterPanel();card(characterPanel);
        SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);LinearLayout presenceCard=card("Elysium's presence","Quiet mode and placement apply to Elysium’s floating presence. The workspace shares the same cognitive state.");
        gap(presenceCard,14);presenceCard.addView(button(prefs.getBoolean("quiet",false)?"Leave quiet mode":"Quiet mode",()->{prefs.edit().putBoolean("quiet",!prefs.getBoolean("quiet",false)).apply();reportPresence("quiet");bindPresence();renderBody();}));
        gap(presenceCard,8);presenceCard.addView(button(prefs.getBoolean("visible",false)?"Hide from screen":"Show over other apps",()->{if(prefs.getBoolean("visible",false)){prefs.edit().putBoolean("visible",false).apply();reportPresence("hide");stopService(new Intent(this,ElysiumOverlayService.class));renderBody();}else showOverlay();}));
        gap(presenceCard,10);presenceCard.addView(text("Drag to reposition. Pinch to change size. Long-press for quiet mode. Tap to return here. Dismissing Elysium leaves cognitive work intact.",13,DesignSystem.MUTED,false));
        gap(presenceCard,14);presenceCard.addView(text("Presence size",14,DesignSystem.TEXT,true));
        presenceCard.addView(presenceSizeControl(prefs),lp(-1,48));card(presenceCard);
        LinearLayout sensors=card("Sensors & voice","Elysium uses only access you have granted. Native voice requires an independently accepted speech model and an explicit foreground turn.");
        gap(sensors,12);sensors.addView(button("Native conversation",()->{
            if(!alive||!started||!resumed)return;
            closeNativeVoicePanel();nativeVoicePanel=new NativeVoiceTurnPanel(this);
        }));
        gap(sensors,12);sensors.addView(button("Observe current screen",()->new AlertDialog.Builder(this).setTitle("Observe the current screen?").setMessage("This reads one sample from an already authorized sharing session and available accessibility controls. It does not start sharing or infer hidden text. For another app, use Observe in Elysium's visible notification while that app is open.")
            .setNegativeButton("Cancel",null).setPositiveButton("Observe",(d,w)->observeScreen()).show()));
        gap(sensors,12);sensors.addView(button("Review Android sensor permissions",()->startActivity(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:"+getPackageName())))));card(sensors);
        JSONObject affect=state.optJSONObject("affect");
        JSONObject personality=affect==null?null:affect.optJSONObject("personality");
        LinearLayout continuity=card("Continuity","Computational affect shapes expression. Task verification, permissions and factual evidence retain their separate authority.");
        if(affect!=null){gap(continuity,12);continuity.addView(button("View current state",()->showEvidence("Shared computational state",affect)));}if(personality!=null&&personality.length()>0){gap(continuity,8);continuity.addView(button("View developing personality",()->showResult("Developing personality",personality)));}card(continuity);
    }
    private void visualWorkActions(LinearLayout actions,int index,WorkRows snapshot){
        VisualWork selected=VisualWork.from(new WorkEvidence(index),state);
        if(selected==null)return;
        addAction(actions,"Interpret current screen",()->{
            if(alive&&started&&resumed&&"Work".equals(tab)&&snapshot==workRows)interpretScreen(selected);
        });
        VisualTrial running=visualTrial.get();
        if(running!=null&&running.work.same(selected))addAction(actions,"Stop screen interpretation",()->{
            if(visualTrial.get()!=running)return;
            stopVisualInterpretation();showNotice("Screen interpretation stopped.");renderBody();
        });
    }
    private boolean visualActive(VisualTrial trial){
        return trial!=null&&!trial.getAsBoolean()&&visualTrial.get()==trial&&alive&&started&&resumed
            &&"Work".equals(tab)&&runtime==trial.host&&runtime==ControlCognitionRuntime.existing();
    }
    private void invalidateVisualWork(JSONObject snapshot){
        VisualTrial trial=visualTrial.get();
        if(trial!=null&&trial.work.model(snapshot)==null){
            stopVisualInterpretation();showNotice("The selected visual learning result is no longer available. Reopen its current result before interpreting another screen.");
        }
    }
    private void stopVisualInterpretation(){
        VisualTrial trial=visualTrial.getAndSet(null);
        if(trial!=null)trial.stop();
        if(trial!=null||visualDialog!=null){
            observation.stop();
            if(alive&&started&&resumed)observation.start();
        }
        if(visualLeaseCheck!=null){ui.removeCallbacks(visualLeaseCheck);visualLeaseCheck=null;}
        // Drop the pending receipt and visible text synchronously; Android may
        // deliver onDismiss after a replacement request has already started.
        LinearLayout content=visualContent;visualContent=null;if(content!=null)content.removeAllViews();
        AlertDialog dialog=visualDialog;visualDialog=null;if(dialog!=null)dialog.dismiss();
    }
    private void interpretScreen(VisualWork selected){
        if(!alive||!started||!resumed||!"Work".equals(tab)||runtime==null)return;
        stopVisualInterpretation();
        VisualTrial trial=new VisualTrial(selected,runtime);visualTrial.set(trial);
        showNotice("Interpreting one fresh sample from the authorized screen-sharing session with this task's acquired examples. Stop releases the transient result.");
        renderBody();
        observation.request(reads,ui::post,()->{
            try{
                if(!visualActive(trial))return null;
                // Validate the selected owner immediately before using any
                // acquired material; never submit a durable sampling task.
                JSONObject model=trial.work.model(trial.host.snapshot());
                if(model==null||!visualActive(trial))return null;
                JSONObject request=new JSONObject().put("operation","perception.screen.interpret")
                    .put("model",model).put("requestId",trial.invocation);
                JSONObject result=trial.host.executeCancellable(request,trial);
                if(!visualActive(trial)||trial.work.model(trial.host.snapshot())==null)return null;
                // Retain the actual host-issued receipt object through initial
                // delivery. A JSON round-trip cannot mint capture authority.
                return result;
            }finally{trial.returned();}
        },result->{
            if(!visualActive(trial))return;
            // Build the bounded presentation before the final owner and
            // fresh-capture checks, so formatting cannot extend authority.
            String preview=ControlVisualWorkPreview.render(result,trial.work.revision());
            JSONObject latest=trial.host.snapshot();
            if(!visualActive(trial)||trial.work.model(latest)==null){
                stopVisualInterpretation();showNotice("The selected visual learning result changed or was withdrawn before delivery.");renderBody();return;
            }
            if(!ControlVisualObservation.current(result)||!ControlVisualWorkPreview.presentable(result,trial.work.revision())){
                stopVisualInterpretation();showNotice("No fresh screen interpretation was delivered. Check the current sharing session and the selected visual learning result.");renderBody();return;
            }
            showNotice("");showVisualInterpretation(trial,result,preview);renderBody();
        });
    }
    private void showVisualInterpretation(VisualTrial trial,JSONObject result,String summaryText){
        if(!visualActive(trial))return;
        // Initial delivery was fresh. This is now a timestamped single sample,
        // never a claim about a changing live screen or permission for an action.
        LinearLayout content=form();visualContent=content;content.setSaveEnabled(false);
        TextView interpretation=text(summaryText,15,DesignSystem.TEXT,false);
        interpretation.setTextIsSelectable(true);interpretation.setSaveEnabled(false);
        AtomicBoolean details=new AtomicBoolean();
        TextView toggle=actionButton("Read-only details",clicked->{
            if(!visualActive(trial)||!ControlVisualObservation.authorized(result)){
                stopVisualInterpretation();showNotice("This screen interpretation is no longer authorized.");renderBody();return;
            }
            boolean exact=!details.get();String display;
            if(exact){
                EvidencePreview preview=EvidencePreview.from(result);
                display=(preview.partial()?"Partial read-only JSON preview. The full result is not exported or saved.\n\n":"Read-only captured observation and candidate evidence.\n\n")+preview.text();
            }else display=summaryText;
            if(!visualActive(trial)||trial.work.model(trial.host.snapshot())==null||!ControlVisualObservation.authorized(result)){
                stopVisualInterpretation();showNotice("This screen interpretation is no longer authorized.");renderBody();return;
            }
            details.set(exact);interpretation.setText(display);
            ((TextView)clicked).setText(exact?"Interpretation summary":"Read-only details");
            clicked.setContentDescription(exact?"Interpretation summary":"Read-only details");
        });
        toggle.setSaveEnabled(false);content.addView(toggle);gap(content,12);content.addView(interpretation);
        ScrollView scroll=new ScrollView(this);scroll.setSaveEnabled(false);scroll.addView(content);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Captured screen interpretation").setView(scroll)
            .setNegativeButton("Stop",(d,w)->{stopVisualInterpretation();showNotice("Screen interpretation stopped.");renderBody();})
            .setPositiveButton("Close",null).create();
        visualDialog=dialog;
        dialog.setOnDismissListener(d->{
            if(visualDialog!=dialog)return;
            stopVisualInterpretation();if(alive&&started&&"Work".equals(tab))renderBody();
        });
        if(!visualActive(trial)||!ControlVisualObservation.current(result)){
            stopVisualInterpretation();showNotice("The screen observation expired before it could be shown.");return;
        }
        dialog.show();
        // Age expiry alone does not erase an already delivered sample. Actual
        // capture/accessibility revocation and Stop still retire its contents.
        // No runtime snapshot or model copy is taken by this cheap lease check.
        visualLeaseCheck=new Runnable(){@Override public void run(){
            if(visualDialog!=dialog||visualTrial.get()!=trial)return;
            if(!visualActive(trial)||!ControlVisualObservation.authorized(result)){
                stopVisualInterpretation();showNotice("The screen observation is no longer authorized.");
                if(alive&&started&&"Work".equals(tab))renderBody();return;
            }
            ui.postDelayed(this,250);
        }};
        ui.postDelayed(visualLeaseCheck,250);
    }
    private void observeScreen(){
        if(!alive||!started)return;
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        stopVisualInterpretation();
        observation.request(reads,ui::post,
            ()->runtime.execute(new JSONObject().put("operation","perception.screen.sample")),result->{
                if(!alive||!started)return;
                if(result==null){showNotice(ElysiumOverlayService.observationMessage(null));return;}
                showNotice("");showResult("Current screen observation",result);refresh();
            });
    }
    private void showOverlay(){
        if(!Settings.canDrawOverlays(this)){
            new AlertDialog.Builder(this).setTitle("Show Elysium over other apps?").setMessage("Android must grant display-over-other-apps access. Elysium uses only its own touch area and a visible notification. Return here after granting access and choose Show again.")
                .setNegativeButton("Cancel",null).setPositiveButton("Open Android setting",(d,w)->{try{startActivity(new Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION,Uri.parse("package:"+getPackageName())));}catch(RuntimeException unavailable){showNotice("Android's overlay setting is unavailable on this device.");}}).show();return;
        }
        try{startForegroundService(new Intent(this,ElysiumOverlayService.class));toast("Opening Elysium presence");}catch(RuntimeException rejected){showNotice("Android could not start Elysium's presence. Keep Control open and review overlay access.");}
    }
    private void reportPresence(String gesture){
        SharedPreferences prefs=getSharedPreferences(ElysiumOverlayService.PREFERENCES,MODE_PRIVATE);
        // Freeze the actual change, not whatever settings happen to exist when
        // earlier background work finishes.
        ElysiumPlacement saved=new ElysiumPlacement(prefs.getFloat("horizontal",.88f),
            prefs.getFloat("vertical",.36f),prefs.getFloat("scale",1));
        boolean quiet=prefs.getBoolean("quiet",false),visible=prefs.getBoolean("visible",false);
        perform(()->runtime.execute(new JSONObject().put("operation","presence.interaction").put("gesture",gesture)
            .put("horizontal",saved.horizontal).put("vertical",saved.vertical).put("scale",saved.scale)
            .put("quiet",quiet).put("visible",visible)),receipt->refresh());
    }
    private void inspectPartnerRoutes(){
        if(!alive||!started||!resumed||!"Capabilities".equals(tab))return;
        perform(()->AppBridge.list(this),inventory->{
            if(!resumed||!"Capabilities".equals(tab))return;
            JSONArray apps=inventory.optJSONArray("apps");
            if(apps==null||apps.length()==0){showNotice("No visible signed bridge was discovered.");return;}
            java.util.ArrayList<String> labels=new java.util.ArrayList<>(),packages=new java.util.ArrayList<>();
            for(int i=0;i<apps.length();i++){
                JSONObject row=apps.optJSONObject(i);if(row==null)continue;
                packages.add(row.optString("package"));labels.add(row.optString("name")+" · "+
                    (row.optBoolean("approved")?"locally approved":"approval required"));
            }
            new AlertDialog.Builder(this).setTitle(inventory.optBoolean("truncated")?"Visible partners (partial)":"Visible partners")
                .setItems(labels.toArray(new String[0]),(d,index)->{
                    if(!alive||!started||!resumed||!"Capabilities".equals(tab))return;
                    perform(()->AssistantCapabilities.dependencyGraph(this,packages.get(index)),graph->{
                        if(resumed&&"Capabilities".equals(tab))showResult("Signed provider dependency evidence",graph);
                    });
                }).setNegativeButton("Close",null).show();
        });
    }
    private void renderCapabilities(){
        LinearLayout partners=card("Signed partner routes","Inspect the observed provider, version and action dependencies. No action, Library access or permission is granted by discovery.");
        gap(partners,10);partners.addView(button("Inspect signed partner routes",this::inspectPartnerRoutes));card(partners);
        body.addView(text("Actual capabilities",20,DesignSystem.TEXT,true));gap(body,8);body.addView(text("Availability, execution and verification are separate measurements. A source implementation alone does not establish competence.",14,DesignSystem.MUTED,false));gap(body,14);JSONArray capabilities=state.optJSONArray("capabilities");
        if(capabilities==null||capabilities.length()==0)card(card("Capability discovery pending","No capability observations are currently available."));
        else for(int i=0;i<capabilities.length();i++){
            JSONObject capability=capabilities.optJSONObject(i);if(capability==null)continue;String title=capability.optString("title",operationLabel(capability.optString("id",capability.optString("operation"))));LinearLayout c=card(title,capability.optString("description",capability.optString("reason","")));
            String status=capability.optString("status","unknown");gap(c,10);c.addView(DesignSystem.pill(this,human(status),"verified".equals(status)?DesignSystem.TEAL:DesignSystem.MUTED));gap(c,8);c.addView(button("Evidence & limitations",()->showEvidence(title,capability)));card(c);
        }
        JSONObject world=state.optJSONObject("world");if(world!=null&&world.length()>0){LinearLayout c=card("Observed environment","Facts, observations and inferences remain distinguishable in the persistent world representation.");gap(c,10);c.addView(button("Inspect observations",()->showResult("Observed environment",world)));card(c);}
        JSONArray evolution=state.optJSONArray("evolution");if(evolution!=null&&evolution.length()>0){LinearLayout c=card("Evolution history",evolution.length()+" recorded candidate events");gap(c,10);c.addView(button("Review candidate evidence",()->showResult("Evolution history",evolution)));card(c);}
    }
    private void newWork(){
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        String[] choices={"Solve a system of equations","Reason from facts and rules","Understand source structure","Construct a reusable mechanism","Import a text source","Inspect Control's implementation","Compare measurements","Advanced typed task"};
        new AlertDialog.Builder(this).setTitle("Create native work").setItems(choices,(d,item)->{switch(item){case 0:linearTask();break;case 1:deductionTask();break;case 2:sourceTask();break;case 3:constructMechanism();break;case 4:importSource();break;case 5:inspectImplementation(0);break;case 6:measurementStudy(null,workRows);break;default:advancedTask();}}).setNegativeButton("Cancel",null).show();
    }
    private void inspectImplementation(int start){
        perform(()->runtime.execute(new JSONObject().put("operation","architecture.sources").put("start",start).put("limit",40)),page->{
            JSONArray sources=page.optJSONArray("sources");if(sources==null||sources.length()==0){showNotice("No further source files in this build.");return;}
            ArrayList<String> labels=new ArrayList<>();for(int i=0;i<sources.length();i++){JSONObject source=sources.optJSONObject(i);labels.add(source==null?"Unavailable":source.optString("path"));}
            int count=sources.length();boolean more=page.optInt("next")<page.optInt("total_sources");if(more)labels.add("Next source page");
            new AlertDialog.Builder(this).setTitle("Exact built source").setItems(labels.toArray(new String[0]),(dialog,index)->{
                if(index==count){inspectImplementation(page.optInt("next"));return;}
                JSONObject source=sources.optJSONObject(index);if(source==null)return;
                new AlertDialog.Builder(this).setTitle("Inspect source structure?").setMessage(source.optString("path")+"\n\nThe native analyzer checks the exact built source digest. Its call relationships remain inferred until independently resolved.")
                    .setNegativeButton("Cancel",null).setPositiveButton("Analyze",(d,w)->perform(()->{
                        JSONObject request=new JSONObject().put("operation","architecture.analyze").put("path",source.getString("path"));
                        return new JSONObject().put("id",runtime.submit(new JSONObject().put("objective","Inspect "+source.getString("path")).put("request",request)));
                    },result->{toast("Source investigation queued");refresh();})).show();
            }).setNegativeButton("Close",null).show();
        });
    }
    private void useMechanism(JSONObject descriptor){
        JSONObject domain=descriptor.optJSONObject("domain");if(domain==null){showNotice("This retained invocation lacks its exact input domain.");return;}
        LinearLayout content=form();content.addView(text("Execute the retained native component within its qualified numerical domain.",14,DesignSystem.MUTED,false));gap(content,12);
        java.util.LinkedHashMap<String,EditText> fields=new java.util.LinkedHashMap<>();
        for(java.util.Iterator<String> it=domain.keys();it.hasNext();){String name=it.next();EditText input=editor(name+" · "+domain.opt(name),false);fields.put(name,input);content.addView(input);gap(content,10);}
        taskDialog("Use "+descriptor.optString("skill_id","native mechanism"),content,"Execute",()->{
            try{JSONObject request=new JSONObject(descriptor.toString()),inputs=new JSONObject();
                for(java.util.Map.Entry<String,EditText> entry:fields.entrySet())inputs.put(entry.getKey(),Long.parseLong(entry.getValue().getText().toString().strip()));
                request.put("inputs",inputs);perform(()->new JSONObject().put("id",runtime.submit(new JSONObject().put("objective","Use "+descriptor.optString("skill_id","native mechanism")).put("request",request))),result->{toast("Native execution queued");refresh();});
            }catch(Exception invalid){throw new IllegalArgumentException("Enter an integer for each declared input");}
        });
    }
    private EditText editor(String hint,boolean multi){
        EditText e=new EditText(this);e.setTextColor(DesignSystem.TEXT);e.setHintTextColor(DesignSystem.MUTED);e.setTextSize(15);e.setHint(hint);e.setPadding(dp(12),dp(10),dp(12),dp(10));e.setBackground(DesignSystem.shape(this,DesignSystem.SURFACE2,DesignSystem.EDGE,12));e.setSingleLine(!multi);
        if(multi){e.setMinLines(3);e.setMaxLines(9);e.setGravity(Gravity.TOP|Gravity.START);e.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE|android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS);}e.setContentDescription(hint);return e;
    }
    private LinearLayout form(){LinearLayout content=DesignSystem.vertical(this);content.setPadding(dp(22),dp(10),dp(22),dp(4));return content;}
    private AlertDialog taskDialog(String title,LinearLayout content,String action,Runnable run){
        ScrollView scroll=new ScrollView(this);scroll.addView(content);AlertDialog dialog=new AlertDialog.Builder(this).setTitle(title).setView(scroll).setNegativeButton("Cancel",null).setPositiveButton(action,null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(button->{try{run.run();dialog.dismiss();}catch(IllegalArgumentException invalid){toast(invalid.getMessage());}}));dialog.show();return dialog;
    }
    private void linearTask(){
        LinearLayout content=form();content.addView(text("Enter one equation per line: its coefficients, then = and the right-hand value. Exact fractions are supported.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText name=editor("Task name",false);name.setText("Solve a linear system");content.addView(name);gap(content,12);EditText names=editor("Variable names, separated by spaces",false);content.addView(names);gap(content,12);EditText equations=editor("2 1 = 7\n1 -1 = 2",true);content.addView(equations);gap(content,10);
        content.addView(text("The result includes exact residual checks and identifies inconsistent or underdetermined systems.",12,DesignSystem.MUTED,false));
        taskDialog("System of equations",content,"Start task",()->{
            try{
                JSONArray matrix=new JSONArray(),rhs=new JSONArray();int columns=-1;
                for(String line:equations.getText().toString().strip().split("\\R")){
                    if(line.isBlank())continue;String[] halves=line.split("=",-1);if(halves.length!=2||halves[1].isBlank())throw new IllegalArgumentException("Each line needs coefficients = value.");
                    String[] coefficients=halves[0].trim().split("[\\s,;]+");if(columns<0)columns=coefficients.length;if(columns!=coefficients.length||columns==0)throw new IllegalArgumentException("Every equation needs the same number of coefficients.");
                    JSONArray row=new JSONArray();for(String coefficient:coefficients){if(!exactNumber(coefficient))throw new IllegalArgumentException("Use integers or fractions such as 1/3.");row.put(coefficient);}String value=halves[1].trim();if(!exactNumber(value))throw new IllegalArgumentException("Use one exact value after each = sign.");matrix.put(row);rhs.put(value);
                }
                if(matrix.length()==0)throw new IllegalArgumentException("Enter at least one equation.");JSONArray variables=new JSONArray();String variablesText=names.getText().toString().trim();
                if(variablesText.isEmpty()){for(int i=0;i<columns;i++)variables.put("x"+(i+1));}else{String[] supplied=variablesText.split("[\\s,;]+");if(supplied.length!=columns)throw new IllegalArgumentException("Supply one name for each coefficient column.");for(String variable:supplied)variables.put(variable);}
                submit(name.getText().toString().trim(),new JSONObject().put("operation","reasoning.solve_linear").put("matrix",matrix).put("rhs",rhs).put("names",variables),true);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The equation task could not be constructed.");}
        });
    }
    private static boolean exactNumber(String value){return value.matches("[+-]?[0-9]+(?:/[+-]?[0-9]+)?")&&!value.matches(".*/[+-]?0+");}
    private void deductionTask(){
        LinearLayout content=form();content.addView(text("Supply observed facts and explicit rules. A query may be supported, refuted, conflicted or unknown. Every conclusion retains its proof.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText objective=editor("Objective",false),origin=editor("Source identity or exact revision",false),facts=editor("Facts, one per line: depends(Control,Files)",true),rules=editor("Rules, one per line: needs(?x,?y) <- depends(?x,?y)",true),queries=editor("Queries, one per line: needs(Control,Files)",true);
        for(EditText field:new EditText[]{objective,origin,facts,rules,queries}){content.addView(field);gap(content,12);}content.addView(text("Use !predicate(value) for explicit negation and ?name for rule variables. Separate multiple premises with &. A missing fact remains unknown.",12,DesignSystem.MUTED,false));
        taskDialog("Facts, rules & proof",content,"Investigate",()->{
            try{
                String revision=origin.getText().toString().trim();if(revision.isBlank())throw new IllegalArgumentException("Give the facts a source identity.");JSONArray evidence=new JSONArray(),principles=new JSONArray(),questions=new JSONArray();int f=0,r=0;
                for(String line:facts.getText().toString().split("\\R"))if(!line.isBlank())evidence.put(new JSONObject().put("id","fact-"+(++f)).put("atom",parseAtom(line.trim(),false)).put("source",new JSONObject().put("id",revision).put("kind","observation").put("revision",revision)));
                for(String line:rules.getText().toString().split("\\R"))if(!line.isBlank()){
                    String[] halves=line.split("<-",-1);if(halves.length!=2)throw new IllegalArgumentException("Each rule needs conclusion <- premises.");JSONArray premises=new JSONArray();for(String premise:halves[1].split("&",-1))premises.put(parseAtom(premise.trim(),true));principles.put(new JSONObject().put("id","rule-"+(++r)).put("if",premises).put("then",parseAtom(halves[0].trim(),true)));
                }
                for(String line:queries.getText().toString().split("\\R"))if(!line.isBlank())questions.put(parseAtom(line.trim(),false));if(evidence.length()==0||questions.length()==0)throw new IllegalArgumentException("Supply at least one fact and one query.");
                submit(objective.getText().toString().trim().isEmpty()?"Investigate facts and rules":objective.getText().toString().trim(),new JSONObject().put("operation","reasoning.deduce").put("facts",evidence).put("rules",principles).put("queries",questions),true);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The reasoning task could not be constructed.");}
        });
    }
    private static JSONObject parseAtom(String source,boolean variables)throws org.json.JSONException{
        boolean negative=source.startsWith("!");if(negative)source=source.substring(1).trim();java.util.regex.Matcher m=java.util.regex.Pattern.compile("([\\p{L}_][\\p{L}\\p{N}_.-]*)\\((.*)\\)").matcher(source);
        if(!m.matches())throw new IllegalArgumentException("Use predicate(value, value) for each fact, premise or query.");JSONArray args=new JSONArray();String values=m.group(2).trim();
        if(!values.isEmpty())for(String token:values.split(",",-1)){String value=token.trim();if(value.isEmpty()||value.contains("(")||value.contains(")")||(!variables&&value.startsWith("?")))throw new IllegalArgumentException("Facts and queries require concrete values; variables belong in rules.");args.put(value);}return new JSONObject().put("predicate",m.group(1)).put("args",args).put("negative",negative);
    }
    private void sourceTask(){
        LinearLayout content=form();content.addView(text("Build a structural symbol, dependency and call graph. Candidate call edges remain distinct from compiler-established resolution.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText path=editor("Source path",false),language=editor("Language",false),revision=editor("Exact revision or source identity",false),source=editor("Source text",true);for(EditText field:new EditText[]{path,language,revision,source}){content.addView(field);gap(content,12);}
        taskDialog("Source structure",content,"Analyze",()->{
            String text=source.getText().toString();if(text.isBlank()||path.getText().toString().isBlank())throw new IllegalArgumentException("Provide a source path and its actual contents.");
            try{JSONObject file=new JSONObject().put("path",path.getText().toString().trim()).put("language",language.getText().toString().trim()).put("source",text).put("revision",revision.getText().toString().trim());submit("Understand "+path.getText().toString().trim(),new JSONObject().put("operation","reasoning.analyze_source").put("files",new JSONArray().put(file)),true);}
            catch(org.json.JSONException invalid){throw new IllegalArgumentException("The source task could not be constructed.");}
        });
    }
    private void constructMechanism(){
        LinearLayout content=form();content.addView(text("Construct a native executable relationship from integer examples. Supply separate, unfamiliar validation cases and the explicit input ranges where the mechanism should operate.",14,DesignSystem.MUTED,false));gap(content,12);
        EditText skill=editor("Mechanism name",false),project=editor("Project",false),domain=editor("Inputs, one per line: name minimum maximum",true),examples=editor("Construction cases: input1, input2 -> output",true),validation=editor("Separate validation cases: input1, input2 -> output",true);
        for(EditText field:new EditText[]{skill,project,domain,examples,validation}){content.addView(field);gap(content,12);}content.addView(text("Inputs in each case follow the order declared above. Validation inputs must differ from construction inputs. A successful result establishes only the tested mechanism and declared domain; it does not establish general intelligence.",12,DesignSystem.MUTED,false));
        taskDialog("Construct a reusable mechanism",content,"Construct & verify",()->{
            try{
                String name=skill.getText().toString().trim();if(name.isBlank())throw new IllegalArgumentException("Give the mechanism a name.");ArrayList<String> variableNames=new ArrayList<>();JSONObject bounds=new JSONObject();JSONArray variables=new JSONArray();
                for(String line:domain.getText().toString().split("\\R"))if(!line.isBlank()){
                    String[] parts=line.trim().split("[\\s,;]+");if(parts.length!=3||!parts[0].matches("[A-Za-z_][A-Za-z0-9_]*")||variableNames.contains(parts[0]))throw new IllegalArgumentException("Declare each distinct input as name minimum maximum.");
                    long low=safeInteger(parts[1]),high=safeInteger(parts[2]);if(low>high)throw new IllegalArgumentException("Each input minimum must be no greater than its maximum.");variableNames.add(parts[0]);variables.put(parts[0]);bounds.put(parts[0],new JSONArray().put(low).put(high));
                }
                if(variableNames.isEmpty())throw new IllegalArgumentException("Declare at least one input and its range.");JSONArray construction=parseCases(examples.getText().toString(),variableNames,bounds),assessment=parseCases(validation.getText().toString(),variableNames,bounds);
                if(construction.length()==0||assessment.length()==0)throw new IllegalArgumentException("Supply construction examples and separate validation cases.");String projectName=project.getText().toString().trim();
                submit("Construct "+name,new JSONObject().put("operation","competence.construct").put("skill_id",name).put("project",projectName.isBlank()?"General":projectName).put("variables",variables).put("examples",construction).put("validation",assessment).put("domain",bounds),false);
            }catch(org.json.JSONException impossible){throw new IllegalArgumentException("The mechanism task could not be constructed.");}
        });
    }
    private static long safeInteger(String value){try{long number=Long.parseLong(value);if(number < -9007199254740991L||number>9007199254740991L)throw new NumberFormatException();return number;}catch(NumberFormatException invalid){throw new IllegalArgumentException("Use exact integers between −9007199254740991 and 9007199254740991 for this mechanism.");}}
    private static JSONArray parseCases(String source,ArrayList<String> names,JSONObject bounds)throws org.json.JSONException{
        JSONArray cases=new JSONArray();for(String line:source.split("\\R"))if(!line.isBlank()){
            String[] halves=line.split("->",-1);if(halves.length!=2)throw new IllegalArgumentException("Each case needs input values -> output.");String[] values=halves[0].trim().split("[\\s,;]+");if(values.length!=names.size())throw new IllegalArgumentException("Every case needs one value for each declared input.");JSONObject inputs=new JSONObject();
            for(int i=0;i<values.length;i++){long number=safeInteger(values[i]);JSONArray interval=bounds.getJSONArray(names.get(i));if(number<interval.getLong(0)||number>interval.getLong(1))throw new IllegalArgumentException("Every case must lie within the declared input ranges.");inputs.put(names.get(i),number);}cases.put(new JSONObject().put("inputs",inputs).put("output",safeInteger(halves[1].trim())));
        }return cases;
    }
    private void measurementStudy(JSONObject parent,WorkRows captured){
        if(!started||!alive||!"Work".equals(tab)||parent!=null&&captured!=workRows)return;
        LinearLayout content=form();
        EditText project=editor("Project",false),inputs=editor("Inputs · one name and unit per line",true),
            output=editor("Output · name and unit",false),measurements=editor("Measurements · one observation per line",true),
            settings=editor("Degree, refinement rounds and tolerance",false);
        if(parent==null){
            content.addView(text("Give each field a name and unit, such as length m or latency ms. Control converts compatible units and compares approximate predictions.",14,DesignSystem.MUTED,false));
            gap(content,10);
            for(EditText field:new EditText[]{project,inputs,output}){content.addView(field);gap(content,10);}
            settings.setText("2 3 0.000001");
        }else{
            JSONObject prior=parent.optJSONObject("request"),result=parent.optJSONObject("result");
            if(prior==null||result==null)return;
            JSONArray ports=prior.optJSONArray("inputPorts");JSONObject target=prior.optJSONObject("outputPort");
            if(ports==null||target==null)return;
            StringBuilder description=new StringBuilder(prior.optString("project")).append("   ·   Retained computation\n");
            for(int i=0;i<ports.length();i++){
                JSONObject p=ports.optJSONObject(i);if(p==null)return;
                description.append(p.optString("meaning")).append(" ").append(p.optString("unit")).append("   ");
            }
            description.append("→ ").append(target.optString("meaning")).append(" ").append(target.optString("unit"));
            JSONObject diagnosis=result.optJSONObject("diagnosis"),probe=diagnosis==null?null:diagnosis.optJSONObject("proposedMeasurement");
            if(probe!=null)description.append("\nUse fresh development evidence to check ").append(probe.opt("input")).append(".");
            content.addView(text(description.toString(),15,DesignSystem.TEXT,true));gap(content,10);
            settings.setText(prior.optInt("degree")+" "+prior.optInt("rounds")+" "+prior.optDouble("tolerance"));
        }
        content.addView(text("Enter partition, source ID, inputs in order and measured output. For example, fit run1 2m 40ms. Use separate sources for fit, development and retention. Add probe followed by unmeasured inputs to compare predictions.",14,DesignSystem.MUTED,false));
        gap(content,10);content.addView(measurements);gap(content,12);
        content.addView(text("Search degree · refinement rounds · absolute tolerance",13,DesignSystem.MUTED,true));
        gap(content,6);content.addView(settings);gap(content,10);
        content.addView(text("This creates a development candidate. Activation requires independent review.",13,DesignSystem.MUTED,false));
        taskDialog(parent==null?"Compare measurements":"Extend a measured relationship",content,"Investigate",()->{
            if(!started||!alive||!"Work".equals(tab))return;
            try{
                JSONObject request=ControlLawSearch.workRequest(parent,project.getText().toString(),inputs.getText().toString(),
                    output.getText().toString(),measurements.getText().toString(),settings.getText().toString());
                submit("Investigate "+request.getJSONObject("outputPort").getString("meaning"),request,true);
            }catch(NumberFormatException invalid){throw new IllegalArgumentException("Check numerical values and search sizes.");}
            catch(IllegalArgumentException invalid){throw invalid;}
            catch(Exception unavailable){throw new IllegalArgumentException("The selected computation or its evidence is unavailable.");}
        });
    }
    private void advancedTask(){
        LinearLayout content=form();content.addView(text("For development and reproducible experiments, submit an exact typed native request. No shell command or external intelligence is invoked.",14,DesignSystem.MUTED,false));gap(content,12);EditText objective=editor("Objective",false),payload=editor("Typed request JSON",true);content.addView(objective);gap(content,12);content.addView(payload);
        taskDialog("Typed native task",content,"Submit",()->{
            try{JSONObject request=new JSONObject(payload.getText().toString());String operation=request.optString("operation",request.optString("op"));if(operation.isBlank())throw new IllegalArgumentException("The request needs an operation.");submit(objective.getText().toString().trim(),request,operation.startsWith("reasoning.")||"foundation.inspect".equals(operation));}
            catch(org.json.JSONException invalid){throw new IllegalArgumentException("The request must be a JSON object.");}
        });
    }
    private void submit(String objective,JSONObject request,boolean replaySafe){
        perform(()->{JSONObject task=new JSONObject().put("objective",objective.isBlank()?operationLabel(request.optString("operation")):objective).put("request",request).put("dependencies",new JSONArray()).put("resources",new JSONArray()).put("replaySafe",replaySafe);return new JSONObject().put("id",runtime.submit(task));},result->{select("Work");toast("Task queued");refresh();});
    }
    private void importSource(){
        new AlertDialog.Builder(this).setTitle("Import a text source").setMessage("Choose a UTF-8 text document up to 8 MiB. Control saves the text and its source details in the General project. Deleting a conversation won’t remove this copy.")
            .setNegativeButton("Cancel",null).setPositiveButton("Select document",(d,w)->pickSource()).show();
    }
    private int nextImportRequest=IMPORT_SOURCE,pendingImportRequest=-1,restoredImportFloor=IMPORT_SOURCE;
    private volatile boolean readingImport;
    private void pickSource(){
        if(!alive||!started)return;
        if(pendingImportRequest!=-1||readingImport){showNotice("Finish the current text import first.");return;}
        // Android activity results have a 16-bit request code. Never reuse a
        // consumed code in this workspace, including after recreation.
        if(nextImportRequest>0xffff){showNotice("Reopen the workspace to select another document.");return;}
        Intent choose=new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        pendingImportRequest=nextImportRequest++;
        try{startActivityForResult(choose,pendingImportRequest);}
        catch(RuntimeException unavailable){pendingImportRequest=-1;showNotice("No document picker is available.");}
    }
    private boolean readableSource(Uri uri){
        try{
            return uri!=null&&"content".equals(uri.getScheme())&&uri.getAuthority()!=null&&!uri.getAuthority().isBlank()
                &&android.provider.DocumentsContract.isDocumentUri(this,uri)
                &&checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),
                    Intent.FLAG_GRANT_READ_URI_PERMISSION)==android.content.pm.PackageManager.PERMISSION_GRANTED;
        }catch(RuntimeException unavailable){return false;}
    }
    private record SourceImport(JSONObject report,String issue){}
    private SourceImport readSelectedSource(Uri uri){
        String issue="Could not read the selected document. Select a readable text file and try again.";
        try{
            if(!readingImport||!readableSource(uri)||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            try(InputStream input=getContentResolver().openInputStream(uri)){
                if(input==null)return new SourceImport(null,issue);
                byte[] buffer=new byte[32768];int count;
                while((count=input.read(buffer))!=-1){
                    if(count==0||!readingImport||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
                    if(bytes.size()+count>8*1024*1024)return new SourceImport(null,"This text import has an 8 MiB staging allowance. Keep larger sources in the existing Nexus Library.");
                    bytes.write(buffer,0,count);
                }
            }
            if(bytes.size()==0)return new SourceImport(null,"The selected document is empty. Choose a nonempty UTF-8 text file.");
            byte[] original=bytes.toByteArray();String source;
            try{source=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(original)).toString();}
            catch(java.nio.charset.CharacterCodingException invalid){return new SourceImport(null,"Choose a UTF-8 text document.");}
            StringBuilder hash=new StringBuilder();
            for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(original))hash.append(String.format(Locale.ROOT,"%02x",b&255));
            JSONObject request=new JSONObject().put("operation","source.acquire").put("content",source)
                .put("title",uri.getLastPathSegment()).put("uri",uri.toString()).put("sha256",hash.toString()).put("retention","project");
            if(!readableSource(uri)||!readingImport||Thread.currentThread().isInterrupted())return new SourceImport(null,issue);
            // A storage error can occur after a partial commit. Do not retry
            // automatically or echo provider/runtime diagnostics into the UI.
            issue="Text import not confirmed. Check General before trying again.";
            JSONObject report=runtime.execute(request);
            if(report==null||report.has("ok")&&!Boolean.TRUE.equals(report.opt("ok"))
                ||!hash.toString().equals(report.opt("sha256")))return new SourceImport(null,issue);
            return new SourceImport(report,null);
        }catch(Exception unavailable){return new SourceImport(null,issue);}
    }
    private void receiveSource(int code,int result,Intent data){
        if(code!=pendingImportRequest){
            if(alive&&started&&result==RESULT_OK&&code<restoredImportFloor&&nextImportRequest==restoredImportFloor)
                showNotice("This selection expired when the workspace reopened. Select the text document again.");
            return;
        }
        pendingImportRequest=-1;
        if(!alive||!started)return;
        if(result!=RESULT_OK){showNotice("Selection canceled. No document was imported.");return;}
        if(runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        final Uri uri;
        try{uri=data==null?null:data.getData();}
        catch(RuntimeException malformed){showNotice("Document selection unavailable. Please choose the file again.");return;}
        if(uri==null){showNotice("No document was returned. Please select a text file.");return;}
        readingImport=true;
        try{reads.execute(()->{
            SourceImport outcome=readSelectedSource(uri);
            ui.post(()->{
                readingImport=false;
                if(!alive||!started)return;
                if(outcome.issue()!=null){showNotice(outcome.issue());return;}
                showNotice("");showResult("Source acquisition",outcome.report(),null,importPreview(outcome.report()));refresh();
            });
        });}catch(java.util.concurrent.RejectedExecutionException unavailable){
            readingImport=false;showNotice("Could not start the text import. Please try again.");
        }
    }
    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data){
        super.onActivityResult(requestCode,resultCode,data);
        if(requestCode==ElysiumCharacterPicker.REQUEST){characters.receive(resultCode,data);return;}
        if(requestCode==NexusLibraryActivity.REQUEST_PICK){characters.receiveLibrary(resultCode,data);return;}
        if(requestCode>=IMPORT_SOURCE&&requestCode<=0xffff){receiveSource(requestCode,resultCode,data);return;}
        if(requestCode==EXPORT_RESULT)receiveExport(resultCode,data);
    }
    private void perform(RequestWork work,Response response){
        if(!alive||runtime==null){showNotice("The cognitive runtime is unavailable.");return;}
        try{reads.execute(()->{
            try{JSONObject result=work.run();ui.post(()->{if(!alive||!started)return;if(result!=null&&result.has("ok")&&!result.optBoolean("ok")){showNotice(result.optString("error","The operation did not succeed."));return;}showNotice("");response.accept(result==null?new JSONObject():result);});}
            catch(Exception failure){String message=failure.getMessage();if(message==null||message.isBlank())message="The operation could not be completed.";final String issue=message;ui.post(()->{if(alive)showNotice(issue);});}
        });}catch(java.util.concurrent.RejectedExecutionException destroyed){}
    }
    // This picker requests project retention without a project override (General).
    // Keep its receipt ahead of potentially thousands of structure-analysis rows.
    static String importPreview(JSONObject report){
        JSONObject receipt=report.optJSONObject("receipt");
        JSONArray affected=receipt==null?null:receipt.optJSONArray("affected");
        if(receipt==null||!Boolean.TRUE.equals(receipt.opt("ok"))||!Boolean.TRUE.equals(receipt.opt("committed"))
            ||!"source.put".equals(receipt.opt("kind"))||!"project".equals(report.opt("retention"))
            ||!(report.opt("source_id") instanceof String id)||id.isBlank()||id.length()>200
            ||affected==null||affected.length()!=1||!id.equals(affected.opt(0))
            ||!(report.opt("sha256") instanceof String digest)||!digest.matches("[0-9a-f]{64}"))
            return "Text import not confirmed. Open Exact evidence to review the report.";
        String lead="Text saved in the General project. Deleting a conversation won’t remove this copy.\n"
            +"The JSON export saves the import report, not the original file.\n\nSource ID: "+id+"\nSHA-256: "+digest+"\n\n";
        JSONObject analysis=report.optJSONObject("analysis");
        if("unavailable_for_this_source".equals(report.opt("analysis_status"))){
            if(analysis==null)return lead+"Structure analysis unavailable for this source.";
            lead+="Control flagged the analysis as unavailable despite returning these details.\n";
        }
        return lead+(analysis==null?"No structure analysis was returned.":summary(analysis,50000-lead.length()));
    }
    private void showResult(String title,Object value){showResult(title,value,null);}
    private void showResult(String title,Object value,WorkEvidence work){
        showResult(title,value,work,summary(value,50000));
    }
    private void showResult(String title,Object value,WorkEvidence work,String preview){
        WorkEvidence sheet=work==null?null:work.resultPreview();
        LinearLayout content=form();
        HorizontalScrollView actions=new HorizontalScrollView(this);LinearLayout row=DesignSystem.horizontal(this);
        addAction(row,"Exact evidence",()->{
            if(sheet==null||evidenceDialogs.containsValue(sheet))showEvidence(title,value,work);
        });
        addAction(row,"Export result (JSON)",()->export(title,value,sheet));actions.addView(row);content.addView(actions);
        gap(content,12);TextView result=text(preview,15,DesignSystem.TEXT,false);
        result.setTextIsSelectable(true);content.addView(result);
        ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle(title).setView(scroll).setPositiveButton("Close",null).create(),sheet);
    }
    record EvidencePreview(String text,boolean partial){
        static EvidencePreview from(Object value){
            String json=pretty(value);int end=120000;
            if(json.length()<=end)return new EvidencePreview(json,false);
            // The selectable prefix must not contain half a Unicode character or a UI notice.
            if(Character.isSurrogatePair(json.charAt(end-1),json.charAt(end)))end--;
            return new EvidencePreview(json.substring(0,end),true);
        }
    }
    private void showEvidence(String title,Object value){showEvidence(title,value,null);}
    private void showEvidence(String title,Object value,WorkEvidence work){
        LinearLayout content=form();EvidencePreview preview=EvidencePreview.from(value);
        if(preview.partial()){
            content.addView(text("Partial JSON preview. Export to get the complete report.",13,DesignSystem.WARNING,false));
            gap(content,8);
        }
        content.addView(button("Export complete evidence (JSON)",()->export(title,value,work)));gap(content,12);
        TextView exact=text(preview.text(),12,DesignSystem.TEXT,false);
        exact.setTypeface(android.graphics.Typeface.MONOSPACE);exact.setTextIsSelectable(true);content.addView(exact);
        ScrollView scroll=new ScrollView(this);scroll.addView(content);track(new AlertDialog.Builder(this).setTitle(title+" · evidence").setView(scroll).setPositiveButton("Close",null).create(),work);
    }
    private void track(AlertDialog dialog){track(dialog,null);}
    private void track(AlertDialog dialog,WorkEvidence work){
        evidenceDialogs.put(dialog,work);
        dialog.setOnDismissListener(d->{
            evidenceDialogs.remove(dialog);
            if(characterTransform==dialog)characterTransform=null;
        });
        dialog.show();
    }
    private void export(String title,Object value,WorkEvidence work){
        if(pendingExport!=null){toast("Finish the current export first.");return;}
        if(work!=null&&(!alive||!started||!evidenceDialogs.containsValue(work)))return;
        WorkOwner owner=work==null?null:work.exportOwner(state);
        if(work!=null&&owner==null){showNotice("Reopen Work to check the latest result before exporting.");return;}
        pendingExport=new PendingExport(pretty(value).getBytes(StandardCharsets.UTF_8),owner);
        Intent create=new Intent(Intent.ACTION_CREATE_DOCUMENT).setType("application/json").addCategory(Intent.CATEGORY_OPENABLE)
            .putExtra(Intent.EXTRA_TITLE,suggestedJsonName(title,pendingExport.bytes()));
        try{startActivityForResult(create,EXPORT_RESULT);}catch(RuntimeException unavailable){pendingExport=null;showNotice("No export destination is available.");}
    }
    private void receiveExport(int resultCode,Intent data){
        final PendingExport staged=pendingExport;pendingExport=null;
        if(resultCode!=RESULT_OK||!alive)return;
        if(staged==null||staged==PendingExport.WITHDRAWN){showNotice("The export was interrupted. Open the result and choose Export again.");return;}
        final Uri uri;
        try{uri=data==null?null:data.getData();}
        catch(RuntimeException malformed){showNotice("The selected destination is unavailable.");return;}
        if(uri==null){showNotice("No export destination was selected.");return;}
        perform(()->{
            if(!staged.write(runtime::snapshot,()->alive&&runtime==ControlCognitionRuntime.existing()&&!Thread.currentThread().isInterrupted(),
                ()->getContentResolver().openOutputStream(uri,"wt")))
                throw new IllegalStateException("The task could not be confirmed. Reopen Work before exporting.");
            return new JSONObject().put("written",true);
        },result->toast("JSON export: "+staged.bytes().length+" bytes written."));
    }
    // Picker suggestion only. Distinguish same-title reports without looking up source names or IDs.
    static String suggestedJsonName(String title,byte[] staged){
        String stem=java.text.Normalizer.normalize(title.toLowerCase(Locale.ROOT),java.text.Normalizer.Form.NFC)
            .replaceAll("[^\\p{L}\\p{M}\\p{Nd}]+","-").replaceFirst("^[\\p{M}-]+","");
        // Even four-byte characters leave room for the report tag and extension.
        if(stem.codePointCount(0,stem.length())>48)stem=stem.substring(0,stem.offsetByCodePoints(0,48));
        if(stem.endsWith("-"))stem=stem.substring(0,stem.length()-1);
        if(stem.isEmpty())stem="report";
        StringBuilder name=new StringBuilder(stem).append('-');
        try{
            byte[] digest=java.security.MessageDigest.getInstance("SHA-256").digest(staged);
            for(int i=0;i<6;i++)name.append(String.format(Locale.ROOT,"%02x",digest[i]&255));
        }catch(java.security.NoSuchAlgorithmException unavailable){
            name.append(java.util.UUID.randomUUID().toString(),0,8);
        }
        return name.append(".json").toString();
    }
    private static String pretty(Object value){try{return value instanceof JSONObject?((JSONObject)value).toString(2):value instanceof JSONArray?((JSONArray)value).toString(2):String.valueOf(value);}catch(org.json.JSONException impossible){return String.valueOf(value);}}
    private static String trim(String value,int limit){if(value==null)return "";return value.length()<=limit?value:value.substring(0,limit)+"\n… Open or export complete evidence for the remaining content.";}
    private static String human(String value){if(value==null||value.isBlank())return "Unknown";String result=value.replace('_',' ').replace('-',' ').replaceAll("([a-z])([A-Z])","$1 $2");return Character.toUpperCase(result.charAt(0))+result.substring(1);}
    static String workResultPreview(String operation,JSONObject task,int limit){
        if(!WorkLinks.published(task))return "";
        // A rejected return can outlive the blocked status (for example
        // after owner cancellation). Never descend into its historical data
        // here. Explicit evidence still uses the original, row-scoped value.
        JSONObject result=task.optJSONObject("result");
        String invalid="objective_completion_invalid";
        if(invalid.equals(task.opt("reason"))||invalid.equals(task.opt("blockKind"))
            ||result!=null&&(invalid.equals(result.opt("blockKind"))||result.has("legacyReturn")
                ||result.has("hostRejectedResult")&&!Boolean.FALSE.equals(result.opt("hostRejectedResult")))){
            String text="reconciliation_required".equals(task.opt("reason"))
                ?"Result rejected. The outcome still needs independent verification."
                :"Result rejected. This report does not establish completion.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        // A late request is not an acknowledgement. A later owner stop
        // does change the task, but preserves the previous result verbatim.
        if("cancelled".equals(task.opt("status"))||"canceled".equals(task.opt("status"))){
            String text="This objective was cancelled.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        // A reviewed effect may be complete while its objective remains
        // blocked. The generic renderer otherwise labels it "Completed: Yes".
        boolean partial="reconciled_objective_incomplete".equals(task.opt("reason"));
        if(partial||result!=null&&Boolean.TRUE.equals(result.opt("completed"))&&Boolean.FALSE.equals(result.opt("objectiveComplete"))){
            JSONObject review=task.optJSONObject("reconciliation");
            boolean verified=partial&&"blocked".equals(task.opt("status"))&&Boolean.FALSE.equals(task.opt("objectiveComplete"))
                &&partialObservation(result)&&partialObservation(review);
            String text=verified?"The operation was confirmed. The objective is still incomplete.":
                "This report does not establish completion.";
            return limit<=0?"":text.length()<=limit?text:"…";
        }
        String language=ControlLanguageWorkPreview.render(operation,task,limit);
        return language==null?summary(task.opt("result"),limit):language;
    }
    private static boolean partialObservation(JSONObject value){
        return value!=null&&Boolean.TRUE.equals(value.opt("completed"))&&Boolean.FALSE.equals(value.opt("objectiveComplete"))
            &&(!value.has("blocked")||value.opt("blocked") instanceof Boolean);
    }
    private static String operationLabel(String operation){
        switch(operation){case "reasoning.solve_linear":return "Exact linear algebra";case "reasoning.analyze_source":return "Source structure";case "reasoning.deduce":return "Deduction and proof";case "reasoning.counterfactual":return "Counterfactual investigation";case "reasoning.synthesize":return "Program construction";case "competence.construct":return "Reusable mechanism construction";case "source.acquire":return "Knowledge acquisition";case "foundation.inspect":return "Native runtime inspection";default:return human(operation);}
    }
    private static String summary(Object value,int limit){String presentation=ControlCognitivePresentation.render(value,limit);if(presentation!=null)return trim(presentation,limit);StringBuilder out=new StringBuilder();describe(value,out,0,limit);return trim(out.toString().strip(),limit);}
    private static int fieldPriority(String key){switch(key){case "status":return 0;case "reason":return 1;case "error":return 2;case "result":return 3;case "source":return 4;case "verification":return 5;default:return 20;}}
    private static void describe(Object value,StringBuilder out,int depth,int budget){
        if(out.length()>budget)return;if(value==null||value==JSONObject.NULL){out.append("Unavailable");return;}
        if(value instanceof JSONObject){
            JSONObject object=(JSONObject)value;ArrayList<String> keys=new ArrayList<>();object.keys().forEachRemaining(keys::add);keys.sort(java.util.Comparator.comparingInt(ControlCognitionActivity::fieldPriority).thenComparing(key->key));
            for(String key:keys){if(out.length()>budget)break;if("schema".equals(key)||"trace".equals(key))continue;if(out.length()>0&&out.charAt(out.length()-1)!='\n')out.append('\n');out.append(human(key)).append(": ");Object item=object.opt(key);if(depth<4)describe(item,out,depth+1,budget);else out.append(item instanceof JSONObject?"Structured evidence":item instanceof JSONArray?((JSONArray)item).length()+" records":String.valueOf(item));out.append('\n');}
        }else if(value instanceof JSONArray){JSONArray array=(JSONArray)value;if(array.length()==0){out.append("None");return;}for(int i=0;i<array.length()&&out.length()<=budget;i++){Object item=array.opt(i);if(i>0)out.append(item instanceof JSONObject?"\n":"; ");if(item instanceof JSONObject)out.append(i+1).append(". ");describe(item,out,depth+1,budget);}}
        else if(value instanceof Boolean)out.append((Boolean)value?"Yes":"No");else out.append(String.valueOf(value));
    }
}
