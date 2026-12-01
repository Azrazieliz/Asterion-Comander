package com.asterion.control;

import java.math.BigDecimal;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;
import org.json.JSONTokener;

/** A composable, bounded native interface. A specification contains data, never executable code. */
final class AssistantInterface {
    static final String FENCE = "asterion_ui";
    static final String GUIDANCE =
        "For a custom interactive response, you may emit one asterion_ui fence containing JSON " +
        "with version:1, title, state and layout. State fields are named integer ranges {min,max,initial}. " +
        "Compose column, row or panel nodes with children. Leaf nodes are text {label}, value " +
        "{label,formula,unit}, meter {label,formula}, range {label,field}, set {label,field,formula}, " +
        "event {label,name}, chart {label,bars:[{label,formula}]}, or review {label,package,action,payload}. " +
        "Chart bars must evaluate to nonnegative finite values. A when node has formula and children. " +
        "Use choice {label,field,options:[{label,value}]} for selectable decisions; values are integers within the field range. " +
        "Use table {label,headers:[strings],rows:[[strings]]} for structured comparisons and flow {label,steps:[strings]} for sequential architecture or workflows. " +
        "Formulae use arithmetic and $field bindings. E.g. {type:\"value\",label:\"Total\",formula:\"$units * 12\"}. " +
        "Review buttons propose only advertised signed operations and require owner confirmation.";
    private static final Pattern NAME = AssistantInterfaceState.FIELD;
    private static final Pattern BINDING = Pattern.compile("\\$([A-Za-z][A-Za-z0-9_]{0,23})");
    private static final Pattern PACKAGE = Pattern.compile("[A-Za-z][A-Za-z0-9_]*(\\.[A-Za-z][A-Za-z0-9_]*){1,12}");
    private static final Pattern ACTION = Pattern.compile("[a-z][a-z0-9_.-]{0,79}");
    private static final int LIMIT = AssistantInterfaceState.LIMIT;
    final String title, digest;
    final Map<String, Field> fields;
    final Node layout;

    record Field(int min, int max, int initial) {}
    static JSONObject saveState(AssistantInterfaceState state) throws JSONException {
        return new JSONObject().put("digest", state.digest()).put("values", new JSONObject(state.values()));
    }

    static AssistantInterfaceState loadState(JSONObject object) throws JSONException {
        keys(object, Set.of("digest", "values"), Set.of());
        JSONObject saved = object.getJSONObject("values");
        if (saved.length() > 12) throw invalid("invalid_interface_snapshot");
        Map<String, Integer> fields = new LinkedHashMap<>();
        for (var it = saved.keys(); it.hasNext();) {
            String name = it.next();
            fields.put(name, integer(saved, name));
        }
        return new AssistantInterfaceState(string(object, "digest", 64), fields);
    }

    interface Node {}
    record Group(String type, List<Node> children) implements Node {}
    record Text(String label) implements Node {}
    record Value(String label, Formula formula, String unit, boolean meter) implements Node {}
    record ChartBar(String label, Formula formula) {}
    record Chart(String label, List<ChartBar> bars) implements Node {
        AssistantStructured data(Map<String, Integer> state) {
            // Reuse the existing native chart model and its exact numeric
            // and label admission rules. No alternate rendering engine.
            StringBuilder body = new StringBuilder("title|").append(label).append('\n');
            for (ChartBar bar : bars) {
                String value = new BigDecimal(bar.formula.evaluate(state)).stripTrailingZeros().toPlainString();
                body.append("bar|").append(bar.label).append('|').append(value).append('\n');
            }
            return AssistantStructured.parse(AssistantStructured.CHART, body.toString());
        }
    }
    record ChoiceOption(String label, int value) {}
    record Choice(String label,String field,List<ChoiceOption> options) implements Node {}
    record Table(String label,List<String> headers,List<List<String>> rows) implements Node {}
    record Flow(String label,List<String> steps) implements Node {}
    record Range(String label, String field) implements Node {}
    record SetValue(String label, String field, Formula formula) implements Node {}
    record Event(String label, String name) implements Node {}
    record When(Formula formula, List<Node> children) implements Node {}
    record Review(String label, String packageName, String action, Map<String, Object> payload) implements Node {
        JSONObject proposal(Map<String, Integer> state) throws JSONException {
            JSONObject resolved = new JSONObject();
            for (var entry : payload.entrySet()) {
                Object value = entry.getValue();
                if (value instanceof Formula formula) value = new BigDecimal(formula.evaluate(state));
                resolved.put(entry.getKey(), value);
            }
            return new JSONObject().put("package", packageName).put("action", action).put("payload", resolved);
        }
    }

