package com.asterion.control;

import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.HexFormat;
import java.util.function.IntToLongFunction;
import java.util.function.ToLongFunction;
import org.json.JSONArray;
import org.json.JSONObject;

import static java.nio.charset.StandardCharsets.UTF_8;

/** Compares the native syntax interpreter and WP09 execution with independently
 * compiled, fixed JVM arithmetic. No dynamic compilation or class loading. */
public final class IntegerSemanticProbe {
    private static final long DUE = 1700000000000L;
    private static final int YEAR = 525600;
    private final String original, same, changed;
    private final JSONObject receipt = new JSONObject();
    private int rows, wideningChecks, overflows, rejections;

    private IntegerSemanticProbe() throws Exception {
        original = Files.readString(Path.of("ScheduleMath.java"));
        same = Files.readString(Path.of("Equivalent.java"));
        changed = Files.readString(Path.of("BoundaryChange.java"));
    }

    private static void require(boolean passed, String message) {
        if (!passed) throw new AssertionError(message);
    }

    private static String sha(String text) throws Exception {
        return HexFormat.of().formatHex(MessageDigest.getInstance("SHA-256").digest(text.getBytes(UTF_8)));
    }

    private static JSONArray range(long low, long high) { return new JSONArray().put(low).put(high); }
    private static JSONObject x(long low, long high) { return new JSONObject().put("x", range(low, high)); }

    private static JSONObject file(String path, String source) {
        return new JSONObject().put("path", path).put("language", "java").put("source", source);
    }

    private static JSONObject analyze(String text, String other, String method, JSONObject domain,
                                      JSONObject options) throws Exception {
        JSONArray files = new JSONArray().put(file("a.java", text));
        options.put("path", "a.java").put("method", method).put("domain", domain)
               .put("sourceFileSha256", sha(text));
        if (other != null) {
            files.put(file("b.java", other));
            options.put("comparePath", "b.java").put("compareSourceFileSha256", sha(other));
        }
        JSONObject result = NativeControlKernel.call(new JSONObject().put("operation", "reasoning.analyze_source")
                .put("files", files).put("semanticTarget", options)).getJSONObject("semantics");
        require(!result.getBoolean("javaExecuted") && !result.getBoolean("activationPerformed")
                && result.getString("sourceFileSha256").equals(sha(text)), method + ": source scope");
        if (options.has("points")) {
            JSONArray points = options.getJSONArray("points"), checks = result.getJSONArray("checks");
            for (int i = 0; i < points.length(); ++i) {
                JSONObject expected = points.getJSONObject(i);
                boolean covered = false;
                for (int j = 0; j < checks.length(); ++j) {
                    JSONObject seen = checks.getJSONObject(j).getJSONObject("inputs");
                    if (expected.keySet().equals(seen.keySet())
                            && expected.keySet().stream().allMatch(k -> expected.getLong(k) == seen.getLong(k))) {
                        covered = true;
                        break;
                    }
                }
                require(covered, method + ": missing explicit case " + expected);
            }
        }
        if (other == null) return result;
        JSONObject pair = result.getJSONObject("comparison");
        require(!pair.getBoolean("authorizedForActivation") && !pair.getBoolean("activationPerformed")
                && !pair.getBoolean("javaExecuted")
                && pair.getJSONObject("reference").getString("sourceFileSha256").equals(sha(text))
                && pair.getJSONObject("candidate").getString("sourceFileSha256").equals(sha(other)),
                method + ": comparison scope");
        return pair;
    }

    private static int checkRows(JSONObject result, ToLongFunction<JSONObject> oracle) {
        JSONArray checks = result.getJSONArray("checks");
        require(checks.length() > 0, "missing comparisons");
        for (int i = 0; i < checks.length(); ++i) {
            JSONObject row = checks.getJSONObject(i);
            long jvm = oracle.applyAsLong(row.getJSONObject("inputs"));
            require(row.getBoolean("verified") && row.getLong("actual") == jvm
                    && row.getLong("sourceInterpreter") == jvm, "JVM mismatch: " + row);
        }
        return checks.length();
    }

    private void unary(String name, JSONObject domain, IntToLongFunction oracle) throws Exception {
        JSONArray points = new JSONArray();
        for (int n : new int[]{-35792, -35791, -137, -1, 0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 35791, 35792}) {
            points.put(new JSONObject().put("x", n));
        }
        JSONObject options = new JSONObject().put("points", points).put("challengeCount", 53);
        rows += checkRows(analyze(original, null, name, domain, options), p -> oracle.applyAsLong(p.getInt("x")));
    }

