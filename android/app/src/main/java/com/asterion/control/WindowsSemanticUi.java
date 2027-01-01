package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** A contextual Windows UIA source/operation view. It never simulates
 * accessibility from pixels, creates a shell, or falls back to coordinates. */
final class WindowsSemanticUi {
  private static final String OBSERVE="/api/v1/phone/windows-ui/observe";
  private static final String ACT="/api/v1/phone/windows-ui/action";
  private static final Set<String> ACTIONS=Set.of("focus","invoke","toggle","set_value");
  interface Rpc { JSONObject request(String method,String path,JSONObject body)throws Exception; }
  private record Node(String ticket,String name,String automationId,String type,boolean children,
                      boolean enabled,boolean offscreen,boolean password,ArrayList<String> actions){}
  private final Activity owner;
  private final Executor worker;
  private final BooleanSupplier currentRead,canAct;
  private final Rpc rpc;
  private final LinearLayout body,rows;
  private final TextView message;
  private final Button root,more,back,discuss;
  private WindowsTransientObservation.Scope observationScope;
  private JSONObject observedPage;
  private long observedAt;
  private final ArrayList<String> ancestors=new ArrayList<>();
  private AlertDialog dialog;
  private Node parent;
  private String after;
  private boolean busy;
  private volatile boolean closed;
  private int generation;
  private WindowsSemanticUi(Activity owner,Executor worker,BooleanSupplier currentRead,BooleanSupplier canAct,Rpc rpc){
    this.owner=owner;this.worker=worker;this.currentRead=currentRead;this.canAct=canAct;this.rpc=rpc;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(8));
    message=DesignSystem.text(owner,"Reading actual Windows foreground controls…",14,DesignSystem.TEXT,false);
    message.setTextIsSelectable(true);body.addView(message);
    LinearLayout nav=new LinearLayout(owner);
    root=button("Foreground",()->{ancestors.clear();observe(null,null);});
    back=button("Up",()->{if(!ancestors.isEmpty())observe(ancestors.remove(ancestors.size()-1),null);});
    more=button("More",()->{if(parent!=null&&after!=null)observe(parent.ticket,after);});
    nav.addView(root,new LinearLayout.LayoutParams(0,-2,1));nav.addView(back,new LinearLayout.LayoutParams(0,-2,1));
    nav.addView(more,new LinearLayout.LayoutParams(0,-2,1));body.addView(nav);
    discuss=button("Discuss this page privately",this::discuss);body.addView(discuss);
    ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);
    body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(360)));
  }
  static void show(Activity owner,Executor worker,BooleanSupplier currentRead,BooleanSupplier canAct,Rpc rpc){
    if(currentRead.getAsBoolean())new WindowsSemanticUi(owner,worker,currentRead,canAct,rpc).open();
  }
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){
    Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;
  }
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&currentRead.getAsBoolean();}
  private void open(){
    dialog=new AlertDialog.Builder(owner).setTitle("Inspect Windows controls").setView(body)
      .setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;retireObservation();});
    dialog.show();observe(null,null);
  }
  private void controls(){
    root.setEnabled(!busy);back.setEnabled(!busy&&!ancestors.isEmpty());more.setEnabled(!busy&&after!=null&&parent!=null);
    discuss.setEnabled(!busy&&observedPage!=null&&observationScope!=null&&observationScope.current());
  }
  private static boolean flag(JSONObject row,String name)throws Exception{
    if(!(row.get(name) instanceof Boolean))throw new IllegalStateException("Invalid semantic flag");
    return row.getBoolean(name);
  }
  private static Node node(JSONObject row)throws Exception{
    String ticket=row.getString("ticket"),name=row.getString("name"),automation=row.getString("automation_id"),type=row.getString("control_type");
    if(!ticket.matches("[a-f0-9]{32}")||name.length()>2048||automation.length()>2048||type.isBlank())
      throw new IllegalStateException("Invalid Windows semantic identity");
    boolean enabled=flag(row,"enabled"),offscreen=flag(row,"offscreen"),password=flag(row,"password"),children=flag(row,"children");
    JSONArray supported=row.getJSONArray("actions");ArrayList<String> actions=new ArrayList<>();
    for(int i=0;i<supported.length();i++){
      String action=supported.getString(i);
      if(!ACTIONS.contains(action)||actions.contains(action))throw new IllegalStateException("Invalid semantic action");
      actions.add(action);
    }
    if((!enabled||offscreen||password)&&!actions.isEmpty()||password&&(!name.isEmpty()||!automation.isEmpty()))
      throw new IllegalStateException("Protected or unavailable semantic control");
    return new Node(ticket,name,automation,type,children,enabled,offscreen,password,actions);
  }
  private static String label(Node n){
    String type=n.type.replace("ControlType.","");
    String name=n.password?"Protected field":!n.name.isBlank()?n.name:!n.automationId.isBlank()?n.automationId:"Unnamed control";
    return (n.children?"▸ ":"")+name+" · "+type+(n.offscreen?" · offscreen":!n.enabled?" · disabled":"");
  }
  private interface Receive { void accept(JSONObject data)throws Exception; }
  private void request(String path,JSONObject data,boolean mutation,Receive accepted){
    if(!valid()||busy||mutation&&!canAct.getAsBoolean())return;
    busy=true;controls();int issued=++generation;
    try{worker.execute(()->{
      try{
        if(!currentRead.getAsBoolean()||mutation&&!canAct.getAsBoolean())throw new SecurityException("Original Windows authority changed");
        JSONObject result=rpc.request("POST",path,data);
        owner.runOnUiThread(()->{
          if(!valid()||issued!=generation)return;
          busy=false;
          try{accepted.accept(result);}catch(Exception invalid){unknown();}
          controls();
        });
      }catch(Exception e){owner.runOnUiThread(()->{if(valid()&&issued==generation)unknown();});}
    });}catch(Exception e){unknown();}
  }
  private void retireObservation(){
    observedPage=null;observedAt=0;if(observationScope!=null){observationScope.close();observationScope=null;}
  }
  private void discuss(){
    if(!valid()||busy||observedPage==null||observationScope==null||!observationScope.current())return;
    JSONObject exact=observedPage;WindowsTransientObservation.Scope scope=observationScope;long time=observedAt;
    new AlertDialog.Builder(owner).setTitle("Discuss this Windows page privately?")
      .setMessage("Use this exact observed accessibility page as historical evidence in a private Control conversation. Names and relationships remain in this process only. No desktop action, screen stream, file operation, history, learning or export is authorized.")
      .setPositiveButton("Open private conversation",(d,w)->{
        if(!valid()||busy||exact!=observedPage||scope!=observationScope||!scope.current())return;
        WindowsTransientObservation source=null;
        try{
          source=WindowsTransientObservation.capture(scope,exact,time);String id=source.offer();
          if(id.isEmpty())throw new IllegalStateException("Original observation unavailable");
          observationScope=null;observedPage=null;owner.startActivity(new android.content.Intent(owner,AssistantActivity.class).putExtra(WindowsTransientObservation.EXTRA,id).putExtra(AssistantActivity.FROM_LAUNCHER,true));
          if(dialog!=null)dialog.dismiss();
        }catch(Exception unavailable){if(source!=null)source.close();unknown();}
      }).setNegativeButton("Cancel",null).show();
  }
  private void unknown(){
    retireObservation();
    busy=false;parent=null;after=null;ancestors.clear();rows.removeAllViews();
    message.setText("Windows semantic control unavailable or changed. Inspect the current foreground again. No action was replayed.");
    controls();
  }
  private void observe(String ticket,String cursor){
    if(!valid()||busy)return;
    try{
      retireObservation();
      WindowsTransientObservation.Scope scope=new WindowsTransientObservation.Scope(owner);
      observationScope=scope;
      JSONObject query=new JSONObject();
      if(ticket!=null)query.put("ticket",ticket);
      if(cursor!=null)query.put("after",cursor);
      rows.removeAllViews();parent=null;after=null;message.setText("Reading exact foreground accessibility controls…");
      request(OBSERVE,query,false,result->{
        if(!Boolean.TRUE.equals(result.get("ok"))||!"windows_ui_automation_control_view".equals(result.get("source"))||
           !Boolean.FALSE.equals(result.get("pixel_fallback_used"))||
           !Boolean.TRUE.equals(result.getJSONObject("window").get("foreground_bound")))
          throw new IllegalStateException("Windows native semantics unavailable");
        Node selected=node(result.getJSONObject("parent"));
        JSONArray children=result.getJSONArray("children");
        if(children.length()>16)throw new IllegalStateException("Windows semantic page invalid");
        HashSet<String> ids=new HashSet<>();ids.add(selected.ticket);
        ArrayList<Node> nodes=new ArrayList<>();
        for(int i=0;i<children.length();i++){
          Node item=node(children.getJSONObject(i));
          if(!ids.add(item.ticket))throw new IllegalStateException("Duplicate semantic identity");
          nodes.add(item);
        }
        String next=result.isNull("next_after")?null:result.getString("next_after");
        if(next!=null&&(nodes.isEmpty()||!next.equals(nodes.get(nodes.size()-1).ticket)))throw new IllegalStateException("Invalid semantic cursor");
        parent=selected;after=next;
        if(observationScope==scope&&scope.current()){observedPage=new JSONObject(result.toString());observedAt=System.currentTimeMillis();}
        message.setText("Actual Windows foreground: "+label(selected)+
          "\nObserve a child or explicitly select one supported action.");
        rows.addView(button("Selected control: "+label(selected),()->choose(selected)));
        for(Node item:nodes)rows.addView(button(label(item),()->choose(item)));
        if(nodes.isEmpty())rows.addView(DesignSystem.text(owner,"No accessible child controls on this page.",12,DesignSystem.MUTED,false));
      });
    }catch(Exception e){unknown();}
  }
  private void choose(Node selected){
    if(!valid()||busy||parent==null)return;
    ArrayList<String> choices=new ArrayList<>(),operations=new ArrayList<>();
    if(selected.children&&!selected.ticket.equals(parent.ticket)){choices.add("Inspect child controls");operations.add("inspect");}
    if(canAct.getAsBoolean()){
      for(String action:selected.actions){
        choices.add(switch(action){case "focus"->"Focus control";case "invoke"->"Invoke control";
          case "toggle"->"Toggle control";default->"Set exact text value";});
        operations.add(action);
      }
    }
    if(choices.isEmpty()){message.setText(label(selected)+"\nNo observed action is available.");return;}
    new AlertDialog.Builder(owner).setTitle(label(selected)).setItems(choices.toArray(new String[0]),(d,i)->{
      if(!valid()||busy)return;
      String action=operations.get(i);
      if("inspect".equals(action)){ancestors.add(parent.ticket);observe(selected.ticket,null);return;}
      if(!canAct.getAsBoolean())return;
      if("set_value".equals(action)){
        EditText text=new EditText(owner);text.setSingleLine(false);text.setHint("Exact replacement value");
        new AlertDialog.Builder(owner).setTitle("Set selected Windows control value?").setView(text)
          .setMessage(label(selected)+"\nThis replaces the selected editable value, not clipboard text.")
          .setPositiveButton("Set value",(edit,w)->confirm(selected,action,text.getText().toString()))
          .setNegativeButton("Cancel",null).show();
      }else confirm(selected,action,null);
    }).setNegativeButton("Close",null).show();
  }
  private void confirm(Node selected,String action,String value){
    if(!valid()||busy||!canAct.getAsBoolean()||!selected.actions.contains(action))return;
    if(value!=null&&value.codePointCount(0,value.length())>131072)return;
    new AlertDialog.Builder(owner).setTitle("Apply one Windows semantic action?")
      .setMessage(label(selected)+"\n\n"+action.replace('_',' ')+" on this exact observed foreground control. No automatic retry or coordinate fallback.")
      .setPositiveButton("Apply",(d,w)->{
        if(!valid()||busy||!canAct.getAsBoolean())return;
        try{
          JSONObject body=new JSONObject().put("ticket",selected.ticket).put("action",action);
          if(value!=null)body.put("value",value);
          retireObservation();parent=null;after=null;ancestors.clear();rows.removeAllViews();message.setText("Submitting exact semantic action…");
          request(ACT,body,true,result->{
            if(!Boolean.TRUE.equals(result.get("submitted"))||!Boolean.TRUE.equals(result.get("ok"))||
               !"windows_ui_automation".equals(result.get("source"))||
               !Boolean.FALSE.equals(result.get("pixel_fallback_used"))||
               !(result.get("effect_verified") instanceof Boolean))
              throw new IllegalStateException("Windows semantic effect unavailable");
            message.setText(result.getBoolean("effect_verified")?
              "Windows UI Automation observed the requested control state. Inspect foreground for the current controls.":
              "Windows UI Automation submitted the selected pattern. Application effect was not independently verified. Inspect foreground.");
          });
        }catch(Exception e){unknown();}
      }).setNegativeButton("Cancel",null).show();
  }
}
