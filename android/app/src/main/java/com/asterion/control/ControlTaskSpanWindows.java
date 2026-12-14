package com.asterion.control;

import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.io.OutputStreamWriter;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;

/** Streaming UTF-8 windows for the existing authenticated task-span format.
 * Content-defined cuts are byte-for-byte compatible with task-spans/1.
 * The owning store still authenticates every page and commits its root. */
final class ControlTaskSpanWindows {
    static final int PAGE_MAX = 64 * 1024;
    interface Sink { void accept(byte[] page) throws Exception; }
    interface Source { byte[] read(int index) throws Exception; }
    private ControlTaskSpanWindows() {}

    private static final class Cuts extends OutputStream {
        final Sink sink;
        final byte[] buffer = new byte[PAGE_MAX];
        int size, hash;
        long length;
        Cuts(Sink sink) { this.sink = sink; }
        @Override public void write(int unit) throws IOException {
            buffer[size++] = (byte) unit;
            int value = (unit & 255) * 0x9e3779b9;
            hash = (hash << 1) + (value ^ (value >>> 16));
            if (size == PAGE_MAX || (size >= 8192 && (hash & 16383) == 0)) emit();
        }
        @Override public void write(byte[] bytes, int offset, int count) throws IOException {
            for (int i = 0; i < count; i++) write(bytes[offset + i]);
        }
        void emit() throws IOException {
            if (size == 0) return;
            try {
                sink.accept(Arrays.copyOf(buffer, size));
                length = Math.addExact(length, size);
            } catch (Exception failure) {
                throw new IOException("task_span_write_failed", failure);
            }
            size = 0;
            hash = 0;
        }
        @Override public void close() throws IOException { emit(); }
    }

    static long encode(String text, Sink sink) throws IOException {
        Cuts cuts = new Cuts(sink);
        try (OutputStreamWriter writer = new OutputStreamWriter(cuts, StandardCharsets.UTF_8)) {
            // Avoid OutputStreamWriter.write(String) copying an entire row into
            // a temporary char array. Its encoder retains split surrogate pairs.
            for (int offset = 0; offset < text.length();) {
                int count = Math.min(8192, text.length() - offset);
                writer.write(text, offset, count);
                offset += count;
            }
        }
        return cuts.length;
    }

    private static final class Pages extends InputStream {
        final Source source;
        final int count;
        final long length;
        int index, position;
        long consumed;
        byte[] page = new byte[0];
        Pages(long length, int count, Source source) throws IOException {
            if (length <= 0 || length > (long) count * PAGE_MAX || count <= 0)
                throw new IOException("invalid_task_size");
            this.length = length;
            this.count = count;
            this.source = source;
        }
        boolean next() throws IOException {
            if (position < page.length) return true;
            if (index == count) {
                if (consumed != length) throw new IOException("incomplete_task_spans");
                return false;
            }
            try { page = source.read(index++); }
            catch (Exception failure) { throw new IOException("task_span_read_failed", failure); }
            position = 0;
            if (page == null || page.length == 0 || page.length > PAGE_MAX || page.length > length - consumed)
                throw new IOException("invalid_task_span");
            consumed += page.length;
            return true;
        }
        @Override public int read() throws IOException { return next() ? page[position++] & 255 : -1; }
        @Override public int read(byte[] out, int offset, int requested) throws IOException {
            if (requested == 0) return 0;
            if (!next()) return -1;
            int n = Math.min(requested, page.length - position);
            System.arraycopy(page, position, out, offset, n);
            position += n;
            return n;
        }
    }

    static String decode(long bytes, int count, Source source) throws IOException {
        // Decode across page boundaries, preserving UTF-8 code points even
        // where a content-defined cut falls inside a multibyte character.
        Pages pages = new Pages(bytes, count, source);
        StringBuilder text = new StringBuilder((int) Math.min(bytes, PAGE_MAX));
        try (InputStreamReader reader = new InputStreamReader(pages, StandardCharsets.UTF_8.newDecoder()
                .onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT))) {
            char[] chars = new char[8192];
            for (int n; (n = reader.read(chars)) != -1;) text.append(chars, 0, n);
        }
        return text.toString();
    }
}
