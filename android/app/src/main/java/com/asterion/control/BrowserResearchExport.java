package com.asterion.control;

import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashSet;
import java.util.List;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;
import java.util.zip.ZipEntry;
import java.util.zip.ZipOutputStream;

/** Exact portable, owner-selected research originals. No browsing,
 * network client, share intent or partner permission in this component. */
final class BrowserResearchExport {
    private static final String DIRECTORY="browser-research-export-stage";
    private static boolean cleaned;
    private BrowserResearchExport(){}
    record Ref(String id,String digest,String name){
        Ref{
            if(id==null||id.isBlank()||digest==null||!digest.matches("[a-f0-9]{64}")||name==null)
                throw new IllegalArgumentException("Invalid capture selection");
        }
    }
    interface Sources{
        String read(Ref ref)throws Exception;
        boolean current(Ref ref)throws Exception;
    }
    private static void continuing(BooleanSupplier cancelled){
        if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new CancellationException();
    }
    static void requireCurrent(List<Ref> refs,Sources sources,BooleanSupplier cancelled)throws Exception{
        for(Ref ref:refs){continuing(cancelled);if(!sources.current(ref))throw new SecurityException("Original capture revision changed");}
        continuing(cancelled);
    }
    private static void entry(ZipOutputStream zip,String path,byte[] content)throws IOException{
        ZipEntry item=new ZipEntry(path);
        zip.putNextEntry(item);zip.write(content);zip.closeEntry();
    }
    /** Stream source records one at a time; the only retained payload is the
     * private staged ZIP. Metadata comes from validated original records, not
     * picker names or assigned citation numbers. All filenames are owned. */
    static void writeBundle(OutputStream output,List<Ref> refs,Sources sources,BooleanSupplier cancelled)throws Exception{
        if(refs==null||refs.isEmpty())throw new IllegalArgumentException("No reviewed captures selected");
        HashSet<String> ids=new HashSet<>();for(Ref ref:refs)if(!ids.add(ref.id()))throw new SecurityException("Repeated capture selection");
        StringBuilder manifest=new StringBuilder("entry\trecord_sha256\tutf8_bytes\tvisible_text_sha256\trecorded_url_query_fragment_removed\tcaptured_utc\ttitle\textraction_scope\n");
        try(ZipOutputStream zip=new ZipOutputStream(output,StandardCharsets.UTF_8)){
            int index=0;
            for(Ref ref:refs){
                continuing(cancelled);
                if(!sources.current(ref))throw new SecurityException("Original capture revision changed");
                String original=sources.read(ref);int body=BrowserResearchText.validateCapture(original);
                if(!ref.digest().equals(BrowserResearchText.sha(original))||!sources.current(ref))
                    throw new SecurityException("Original capture revision changed");
                byte[] exact=original.getBytes(StandardCharsets.UTF_8);
                String path=String.format(java.util.Locale.ROOT,"captures/source-%04d.txt",++index);
                String[] header=original.substring(0,body-2).split("\n",-1);
                // validateCapture rejects control characters in every header
                // line; no tabs or newlines can alter these TSV field bounds.
                manifest.append(path).append('\t').append(ref.digest()).append('\t').append(exact.length)
                    .append('\t').append(header[4].substring("Visible text SHA-256: ".length()))
                    .append('\t').append(header[1].substring("URL (query/fragment removed): ".length()))
                    .append('\t').append(header[3].substring("Captured UTC: ".length()))
                    .append('\t').append(header[2].substring("Title: ".length()))
                    .append('\t').append(header[5]).append('\n');
                entry(zip,path,exact);
            }
            requireCurrent(refs,sources,cancelled);
            entry(zip,"manifest.tsv",manifest.toString().getBytes(StandardCharsets.UTF_8));
            entry(zip,"README.txt",("Asterion Control — selected Browser Research source captures\n\n"+
                "Each captures/ file is the exact retained UTF-8 Browser source record. manifest.tsv records the whole record SHA-256 and exact byte length, "+
                "visible text SHA-256, recorded URL without query/fragment, original capture UTC, title and extraction scope. "+
                "These are observed retained sources, not verified independent truth, not a live web refresh, and not necessarily a complete page. "+
                "Distinct capture entries need not denote independent sources.\n").getBytes(StandardCharsets.UTF_8));
            continuing(cancelled);
        }
    }
    // A previous interrupted export can leave its plaintext staging copy
    // inside app-private cache. Delete only our owned stages at first use.
    static synchronized void cleanOldStages(File cache){
        if(cleaned)return;cleaned=true;
        try{File[] staged=new File(cache,DIRECTORY).listFiles();
            if(staged!=null)for(File file:staged)if(file.isFile()&&file.getName().matches("research-[a-zA-Z0-9_-]+\\.zip"))file.delete();
        }catch(RuntimeException unavailable){/* Private staging cleanup must not prevent opening the research board. */}
    }
    static synchronized File stage(File cache)throws IOException{
        cleanOldStages(cache);
        File directory=new File(cache,DIRECTORY);
        if(!directory.isDirectory()&&!directory.mkdirs())throw new IOException("Private research staging unavailable");
        return File.createTempFile("research-",".zip",directory);
    }
    static void discard(File file){if(file!=null)try{file.delete();}catch(RuntimeException unavailable){/* next process opening retries owned-stage cleanup */}}
}