    record Formula(String source) {
        String evaluate(Map<String, Integer> state) {
            var matcher = BINDING.matcher(source);
            var bound = new StringBuilder();
            int at = 0;
            while (matcher.find()) {
                Integer value = state.get(matcher.group(1));
                if (value == null) throw invalid("unknown_interface_binding");
                bound.append(source, at, matcher.start()).append('(').append(value).append(')');
                at = matcher.end();
            }
            bound.append(source, at, source.length());
            return AssistantCalculator.calculate(bound.toString());
        }
    }

    static AssistantInterface parse(String raw) throws JSONException {
        if (raw == null || raw.isBlank() || raw.length() > 12_000)
            throw invalid("interface_document_budget_exceeded");
        int depth = 0;
        boolean inString = false, escape = false;
        for (int i = 0; i < raw.length(); i++) {
            char c = raw.charAt(i);
            if (inString) {
                if (c < 32) throw invalid("interface_requires_json_strings");
                if (escape) escape = false;
                else if (c == '\\') escape = true;
                else if (c == '"') inString = false;
            } else if (c == '"') inString = true;
            else if (c == '{' || c == '[') {
                if (++depth > 22) throw invalid("interface_document_too_deep");
            } else if (c == '}' || c == ']') {
                if (--depth < 0) throw invalid("unbalanced_interface_document");
            } else if (c == '\'' || c == '/' || c == '#') throw invalid("interface_requires_json_strings");
        }
        if (depth != 0 || inString) throw invalid("unbalanced_interface_document");
        JSONTokener tokener = new JSONTokener(raw);
        Object decoded = tokener.nextValue();
        if (!(decoded instanceof JSONObject object) || tokener.nextClean() != 0)
            throw invalid("interface_requires_one_json_object");
        keys(object, Set.of("version", "title", "state", "layout"), Set.of());
        if (integer(object, "version") != 1) throw invalid("unsupported_interface_version");
        return new AssistantInterface(object, sha256(raw));
    }

    private AssistantInterface(JSONObject object, String digest) throws JSONException {
        this.title = string(object, "title", 120);
        this.digest = digest;
        JSONObject state = object.getJSONObject("state");
        if (state.length() > 12) throw invalid("too_many_interface_fields");
        Map<String, Field> definitions = new LinkedHashMap<>();
        for (var it = state.keys(); it.hasNext();) {
            String name = it.next();
            JSONObject field = state.getJSONObject(name);
            keys(field, Set.of("min", "max", "initial"), Set.of());
            int min = integer(field, "min"), max = integer(field, "max"), initial = integer(field, "initial");
            if (!NAME.matcher(name).matches() || min < -LIMIT || max > LIMIT || min >= max ||
                initial < min || initial > max || (long)max - min > LIMIT)
                throw invalid("invalid_interface_field_range");
            definitions.put(name, new Field(min, max, initial));
        }
        fields = Collections.unmodifiableMap(definitions);
        layout = new Reader().node(object.getJSONObject("layout"), 0);
    }

    Map<String, Integer> restore(AssistantInterfaceState snapshot) {
        Map<String, Integer> initial = new LinkedHashMap<>();
        fields.forEach((name, field) -> initial.put(name, field.initial));
        if (snapshot == null || !digest.equals(snapshot.digest())) return initial;
        if (!snapshot.values().keySet().equals(fields.keySet())) throw invalid("interface_snapshot_fields_changed");
        snapshot.values().forEach(this::requireValue);
        return new LinkedHashMap<>(snapshot.values());
    }

    AssistantInterfaceState update(Map<String, Integer> current, String name, int value) {
        requireValue(name, value);
        Map<String, Integer> next = new LinkedHashMap<>(current);
        next.put(name, value);
        if (!fields.keySet().equals(next.keySet())) throw invalid("interface_snapshot_fields_changed");
        next.forEach(this::requireValue);
        return new AssistantInterfaceState(digest, next);
    }

    private void requireValue(String name, int value) {
        Field field = fields.get(name);
        if (field == null || value < field.min || value > field.max) throw invalid("interface_value_out_of_range");
    }

    private final class Reader {
        private int nodes, reviews;

