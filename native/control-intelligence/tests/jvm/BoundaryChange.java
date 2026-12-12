package com.asterion.control;

final class BoundaryChange {
    static long next(long due, long now, int interval) {
        if (interval == 0) return 0;
        long period = Math.multiplyExact(interval, 60000L);
        if (now < due) return due;
        return due + period + ((now - due + 1) / period) * period;
    }

    static long adjusted(int x) { return safeMillis(x) + 10; }

    private static long safeMillis(int n) {
        if (n <= 0 || n >= 35791) return 0;
        return n * 60000;
    }

    static long placement(int x) { return (long)(x << 32); }
    static long quotient(long x) { return (x + 1) / 31536000000L; }
    static long reserve(long x) { return Math.max(8 * x, 8L << 20); }

    static long flagged(long now, int enabled) { return now + 60000L * enabled * enabled; }
    static long interior(int x) { return x * (x - 1L) * (x - 999L); }

    static long pulse(long x) {
        return Math.max(x - 136, 0) - 2 * Math.max(x - 137, 0) + Math.max(x - 138, 0);
    }

    static long crossing(int x, int y) {
        long nearX = Math.max(0L, x - 136L) - 2 * Math.max(0L, x - 137L) + Math.max(0L, x - 138L);
        long nearY = Math.max(0L, y - 41L) - 2 * Math.max(0L, y - 42L) + Math.max(0L, y - 43L);
        return nearY * nearX;
    }

    static long composed(long x) {
        return Math.min(23 - 5 * x, 7 * x + 1) + 7L + Math.max(x * 8L, 1000L);
    }

    static long amount(long x) {
        if (x < 137) return x + x + 1;
        if (x < 138) return 0;
        return x + x + 1;
    }
}
