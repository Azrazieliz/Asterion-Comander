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
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Set;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;

/** Actual owner-reviewed Windows processes and SCM service metadata.
 * No arbitrary process termination, service changes, shell, or command-line data. */
final class WindowsSystemInventoryWorkspace {
  static final String START="/api/v1/phone/windows-system/snapshot",PAGE="/api/v1/phone/windows-system/page";
  interface Rpc {JSONObject request(String path,JSONObject body)throws Exception;}
  private record Row(String name,String status,Long pid,Long started,String display,String startType,
      Long memory,Double cpuCore,Double cpuTotal,Long cpuMs,Long linked,String processName,Long observed){}
  private record Inventory(String ticket,long observed,long duration,Long logical,long processCount,long processPartial,
      boolean servicesAvailable,long serviceCount,long servicePartial,String view,String sort,String query,
      long offset,long matched,Long filterPid,Long filterStarted,Long next,ArrayList<Row> rows){}
  private final Activity owner;
  private final Executor worker;
  private final String scopePin;
  private final BooleanSupplier current;
  private final WindowsTransientObservation.Scope scope;
  private final Rpc rpc;
  private final LinearLayout body,rows;
  private final TextView message;
  private final EditText query;
  private final Button processes,services,sortButton,refreshButton,apply,previous,next;
  private AlertDialog dialog,child;
  private volatile boolean closed;
  private boolean busy;
  private int generation;
  private Inventory shown;
  private String view="processes",sort="cpu",filter="";
  private Long filterPid,filterStarted;
  private final ArrayDeque<Long> prior=new ArrayDeque<>();

