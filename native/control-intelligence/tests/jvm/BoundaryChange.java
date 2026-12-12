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

    static long amount(long x) {
        if (x < 137) return x + x + 1;
        if (x < 138) return 0;
        return x + x + 1;
    }
}