    private void expressions() throws Exception {
        JSONObject broad = x(-2000000000, 2000000000), full = x(Integer.MIN_VALUE, Integer.MAX_VALUE);
        unary("signed", broad, ScheduleMath::signed);
        unary("bounded", broad, ScheduleMath::bounded);
        unary("crop", broad, ScheduleMath::crop);
        unary("inverted", broad, ScheduleMath::inverted);
        unary("masked", broad, ScheduleMath::masked);
        unary("shift", broad, ScheduleMath::shift);
        unary("windowAnd", broad, ScheduleMath::windowAnd);
        unary("windowOr", broad, ScheduleMath::windowOr);
        unary("grouped", broad, ScheduleMath::grouped);
        unary("ungrouped", broad, ScheduleMath::ungrouped);
        unary("affine", broad, ScheduleMath::affine);
        unary("earlierLocal", x(-500000, 500000), ScheduleMath::earlierLocal);
        unary("restrictedMin", full, ScheduleMath::restrictedMin);
        unary("endpoint", full, ScheduleMath::endpoint);
        unary("composite", x(-500000, 500000), ScheduleMath::composite);
        unary("lazy", broad, ScheduleMath::lazy);
        JSONObject a = new JSONObject().put("now", range(0, 2000000000000L)).put("delay", range(1, YEAR));
        JSONObject b = new JSONObject().put("now", range(0, 2000000000000L)).put("interval", range(0, YEAR));
        rows += checkRows(analyze(original, null, "first", a, new JSONObject().put("challengeCount", 53)),
                p -> ScheduleMath.first(p.getLong("now"), p.getInt("delay")));
        rows += checkRows(analyze(original, null, "composed", b, new JSONObject().put("challengeCount", 53)),
                p -> ScheduleMath.composed(p.getLong("now"), p.getInt("interval")));
    }

    private static JSONObject discrepancy(JSONObject result, String variable, long input, long before, long after) {
        JSONObject w = result.getJSONObject("witness"), replay = w.getJSONObject("sourceReplay");
        require(before != after && result.getString("status").equals("different")
                && w.getBoolean("bothPackagesReplayed") && w.getJSONObject("inputs").getLong(variable) == input
                && w.getLong("reference") == before && w.getLong("candidate") == after
                && replay.getJSONObject("reference").getLong("result") == before
                && replay.getJSONObject("candidate").getLong("result") == after, "unreproducible difference");
        return w;
    }

    private void ticks() throws Exception {
        int direct = 0;
        JSONArray deltas = new JSONArray();
        for (int interval : new int[]{0, 15, 51, YEAR}) {
            long period = 60000L * interval, tick = DUE + period - 1;
            JSONObject domain = new JSONObject().put("now", range(0, DUE + period + 17));
            JSONObject bindings = new JSONObject().put("due", DUE).put("interval", interval);
            JSONArray points = new JSONArray();
            for (long n : new long[]{DUE - 1, DUE, DUE + 1, tick, tick + 1, tick + 2}) {
                points.put(new JSONObject().put("now", n));
            }
            JSONObject options = new JSONObject().put("bindings", bindings).put("points", points).put("challengeCount", 53);
            rows += checkRows(analyze(original, null, "next", domain, options),
                    p -> ScheduleMath.next(DUE, p.getLong("now"), interval));
            if (interval == 0) continue;
            JSONObject equal = analyze(original, same, "next", domain, new JSONObject().put("bindings", bindings));
            require(equal.getBoolean("equivalenceEstablished") && equal.getLong("evaluatedPairs") == 0
                    && equal.getJSONArray("regions").getJSONObject(1).getString("method")
                       .equals("exact_identity_over_shared_truncated_quotients"), "rewrite not proven");
            JSONObject pair = analyze(original, changed, "next", domain, new JSONObject().put("bindings", bindings));
            JSONObject w = discrepancy(pair, "now", tick, ScheduleMath.next(DUE, tick, interval),
                    BoundaryChange.next(DUE, tick, interval));
            require(w.getJSONObject("probe").getString("kind").equals("affine_integer_quotient_boundary"),
                    "missing quotient witness");
            deltas.put(tick);
            long radius = Math.min(1000000, period / 2);
            for (long n = tick - radius; n <= tick + radius; ++n) {
                long expected = ScheduleMath.next(DUE, n, interval);
                require(Equivalent.next(DUE, n, interval) == expected
                        && (BoundaryChange.next(DUE, n, interval) != expected) == (n == tick), "JVM tick");
                direct++;
            }
        }
        long divisor = 31536000000L;
        for (long p : new long[]{divisor - 1, -divisor}) {
            JSONObject domain = p < 0 ? x(-divisor - 3, -1) : x(0, divisor + 3);
            discrepancy(analyze(same, changed, "quotient", domain, new JSONObject()), "x", p,
                    Equivalent.quotient(p), BoundaryChange.quotient(p));
        }
        receipt.put("tickWitnesses", deltas).put("jvmSchedulingTriples", direct);
    }