  private WindowsSystemInventoryWorkspace(Activity owner,Executor worker,String scopePin,BooleanSupplier current,
      WindowsTransientObservation.Scope scope,Rpc rpc){
    this.owner=owner;this.worker=worker;this.scopePin=scopePin;this.current=current;this.scope=scope;this.rpc=rpc;
    body=DesignSystem.vertical(owner);body.setPadding(dp(18),dp(10),dp(18),dp(10));
    LinearLayout tabs=new LinearLayout(owner);
    processes=button("Processes",()->changeView("processes"));services=button("Services",()->changeView("services"));
    tabs.addView(processes,new LinearLayout.LayoutParams(0,-2,1));tabs.addView(services,new LinearLayout.LayoutParams(0,-2,1));body.addView(tabs);
    message=DesignSystem.text(owner,"Refresh to observe the current Windows system. No process or service is changed.",13,DesignSystem.TEXT,false);
    body.addView(message);
    query=new EditText(owner);query.setSingleLine(true);query.setHint("Filter by name");
    LinearLayout filters=new LinearLayout(owner);filters.addView(query,new LinearLayout.LayoutParams(0,-2,1));
    apply=button("Filter",this::applyFilter);filters.addView(apply);body.addView(filters);
    LinearLayout actions=new LinearLayout(owner);
    sortButton=button("Sort: CPU",this::chooseSort);refreshButton=button("Refresh",this::refresh);
    actions.addView(sortButton,new LinearLayout.LayoutParams(0,-2,1));actions.addView(refreshButton,new LinearLayout.LayoutParams(0,-2,1));body.addView(actions);
    ScrollView scroll=new ScrollView(owner);rows=DesignSystem.vertical(owner);scroll.addView(rows);
    body.addView(scroll,new LinearLayout.LayoutParams(-1,dp(300)));
    LinearLayout nav=new LinearLayout(owner);previous=button("Previous",()->navigate(false));next=button("Next",()->navigate(true));
    nav.addView(previous,new LinearLayout.LayoutParams(0,-2,1));nav.addView(next,new LinearLayout.LayoutParams(0,-2,1));body.addView(nav);
  }
  static WindowsSystemInventoryWorkspace show(Activity owner,Executor worker,String scopePin,BooleanSupplier current,
      WindowsTransientObservation.Scope scope,Rpc rpc){
    if(!scopePin.matches("[a-f0-9]{64}")||!current.getAsBoolean()){scope.close();return null;}
    WindowsSystemInventoryWorkspace workspace=new WindowsSystemInventoryWorkspace(owner,worker,scopePin,current,scope,rpc);
    workspace.open();return workspace;
  }
  void close(){if(dialog!=null&&dialog.isShowing())dialog.dismiss();}
  private int dp(int value){return DesignSystem.dp(owner,value);}
  private Button button(String text,Runnable run){Button b=new Button(owner);b.setAllCaps(false);b.setText(text);b.setOnClickListener(v->run.run());return b;}
  private boolean valid(){return !closed&&!owner.isFinishing()&&!owner.isDestroyed()&&current.getAsBoolean();}
  private void open(){
    dialog=new AlertDialog.Builder(owner).setTitle("Windows processes and services").setView(body).setNegativeButton("Close",null).create();
    dialog.setOnDismissListener(ignored->{closed=true;generation++;if(child!=null)child.dismiss();rows.removeAllViews();shown=null;prior.clear();scope.close();});
    dialog.show();if(dialog.getWindow()!=null)dialog.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
    scope.onRetire(()->owner.runOnUiThread(()->{if(!closed)dialog.dismiss();}));updateActions();refresh();
  }
  private void updateActions(){
    boolean enabled=valid()&&!busy;
    processes.setEnabled(enabled);services.setEnabled(enabled);sortButton.setEnabled(enabled);refreshButton.setEnabled(enabled);apply.setEnabled(enabled);query.setEnabled(enabled);
    previous.setEnabled(enabled&&shown!=null&&!prior.isEmpty());next.setEnabled(enabled&&shown!=null&&shown.next()!=null);
    sortButton.setText("Sort: "+switch(sort){case "cpu"->"CPU";case "memory"->"Memory";case "state"->"State";default->"Name";});
  }
  private void changeView(String target){
    if(!valid()||busy)return;
    view=target;sort=target.equals("processes")?"cpu":"name";filter="";query.setText("");filterPid=null;filterStarted=null;prior.clear();
    showFirst(false);
  }
  private void applyFilter(){
    if(!valid()||busy)return;
    String selected=query.getText().toString();
    if(!validQuery(selected)){query.setError("Filter up to 120 characters");return;}
    filter=selected;filterPid=null;filterStarted=null;prior.clear();showFirst(false);
  }
  private void chooseSort(){
    if(!valid()||busy)return;
    String[] choices=view.equals("processes")?new String[]{"cpu","memory","name"}:new String[]{"name","state"};
    String[] labels=view.equals("processes")?new String[]{"Measured CPU","Resident memory","Name"}:new String[]{"Name","State"};
    child=new AlertDialog.Builder(owner).setTitle("Sort current observation").setItems(labels,(d,i)->{
      if(valid()){sort=choices[i];prior.clear();showFirst(false);}
    }).setNegativeButton("Cancel",null).create();child.show();
  }
  private void refresh(){
    if(!valid()||busy)return;
    filterPid=null;filterStarted=null;prior.clear();showFirst(true);
  }
  private void showFirst(boolean fresh){
    Inventory original=shown;
    if(fresh||original==null){
      shown=null;rows.removeAllViews();
      request(null,0,result->{if(result.offset()!=0)throw new IllegalStateException("Inventory offset changed");show(result);});
    }else{
      request(original.ticket(),0,result->{if(result.offset()!=0)throw new IllegalStateException("Inventory offset changed");show(result);});
    }
  }
  private void navigate(boolean forward){
    Inventory old=shown;if(!valid()||busy||old==null)return;
    Long offset=forward?old.next():prior.peekLast();if(offset==null)return;
    request(old.ticket(),offset,result->{
      if(result.offset()!=offset)throw new IllegalStateException("Inventory page changed");
      if(forward)prior.addLast(old.offset());else prior.removeLast();
      show(result);
    });
  }
  private void linked(Row row,String target){
    if(!valid()||busy||shown==null||row.pid()==null||row.started()==null)return;
    view=target;sort=target.equals("processes")?"cpu":"name";filter="";query.setText("");
    filterPid=row.pid();filterStarted=row.started();prior.clear();showFirst(false);
  }
  private void show(Inventory result){
    shown=result;view=result.view();sort=result.sort();filter=result.query();filterPid=result.filterPid();filterStarted=result.filterStarted();
    String time=new java.text.SimpleDateFormat("HH:mm:ss",java.util.Locale.getDefault()).format(new java.util.Date(result.observed()));
    String serviceCoverage=result.servicesAvailable()?result.serviceCount()+" service records":result.serviceCount()+" partial service records; full SCM inventory unavailable";
    message.setText("Observed "+time+" · "+result.duration()+" ms\n"+
      result.processCount()+" process IDs · "+result.processPartial()+" partial/unavailable metadata observations\n"+
      serviceCoverage+" · "+result.servicePartial()+" partial/unavailable\n"+
      result.matched()+" matching "+result.view()+(filterPid==null?"":" · linked observed PID "+filterPid));
    rows.removeAllViews();
    for(Row row:result.rows()){
      String title=result.view().equals("processes")?(row.name()==null?"Unknown process":row.name())+" · PID "+row.pid():
        row.display()==null?row.name():row.display();
      String subtitle=result.view().equals("processes")?cpu(row)+" · "+memory(row)+" · "+unknown(row.status()):
        unknown(row.status())+" · "+unknown(row.startType())+(row.pid()==null?" · PID unavailable":row.pid()==0?" · No running PID":" · PID "+row.pid());
      Button item=button(title+"\n"+subtitle,()->detail(row,result.view()));rows.addView(item);
    }
    if(result.rows().isEmpty())rows.addView(DesignSystem.text(owner,"No matching records in this observation.",13,DesignSystem.MUTED,false));
  }
  private static String unknown(String value){return value==null?"Unavailable":value;}
  private String memory(Row row){return row.memory()==null?"Memory unavailable":android.text.format.Formatter.formatFileSize(owner,row.memory());}
  private String cpu(Row row){
    if(row.cpuTotal()!=null)return String.format(java.util.Locale.US,"%.2f%% total CPU",row.cpuTotal());
    if(row.cpuCore()!=null)return String.format(java.util.Locale.US,"%.2f%% of one core",row.cpuCore());
    return "CPU unmeasured";
  }
  private void detail(Row row,String mode){
    if(!valid()||busy)return;
    boolean process="processes".equals(mode);
    String start=row.started()==null?"Creation identity unavailable":
      new java.text.SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS",java.util.Locale.getDefault()).format(new java.util.Date(row.started()/1000));
    String text=process?
      "PID: "+row.pid()+"\nObserved start: "+start+"\n"+unknown(row.status())+"\n"+memory(row)+"\n"+cpu(row)+
      (row.cpuMs()==null?"":" over "+row.cpuMs()+" ms")+"\n"+row.linked()+" observed linked services":
      "Service: "+row.name()+"\n"+unknown(row.status())+"\nStart type: "+unknown(row.startType())+
      "\nPID: "+(row.pid()==null?"Unavailable":row.pid())+"\nLinked process: "+unknown(row.processName())+
      (row.started()==null?"":" · observed start "+start);
    AlertDialog.Builder builder=new AlertDialog.Builder(owner).setTitle(process?unknown(row.name()):unknown(row.display()==null?row.name():row.display()))
      .setMessage(text+"\n\nRead-only original observation. This does not terminate a process or change a service.").setNegativeButton("Close",null);
    if(row.pid()!=null&&row.started()!=null&&(!process||row.linked()!=null&&row.linked()>0))
      builder.setPositiveButton(process?"Show linked services":"Show observed process",(d,w)->linked(row,process?"services":"processes"));
    child=builder.create();child.show();if(child.getWindow()!=null)child.getWindow().addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE);
  }
  private interface Delivery {void accept(Inventory row)throws Exception;}
  private void request(String ticket,long offset,Delivery delivered){
    if(!valid()||busy)return;
    final String requestedView=view,requestedSort=sort,requestedQuery=filter;
    final Long requestedPid=ticket==null?null:filterPid,requestedStarted=ticket==null?null:filterStarted;
    String path=ticket==null?START:PAGE;
    JSONObject body;
    try{
      body=new JSONObject().put("scope_pin",scopePin).put("view",requestedView).put("sort",requestedSort).put("query",requestedQuery);
      if(ticket!=null)body.put("snapshot",ticket).put("offset",offset).put("pid",requestedPid==null?JSONObject.NULL:requestedPid)
        .put("started_us",requestedStarted==null?JSONObject.NULL:requestedStarted);
      if(!validRequest(path,body))throw new IllegalStateException("Invalid inventory page request");
    }catch(Exception invalid){unavailable();return;}
    busy=true;int id=++generation;updateActions();message.setText(ticket==null?"Observing actual Windows process and service state…":"Reading original retained observation…");
    try{worker.execute(()->{
      try{
        if(!valid())throw new SecurityException("Original inventory authority changed");
        Inventory result=decode(rpc.request(path,body));
        if(ticket!=null&&!ticket.equals(result.ticket())||!requestedView.equals(result.view())||!requestedSort.equals(result.sort())||
          !requestedQuery.equals(result.query())||!java.util.Objects.equals(requestedPid,result.filterPid())||
          !java.util.Objects.equals(requestedStarted,result.filterStarted()))throw new IllegalStateException("Different observation");
        owner.runOnUiThread(()->{if(valid()&&id==generation){busy=false;try{delivered.accept(result);updateActions();}catch(Exception e){unavailable();}}});
      }catch(Exception error){owner.runOnUiThread(()->{if(valid()&&id==generation)unavailable();});}
    });}catch(Exception error){unavailable();}
  }
  private void unavailable(){busy=false;shown=null;prior.clear();rows.removeAllViews();message.setText("Original Windows inventory unavailable or expired. Refresh to obtain a new observation.");updateActions();}
  private static boolean integer(Object value){return value instanceof Integer||value instanceof Long;}
  private static boolean validQuery(String text){return text!=null&&text.length()<=120&&text.codePoints().noneMatch(c->c==0||c>=0xd800&&c<=0xdfff);}
  private static boolean validSort(String view,String sort){return "processes".equals(view)?Set.of("cpu","memory","name").contains(sort):"services".equals(view)&&Set.of("name","state").contains(sort);}
  static boolean validRequest(String path,JSONObject body){
    if(body==null||!(body.opt("scope_pin") instanceof String pin)||!pin.matches("[a-f0-9]{64}")||
      !(body.opt("view") instanceof String view)||!(body.opt("sort") instanceof String sort)||!validSort(view,sort)||
      !(body.opt("query") instanceof String q)||!validQuery(q))return false;
    if(START.equals(path))return body.length()==4;
    Object pid=body.opt("pid"),started=body.opt("started_us"),offset=body.opt("offset");
    return PAGE.equals(path)&&body.length()==8&&body.opt("snapshot") instanceof String id&&id.matches("[a-f0-9]{32}")&&
      integer(offset)&&((Number)offset).longValue()>=0&&((Number)offset).longValue()<=Integer.MAX_VALUE&&
      (pid==JSONObject.NULL&&started==JSONObject.NULL||integer(pid)&&integer(started)&&
      ((Number)pid).longValue()>=0&&((Number)pid).longValue()<=0xffffffffL&&((Number)started).longValue()>=0&&((Number)started).longValue()<=((1L<<53)-1));
  }
  private static Long number(JSONObject row,String name,boolean nullable)throws Exception{
    if(!row.has(name))throw new IllegalStateException("Missing original observation");
    Object value=row.opt(name);if(nullable&&value==JSONObject.NULL)return null;
    if(!integer(value)||((Number)value).longValue()<0||((Number)value).longValue()>((1L<<53)-1))throw new IllegalStateException("Invalid observation number");
    return ((Number)value).longValue();
  }
  private static Double measured(JSONObject row,String name)throws Exception{
    if(!row.has(name))throw new IllegalStateException("Missing CPU observation");
    Object value=row.opt(name);if(value==JSONObject.NULL)return null;
    if(!(value instanceof Number n)||!Double.isFinite(n.doubleValue())||n.doubleValue()<0)throw new IllegalStateException("Invalid measured CPU");
    return n.doubleValue();
  }
  private static String text(JSONObject row,String name,boolean nullable)throws Exception{
    if(!row.has(name))throw new IllegalStateException("Missing observation text");
    Object value=row.opt(name);if(nullable&&value==JSONObject.NULL)return null;
    if(!(value instanceof String text)||text.isEmpty()||text.length()>1024||text.codePoints().anyMatch(c->c==0||c>=0xd800&&c<=0xdfff))
      throw new IllegalStateException("Invalid observation text");
    return text;
  }
  private static Inventory decode(JSONObject row)throws Exception{
    if(row.length()!=19||!Boolean.TRUE.equals(row.opt("read_only"))||
      !(row.opt("services_available") instanceof Boolean available)||
      !(row.opt("snapshot") instanceof String ticket)||!ticket.matches("[a-f0-9]{32}")||
      !(row.opt("view") instanceof String view)||!(row.opt("sort") instanceof String sort)||!validSort(view,sort)||
      !(row.opt("query") instanceof String query)||!validQuery(query))throw new IllegalStateException("Invalid system inventory");
    long offset=number(row,"offset",false),matched=number(row,"matched",false);
    Long next=number(row,"next",true),pid=number(row,"pid",true),started=number(row,"started_us",true),logical=number(row,"logical_cpus",true);
    JSONArray items=row.getJSONArray("items");
    if(items.length()>20||offset+items.length()>matched||next!=null&&(next!=offset+items.length()||next>=matched)||
      next==null&&offset+items.length()!=matched||(pid==null)!=(started==null)||pid!=null&&pid>0xffffffffL||logical!=null&&logical<1)
      throw new IllegalStateException("Invalid inventory page extent");
    ArrayList<Row> values=new ArrayList<>();
    for(int i=0;i<items.length();i++){
      JSONObject item=items.getJSONObject(i);
      if("processes".equals(view)){
        if(item.length()!=9)throw new IllegalStateException("Invalid process observation");
        Long actualPid=number(item,"pid",false),identity=number(item,"started_us",true),cpuMs=number(item,"cpu_sample_ms",true);
        Double core=measured(item,"cpu_core_percent"),total=measured(item,"cpu_total_percent");
        if(actualPid>0xffffffffL||(core==null)!=(cpuMs==null)||total!=null&&(core==null||logical==null)||
          pid!=null&&(!pid.equals(actualPid)||!started.equals(identity)))throw new IllegalStateException("Invalid process identity");
        values.add(new Row(text(item,"name",true),text(item,"status",true),actualPid,identity,null,null,number(item,"memory",true),
          core,total,cpuMs,number(item,"linked_service_count",false),null,null));
      }else{
        if(item.length()!=8)throw new IllegalStateException("Invalid service observation");
        Long actualPid=number(item,"pid",true),identity=number(item,"process_started_us",true);
        String processName=text(item,"process_name",true);
        if(actualPid!=null&&actualPid>0xffffffffL||identity!=null&&(actualPid==null||actualPid==0)||
          processName!=null&&identity==null||pid!=null&&(!pid.equals(actualPid)||!started.equals(identity)))
          throw new IllegalStateException("Invalid service association");
        values.add(new Row(text(item,"name",false),text(item,"status",true),actualPid,identity,text(item,"display_name",true),
          text(item,"start_type",true),null,null,null,null,null,processName,number(item,"observed_ms",false)));
      }
    }
    return new Inventory(ticket,number(row,"observed_ms",false),number(row,"duration_ms",false),logical,
      number(row,"process_count",false),number(row,"process_unavailable",false),available,number(row,"service_count",false),
      number(row,"service_unavailable",false),view,sort,query,offset,matched,pid,started,next,values);
  }
}
