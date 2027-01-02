package com.asterion.control;

import android.app.Activity;
import android.app.AlertDialog;
import android.view.WindowManager;
import android.widget.ScrollView;
import android.widget.TextView;
import org.json.JSONObject;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Executor;
import java.util.function.BooleanSupplier;
import java.util.function.Consumer;

/** Exact prospective dependency review. Owner chooses both actual actions
 * and port mappings; no provider data, action, publication or transfer. */
final class ControlPartnerDependencyPanel {
    private final Activity owner;private final Executor worker;private final BooleanSupplier active;private final Consumer<String> notice;
    private final List<String> packages,labels;private volatile boolean closed;
    private ControlPartnerDependencyReview.Action from,to;
    private List<PartnerSchemaCompatibility.Binding> declared=List.of();private final ArrayList<PartnerSchemaCompatibility.Binding> added=new ArrayList<>();
    private ControlPartnerDependencyPanel(Activity owner,Executor worker,BooleanSupplier active,Consumer<String> notice,List<String> packages,List<String> labels){
        this.owner=owner;this.worker=worker;this.active=active;this.notice=notice;this.packages=List.copyOf(packages);this.labels=List.copyOf(labels);
    }
    static void show(Activity owner,Executor worker,BooleanSupplier active,Consumer<String> notice,List<String> packages,List<String> labels){
        if(packages.isEmpty()||packages.size()!=labels.size()){notice.accept("No currently approved partners are visible.");return;}
        new ControlPartnerDependencyPanel(owner,worker,active,notice,packages,labels).chooseProducer();
    }
    private boolean current(){return !closed&&active.getAsBoolean()&&!owner.isFinishing()&&!owner.isDestroyed();}
    private void close(){closed=true;}
    private void dialog(AlertDialog d){if(!current())return;d.setOnCancelListener(x->close());d.show();if(d.getWindow()!=null)d.getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);}
    private String[] appLabels(){String[] names=new String[packages.size()];for(int i=0;i<names.length;i++)names[i]=labels.get(i)+" · "+packages.get(i);return names;}
    private void chooseProducer(){dialog(new AlertDialog.Builder(owner).setTitle("Choose source partner").setItems(appLabels(),(d,i)->chooseConsumer(i)).setNegativeButton("Cancel",(d,w)->close()).create());}
    private void chooseConsumer(int first){dialog(new AlertDialog.Builder(owner).setTitle("Choose destination partner").setItems(appLabels(),(d,i)->{
        dialog(new AlertDialog.Builder(owner).setTitle("Read these two signed capability declarations?")
            .setMessage(labels.get(first)+" → "+labels.get(i)+"\nReview current installed action definitions only. No provider data or action is requested.")
            .setNegativeButton("Cancel",(x,w)->close()).setPositiveButton("Read declarations",(x,w)->read(first,i)).create());
    }).setNegativeButton("Cancel",(d,w)->close()).create());}
    private void read(int first,int second){
        if(!current())return;
        try{worker.execute(()->{try{
            if(!current())return;var a=ControlPartnerDependencyReview.read(owner,packages.get(first),labels.get(first));
            if(!current())return;var b=first==second?a:ControlPartnerDependencyReview.read(owner,packages.get(second),labels.get(second));
            ControlPartnerDependencyReview.current(owner,a);if(a!=b)ControlPartnerDependencyReview.current(owner,b);
            List<ControlPartnerDependencyReview.Action> sources=ControlPartnerDependencyReview.actions(a),targets=ControlPartnerDependencyReview.actions(b);
            owner.runOnUiThread(()->{if(!current())return;try{
                ControlPartnerDependencyReview.current(owner,a);if(a!=b)ControlPartnerDependencyReview.current(owner,b);
                if(sources.isEmpty()||targets.isEmpty()){notice.accept("No unique typed action is available from one selected installed partner.");close();return;}chooseAction(sources,targets);
            }catch(Exception changed){failed("Selected installed partner approval changed; start a new review.");}});
        }catch(Exception changed){failed("Current exact signed capabilities unavailable; no action was requested.");}});}catch(RuntimeException unavailable){failed("The selected review could not start.");}
    }
    private static String[] actionLabels(List<ControlPartnerDependencyReview.Action> items){return items.stream().map(a->a.name()+" · "+a.contract().optString("effect_class")).toArray(String[]::new);}
    private void chooseAction(List<ControlPartnerDependencyReview.Action> sources,List<ControlPartnerDependencyReview.Action> targets){
        dialog(new AlertDialog.Builder(owner).setTitle("Choose source action output").setItems(actionLabels(sources),(d,i)->{
            try{
                from=sources.get(i);ControlPartnerDependencyReview.current(owner,from.pack());
                var targetPack=targets.get(0).pack();if(from.pack()!=targetPack)ControlPartnerDependencyReview.current(owner,targetPack);
                dialog(new AlertDialog.Builder(owner).setTitle("Choose destination action input")
                    .setItems(actionLabels(targets),(x,j)->{try{to=targets.get(j);declared=ControlPartnerDependencyReview.declared(from,to);review(false);}catch(Exception changed){failed("The original dependency declaration could not be established.");}})
                    .setNegativeButton("Cancel",(x,w)->close()).create());
            }catch(Exception changed){failed("Selected installed partner approval changed; start a new review.");}
        }).setNegativeButton("Cancel",(d,w)->close()).create());
    }
    private List<PartnerSchemaCompatibility.Binding> mappings(){ArrayList<PartnerSchemaCompatibility.Binding> all=new ArrayList<>(declared);all.addAll(added);return all;}
    private static String actionIdentity(ControlPartnerDependencyReview.Action action){
        JSONObject pack=action.pack().observed();return action.pack().pkg()+" / "+action.name()+"\nInstalled version: "+pack.optString("installed_version")+" ("+pack.optLong("installed_version_code")+") · capability pack "+pack.optInt("pack_version")+
            "\nAuthority revision: "+pack.optString("authority_revision")+"\nTyped contract digest: "+action.digest();
    }
    private void review(boolean rechecked)throws Exception{
        if(!current())return;ControlPartnerDependencyReview.current(owner,from.pack());if(from.pack()!=to.pack())ControlPartnerDependencyReview.current(owner,to.pack());
        var report=PartnerSchemaCompatibility.review(ControlPartnerDependencyReview.output(from),ControlPartnerDependencyReview.input(to),mappings());
        StringBuilder text=new StringBuilder("SOURCE\n"+actionIdentity(from)+"\n\nDESTINATION\n"+actionIdentity(to)+"\n\n");
        text.append(rechecked?"Both exact signed declarations re-read sequentially; installed approval identities checked at display. This is not an atomic provider snapshot.\n":"Captured exact declarations; recheck before relying on compatibility.\n");
        if(declared.isEmpty())text.append("No provider-declared mapping between these selected actions. Cross-app links below are owner proposals only.\n");
        for(var edge:report.edges()){
            var pair=edge.binding();text.append("\n").append(pair.from()).append(" → ").append(pair.to()).append(pair.providerDeclared()?" · provider-declared":" · owner-proposed")
                .append(edge.guaranteed()?" · structurally contained":" · not guaranteed");
            for(String issue:edge.reasons())text.append("\n  ").append(issue);
        }
        if(!report.conflicts().isEmpty())text.append("\n\nMapping conflicts: ").append(report.conflicts());
        if(!report.uncoveredRequired().isEmpty())text.append("\n\nRequired destination roles not guaranteed: ").append(report.uncoveredRequired());
        if(report.edges().isEmpty())text.append("\n\nNo data dependency mapping selected.");
        text.append("\n\n").append(report.completeStructuralCoverage()?"All required destination roles structurally covered by these mappings.":"Destination compatibility is not established by these mappings.")
            .append("\nStructural coverage does not establish semantic correspondence, a working integration, permission, actual execution or any future automatic action.");
        TextView content=DesignSystem.text(owner,text.toString(),13,DesignSystem.TEXT,false);content.setTextIsSelectable(true);int pad=DesignSystem.dp(owner,16);content.setPadding(pad,pad,pad,pad);
        ScrollView scroll=new ScrollView(owner);scroll.addView(content);
        dialog(new AlertDialog.Builder(owner).setTitle("Prospective app dependency review").setView(scroll).setNegativeButton("Close",(d,w)->close())
            .setNeutralButton("Map fields…",(d,w)->fieldMenu()).setPositiveButton("Recheck exact declarations",(d,w)->recheck()).create());
    }
    private void fieldMenu(){
        List<String> options=new ArrayList<>(List.of("Add an owner-proposed mapping"));
        for(var binding:added)options.add("Remove "+binding.from()+" → "+binding.to());
        dialog(new AlertDialog.Builder(owner).setTitle("Review proposed mappings").setItems(options.toArray(String[]::new),(d,i)->{
            try{if(i==0)choosePort();else{added.remove(i-1);review(false);}}catch(Exception changed){failed("Current typed mapping unavailable.");}
        }).setNegativeButton("Back",(d,w)->{try{review(false);}catch(Exception changed){failed("Current typed mapping unavailable.");}}).create());
    }
    private static String[] ports(List<PartnerSchemaCompatibility.Port> rows){return rows.stream().map(p->p.path()+" · "+p.shape().type()+(p.alwaysPresent()?" · required":" · may be absent")).toArray(String[]::new);}
    private void choosePort()throws Exception{
        List<PartnerSchemaCompatibility.Port> outputs=PartnerSchemaCompatibility.ports(ControlPartnerDependencyReview.output(from)),inputs=PartnerSchemaCompatibility.ports(ControlPartnerDependencyReview.input(to));
        if(outputs.isEmpty()||inputs.isEmpty()||added.size()+declared.size()>=128){notice.accept("No additional exact typed ports are available for this review.");review(false);return;}
        dialog(new AlertDialog.Builder(owner).setTitle("Choose exact source output port").setItems(ports(outputs),(d,i)->{
            dialog(new AlertDialog.Builder(owner).setTitle("Choose destination input port").setItems(ports(inputs),(x,j)->{
                try{var candidate=new PartnerSchemaCompatibility.Binding(outputs.get(i).path(),inputs.get(j).path(),false);if(!added.contains(candidate)&&!mappings().stream().anyMatch(b->b.from().equals(candidate.from())&&b.to().equals(candidate.to())))added.add(candidate);review(false);}
                catch(Exception changed){failed("Current typed mapping unavailable.");}
            }).setNegativeButton("Cancel",(x,w)->close()).create());
        }).setNegativeButton("Cancel",(d,w)->close()).create());
    }
    private void recheck(){
        if(!current())return;
        try{worker.execute(()->{try{
            if(!current())return;var a=ControlPartnerDependencyReview.read(owner,from.pack().pkg(),from.pack().label(),from.pack().peer());
            if(!current())return;var b=from.pack().pkg().equals(to.pack().pkg())?a:ControlPartnerDependencyReview.read(owner,to.pack().pkg(),to.pack().label(),to.pack().peer());
            ControlPartnerDependencyReview.current(owner,a);if(a!=b)ControlPartnerDependencyReview.current(owner,b);
            var refreshedFrom=ControlPartnerDependencyReview.revalidate(owner,from,a);var refreshedTo=ControlPartnerDependencyReview.revalidate(owner,to,b);
            owner.runOnUiThread(()->{if(current())try{from=refreshedFrom;to=refreshedTo;review(true);}catch(Exception changed){failed("Exact declaration compatibility changed.");}});
        }catch(Exception changed){failed("Installed approval or exact action declaration changed. Start a new review.");}});}catch(RuntimeException unavailable){failed("The declaration recheck could not start.");}
    }
    private void failed(String issue){owner.runOnUiThread(()->{if(current())notice.accept(issue);close();});}
}