    private void guards() throws Exception {
        JSONObject domain = x(-4000000, 4000000);
        JSONObject pair = analyze(same, changed, "amount", domain, new JSONObject());
        JSONObject w = discrepancy(pair, "x", 137, Equivalent.amount(137), BoundaryChange.amount(137));
        JSONArray events = w.getJSONObject("sourceReplay").getJSONObject("candidate").getJSONArray("events");
        int site = changed.indexOf("return 0;", changed.indexOf("static long amount"));
        require(events.length() == 3 && !events.getJSONObject(0).getBoolean("taken")
                && events.getJSONObject(1).getBoolean("taken") && events.getJSONObject(2).getInt("byte") == site,
                "missing branch trace");
        JSONObject equal = analyze(same, changed, "reserve", domain, new JSONObject());
        require(equal.getBoolean("equivalenceEstablished") && equal.getJSONArray("regions").length() == 3,
                "unexpected min/max refinement");
        JSONObject pulse = analyze(same, changed, "pulse", domain, new JSONObject());
        discrepancy(pulse, "x", 137, Equivalent.pulse(137), BoundaryChange.pulse(137));
        JSONObject composed = analyze(same, changed, "composed", domain, new JSONObject());
        require(composed.getBoolean("equivalenceEstablished") && composed.getLong("evaluatedPairs") == 0,
                "nested extrema were not independently aligned");
        int direct = 0;
        for (int n = -4000000; n <= 4000000; ++n) {
            require(Equivalent.reserve(n) == BoundaryChange.reserve(n)
                    && Equivalent.composed(n) == BoundaryChange.composed(n)
                    && (Equivalent.pulse(n) != BoundaryChange.pulse(n)) == (n == 137)
                    && (Equivalent.amount(n) != BoundaryChange.amount(n)) == (n == 137)
                    && ScheduleMath.windowAnd(n) == ScheduleMath.windowOr(n), "JVM guard");
            direct++;
        }
        JSONObject helper = analyze(same, changed, "adjusted", x(0, YEAR), new JSONObject());
        JSONObject diff = discrepancy(helper, "x", 35791, Equivalent.adjusted(35791), BoundaryChange.adjusted(35791));
        JSONArray trace = diff.getJSONObject("sourceReplay").getJSONObject("candidate").getJSONArray("events");
        boolean call = false, guard = false;
        for (int i = 0; i < trace.length(); i++) {
            JSONObject row = trace.getJSONObject(i);
            if (row.optString("method").equals("safeMillis") && row.getLong("value") == 0) call = true;
            if (row.optString("comparison").equals("ge") && row.getBoolean("taken")
                    && row.getInt("operatorByte") == changed.indexOf(">= 35791")) guard = true;
        }
        require(call && guard, "missing helper or guard site");
        for (int n = 0; n <= YEAR; ++n) {
            require((Equivalent.adjusted(n) != BoundaryChange.adjusted(n)) == (n == 35791), "JVM helper");
        }
        receipt.put("jvmGuardInputsPerPair", direct).put("jvmHelperInputs", YEAR + 1)
                .put("nestedGuardDifference", 137).put("composedGuardRegions", composed.getJSONArray("regions").length());
    }

    private JSONObject measure(int n, boolean reserve) throws Exception {
        String method = reserve ? "reserve" : "amount";
        long value = reserve ? Equivalent.reserve(n) : Equivalent.amount(n);
        JSONObject source = new JSONObject().put("kind", "observation").put("purpose", "acquisition")
                .put("id", "Equivalent." + method).put("revision", sha(same));
        return new JSONObject().put("inputs", new JSONObject().put("x", n)).put("output", value).put("source", source);
    }

