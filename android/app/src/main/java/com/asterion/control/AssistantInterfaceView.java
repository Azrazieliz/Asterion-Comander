package com.asterion.control;

import android.content.Context;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.SeekBar;
import android.widget.TextView;
import java.math.BigDecimal;
import java.util.Map;
import org.json.JSONException;
import org.json.JSONObject;

/** Mounts typed bindings and user events through the conversation's existing owners. */
final class AssistantInterfaceView {
    interface Host {
        AssistantInterfaceState snapshot();
        boolean commit(AssistantInterfaceState next);
        void submit(String event);
        void review(JSONObject proposal);
    }

    private final Context context;
    private final AssistantInterface spec;
    private final Host host;
    private final int text, muted, panel;
    private final LinearLayout root, content;
    private final TextView feedback;
    private Map<String, Integer> state;

    static View render(Context context, AssistantInterface spec, int text, int muted, int panel, Host host) {
        return new AssistantInterfaceView(context, spec, text, muted, panel, host).root;
    }

    private AssistantInterfaceView(Context context, AssistantInterface spec, int text, int muted, int panel, Host host) {
        this.context = context;
        this.spec = spec;
        this.host = host;
        this.text = text;
        this.muted = muted;
        this.panel = panel;
        this.state = spec.restore(host.snapshot());
        root = DesignSystem.vertical(context);
        root.setPadding(dp(16), dp(14), dp(16), dp(14));
        root.setBackground(DesignSystem.shape(context, panel, 0, 18));
        TextView title = DesignSystem.text(context, spec.title, 20, text, true);
        title.setAccessibilityHeading(true);
        root.addView(title);
        content = DesignSystem.vertical(context);
        spacing(root, content, 12);
        feedback = DesignSystem.text(context, "", 13, muted, false);
        feedback.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        root.addView(feedback);
        feedback.setVisibility(View.GONE);
        refresh();
    }

    private void refresh() {
        content.removeAllViews();
        content.addView(node(spec.layout));
    }

    private View node(AssistantInterface.Node item) {
        if (item instanceof AssistantInterface.Group group) {
            boolean horizontal = group.type().equals("row");
            LinearLayout box = horizontal ? DesignSystem.horizontal(context) : DesignSystem.vertical(context);
            if (group.type().equals("panel")) {
                box.setPadding(dp(12), dp(10), dp(12), dp(10));
                box.setBackground(DesignSystem.shape(context, panel, muted, 12));
            }
            for (var child : group.children()) {
                if (horizontal) {
                    LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(0, -2, 1);
                    if (box.getChildCount() > 0) params.setMarginStart(dp(10));
                    box.addView(node(child), params);
                } else spacing(box, node(child), box.getChildCount() == 0 ? 0 : 10);
            }
            return box;
        }
        if (item instanceof AssistantInterface.Text copy)
            return DesignSystem.text(context, copy.label(), 14, text, false);
        if (item instanceof AssistantInterface.Value metric) return value(metric);
        if (item instanceof AssistantInterface.Chart chart) {
            try {
                return AssistantStructuredView.render(context, chart.data(state), text, muted, panel, null);
            } catch (IllegalArgumentException | ArithmeticException invalid) {
                return DesignSystem.text(context, chart.label() + " · Chart unavailable", 14, muted, false);
            }
        }
        if (item instanceof AssistantInterface.Choice choices) return choice(choices);
        if (item instanceof AssistantInterface.Table table) return table(table);
        if (item instanceof AssistantInterface.Flow flow) return flow(flow);
        if (item instanceof AssistantInterface.Range control) return range(control);
        if (item instanceof AssistantInterface.SetValue control)
            return button(control.label(), () -> update(control.field(), decimal(control.formula()).intValueExact()));
        if (item instanceof AssistantInterface.Event event)
            return button(event.label(), () -> host.submit("I activated interface event " + event.name() +
                ". Use the current interface values " + new JSONObject(state) + " to continue this task."));
        if (item instanceof AssistantInterface.Review review)
            return button(review.label(), () -> host.review(review.proposal(state)));
        if (item instanceof AssistantInterface.When condition) {
            LinearLayout box = DesignSystem.vertical(context);
            try {
                if (decimal(condition.formula()).signum() > 0)
                    for (var child : condition.children()) spacing(box, node(child), 8);
                else box.setVisibility(View.GONE);
            } catch (IllegalArgumentException | ArithmeticException badCalculation) {
                box.addView(DesignSystem.text(context, "Condition unavailable", 13, muted, false));
            }
            return box;
        }
        throw new IllegalArgumentException("unknown_interface_node");
    }

