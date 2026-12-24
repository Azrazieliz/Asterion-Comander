// Reusable interface lowering for generated typed resource-state plans.
package __PACKAGE__;
import android.app.*;
import android.content.*;
import android.os.*;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.text.InputType;
import android.view.*;
import android.widget.*;
import org.json.*;

public final class MainActivity extends Activity {
    private static final String TITLE=__TITLE__, PLAN_TEXT=__PLAN__;
    private JSONObject plan,latest;
    private int accent,background=0xfff3f5f9,ink=0xff15243b,muted=0xff58667a;
    private final Handler main=new Handler(Looper.getMainLooper());
    private ResourceService.Local service;
    private boolean connected,visible,historyMode,reading;
    private LinearLayout groupArea;
    private TextView status,summary;
    private final ServiceConnection connection=new ServiceConnection(){
        @Override public void onServiceConnected(ComponentName name,IBinder binder){service=(ResourceService.Local)binder;connected=true;poll.run();}
        @Override public void onServiceDisconnected(ComponentName name){connected=false;service=null;reading=false;}
    };
    private final Runnable poll=new Runnable(){@Override public void run(){
        if(!visible)return;
        if(connected&&!reading){
            reading=true;service.snapshot(result->{reading=false;if(!visible)return;latest=result;render();});
        }
        main.removeCallbacks(this);main.postDelayed(this,850);
    }};
    @Override public void onCreate(Bundle state){
        super.onCreate(state);try{plan=new JSONObject(PLAN_TEXT);accent=Color.parseColor(plan.getJSONObject("visual").getString("accent"));}catch(Exception e){throw new IllegalStateException(e);}
        getWindow().setStatusBarColor(background);getWindow().setNavigationBarColor(background);getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR|View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        LinearLayout shell=column();shell.setBackgroundColor(background);shell.setPadding(dp(18),dp(16),dp(18),dp(8));setContentView(shell);
        shell.addView(text("BACKGROUND WORKSPACE",12,accent,true));
        TextView header=text(TITLE,30,ink,true);header.setPadding(0,dp(6),0,dp(4));shell.addView(header);
        summary=text("Reading durable state…",14,muted,false);shell.addView(summary);
        LinearLayout tabs=row();tabs.setPadding(0,dp(12),0,dp(8));Button board=button("Workspace",false,()->{historyMode=false;render();});Button history=button("Event history",false,()->{historyMode=true;render();});
        tabs.addView(board,new LinearLayout.LayoutParams(0,dp(48),1));tabs.addView(history,new LinearLayout.LayoutParams(0,dp(48),1));shell.addView(tabs);
        LinearLayout tools=row();Button add=button(plan.optJSONObject("createAction").optString("label","New"),true,this::newWork);Button recover=button("Recover queued",false,()->command("recover",null,null));
        tools.addView(add,new LinearLayout.LayoutParams(0,dp(52),1));tools.addView(recover,new LinearLayout.LayoutParams(0,dp(52),1));shell.addView(tools);
        status=text("",13,muted,false);status.setPadding(0,dp(6),0,dp(8));shell.addView(status);
        ScrollView scroll=new ScrollView(this);scroll.setFillViewport(true);groupArea=column();scroll.addView(groupArea);shell.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        render();
    }
    @Override protected void onStart(){super.onStart();visible=true;bindService(new Intent(this,ResourceService.class),connection,BIND_AUTO_CREATE);}
    @Override protected void onStop(){visible=false;main.removeCallbacks(poll);if(connected){unbindService(connection);connected=false;}else{try{unbindService(connection);}catch(IllegalArgumentException ignored){}}service=null;reading=false;super.onStop();}
    private int dp(float v){return Math.round(v*getResources().getDisplayMetrics().density);}
    private LinearLayout column(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.VERTICAL);return l;}
    private LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setOrientation(LinearLayout.HORIZONTAL);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
    private GradientDrawable fill(int color,int border){GradientDrawable d=new GradientDrawable();d.setColor(color);d.setCornerRadius(dp(14));if(border!=0)d.setStroke(dp(1),border);return d;}
    private TextView text(String value,int sp,int color,boolean bold){TextView t=new TextView(this);t.setText(value);t.setTextSize(sp);t.setTextColor(color);if(bold)t.setTypeface(Typeface.DEFAULT,Typeface.BOLD);return t;}
    private Button button(String label,boolean primary,Runnable action){Button b=new Button(this);b.setText(label);b.setAllCaps(false);b.setTextColor(primary?Color.WHITE:accent);b.setBackground(fill(primary?accent:Color.WHITE,primary?0:0xffd5deeb));b.setMinHeight(dp(48));b.setOnClickListener(v->action.run());return b;}
    private void addCard(LinearLayout card){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(0,dp(5),0,dp(7));groupArea.addView(card,p);}
    private LinearLayout card(){LinearLayout c=column();c.setPadding(dp(15),dp(14),dp(15),dp(14));c.setBackground(fill(Color.WHITE,0xffdce3ed));return c;}
    private void command(String action,String key,String address){
        Intent i=new Intent(this,ResourceService.class).putExtra("action",action);
        if(key!=null)i.putExtra("key",key);if(address!=null)i.putExtra("address",address);
        try{startForegroundService(i);status.setText("Request submitted. Waiting for observed state.");}
        catch(Exception e){status.setText("Unable to start background work: "+e.getMessage());}
    }
    private void newWork(){
        LinearLayout body=column();body.setPadding(dp(22),dp(10),dp(22),dp(10));EditText source=null,destination=null;
        JSONArray fields=plan.optJSONArray("inputControls");
        for(int i=0;i<fields.length();i++){
            JSONObject field=fields.optJSONObject(i);body.addView(text(field.optString("label"),14,ink,true));
            EditText input=new EditText(this);input.setSingleLine(true);input.setHint(field.optString("hint"));
            if("http-address".equals(field.optString("kind"))){input.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_URI);source=input;}
            else if("local-filename".equals(field.optString("kind")))destination=input;
            body.addView(input,new LinearLayout.LayoutParams(-1,dp(56)));
        }
        final EditText url=source,name=destination;if(url==null||name==null){status.setText("Required source controls unavailable");return;}
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(plan.optJSONObject("createAction").optString("label")).setView(body)
          .setNegativeButton("Cancel",null).setPositiveButton("Start",null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(b->{
            String address=url.getText().toString().trim(),key=name.getText().toString().trim();
            if(address.isEmpty()){url.setError("Source address required");return;}if(key.isEmpty()){name.setError("File name required");return;}
            command("enqueue",key,address);dialog.dismiss();
        }));dialog.show();
    }
    private void render(){
        groupArea.removeAllViews();
        JSONObject snapshot=latest==null?null:latest.optJSONObject("snapshot");
        JSONArray records=snapshot==null?new JSONArray():snapshot.optJSONArray("records");
        if(records==null)records=new JSONArray();
        summary.setText(connected?records.length()+" tracked "+plan.optString("entity")+" records · local journal":"Opening local journal…");
        if(latest!=null&&!latest.optString("issue").isEmpty())status.setText(latest.optString("issue"));
        else if(connected)status.setText("Local results · requests start only on your action");
        if(historyMode){
            JSONArray events=snapshot==null?null:snapshot.optJSONArray("history");
            if(events==null||events.length()==0){LinearLayout c=card();c.addView(text("No recorded events",16,ink,true));addCard(c);return;}
            for(int i=events.length()-1;i>=0;i--){
                JSONObject event=events.optJSONObject(i);if(event==null)continue;LinearLayout c=card();
                c.addView(text(event.optString("id")+" · "+event.optString("kind"),16,ink,true));
                c.addView(text(event.optString("before","New")+" → "+event.optString("after")+" · "+(event.optBoolean("accepted")?"Applied":"Not applied"),13,muted,false));addCard(c);
            }return;
        }
        JSONArray groups=plan.optJSONArray("stateViews");
        for(int i=0;i<groups.length();i++){
            JSONObject state=groups.optJSONObject(i);String id=state.optString("state");int count=0;
            for(int j=0;j<records.length();j++)if(id.equals(records.optJSONObject(j).optString("state")))count++;
            TextView label=text(state.optString("label")+"  "+count,17,ink,true);label.setPadding(0,dp(14),0,dp(4));groupArea.addView(label);
            for(int j=0;j<records.length();j++){
                JSONObject r=records.optJSONObject(j);if(!id.equals(r.optString("state")))continue;
                String key=r.optString("id");LinearLayout c=card();c.addView(text(key,17,ink,true));
                c.addView(text("Revision "+r.optLong("revision")+" · "+state.optString("label"),13,muted,false));
                if("observed-indeterminate".equals(state.optString("progress"))){ProgressBar progress=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);progress.setIndeterminate(true);progress.setContentDescription("Resource processing");c.addView(progress,new LinearLayout.LayoutParams(-1,dp(10)));}
                JSONArray actions=state.optJSONArray("actions");
                for(int k=0;k<actions.length();k++){
                    JSONObject action=actions.optJSONObject(k);String binding=action.optString("binding");
                    Button button=button(action.optString("label"),"retry".equals(binding),()->command(binding,key,null));c.addView(button,new LinearLayout.LayoutParams(-1,dp(48)));
                }
                addCard(c);
            }
            if(count==0){TextView empty=text("No "+state.optString("label").toLowerCase(java.util.Locale.ROOT)+" work",13,muted,false);empty.setPadding(dp(8),dp(5),0,dp(9));groupArea.addView(empty);}
        }
    }
}