    private JSONObject fit(boolean reserve) throws Exception {
        JSONArray rows = new JSONArray();
        for (int n : new int[]{64, 900000, 1200000, 4000000}) rows.put(measure(n, reserve));
        JSONObject data = new JSONObject().put("model", "piecewise_affine").put("variables", new JSONArray().put("x"))
                .put("max_splits", 1).put("examples", rows);
        return NativeControlKernel.call(new JSONObject().put("operation", "reasoning.refine").put("acquisition", data));
    }

    private JSONObject compareFit(String source, String method, JSONObject fit, int conflicts) throws Exception {
        JSONObject pin = new JSONObject().put("acquisition", fit.getJSONObject("acquisition"))
                .put("acquisitionSha256", fit.getString("acquisitionSha256")).put("sourceSha256", fit.getString("sourceSha256"));
        JSONObject options = new JSONObject().put("compareAcquisition", pin);
        JSONObject pair = analyze(source, null, method, x(64, 4000000), options).getJSONObject("comparison");
        JSONObject recovered = pair.getJSONObject("candidate");
        require(!pair.getBoolean("authorizedForActivation") && !pair.getBoolean("activationPerformed")
                && !pair.getBoolean("heldoutAssessmentPerformed") && !pair.getBoolean("observationsRecorded")
                && !pair.getBoolean("retained") && !pair.getBoolean("javaExecuted")
                && recovered.getString("acquisitionSha256").equals(pin.getString("acquisitionSha256"))
                && recovered.getString("inducedSourceSha256").equals(pin.getString("sourceSha256"))
                && recovered.getInt("observationsReplayed") == pin.getJSONObject("acquisition").getJSONArray("examples").length()
                && recovered.getInt("observationsComparedToSource") == recovered.getInt("observationsReplayed")
                && recovered.getInt("observationDisagreements") == conflicts,
                "invalid fit scope or binding");
        return pair;
    }

    private void acquisition() throws Exception {
        JSONObject active = fit(true);
        JSONObject wrong = compareFit(same, "reserve", active, 0).getJSONObject("witness");
        int n = wrong.getJSONObject("inputs").getInt("x");
        require(wrong.getBoolean("bothPackagesReplayed") && !wrong.getBoolean("newMeasurement")
                && wrong.getLong("reference") == Equivalent.reserve(n) && wrong.getLong("candidate") != Equivalent.reserve(n),
                "missing initial disagreement");

        // Only a new call to the precompiled JVM fixture may supply an answer.
        int rounds = 0;
        while (active.getString("status").equals("measurement_needed")) {
            JSONObject probe = active.getJSONObject("probe");
            int requested = probe.getJSONObject("inputs").getInt("x");
            require(++rounds <= 20 && requested >= 64 && requested <= 4000000, "unexpected refinement probe");
            JSONObject measured = measure(requested, true).put("proposal", probe.getString("proposal"));
            active = NativeControlKernel.call(new JSONObject().put("operation", "reasoning.refine")
                    .put("acquisition", active.getJSONObject("acquisition")).put("observation", measured));
        }
        JSONObject equal = compareFit(same, "reserve", active, 0);
        require(rounds > 0 && equal.getBoolean("equivalenceEstablished") && equal.getLong("evaluatedPairs") == 0,
                "refined guarded rule did not match the bounded source");
        JSONObject affine = fit(false);
        JSONObject w = compareFit(changed, "amount", affine, 0).getJSONObject("witness");
        require(w.getJSONObject("inputs").getInt("x") == 137 && w.getLong("candidate") == Equivalent.amount(137)
                && w.getLong("reference") == BoundaryChange.amount(137) && w.getBoolean("bothPackagesReplayed")
                && w.getJSONObject("sourceReplay").getJSONObject("reference").getLong("result") == BoundaryChange.amount(137),
                "unseen isolated difference was not replayed");
        JSONObject rows = affine.getJSONObject("acquisition");
        rows.getJSONArray("examples").put(measure(137, false));
        JSONObject expanded = NativeControlKernel.call(new JSONObject().put("operation", "reasoning.refine")
                .put("acquisition", rows));
        JSONObject known = compareFit(changed, "amount", expanded, 1).getJSONObject("witness");
        require(known.getJSONObject("inputs").getInt("x") == 137 && !known.getBoolean("newMeasurement")
                && known.getJSONObject("probe").getString("kind").equals("replayed_acquisition_input"),
                "known interior disagreement was not isolated");
        receipt.put("activeMeasurements", rounds).put("initialFitDisagreement", n).put("isolatedFitDifference", 137);
    }

