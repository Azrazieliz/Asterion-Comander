package __GENERATED_PACKAGE__;

import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Native view primitives used by independently emitted route programs.
 * Source state ownership, record identity, command authority and atomic
 * persistence remain in the original host and actual native dispatcher. */
final class NativeWorkspace {
    final MainActivity host;
    final boolean wide;
    final int surface,line,text,muted,accent,onAccent;
    final int spacing;
    NativeWorkspace(MainActivity host){
        this.host=host;wide=host.getResources().getConfiguration().screenWidthDp>=600;
        JSONObject plan=host.model.interaction.optJSONObject("actualNativeAndroidPresentation");
        JSONObject colors=plan==null?null:plan.optJSONObject("palette");
        surface=color(colors,"surface",0xff26313b);line=color(colors,"line",0xff52616d);text=color(colors,"text",Color.WHITE);muted=color(colors,"muted",0xffbac6ce);accent=color(colors,"accent",0xff8ad1cb);onAccent=color(colors,"onAccent",0xff15302e);
        spacing=host.editors.dp(plan!=null&&"compact".equals(plan.optString("density"))?9:14);
    }
    static int color(JSONObject m,String k,int fallback){if(m==null)return fallback;try{return Color.parseColor(m.getString(k));}catch(Exception e){return fallback;}}
    TextView title(String value,float size){TextView v=new TextView(host);v.setText(value);v.setTextColor(text);v.setTextSize(size);v.setTypeface(null,Typeface.BOLD);return v;}
    TextView note(String value){TextView v=new TextView(host);v.setText(value);v.setTextSize(15);v.setTextColor(muted);v.setPadding(0,host.editors.dp(4),0,host.editors.dp(5));return v;}
    GradientDrawable background(int fill,int outline,int radius){GradientDrawable b=new GradientDrawable();b.setColor(fill);b.setCornerRadius(host.editors.dp(radius));b.setStroke(host.editors.dp(1),outline);return b;}
    LinearLayout card(String name){LinearLayout c=host.editors.column();c.setPadding(spacing,spacing,spacing,spacing);c.setBackground(background(surface,line,14));if(name!=null&&!name.isBlank())c.addView(title(name,18));return c;}
    void gap(LinearLayout parent){Space spacer=new Space(host);parent.addView(spacer,new LinearLayout.LayoutParams(1,host.editors.dp(9)));}
    void add(LinearLayout parent,View item){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(0,0,0,host.editors.dp(8));parent.addView(item,p);}
    Button action(String label,Runnable run,boolean primary){Button b=host.editors.button(label,run);b.setTextColor(primary?onAccent:text);b.setBackground(background(primary?accent:surface,primary?accent:line,9));b.setPadding(host.editors.dp(12),host.editors.dp(8),host.editors.dp(12),host.editors.dp(8));b.setGravity(Gravity.START|Gravity.CENTER_VERTICAL);return b;}
    Button route(String id,boolean primary){JSONObject row=host.views.get(id);if(row==null)throw new IllegalStateException("Original route unavailable");Button b=action(row.optString("title",id),()->host.navigate(id),primary);b.setContentDescription("Open "+row.optString("title",id));return b;}
    void section(String text){TextView h=title(text,19);h.setPadding(0,host.editors.dp(10),0,host.editors.dp(6));host.body.addView(h);}
    void cards(LinearLayout outer,List<LinearLayout> cards){
        if(!wide){for(LinearLayout item:cards)add(outer,item);return;}
        for(int i=0;i<cards.size();i+=2){LinearLayout row=new LinearLayout(host);row.setOrientation(LinearLayout.HORIZONTAL);row.setGravity(Gravity.TOP);
            for(int j=i;j<Math.min(i+2,cards.size());j++){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(0,-2,1);p.setMargins(0,0,j==i&&j+1<cards.size()?host.editors.dp(8):0,0);row.addView(cards.get(j),p);}
            if(i+1==cards.size())row.addView(new Space(host),new LinearLayout.LayoutParams(0,1,1));add(outer,row);
        }
    }
    void routeCards(String name,String[] routes,boolean primary)throws Exception{
        List<LinearLayout> cards=new ArrayList<>();LinkedHashSet<String> seen=new LinkedHashSet<>(Arrays.asList(routes));
        for(String id:seen){JSONObject row=host.views.get(id);if(row==null)throw new IllegalStateException("Original nested route unavailable");LinearLayout c=card(row.optString("title",id));
            if(row.has("dataBinding"))c.addView(note(host.summarize(host.projection(row))));
            JSONObject command=row.optJSONObject("argumentShape");if(command!=null)c.addView(note("Original typed operation · "+(command.optJSONObject("fields")==null?"source arguments":command.getJSONObject("fields").length()+" named fields")));
            add(c,action("Open "+row.optString("title",id),()->host.navigate(id),primary));cards.add(c);}
        if(!cards.isEmpty()){section(name);cards(host.body,cards);}
    }
    void stateCards(String name,String[] routes)throws Exception{
        List<LinearLayout> cards=new ArrayList<>();for(String id:new LinkedHashSet<>(Arrays.asList(routes))){
            JSONObject row=host.views.get(id);if(row==null)throw new IllegalStateException("Original state route unavailable");LinearLayout c=card(row.getString("title"));Object value=host.projection(row);
            c.addView(title(host.summarize(value),value instanceof Number?27:21));JSONArray columns=row.optJSONArray("recordColumns");
            // Only source-declared scalar projections are previewed. Exact
            // complete fields remain available in the original nested view.
            if(value instanceof Map<?,?>&&columns!=null)for(int i=0;i<Math.min(3,columns.length());i++){JSONObject f=columns.getJSONObject(i);c.addView(note(f.getString("title")+": "+host.summarize(AppModel.get(value,f.getString("path")))));}
            add(c,action("Inspect "+row.getString("title"),()->host.navigate(id),false));cards.add(c);}
        if(!cards.isEmpty()){section(name);cards(host.body,cards);}
    }
    void audience(String audience){host.body.addView(note("Original audience context: "+audience+". These workspace routes do not change app permissions."));}
    JSONObject exactArgumentShape(String command,String path)throws Exception{
        JSONObject shape=host.model.ops.getJSONObject(command);if(path.isEmpty())return shape;if(!path.startsWith("/"))throw new IllegalArgumentException("Invalid original argument projection");
        for(String raw:path.substring(1).split("/",-1)){String field=raw.replace("~1","/").replace("~0","~");if(!"record".equals(shape.getString("kind")))throw new IllegalArgumentException("Original argument projection is not a named record field");shape=shape.getJSONObject("fields").getJSONObject(field);}
        return shape;
    }
    void taskStage(int stage,String name,boolean recurring,String[] commandRoutes,JSONObject route)throws Exception{
        LinearLayout c=card("Dependency group "+stage+" · "+name);if(recurring)c.addView(note("Interdependent source operations. No mandatory order inferred."));else c.addView(note("Related original source dependencies; actions remain separate choices."));
        List<?> receipts=AppModel.array(host.state.get("receipts"));Map<String,Object> latest=receipts.isEmpty()?null:AppModel.record(receipts.get(receipts.size()-1));
        JSONArray transitions=route.optJSONArray("actualOriginalSuggestedTransitions");
        for(String id:commandRoutes){JSONObject target=host.views.get(id);if(target==null)throw new IllegalStateException("Original workflow command route unavailable");String command=target.getString("actualOriginalCommand");
            LinearLayout item=card(target.getString("title"));long count=receipts.stream().filter(r->command.equals(AppModel.record(r).get("operation"))).count();
            item.addView(note(count==0?"No committed receipt yet":count+" committed receipt"+(count==1?"":"s")));add(item,action("Review "+target.getString("title"),()->host.navigate(id),false));
            // Offer exactly the previous source result projections already
            // admitted by the original plan. A receipt must still identify
            // the current state revision; route review does not submit it.
            if(latest!=null&&AppModel.revision(latest)==AppModel.revision(host.state)&&transitions!=null)for(int k=0;k<transitions.length();k++){
                JSONObject edge=transitions.getJSONObject(k),from=host.views.get(edge.getString("from"));if(from==null||!id.equals(edge.getString("to"))||!Objects.equals(from.optString("actualOriginalCommand"),latest.get("operation")))continue;
                JSONArray transfers=edge.optJSONArray("actualResultToArgumentReviewBindings");if(transfers==null||transfers.length()==0)continue;Map<String,Object> values=AppModel.map();boolean valid=true;
                for(int t=0;t<transfers.length();t++){JSONObject binding=transfers.getJSONObject(t);Object value=AppModel.get(latest.get("result"),binding.getString("sourceFieldPath"));if(value==AppModel.MISSING||!AppModel.matches(exactArgumentShape(command,binding.getString("targetArgumentPath")),value)){valid=false;break;}AppModel.put(values,binding.getString("targetArgumentPath"),value);}
                if(valid&&!values.isEmpty()){String pin=host.statePin;add(item,action("Review with latest "+from.getString("title")+" result",()->{if(!Objects.equals(pin,host.statePin)){host.status.setText("Original result revision expired");return;}host.prefillRoute=id;host.prefills=values;host.prefillPin=pin;host.navigate(id);},false));}
            }
            add(c,item);
        }add(host.body,c);
    }
    void recordDetail(JSONObject route,String[] paths,String[] labels,String[] children,String[] related)throws Exception{
        Object value=host.projection(route);if(value==AppModel.MISSING){host.body.addView(note("Original selected record is no longer available."));return;}
        LinearLayout data=card(route.getString("title"));for(int i=0;i<paths.length;i++){data.addView(note(labels[i]));data.addView(title(host.summarize(AppModel.get(value,paths[i])),19));}
        if(paths.length==0)data.addView(note(host.summarize(value)));add(host.body,data);exact(route.getString("title"),value,host.body);
        routeCards("Nested source data",children,false);routeCards("Related operations",Arrays.stream(related).filter(id->!Arrays.asList(children).contains(id)).toArray(String[]::new),false);
        String parent=route.optString("parent");JSONObject collection=host.views.get(parent);if(collection!=null&&host.selections.containsKey(parent))host.prefill(collection,value);
    }
    void valueFocus(JSONObject route,boolean number,String[] children,String[] related)throws Exception{
        Object value=host.projection(route);LinearLayout data=card(route.getString("title"));TextView v=title(host.summarize(value),number?34:22);v.setTextIsSelectable(true);data.addView(v);add(host.body,data);
        if(value instanceof Map<?,?>||value instanceof List<?>)exact("Exact original value",value,host.body);
        routeCards("Nested source data",children,false);routeCards("Related operations",Arrays.stream(related).filter(id->!Arrays.asList(children).contains(id)).toArray(String[]::new),false);
    }
    void collection(JSONObject route,String mode,String[] paths,String[] labels)throws Exception{new SourceCollectionView(host).render(route,mode,paths,labels);}
    void exact(String name,Object value,LinearLayout target)throws Exception{
        LinearLayout block=card(null);Button show=action("View exact "+name,()->{},false);block.addView(show);TextView data=new TextView(host);data.setTextColor(text);data.setTextIsSelectable(true);data.setVisibility(View.GONE);block.addView(data);
        show.setOnClickListener(v->{try{boolean open=data.getVisibility()!=View.VISIBLE;if(open)data.setText(value==AppModel.MISSING?"Not present":AppModel.encode(value));data.setVisibility(open?View.VISIBLE:View.GONE);show.setText((open?"Hide exact ":"View exact ")+name);}catch(Exception e){host.status.setText(host.message(e));}});add(target,block);
    }
    void result(String titleText,Object value,JSONObject shape,LinearLayout target)throws Exception{
        LinearLayout card=card(titleText);if(value instanceof Map<?,?> map&&shape!=null&&shape.optJSONObject("fields")!=null){
            Iterator<String> fields=shape.getJSONObject("fields").keys();while(fields.hasNext()){String k=fields.next();if(!map.containsKey(k))continue;Object field=map.get(k);card.addView(note(AppModel.human(k)));card.addView(title(host.summarize(field),18));}
        }else card.addView(title(host.summarize(value),20));
        add(target,card);exact(titleText,value,target);
    }
    void command(JSONObject route,String name,String mode,String[] fields,String[] next)throws Exception{
        String id=route.getString("id");if(!name.equals(route.getString("actualOriginalCommand")))throw new IllegalStateException("Original command identity changed");
        long revision=AppModel.revision(host.state);String pin=host.statePin;String selected=Objects.equals(host.prefillRoute,id)?host.prefillPin:null;
        JSONObject argShape=host.model.ops.getJSONObject(name),resultShape=host.model.results.getJSONObject(name);
        LinearLayout inputs=card("Operation inputs"),context=host.editors.column(),previewArea=host.editors.column();
        JSONArray bindings=route.optJSONArray("stateContextBindings");LinearLayout current=card("Source context · revision "+revision);
        if(bindings!=null)for(int i=0;i<bindings.length();i++){JSONObject b=bindings.getJSONObject(i);String slot=b.getString("sourceStateSlot");Object v=AppModel.get(host.state.get("data"),b.getString("sourceProjection"));
            current.addView(note((b.optBoolean("read")?"Reads ":"")+(b.optBoolean("write")?"Updates ":"")+AppModel.human(slot)));current.addView(title(host.summarize(v),18));
            String viewRoute=b.optString("viewRoute","");if(host.views.containsKey(viewRoute))add(current,action("Inspect "+AppModel.human(slot),()->host.navigate(viewRoute),false));}
        add(context,current);if(selected!=null)inputs.addView(note("Review the selected source values. Submission is fenced to the selected revision."));
        StateEditors.Editor args=host.editors.makeStructured("Original command inputs",argShape,Objects.equals(host.prefillRoute,id)?host.prefills:AppModel.MISSING,fields,"adaptive-typed-grid".equals(mode));
        inputs.addView(args.view());
        Button preview=action("Preview source result",()->{if(host.busy)return;try{
            Object payload=args.value();Map<String,Object> cmd=AppModel.map("id",UUID.randomUUID().toString(),"operation",name,"expectedRevision",revision,"arguments",payload);
            previewArea.removeAllViews();previewArea.addView(note("Computing a non-persisted source preview…"));
            host.submitWork(()->{try{Map<String,Object> before=host.store.snapshot();if(before==null||!Objects.equals(AppModel.pin(before),pin)||(selected!=null&&!Objects.equals(selected,pin)))throw new IllegalStateException("Original selected or reviewed revision changed; reopen the operation.");
                // The exact source solve is performed against an isolated
                // copy. No database update, receipt or job is produced.
                Map<String,Object> prior=AppModel.record(AppModel.parse(AppModel.encode(before)));Map<String,Object> reply=host.model.solve(prior,cmd);
                Map<String,Object> now=host.store.snapshot();boolean stale=now==null||!Objects.equals(AppModel.pin(now),pin);
                host.main.post(()->{if(host.destroyed)return;host.busy=false;if(!id.equals(host.route)||!previewArea.isAttachedToWindow())return;previewArea.removeAllViews();try{
                    if(stale||!Objects.equals(pin,host.statePin)){previewArea.addView(note("Saved state changed. Reopen this operation to preview the current revision."));return;}
                    previewArea.addView(note("Preview only · original revision "+revision+" · not persisted. Inputs may change; submit only after reviewing the current values."));
                    previewArea.addView(title("Proposed outcome: "+reply.get("status"),19));if(reply.get("error")!=null)previewArea.addView(note(String.valueOf(reply.get("error"))));
                    result("Source result",reply.get("result"),resultShape,previewArea);
                    Map<String,Object> nextState=AppModel.record(reply.get("state"));if(bindings!=null)for(int k=0;k<bindings.length();k++){JSONObject b=bindings.getJSONObject(k);if(b.optBoolean("write"))result("Proposed "+AppModel.human(b.getString("sourceStateSlot")),AppModel.get(nextState.get("data"),b.getString("sourceProjection")),null,previewArea);}
                    exact("reviewed arguments",payload,previewArea);
                }catch(Exception e){host.status.setText(host.message(e));}});
            }catch(Exception failure){host.main.post(()->{if(host.destroyed)return;host.busy=false;host.status.setText(host.message(failure));if(id.equals(host.route)&&previewArea.isAttachedToWindow()){previewArea.removeAllViews();previewArea.addView(note("Preview unavailable: "+host.message(failure)));}});}});
        }catch(Exception error){host.status.setText(host.message(error));}},false);
        add(inputs,preview);
        add(inputs,action(route.getString("title"),()->{try{Object payload=args.value();Map<String,Object> cmd=AppModel.map("id",UUID.randomUUID().toString(),"operation",name,"expectedRevision",revision,"arguments",payload);host.execute(cmd,selected,false);}catch(Exception error){host.status.setText(host.message(error));}},true));
        if(host.async)add(inputs,action("Queue "+route.getString("title"),()->{try{Object payload=args.value();Map<String,Object> cmd=AppModel.map("id",UUID.randomUUID().toString(),"operation",name,"expectedRevision",revision,"arguments",payload);host.execute(cmd,selected,true);}catch(Exception error){host.status.setText(host.message(error));}},false));
        inputs.addView(note("Preview does not commit state. An explicit submission uses the reviewed revision; the original source may reject stale or invalid input."));
        if(wide){LinearLayout columns=new LinearLayout(host);columns.setOrientation(LinearLayout.HORIZONTAL);LinearLayout.LayoutParams a=new LinearLayout.LayoutParams(0,-2,1.3f);a.setMargins(0,0,host.editors.dp(9),0);columns.addView(inputs,a);columns.addView(context,new LinearLayout.LayoutParams(0,-2,1));add(host.body,columns);}else{add(host.body,context);add(host.body,inputs);}
        add(host.body,previewArea);
        if(host.lastResult instanceof Map<?,?> answer){host.body.addView(title("Last actual operation outcome",20));host.body.addView(note(String.valueOf(answer.get("status"))));result("Actual source result",answer.get("result"),resultShape,host.body);}
        routeCards("Related next operations",next,false);
    }
    void initial()throws Exception{
        LinearLayout welcome=card(host.model.interaction.getString("actualOriginalApplicationTitle"));welcome.addView(note("Supply the original initial state. The private application state is created only after you submit it."));
        JSONObject overview=host.views.get(host.model.interaction.getString("initialRoute"));if(overview!=null){JSONArray roles=overview.optJSONArray("stateViews");if(roles!=null)for(int i=0;i<roles.length();i++){JSONObject view=host.views.get(roles.getString(i));if(view!=null)welcome.addView(note(view.getString("title")));}}
        add(host.body,welcome);List<String> fields=new ArrayList<>();host.model.stateShape.getJSONObject("fields").keys().forEachRemaining(fields::add);
        LinearLayout input=card("Initial source state");StateEditors.Editor e=host.editors.makeStructured("Original values",host.model.stateShape,AppModel.MISSING,fields.toArray(String[]::new),false);input.addView(e.view());
        add(input,action("Initialize application state",()->{try{Object initial=e.value();host.submitWork(()->{host.store.initialize(initial);host.main.post(()->{if(!host.destroyed){host.busy=false;host.load(true);}});});}catch(Exception error){host.status.setText(host.message(error));}},true));add(host.body,input);
    }
    void history(JSONObject row)throws Exception{host.body.addView(note("Original committed command receipts and queued work are separate. Review an exact receipt before replay."));host.history(row);}
}