        Node node(JSONObject object, int depth) throws JSONException {
            if (++nodes > 48 || depth > 7) throw invalid("interface_layout_budget_exceeded");
            String type = string(object, "type", 16);
            return switch (type) {
                case "column", "row", "panel" -> {
                    keys(object, Set.of("type", "children"), Set.of());
                    yield new Group(type, children(object, depth, type.equals("row") ? 3 : 12));
                }
                case "text" -> {
                    keys(object, Set.of("type", "label"), Set.of());
                    yield new Text(string(object, "label", 500));
                }
                case "value", "meter" -> {
                    keys(object, Set.of("type", "label", "formula"), type.equals("value") ? Set.of("unit") : Set.of());
                    yield new Value(string(object, "label", 120), formula(object),
                        object.has("unit") ? string(object, "unit", 20) : "", type.equals("meter"));
                }
                case "chart" -> chart(object);
                case "choice" -> choice(object);
                case "table" -> table(object);
                case "flow" -> {
                    keys(object,Set.of("type","label","steps"),Set.of());
                    yield new Flow(string(object,"label",120),strings(object.getJSONArray("steps"),2,12,240));
                }
                case "range" -> {
                    keys(object, Set.of("type", "label", "field"), Set.of());
                    yield new Range(string(object, "label", 120), field(object));
                }
                case "set" -> {
                    keys(object, Set.of("type", "label", "field", "formula"), Set.of());
                    yield new SetValue(string(object, "label", 120), field(object), formula(object));
                }
                case "when" -> {
                    keys(object, Set.of("type", "formula", "children"), Set.of());
                    yield new When(formula(object), children(object, depth, 12));
                }
                case "event" -> {
                    keys(object, Set.of("type", "label", "name"), Set.of());
                    String name = string(object, "name", 24);
                    if (!NAME.matcher(name).matches()) throw invalid("invalid_interface_event");
                    yield new Event(string(object, "label", 120), name);
                }
                case "review" -> review(object);
                default -> throw invalid("unsupported_interface_node");
            };
        }

        private List<Node> children(JSONObject object, int depth, int max) throws JSONException {
            JSONArray array = object.getJSONArray("children");
            if (array.length() == 0 || array.length() > max) throw invalid("invalid_interface_child_count");
            List<Node> children = new ArrayList<>();
            for (int i = 0; i < array.length(); i++) children.add(node(array.getJSONObject(i), depth + 1));
            return List.copyOf(children);
        }

        private String field(JSONObject object) throws JSONException {
            String name = string(object, "field", 24);
            if (!fields.containsKey(name)) throw invalid("unknown_interface_field");
            return name;
        }

        private Formula formula(JSONObject object) throws JSONException {
            String source = string(object, "formula", 160);
            var matcher = BINDING.matcher(source);
            while (matcher.find()) if (!fields.containsKey(matcher.group(1))) throw invalid("unknown_interface_binding");
            if (!BINDING.matcher(source).replaceAll("0").matches("[0-9.()+*/%^ \\t-]+"))
                throw invalid("invalid_interface_formula");
            return new Formula(source);
        }

        private List<String> strings(JSONArray values,int min,int max,int length)throws JSONException{
            if(values.length()<min||values.length()>max)throw invalid("invalid_visual_item_count");
            List<String> result=new ArrayList<>();
            for(int i=0;i<values.length();i++){
                Object raw=values.get(i);
                if(!(raw instanceof String value)||value.isBlank()||value.length()>length||
                    value.codePoints().anyMatch(x->Character.isISOControl(x)||(x>=0x202a&&x<=0x202e)||(x>=0x2066&&x<=0x2069)))
                    throw invalid("invalid_visual_label");
                result.add(value);
            }
            return List.copyOf(result);
        }
        private Choice choice(JSONObject object)throws JSONException{
            keys(object,Set.of("type","label","field","options"),Set.of());
            String field=field(object);
            JSONArray array=object.getJSONArray("options");
            if(array.length()<2||array.length()>8)throw invalid("invalid_choice_count");
            List<ChoiceOption> options=new ArrayList<>();
            Set<Integer> values=new java.util.HashSet<>();
            Set<String> labels=new java.util.HashSet<>();
            for(int i=0;i<array.length();i++){
                JSONObject option=array.getJSONObject(i);
                keys(option,Set.of("label","value"),Set.of());
                String label=string(option,"label",120);int value=integer(option,"value");
                requireValue(field,value);
                if(!values.add(value)||!labels.add(label))throw invalid("duplicate_choice_option");
                options.add(new ChoiceOption(label,value));
            }
            if(!values.contains(fields.get(field).initial()))throw invalid("missing_initial_choice");
            return new Choice(string(object,"label",120),field,List.copyOf(options));
        }
        private Table table(JSONObject object)throws JSONException{
            keys(object,Set.of("type","label","headers","rows"),Set.of());
            List<String> headers=strings(object.getJSONArray("headers"),2,6,80);
            if(new java.util.HashSet<>(headers).size()!=headers.size())throw invalid("duplicate_table_header");
            JSONArray array=object.getJSONArray("rows");
            if(array.length()<1||array.length()>24)throw invalid("invalid_table_row_count");
            List<List<String>> rows=new ArrayList<>();
            for(int i=0;i<array.length();i++)rows.add(strings(array.getJSONArray(i),headers.size(),headers.size(),240));
            return new Table(string(object,"label",120),headers,List.copyOf(rows));
        }