    private void guardCells() throws Exception {
        JSONObject domain = new JSONObject().put("x", range(0, 1000000)).put("y", range(0, 1000000));
        JSONObject equal = analyze(same, changed, "crossing", domain, new JSONObject().put("challengeCount", 1));
        require(equal.getBoolean("equivalenceEstablished") && equal.getJSONArray("regions").length() == 16,
                "crossed guard alignment");
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        int[][] xs = {{0,136}, {137,137}, {138,138}, {139,1000000}};
        int[][] ys = {{0,41}, {42,42}, {43,43}, {44,1000000}};
        for (int[] x : xs) {
            for (int[] y : ys) {
                long reference = Equivalent.crossing(x[0], y[0]);
                require(reference == BoundaryChange.crossing(x[0], y[0]), "commuted JVM cell");
                digest.update(java.nio.ByteBuffer.allocate(56)
                        .putLong(x[0]).putLong(x[1]).putLong(x[0])
                        .putLong(y[0]).putLong(y[1]).putLong(y[0]).putLong(reference).array());
            }
        }
        String rowDigest = HexFormat.of().formatHex(digest.digest());
        int actual = 0;
        for (String side : new String[]{"reference", "candidate"}) {
            boolean left = side.equals("reference");
            JSONObject result = analyze(left ? same : changed, null, "crossing", domain,
                    new JSONObject().put("challengeCount", 1));
            JSONArray checks = result.getJSONArray("checks");
            int anchors = 0, hits = 0;
            for (int i = 0; i < checks.length(); ++i) {
                JSONObject row = checks.getJSONObject(i);
                JSONObject point = row.getJSONObject("inputs");
                int x = point.getInt("x"), y = point.getInt("y");
                long expected = x == 137 && y == 42 ? 1 : 0;
                require(Equivalent.crossing(x, y) == expected && BoundaryChange.crossing(x, y) == expected
                        && row.getLong("actual") == expected && row.getLong("sourceInterpreter") == expected
                        && row.getBoolean("verified"), "crossed anchor did not replay");
                if (row.has("guardCell")) ++anchors;
                if (expected == 1) ++hits;
                ++actual;
            }
            require(hits == 1 && anchors == 16, "only nonzero guard cell was skipped");
            for (JSONObject coverage : new JSONObject[]{result.getJSONObject("guardCoverage"),
                    equal.getJSONObject(side).getJSONObject("guardCoverage")}) {
                require(coverage.getString("rowsSha256").equals(rowDigest) && coverage.getInt("checkedCells") == 16
                        && !coverage.getBoolean("domainExhausted"), "bounded guard replay digest");
            }
        }
        receipt.put("guardCellRowsSha256", rowDigest).put("guardCellsPerMethod", 16)
                .put("guardJvmReplayRows", actual);
    }

