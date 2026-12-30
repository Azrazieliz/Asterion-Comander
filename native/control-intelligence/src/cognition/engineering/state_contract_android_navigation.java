package __GENERATED_PACKAGE__;

import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/** Native navigation and composition based on actual original route graph.
 * The shell is shared; primary surfaces, contextual navigation and grouping
 * are derived from independently generated source state/workflow identities. */
final class SourceNavigation {
    private final MainActivity host;
    private LinearLayout rail,trail,content;
    private final boolean wide;
    SourceNavigation(MainActivity host){this.host=host;wide=host.getResources().getConfiguration().screenWidthDp>=600;}
    LinearLayout build(){
        NativeWorkspace ui=new NativeWorkspace(host);LinearLayout root=host.editors.column();JSONObject p=host.model.interaction.optJSONObject("actualNativeAndroidPresentation");JSONObject palette=p==null?null:p.optJSONObject("palette");root.setBackgroundColor(NativeWorkspace.color(palette,"background",0xff111820));root.setPadding(host.editors.dp(16),host.editors.dp(12),host.editors.dp(16),host.editors.dp(8));
        host.heading=new TextView(host);host.heading.setTextSize(27);host.heading.setTextColor(ui.text);host.heading.setTypeface(null,Typeface.BOLD);root.addView(host.heading);
        host.status=new TextView(host);host.status.setTextColor(ui.muted);host.status.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);root.addView(host.status);
        LinearLayout middle=new LinearLayout(host);middle.setOrientation(wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);
        rail=new LinearLayout(host);rail.setOrientation(wide?LinearLayout.VERTICAL:LinearLayout.HORIZONTAL);rail.setPadding(0,host.editors.dp(8),host.editors.dp(8),host.editors.dp(8));
        if(wide){ScrollView nav=new ScrollView(host);nav.addView(rail);middle.addView(nav,new LinearLayout.LayoutParams(host.editors.dp(190),-1));}
        else {HorizontalScrollView nav=new HorizontalScrollView(host);nav.setHorizontalScrollBarEnabled(false);nav.addView(rail);middle.addView(nav,new LinearLayout.LayoutParams(-1,-2));}
        content=host.editors.column();middle.addView(content,wide?new LinearLayout.LayoutParams(0,-1,1):new LinearLayout.LayoutParams(-1,0,1));
        trail=new LinearLayout(host);trail.setOrientation(LinearLayout.HORIZONTAL);HorizontalScrollView crumb=new HorizontalScrollView(host);crumb.setHorizontalScrollBarEnabled(false);crumb.addView(trail);content.addView(crumb);
        ScrollView scroll=new ScrollView(host);host.body=host.editors.column();scroll.addView(host.body);content.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));root.addView(middle,new LinearLayout.LayoutParams(-1,0,1));return root;
    }
    void update(String current,boolean initialized)throws Exception{
        rail.removeAllViews();trail.removeAllViews();if(!initialized)return;
        JSONObject plan=host.model.interaction;NativeWorkspace ui=new NativeWorkspace(host);LinkedHashSet<String> added=new LinkedHashSet<>();
        navGroup(ui,"Workspace",List.of(plan.getString("initialRoute")),current,added);
        for(String field:List.of("actualOriginalTaskWorkflowRoutes","navigationRootRoutes","actualOriginalActorWorkspaceRoutes")){
            JSONArray values=plan.optJSONArray(field);List<String> ids=new ArrayList<>();if(values!=null)for(int i=0;i<values.length();i++)ids.add(values.getString(i));
            navGroup(ui,field.equals("actualOriginalTaskWorkflowRoutes")?"Task flows":field.equals("navigationRootRoutes")?"Resources":"Audience workspaces",ids,current,added);
        }
        navGroup(ui,"Activity",List.of(plan.getString("historyRoute")),current,added);
        List<String> chain=new ArrayList<>();String id=current;Set<String> seen=new HashSet<>();while(id!=null&&seen.add(id)&&host.views.containsKey(id)){chain.add(id);JSONObject row=host.views.get(id);id=row.isNull("parent")?null:row.optString("parent",null);}
        Collections.reverse(chain);for(String entry:chain){JSONObject row=host.views.get(entry);if(entry.equals(current))continue;Button link=host.editors.button(row.getString("title")+" ›",()->host.navigate(entry));link.setAllCaps(false);trail.addView(link);}
        Button refresh=host.editors.button("Refresh",()->host.load(true));refresh.setAllCaps(false);trail.addView(refresh);
    }
    private void navGroup(NativeWorkspace ui,String name,List<String> ids,String current,Set<String> added)throws Exception{
        LinearLayout group=host.editors.column();group.setPadding(0,host.editors.dp(4),wide?0:host.editors.dp(8),host.editors.dp(5));boolean any=false;
        for(String id:ids){JSONObject row=host.views.get(id);if(row==null||!added.add(id))continue;if(!any){group.addView(ui.note(name));any=true;}
            Button link=ui.action(row.getString("title"),()->host.navigate(id),id.equals(current));link.setSelected(id.equals(current));link.setEnabled(!id.equals(current));link.setContentDescription("Open "+row.getString("title"));ui.add(group,link);}
        if(any)rail.addView(group,wide?new LinearLayout.LayoutParams(-1,-2):new LinearLayout.LayoutParams(host.editors.dp(164),-2));
    }
    private LinearLayout card(String title){LinearLayout block=host.editors.column();int pad=host.editors.dp(12);block.setPadding(pad,pad,pad,pad);GradientDrawable border=new GradientDrawable();border.setCornerRadius(host.editors.dp(12));border.setStroke(host.editors.dp(1),Color.GRAY);block.setBackground(border);TextView header=new TextView(host);header.setTypeface(null,Typeface.BOLD);header.setTextSize(18);header.setText(title);block.addView(header);return block;}
    private String label(String title,Object value)throws Exception{return title+"\n"+host.summarize(value);}
    void overview(JSONObject row)throws Exception{
        JSONArray tasks=row.optJSONArray("primaryTaskWorkflowRoutes");if(tasks!=null&&tasks.length()>0){LinearLayout block=card("Primary workflows");for(int i=0;i<tasks.length();i++){String id=tasks.getString(i);JSONObject target=host.views.get(id);if(target!=null)block.addView(host.editors.button(target.getString("title"),()->host.navigate(id)));}host.body.addView(block);}
        JSONArray slots=row.optJSONArray("stateViews");if(slots!=null&&slots.length()>0){
            LinearLayout group=wide?new LinearLayout(host):host.editors.column();if(wide)group.setOrientation(LinearLayout.HORIZONTAL);
            for(int i=0;i<slots.length();i++){String id=slots.getString(i);JSONObject target=host.views.get(id);if(target==null)continue;LinearLayout block=card(target.getString("title"));TextView info=new TextView(host);info.setText(host.summarize(host.projection(target)));block.addView(info);block.addView(host.editors.button("Inspect "+target.getString("title"),()->host.navigate(id)));group.addView(block,wide?new LinearLayout.LayoutParams(0,-2,1):new LinearLayout.LayoutParams(-1,-2));if(wide&&(i%2==1||i+1==slots.length())){host.body.addView(group);group=new LinearLayout(host);group.setOrientation(LinearLayout.HORIZONTAL);}}
            if(!wide)host.body.addView(group);
        }
        JSONArray children=row.optJSONArray("children");if(children!=null){LinearLayout block=card("Related workspaces");for(int i=0;i<children.length();i++){String id=children.getString(i);JSONObject target=host.views.get(id);if(target!=null&&!id.equals("history"))block.addView(host.editors.button(target.getString("title"),()->host.navigate(id)));}if(block.getChildCount()>1)host.body.addView(block);}
    }
    void workflow(JSONObject row)throws Exception{
        JSONArray children=row.optJSONArray("children"),commands=row.optJSONArray("commandRoutes");LinkedHashSet<String> seen=new LinkedHashSet<>();LinearLayout resources=card("Current state and workflow");if(children!=null)for(int i=0;i<children.length();i++){String id=children.getString(i);JSONObject child=host.views.get(id);if(child==null||"command".equals(child.optString("kind")))continue;String caption=child.has("dataBinding")?label(child.getString("title"),host.projection(child)):child.getString("title");resources.addView(host.editors.button(caption,()->host.navigate(id)));seen.add(id);}if(resources.getChildCount()>1)host.body.addView(resources);
        LinearLayout actions=card("Available original actions");if(commands!=null)for(int i=0;i<commands.length();i++){String id=commands.getString(i);JSONObject child=host.views.get(id);if(child!=null&&seen.add(id))actions.addView(host.editors.button(child.getString("title"),()->host.navigate(id)));}if(actions.getChildCount()>1)host.body.addView(actions);
    }
}
