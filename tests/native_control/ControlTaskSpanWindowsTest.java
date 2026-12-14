package com.asterion.control;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Random;

/** Inert host fixture; no Android runtime or owner storage is used. */
public final class ControlTaskSpanWindowsTest {
    private static List<byte[]> legacy(byte[] data) {
        List<byte[]> pages = new ArrayList<>();
        for (int start = 0, end; start < data.length; start = end) {
            int hash = 0; end = start;
            do {
                int value = (data[end++] & 255) * 0x9e3779b9;
                hash = (hash << 1) + (value ^ (value >>> 16));
            } while (end < data.length && end - start < 64 * 1024 && (end - start < 8192 || (hash & 16383) != 0));
            pages.add(Arrays.copyOfRange(data, start, end));
        }
        return pages;
    }
    private static void require(boolean value) { if (!value) throw new AssertionError(); }
    interface Checked { void run() throws Exception; }
    private static void rejects(Checked operation) throws Exception {
        try { operation.run(); } catch (IOException expected) { return; }
        throw new AssertionError("corrupt extent accepted");
    }
    private static long check(String text) throws Exception {
        byte[] old = text.getBytes(StandardCharsets.UTF_8);
        List<byte[]> expected = legacy(old), actual = new ArrayList<>();
        long n = ControlTaskSpanWindows.encode(text, actual::add);
        require(n == old.length && expected.size() == actual.size());
        for (int i = 0; i < actual.size(); i++) require(Arrays.equals(expected.get(i), actual.get(i)));
        if (n > 0) require(ControlTaskSpanWindows.decode(n, actual.size(), actual::get).equals(new String(old, StandardCharsets.UTF_8)));
        return n;
    }
    public static void main(String[] args) throws Exception {
        long bytes = 0;
        for (int n : new int[]{0, 1, 8191, 8192, 8193, 65535, 65536, 65537, 131073}) bytes += check("x".repeat(n));
        bytes += check("x".repeat(8191) + "\ud83d\ude00" + "y".repeat(65535) + "\u00e9");
        Random random = new Random(19703);
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < 1_000_000; i++) text.appendCodePoint(new int[]{'a', 'Z', 0x00e9, 0x6f22, 0x1f680}[random.nextInt(5)]);
        bytes += check(text.toString());
        bytes += check("unpaired-\ud800-tail");
        byte[] utf = "\ud83d\ude00".getBytes(StandardCharsets.UTF_8);
        require(ControlTaskSpanWindows.decode(4, 4, i -> new byte[]{utf[i]}).equals("\ud83d\ude00"));
        rejects(() -> ControlTaskSpanWindows.decode(3, 1, i -> new byte[]{1, 2}));
        rejects(() -> ControlTaskSpanWindows.decode(2, 1, i -> new byte[]{1, 2, 3}));
        rejects(() -> ControlTaskSpanWindows.decode(2, 1, i -> new byte[]{(byte)0xc3, 0x28}));
        rejects(() -> ControlTaskSpanWindows.decode(1, 2, i -> new byte[]{1}));
        rejects(() -> ControlTaskSpanWindows.decode(1, 1, i -> {throw new IOException("authentication failure");}));
        rejects(() -> ControlTaskSpanWindows.encode("some text", page -> {throw new IOException("seal failure");}));
        System.out.println("PASS: legacy cut equality, UTF-8 round trips, split code point, 6 failure cases; " + bytes + " encoded bytes");
    }
}