        private Chart chart(JSONObject object) throws JSONException {
            keys(object, Set.of("type", "label", "bars"), Set.of());
            String label = chartLabel(object);
            JSONArray array = object.getJSONArray("bars");
            if (array.length() < 1 || array.length() > 12) throw invalid("invalid_chart_bar_count");
            List<ChartBar> bars = new ArrayList<>();
            Set<String> names = new java.util.HashSet<>();
            for (int i = 0; i < array.length(); i++) {
                JSONObject bar = array.getJSONObject(i);
                keys(bar, Set.of("label", "formula"), Set.of());
                String name = chartLabel(bar);
                if (!names.add(name)) throw invalid("duplicate_chart_label");
                bars.add(new ChartBar(name, formula(bar)));
            }
            return new Chart(label, List.copyOf(bars));
        }

        private String chartLabel(JSONObject object) throws JSONException {
            String label = string(object, "label", 120).strip();
            if (label.indexOf('|') >= 0 || label.codePoints().anyMatch(c ->
                    Character.isISOControl(c) || c == 0x2028 || c == 0x2029))
                throw invalid("invalid_chart_label");
            return label;
        }

        private Review review(JSONObject object) throws JSONException {
            if (++reviews > 1) throw invalid("one_reviewable_action_per_response");
            keys(object, Set.of("type", "label", "package", "action", "payload"), Set.of());
            String packageName = string(object, "package", 160), action = string(object, "action", 80);
            if (!PACKAGE.matcher(packageName).matches() || !ACTION.matcher(action).matches())
                throw invalid("invalid_interface_partner_identity");
            Map<String, Object> payload = new LinkedHashMap<>();
            JSONObject arguments = object.getJSONObject("payload");
            if (arguments.length() > 12) throw invalid("interface_action_argument_budget_exceeded");
            for (var it = arguments.keys(); it.hasNext();) {
                String key = it.next();
                if (!NAME.matcher(key).matches()) throw invalid("invalid_interface_action_argument");
                Object val = arguments.get(key);
                if (val instanceof JSONObject binding) {
                    keys(binding, Set.of("formula"), Set.of());
                    val = formula(binding);
                } else if (val instanceof String) val = string(arguments, key, 350);
                else if (!(val instanceof Boolean || val instanceof Number))
                    throw invalid("invalid_interface_action_literal");
                payload.put(key, val);
            }
            return new Review(string(object, "label", 120), packageName, action, Collections.unmodifiableMap(payload));
        }
    }

    private static void keys(JSONObject object, Set<String> required, Set<String> optional) {
        for (String key : required) if (!object.has(key)) throw invalid("missing_interface_field");
        for (var it = object.keys(); it.hasNext();) {
            String key = it.next();
            if (!required.contains(key) && !optional.contains(key)) throw invalid("unknown_interface_property");
        }
    }

    private static String string(JSONObject object, String key, int max) throws JSONException {
        Object raw = object.get(key);
        if (!(raw instanceof String value) || value.isBlank() || value.length() > max ||
            value.codePoints().anyMatch(c -> (Character.isISOControl(c) && c != '\n' && c != '\t') ||
                (c >= 0x202a && c <= 0x202e) || (c >= 0x2066 && c <= 0x2069)))
            throw invalid("invalid_interface_text");
        return value;
    }

    private static int integer(JSONObject object, String key) throws JSONException {
        Object raw = object.get(key);
        if (!(raw instanceof Number)) throw invalid("invalid_interface_integer");
        try { return new BigDecimal(raw.toString()).intValueExact(); }
        catch (NumberFormatException | ArithmeticException invalid) { throw invalid("invalid_interface_integer"); }
    }

    private static String sha256(String value) {
        try {
            byte[] hash = MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8));
            StringBuilder out = new StringBuilder(64);
            for (byte part : hash) out.append(Character.forDigit((part & 255) >>> 4, 16))
                .append(Character.forDigit(part & 15, 16));
            return out.toString();
        } catch (java.security.NoSuchAlgorithmException impossible) {
            throw new IllegalStateException(impossible);
        }
    }

    private static IllegalArgumentException invalid(String reason) {
        return new IllegalArgumentException(reason);
    }
}
