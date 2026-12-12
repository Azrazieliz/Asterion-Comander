package com.asterion.control;

final class Equivalent {
    static long next(long due, long now, int interval) {
        if (interval == 0) return 0;
        long period = Math.multiplyExact(interval, 60000L);
        if (now < due) return due;
        return due + period + ((now - due) / period) * period;
    }

    static long adjusted(int x) { return safeMillis(x) + 10; }

    private static long safeMillis(int n) {
        if (n <= 0 || n > 35791) return 0;
        return n * 60000;
    }

    static long placement(int x) { return (long)x << 32; }
    static long quotient(long x) { return x / 31536000000L; }
    static long reserve(long x) { return Math.max(8L << 20, x * 8L); }
    static long flagged(long now, int enabled) { return now + 60000L * enabled; }
    static long interior(int x) { return 0; }

    static long pulse(long x) { return 0; }

    static long crossing(int x, int y) {
        long nearX = Math.max(0L, x - 136L) - 2 * Math.max(0L, x - 137L) + Math.max(0L, x - 138L);
        long nearY = Math.max(0L, y - 41L) - 2 * Math.max(0L, y - 42L) + Math.max(0L, y - 43L);
        return nearX * nearY;
    }

    static long composed(long x) {
        return 7L + Math.max(1000L, x * 8L) + Math.min(7 * x + 1, 23 - 5 * x);
    }

    static long amount(long x) { return 2 * x + 1; }
}