    private View value(AssistantInterface.Value value) {
        LinearLayout box = DesignSystem.vertical(context);
        box.addView(DesignSystem.text(context, value.label(), 13, muted, false));
        try {
            BigDecimal result = decimal(value.formula());
            box.addView(DesignSystem.text(context, result.toString() +
                (value.unit().isEmpty() ? "" : " " + value.unit()), 19, text, true));
            if (value.meter()) {
                ProgressBar meter = new ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal);
                meter.setMax(100);
                meter.setProgress(result.max(BigDecimal.ZERO).min(BigDecimal.valueOf(100)).intValue());
                meter.setContentDescription(value.label());
                spacing(box, meter, 5);
            }
        } catch (IllegalArgumentException | ArithmeticException badCalculation) {
            box.addView(DesignSystem.text(context, "Value unavailable", 14, text, false));
        }
        return box;
    }

    private View choice(AssistantInterface.Choice choice) {
        LinearLayout box=DesignSystem.vertical(context);
        TextView heading=DesignSystem.text(context,choice.label(),14,text,true);
        heading.setAccessibilityHeading(true);box.addView(heading);
        android.widget.RadioGroup group=new android.widget.RadioGroup(context);
        group.setOrientation(android.widget.RadioGroup.VERTICAL);
        for(var option:choice.options()){
            android.widget.RadioButton item=new android.widget.RadioButton(context);
            item.setId(View.generateViewId());
            item.setText(option.label());item.setTextColor(text);item.setMinHeight(dp(48));
            item.setButtonTintList(android.content.res.ColorStateList.valueOf(text));
            item.setChecked(state.get(choice.field())==option.value());
            group.addView(item);
            item.setOnClickListener(v->{
                if(!update(choice.field(),option.value()))refresh();
            });
        }
        box.addView(group);return box;
    }

    private View table(AssistantInterface.Table table){
        LinearLayout box=DesignSystem.vertical(context);
        TextView heading=DesignSystem.text(context,table.label(),15,text,true);
        heading.setAccessibilityHeading(true);box.addView(heading);
        android.widget.HorizontalScrollView scroll=new android.widget.HorizontalScrollView(context);
        scroll.setFillViewport(true);
        android.widget.TableLayout matrix=new android.widget.TableLayout(context);
        int columnWidth=table.headers().size()<=2?144:120;
        tableRow(matrix,table.headers(),columnWidth,true);
        for(var row:table.rows())tableRow(matrix,row,columnWidth,false);
        scroll.addView(matrix,new android.widget.FrameLayout.LayoutParams(-2,-2));
        spacing(box,scroll,8);return box;
    }

    private void tableRow(android.widget.TableLayout matrix,java.util.List<String> cells,int width,boolean header){
        android.widget.TableRow row=new android.widget.TableRow(context);
        for(String cell:cells){
            TextView value=DesignSystem.text(context,cell,13,header?text:muted,header);
            value.setPadding(dp(8),dp(10),dp(8),dp(10));
            if(header)value.setAccessibilityHeading(true);
            value.setBackground(DesignSystem.shape(context,panel,muted,4));
            row.addView(value,new android.widget.TableRow.LayoutParams(dp(width),-2));
        }
        matrix.addView(row,new android.widget.TableLayout.LayoutParams(-2,-2));
    }

    private View flow(AssistantInterface.Flow flow){
        LinearLayout box=DesignSystem.vertical(context);
        TextView heading=DesignSystem.text(context,flow.label(),15,text,true);
        heading.setAccessibilityHeading(true);box.addView(heading);
        for(int i=0;i<flow.steps().size();i++){
            if(i>0){
                TextView connector=DesignSystem.text(context,"↓",20,muted,true);
                connector.setGravity(Gravity.CENTER);
                connector.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
                spacing(box,connector,2);
            }
            TextView step=DesignSystem.text(context,flow.steps().get(i),14,text,false);
            step.setGravity(Gravity.CENTER);
            step.setPadding(dp(12),dp(12),dp(12),dp(12));
            step.setBackground(DesignSystem.shape(context,panel,muted,12));
            step.setContentDescription("Step "+(i+1)+": "+flow.steps().get(i));
            spacing(box,step,4);
        }
        return box;
    }

    private View range(AssistantInterface.Range range) {
        LinearLayout box = DesignSystem.vertical(context);
        AssistantInterface.Field field = spec.fields.get(range.field());
        TextView label = DesignSystem.text(context, range.label() + " · " + state.get(range.field()), 14, text, true);
        box.addView(label);
        SeekBar slider = new SeekBar(context);
        slider.setContentDescription(range.label());
        slider.setMinimumHeight(dp(48));
        slider.setMax(field.max() - field.min());
        slider.setProgress(state.get(range.field()) - field.min());
        slider.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            private boolean dragging;
            @Override public void onStartTrackingTouch(SeekBar bar) { dragging = true; }
            @Override public void onStopTrackingTouch(SeekBar bar) {
                dragging = false;
                settle(bar);
            }
            @Override public void onProgressChanged(SeekBar bar, int progress, boolean fromUser) {
                if (!fromUser) return;
                label.setText(range.label() + " · " + (field.min() + progress));
                if (!dragging) settle(bar);
            }
            private void settle(SeekBar bar) {
                int requested = field.min() + bar.getProgress();
                if (!update(range.field(), requested)) {
                    int current = state.get(range.field());
                    bar.setProgress(current - field.min());
                    label.setText(range.label() + " · " + current);
                }
            }
        });
        box.addView(slider);
        return box;
    }

    private BigDecimal decimal(AssistantInterface.Formula formula) {
        return new BigDecimal(formula.evaluate(state));
    }

    private boolean update(String field, int value) {
        if (state.get(field) == value) return true;
        AssistantInterfaceState next = spec.update(state, field, value);
        if (!host.commit(next)) {
            show("This change could not be saved.");
            return false;
        }
        state = spec.restore(next);
        feedback.setVisibility(View.GONE);
        refresh();
        return true;
    }

    private interface Press { void run() throws JSONException; }

    private Button button(String label, Press handler) {
        Button button = new Button(context);
        button.setAllCaps(false);
        button.setMinHeight(dp(48));
        button.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        button.setText(label);
        button.setTextColor(text);
        DesignSystem.clickable(button, context, panel, muted, 10);
        button.setOnClickListener(view -> {
            try { handler.run(); }
            catch (IllegalArgumentException | ArithmeticException | JSONException invalid) {
                show("This action could not be evaluated.");
            }
        });
        return button;
    }

    private void show(String message) {
        feedback.setText(message);
        feedback.setVisibility(View.VISIBLE);
    }

    private int dp(int value) { return DesignSystem.dp(context, value); }

    private void spacing(LinearLayout parent, View child, int top) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
        params.topMargin = dp(top);
        parent.addView(child, params);
    }
}
