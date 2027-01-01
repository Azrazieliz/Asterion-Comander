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
        boolean commit(AssistantInterfaceState expected, AssistantInterfaceState next);
        boolean submit(AssistantInterfaceState expected, String event);
        boolean review(AssistantInterfaceState expected, JSONObject proposal);
    }

    private final Context context;
    private final AssistantInterface spec;
    private final Host host;
    private final int text, muted, panel;
    private final LinearLayout root, content;
    private final TextView feedback;
    private Map<String, Integer> state;
    private AssistantInterfaceState accepted;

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
        this.accepted = host.snapshot();
        this.state = spec.restore(accepted);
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
        View focus = content.findFocus();
        Object key = focus == null ? null : focus.getTag();
        content.removeAllViews();
        content.addView(node(spec.layout, "root"));
        if (key != null) {
            View replacement = content.findViewWithTag(key);
            if (replacement != null) replacement.requestFocus();
        }
    }

    /** Choose columns from the actual measured space, including nested groups
     * and enlarged system text. Preserve every child and its existing state. */
    static boolean horizontalFits(int width, int childCount, int minimumChild, int spacing) {
        return childCount <= 1 || (long) childCount * minimumChild + (long)(childCount - 1) * spacing <= width;
    }

    private final class AdaptiveRow extends LinearLayout {
        private boolean horizontal = true;
        AdaptiveRow() {
            super(context);
            setOrientation(HORIZONTAL);
        }
        @Override protected void onMeasure(int widthSpec, int heightSpec) {
            int limit = MeasureSpec.getSize(widthSpec) - getPaddingLeft() - getPaddingRight();
            int gap = dp(10);
            float scale = Math.max(1f, context.getResources().getConfiguration().fontScale);
            int childSpace = Math.round(dp(140) * scale);
            boolean fits = MeasureSpec.getMode(widthSpec) == MeasureSpec.UNSPECIFIED ||
                horizontalFits(limit, getChildCount(), childSpace, gap);
            if (fits != horizontal) {
                horizontal = fits;
                setOrientation(horizontal ? HORIZONTAL : VERTICAL);
                for (int i = 0; i < getChildCount(); i++) {
                    View child = getChildAt(i);
                    LayoutParams params = new LayoutParams(horizontal ? 0 : -1, -2, horizontal ? 1f : 0f);
                    if (i > 0) {
                        if (horizontal) params.setMarginStart(gap);
                        else params.topMargin = gap;
                    }
                    child.setLayoutParams(params);
                }
            }
            super.onMeasure(widthSpec, heightSpec);
        }
    }

    private View node(AssistantInterface.Node item, String path) {
        if (item instanceof AssistantInterface.Group group) {
            boolean horizontal = group.type().equals("row");
            LinearLayout box = horizontal ? new AdaptiveRow() : DesignSystem.vertical(context);
            if (group.type().equals("panel")) {
                box.setPadding(dp(12), dp(10), dp(12), dp(10));
                box.setBackground(DesignSystem.shape(context, panel, muted, 12));
            }
            for (int i = 0; i < group.children().size(); i++) {
                var child = group.children().get(i);
                String childPath = path + "/" + i;
                if (horizontal) {
                    LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(0, -2, 1);
                    if (box.getChildCount() > 0) params.setMarginStart(dp(10));
                    box.addView(node(child, childPath), params);
                } else spacing(box, node(child, childPath), box.getChildCount() == 0 ? 0 : 10);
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
        if (item instanceof AssistantInterface.Range control) return range(control, path);
        if (item instanceof AssistantInterface.SetValue control)
            return button(control.label(), path, () -> update(control.field(), decimal(control.formula()).intValueExact()));
        if (item instanceof AssistantInterface.Event event)
            return button(event.label(), path, () -> {
                if (!host.submit(accepted, "I activated interface event " + event.name() +
                    ". Use the current interface values " + new JSONObject(state) + " to continue this task."))
                    show("This event was not sent. Reopen the current response or wait for Chat.");
            });
        if (item instanceof AssistantInterface.Review review)
            return button(review.label(), path, () -> {
                if (!host.review(accepted, review.proposal(state)))
                    show("This action is not current or available for review. Nothing was submitted.");
            });
        if (item instanceof AssistantInterface.When condition) {
            LinearLayout box = DesignSystem.vertical(context);
            try {
                if (decimal(condition.formula()).signum() > 0)
                    for (int i = 0; i < condition.children().size(); i++)
                        spacing(box, node(condition.children().get(i), path + "/" + i), 8);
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

    private View range(AssistantInterface.Range range, String path) {
        LinearLayout box = DesignSystem.vertical(context);
        AssistantInterface.Field field = spec.fields.get(range.field());
        TextView label = DesignSystem.text(context, range.label() + " · " + state.get(range.field()), 14, text, true);
        box.addView(label);
        SeekBar slider = new SeekBar(context);
        slider.setContentDescription(range.label());
        slider.setTag(path);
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
        if (!host.commit(accepted, next)) {
            show("This change was not saved. Reopen the current response to retry.");
            return false;
        }
        accepted = next;
        state = spec.restore(next);
        feedback.setVisibility(View.GONE);
        refresh();
        return true;
    }

    private interface Press { void run() throws JSONException; }

    private Button button(String label, String path, Press handler) {
        Button button = new Button(context);
        button.setAllCaps(false);
        button.setMinHeight(dp(48));
        button.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        button.setText(label);
        button.setTag(path);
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