    private void polynomialGrid() throws Exception {
        JSONObject domain = new JSONObject().put("now", range(0, 3000000000000L)).put("enabled", range(0, 1));
        JSONObject equal = analyze(same, changed, "flagged", domain, new JSONObject());
        JSONObject region = equal.getJSONArray("regions").getJSONObject(0);
        require(equal.getBoolean("equivalenceEstablished") && region.getBoolean("bothPackagesReplayed")
                && region.getString("method").equals("exact_bounded_integer_polynomial_grid")
                && region.getInt("checkedInputs") == 4 && region.getJSONObject("degreeBounds").getInt("enabled") == 2,
                "missing finite-domain proof");

        // Independently rebuild the signed big-endian evidence from the JVM.
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        for (long now : new long[]{0, 1, 123, 1700000000000L, 3000000000000L}) {
            for (int enabled = 0; enabled <= 1; ++enabled) {
                long reference = Equivalent.flagged(now, enabled);
                require(reference == BoundaryChange.flagged(now, enabled), "JVM flag discrepancy");
                if (now <= 1) {
                    digest.update(java.nio.ByteBuffer.allocate(24).putLong(enabled).putLong(now).putLong(reference).array());
                }
            }
        }
        String rowsSha = HexFormat.of().formatHex(digest.digest());
        require(region.getString("rowsSha256").equals(rowsSha), "polynomial evidence digest");
        domain.put("enabled", range(0, 2));
        JSONObject wider = analyze(same, changed, "flagged", domain, new JSONObject()).getJSONObject("witness");
        long now = wider.getJSONObject("inputs").getLong("now");
        require(wider.getJSONObject("inputs").getInt("enabled") == 2
                && wider.getLong("reference") == Equivalent.flagged(now, 2)
                && wider.getLong("candidate") == BoundaryChange.flagged(now, 2), "unbounded flag claim");

        JSONArray rows = new JSONArray();
        for (int n : new int[]{0, 1, 999}) {
            JSONObject origin = new JSONObject().put("kind", "observation").put("purpose", "acquisition")
                    .put("id", "Equivalent.interior").put("revision", sha(same));
            rows.put(new JSONObject().put("inputs", new JSONObject().put("x", n))
                    .put("output", Equivalent.interior(n)).put("source", origin));
        }
        JSONObject data = new JSONObject().put("model", "piecewise_affine").put("max_splits", 0).put("examples", rows);
        JSONObject fit = NativeControlKernel.call(new JSONObject().put("operation", "reasoning.refine").put("acquisition", data));
        JSONObject pin = new JSONObject().put("acquisition", data).put("acquisitionSha256", fit.getString("acquisitionSha256"))
                .put("sourceSha256", fit.getString("sourceSha256"));
        JSONObject options = new JSONObject().put("compareAcquisition", pin);
        JSONObject pair = analyze(changed, null, "interior", x(0, 999), options).getJSONObject("comparison");
        JSONObject w = pair.getJSONObject("witness");
        require(w.getJSONObject("inputs").getInt("x") == 2 && w.getBoolean("bothPackagesReplayed")
                && !w.getBoolean("newMeasurement") && w.getLong("reference") == BoundaryChange.interior(2)
                && w.getLong("candidate") == Equivalent.interior(2)
                && w.getJSONObject("probe").getString("kind").equals("bounded_polynomial_grid"),
                "interior counterexample did not reproduce in fixed JVM methods");
        int differences = 0;
        for (int n = 0; n <= 999; ++n) {
            if (Equivalent.interior(n) != BoundaryChange.interior(n)) differences++;
        }
        require(differences == 997, "unexpected finite cubic behavior");
        receipt.put("flagProofRowsSha256", rowsSha).put("interiorJvmDifferences", differences);
    }

    private void casts() throws Exception {
        JSONObject full = x(Integer.MIN_VALUE, Integer.MAX_VALUE);
        unary("promoted", full, ScheduleMath::promoted);
        unary("promotedExact", full, ScheduleMath::promotedExact);
        unary("negateLong", full, ScheduleMath::negateLong);
        unary("guardedCast", full, ScheduleMath::guardedCast);
        overflow("delayed", x(1, YEAR), 35792, ScheduleMath::delayed);
        overflow("delayedExact", x(1, YEAR), 35792, ScheduleMath::delayedExact);
        overflow("negateInt", full, Integer.MIN_VALUE, ScheduleMath::negateInt);
        JSONObject pair = analyze(same, changed, "placement", x(-4000, 4000), new JSONObject());
        int point = pair.getJSONObject("witness").getJSONObject("inputs").getInt("x");
        JSONObject w = discrepancy(pair, "x", point, Equivalent.placement(point), BoundaryChange.placement(point));
        JSONObject replay = w.getJSONObject("sourceReplay");
        JSONArray before = replay.getJSONObject("reference").getJSONArray("events");
        JSONArray after = replay.getJSONObject("candidate").getJSONArray("events");
        require(before.getJSONObject(0).getString("event").equals("cast")
                && before.getJSONObject(1).getString("type").equals("long")
                && after.getJSONObject(0).getString("type").equals("int")
                && after.getJSONObject(1).getString("event").equals("cast"), "cast site/order");
        int direct = 0;
        for (int n = -4000; n <= 4000; ++n) {
            require(Equivalent.placement(n) == n * 4294967296L && BoundaryChange.placement(n) == n, "JVM cast");
            direct++;
        }
        receipt.put("jvmShiftCastPairs", direct).put("castShiftWitness", point);
    }

    private void rejects(String name, IntToLongFunction oracle) throws Exception {
        try {
            analyze(original, null, name, x(1, YEAR), new JSONObject());
            throw new AssertionError(name + ": unproved expression accepted");
        } catch (IllegalStateException expected) {
            require(expected.getMessage().contains("E_RANGE"), name + ": wrong rejection");
        }
        try {
            long value = oracle.applyAsLong(YEAR);
            require(name.equals("wrap") && value != 60000L * YEAR, name + ": expected JVM overflow");
        } catch (ArithmeticException expected) {
            require(!name.equals("wrap"), name + ": wrapping operator threw");
        }
        rejections++;
    }

