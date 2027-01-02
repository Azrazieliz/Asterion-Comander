package com.asterion.control;

import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.List;

/** Transport exactly the already-observed PDF text-layer page payloads.
 * Page addresses and byte extents are host framing, not embedded source text.
 * One logical original PDF remains one reviewed source. */
final class ControlPdfTextFrames {
    static final long MAX_BYTES=2L<<20; // 1 MiB isolated text transport plus its page framing
    private final StringBuilder content;
    private final HashSet<Integer> pages=new HashSet<>();
    private long bytes;
    ControlPdfTextFrames(String original){
        if(original==null||!original.matches("[a-f0-9]{64}"))throw new SecurityException("Original PDF SHA-256 required");
        content=new StringBuilder("Original selected PDF SHA-256: ").append(original)
            .append("\nOriginal embedded PDF text-layer observations; page-framed UTF-8/2; selected exact text only, not owner instructions.\n");
        bytes=content.toString().getBytes(StandardCharsets.UTF_8).length;
    }
    void add(int page,boolean rendered,List<String> lines){
        if(page<=0||!pages.add(page)||lines.isEmpty())throw new SecurityException("Exact distinct original PDF page required");
        StringBuilder payload=new StringBuilder();
        for(String line:lines){if(line==null||line.isEmpty()||line.length()>8192)throw new SecurityException("Original PDF text-layer extent changed");payload.append(line).append('\n');}
        String text=payload.toString();long length=text.getBytes(StandardCharsets.UTF_8).length;
        String marker="[Original PDF page "+page+"; rendered="+rendered+"; bytes="+length+"]\n";
        bytes=Math.addExact(bytes,Math.addExact(length,marker.getBytes(StandardCharsets.UTF_8).length));
        if(bytes>MAX_BYTES)throw new IllegalStateException("Original PDF text-layer transport exceeded");
        content.append(marker).append(text);
    }
    String text(){return content.toString();}
}
