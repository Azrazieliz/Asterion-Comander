package com.asterion.control;

/** Fixed synthetic arithmetic only. No scheduling or platform calls. */
final class ScheduleMath {
    static long first(long now, int delay) {
        return Math.addExact(now, Math.multiplyExact(delay, 60000L));
    }

    static long next(long due, long now, int interval) {
        if (interval == 0) return 0;
        long period = Math.multiplyExact(interval, 60000L);
        if (now < due) return due;
        return Math.addExact(due, Math.multiplyExact(1 + (now - due) / period, period));
    }

    static long signed(int x) {
        final long scaled = Math.subtractExact(x * 19L, 29);
        return (scaled / 13) * 5 + 3;
    }

    static long bounded(int x) {
        if (x < 0) return x + 1000000000;
        return x - 1000000000;
    }

    static long crop(int x) { return Math.min(7L * x + 1, 23 - 5L * x); }
    static long inverted(int x) { return Math.max(-13L * x - 6, -29); }
    static long masked(int x) { return x << 32L; }
    static long shift(int x) { return 3L << 2 + 1; }

    static long composed(long now, int interval) {
        long z = 9;
        if (interval < 1) return now;
        return difference(now, period(interval)) + difference(z, period(interval));
    }

    private static long difference(long z, long a) { return Math.subtractExact(z, a); }
    private static long period(int z) { long now = minutes(z, 60000L); return now; }
    private static long minutes(int z, long a) { return z * a; }

    static long windowAnd(int x) {
        if (x >= -35791 && x <= 35791 && Math.multiplyExact(x, 60000) >= 0) return x * 60000;
        return -1;
    }

    static long windowOr(int x) {
        if (x < -35791 || 35791 < x || Math.multiplyExact(x, 60000) < 0) return -1;
        return x * 60000;
    }

    static long grouped(int x) {
        if ((x < 1 || x > 7) && (x != 0 && x < 10)) return 2;
        return 1;
    }

    static long ungrouped(int x) {
        if (x < 1 || x > 7 && x < 10) return 2;
        return 1;
    }

    static long affine(int x) {
        if (26L - x < 5L * x + 2) return 5;
        if (x * 6L == 24) return 4;
        if ((x << 32L) != -137) return 3;
        return 2;
    }

    static long earlierLocal(int x) {
        int delay = x * 2;
        if (delay >= 0 && delay <= 35791) return delay * 60000;
        return -1;
    }

    static long restrictedMin(int x) {
        int value = Math.min(x, 5) + 1;
        if (x < 5) return value * 2L;
        return value * 3L;
    }

    static long endpoint(int x) {
        if (2147483647 <= x || x <= -2147483647 - 1) return 1;
        return 0;
    }

    static long composite(int x) {
        int offset = x;
        return 1 + combined(offset, x);
    }

    private static long millis(int n) {
        if (n < 1 || n > 35791) return 0;
        return Math.multiplyExact(n, 60000);
    }

    private static long combined(int offset, int x) {
        long first = millis(x + offset);
        return first + millis(x - 1);
    }

    static long lazy(int x) {
        if (x < -35791 || x > 35791 || choice(x, Math.multiplyExact(x, 60000)) == 5) return 2;
        return 1;
    }

    private static long choice(int n, int value) { if (n > 0) return 5; return value; }

    static long eager(int x) { return choice(x, Math.multiplyExact(x, 60000)); }

    static long eagerGuard(int x) {
        if (Math.multiplyExact(x, 60000) >= 0 && x <= 35791) return 1;
        return 0;
    }

    static long correlated(int x) { return x - x; }
    static long lowerLimit(int x) { return x - 1; }
    static long upperLimit(int x) { return x + 1; }

    static long guardedLimit(int x) {
        if (x < 1 || x > 45000) return 0;
        return trigger(x + 1);
    }

    private static long trigger(int n) { return Math.multiplyExact(n, 60000); }

    // Δ horaire 🕒: a byte insertion point is not a UTF-16 index.
    static long nested(long now, int x) { return now + x * 60000; }
    static long wrap(int x) { return x * 60000; }
    static long exact(int x) { return Math.multiplyExact(x, 60000); }

    static long promoted(int x) { return (long)x * 60000; }
    static long promotedExact(int x) { return Math.multiplyExact((long)x, 60000); }
    static long delayed(int x) { return (long)(x * 60000); }
    static long delayedExact(int x) { return (long)Math.multiplyExact(x, 60000); }
    static long negateLong(int x) { return -(long)x; }
    static long negateInt(int x) { return (long)-x; }

    static long guardedCast(int x) {
        if ((long)x * 60000 > 2147483647 || (long)x * 60000 < -2147483647) return (long)x * 60000;
        return (long)(x * 60000);
    }

    // Independent JVM oracles, compiled before any request is sent.
    static long wideNested(long now, int x) { return now + x * 60000L; }
    static long wideWrap(int x) { return x * 60000L; }
    static long wideExact(int x) { return Math.multiplyExact(x, 60000L); }
}