    private void overflow(String method, JSONObject domain, int failure, IntToLongFunction oracle) throws Exception {
        JSONObject result = analyze(original, null, method, domain, new JSONObject().put("diagnoseOverflow", true));
        require(result.getString("status").equals("rejected_range") && !result.has("expression")
                && !result.getBoolean("wp09Executed") && !result.getBoolean("rejectedSourceExecuted"),
                method + ": original must remain rejected");
        JSONObject detail = result.getJSONObject("overflow");
        if (method.equals("correlated")) {
            require(detail.getString("outcome").equals("not_established") && detail.isNull("witness"),
                    "conservative range failure misreported as an overflow");
            for (int n : new int[]{Integer.MIN_VALUE, -1, 0, 1, Integer.MAX_VALUE}) {
                require(oracle.applyAsLong(n) == 0, "correlated JVM case");
            }
            return;
        }
        JSONObject w = detail.getJSONObject("witness"), neighbor = w.getJSONObject("safeNeighbor");
        int good = neighbor.getJSONObject("inputs").getInt("x");
        require(w.getJSONObject("inputs").getInt("x") == failure && Math.abs((long) failure - good) == 1
                && oracle.applyAsLong(good) == neighbor.getLong("returned"), method + ": bad neighbor");
        try {
            long actual = oracle.applyAsLong(failure);
            require(w.getString("effect").equals("wrapped_int") && w.getLong("wrappedValue") == actual,
                    method + ": wrong JVM wrap");
        } catch (ArithmeticException expected) {
            require(w.getString("effect").equals("ArithmeticException") && w.isNull("wrappedValue"),
                    method + ": wrong exact arithmetic failure");
        }
        overflows++;
    }

    private void widths() throws Exception {
        rejects("wrap", ScheduleMath::wrap);
        rejects("exact", ScheduleMath::exact);
        rejects("eager", ScheduleMath::eager);
        rejects("eagerGuard", ScheduleMath::eagerGuard);
        overflow("wrap", x(1, YEAR), 35792, ScheduleMath::wrap);
        overflow("wrap", x(-YEAR, -1), -35792, ScheduleMath::wrap);
        overflow("exact", x(1, YEAR), 35792, ScheduleMath::exact);
        overflow("guardedLimit", x(-500000, YEAR), 35791, ScheduleMath::guardedLimit);
        overflow("lowerLimit", x(Integer.MIN_VALUE, 0), Integer.MIN_VALUE, ScheduleMath::lowerLimit);
        overflow("upperLimit", x(0, Integer.MAX_VALUE), Integer.MAX_VALUE, ScheduleMath::upperLimit);
        overflow("correlated", x(Integer.MIN_VALUE, Integer.MAX_VALUE), 0, ScheduleMath::correlated);
    }

