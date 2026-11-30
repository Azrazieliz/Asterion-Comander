package com.asterion.control;

import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.regex.Pattern;

/** Immutable state tied to the exact generated interface document. */
record AssistantInterfaceState(String digest, Map<String, Integer> values) {
    static final Pattern FIELD = Pattern.compile("[A-Za-z][A-Za-z0-9_]{0,23}");
    static final int LIMIT = 100_000;
    private static final Pattern DIGEST = Pattern.compile("[0-9a-f]{64}");

    AssistantInterfaceState {
        if (digest == null || !DIGEST.matcher(digest).matches() || values.size() > 12)
            throw new IllegalArgumentException("invalid_interface_snapshot");
        for (var entry : values.entrySet()) {
            if (!FIELD.matcher(entry.getKey()).matches() || Math.abs((long)entry.getValue()) > LIMIT)
                throw new IllegalArgumentException("invalid_interface_snapshot_field");
        }
        values = Collections.unmodifiableMap(new LinkedHashMap<>(values));
    }
}