    private void proposal(String name, ToLongFunction<JSONObject> oracle) throws Exception {
        JSONObject domain = x(1, YEAR);
        if (name.equals("nested")) domain.put("now", range(123, 3000000000000L));
        JSONObject options = new JSONObject().put("diagnoseOverflow", true).put("suggestLiteralWidening", true);
        JSONObject result = analyze(original, null, name, domain, options);
        JSONObject proposal = result.getJSONObject("widening");
        JSONObject edit = proposal.getJSONObject("edit"), pin = proposal.getJSONObject("candidate");
        require(result.getString("status").equals("rejected_range") && !result.has("expression")
                && !result.getBoolean("rejectedSourceExecuted") && proposal.getString("status").equals("validated_candidate")
                && !proposal.getBoolean("applied") && !proposal.getBoolean("authorizedForActivation")
                && !proposal.getBoolean("javaExecuted") && proposal.getBoolean("wp09Executed"), "proposal scope");
        int at = original.indexOf("60000", original.indexOf("static long " + name + "(")) + 5;
        int offset = original.substring(0, at).getBytes(UTF_8).length;
        require(edit.getString("insert").equals("L") && edit.getString("path").equals("a.java")
                && offset == edit.getInt("byteStart") && offset == edit.getInt("byteEnd")
                && sha(original).equals(edit.getString("expectedSourceFileSha256")), "wrong UTF-8 site");

        // Independently expected bytes stay inert and in memory. The proposal is
        // never applied to a file, submitted to javac, or used to select a class.
        String expected = original.substring(0, at) + "L" + original.substring(at);
        require(sha(expected).equals(pin.getString("sourceFileSha256")), "unreproducible candidate bytes");
        JSONObject replay = analyze(expected, null, name, domain, new JSONObject().put("challengeCount", 53));
        require(replay.getString("sourceSha256").equals(pin.getString("sourceSha256"))
                && replay.getString("packageRevision").equals(pin.getString("packageRevision")), "candidate revision");
        wideningChecks += checkRows(replay, oracle);
        wideningChecks += checkRows(proposal, oracle);
        JSONArray checks = proposal.getJSONArray("checks");
        int normal = 0;
        for (int i = 0; i < checks.length(); ++i) {
            JSONObject row = checks.getJSONObject(i);
            boolean safe = row.getJSONObject("inputs").getInt("x") <= 35791;
            String kind = safe ? "unchanged_normal_return" : "single_operation_widened";
            require(kind.equals(row.getString("validation")), "wrong proposal validation");
            if (safe) normal++;
        }
        JSONObject witness = result.getJSONObject("overflow").getJSONObject("witness");
        JSONObject bad = witness.getJSONObject("inputs"), good = witness.getJSONObject("safeNeighbor").getJSONObject("inputs");
        require(bad.getInt("x") == 35792 && good.getInt("x") == 35791 && bad.optLong("now") == good.optLong("now")
                && proposal.getLong("witnessResult") == oracle.applyAsLong(bad)
                && proposal.getLong("safeNeighborResult") == oracle.applyAsLong(good)
                && normal > 0 && normal < checks.length() && proposal.getInt("checkedInputs") == checks.length()
                && proposal.getInt("unchangedNormalInputs") == normal
                && proposal.getInt("matchedWidenedInputs") == checks.length() - normal, "widening receipt");
    }

    private void proposals() throws Exception {
        proposal("wrap", p -> ScheduleMath.wideWrap(p.getInt("x")));
        proposal("exact", p -> ScheduleMath.wideExact(p.getInt("x")));
        proposal("nested", p -> ScheduleMath.wideNested(p.getLong("now"), p.getInt("x")));
        int preserved = 0;
        for (int n = 1; n <= YEAR; ++n) {
            long expected = 60000L * n;
            require(ScheduleMath.wideWrap(n) == expected && ScheduleMath.wideExact(n) == expected
                    && ScheduleMath.wideNested(123, n) == expected + 123, "unexpected wide JVM value");
            if (n <= 35791) {
                require(ScheduleMath.wrap(n) == expected && ScheduleMath.exact(n) == expected
                        && ScheduleMath.nested(123, n) == expected + 123, "safe input changed");
                preserved++;
            } else {
                require(ScheduleMath.wrap(n) != expected && ScheduleMath.nested(123, n) != expected + 123,
                        "expected JVM wrap");
            }
        }
        receipt.put("jvmWidenedInputsPerMethod", YEAR).put("jvmUnchangedInputs", preserved);
    }

    public static void main(String[] args) throws Exception {
        JSONObject build = NativeControlKernel.call(new JSONObject().put("operation", "foundation.inspect"));
        String revision = build.getString("controlSourceRevision");
        String dirty = build.getString("sourceDirtyAtBuild");
        require(args.length == 2 && (args[0].isEmpty() || args[0].equals(revision)), "revision mismatch");
        require(!Boolean.parseBoolean(args[1]) || "false".equals(dirty), "not a clean native build");
        IntegerSemanticProbe probe = new IntegerSemanticProbe();
        probe.expressions();
        probe.ticks();
        probe.guards();
        probe.widths();
        probe.casts();
        probe.acquisition();
        probe.polynomialGrid();
        probe.guardCells();
        probe.proposals();
        System.out.println(probe.receipt.put("status", "CONTROL_INTEGER_JNI_PASS")
                .put("controlSourceRevision", revision).put("sourceDirtyAtBuild", dirty)
                .put("wp09Revision", build.getString("wp09Revision")).put("jvmVersion", Runtime.version().toString())
                .put("jvmInterpreterWp09Checks", probe.rows).put("wideningChecks", probe.wideningChecks)
                .put("overflowWitnessNeighborPairs", probe.overflows).put("rangeRejections", probe.rejections)
                .put("androidDeviceExecuted", false).put("activationPerformed", false));
    }
}
