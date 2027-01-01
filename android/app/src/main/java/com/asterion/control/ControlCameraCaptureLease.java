package com.asterion.control;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** Actual private output lifecycle shared by authorized visual source hosts. */
final class ControlCameraCaptureLease {
    private static final long IMAGE_INPUT_BYTES=32L<<20;
    private enum Phase { WRITING, REVIEW, SEALED }
    private final File directory;
    private final Map<String,Phase> issued=new HashMap<>();
    ControlCameraCaptureLease(File directory){this.directory=directory;}

    static boolean nameAllowed(String name){return name!=null&&name.matches("photo-[0-9a-f]{32}\\.jpg");}
    private File file(String name)throws IOException{
        if(!nameAllowed(name)||!issued.containsKey(name))throw new FileNotFoundException("camera_capture_not_issued");
        File root=directory.getCanonicalFile(),file=new File(root,name);
        if(!file.getCanonicalFile().equals(file)||!file.isFile())throw new FileNotFoundException("camera_capture_unavailable");
        return file;
    }
    synchronized void clearOrphans(){
        File[] files=directory.listFiles();
        if(files!=null)for(File file:files){
            String name=file.getName();
            if((nameAllowed(name)&&!issued.containsKey(name))||name.matches("snapshot-[0-9a-f]{32}\\.tmp"))
                file.delete();
        }
    }
    synchronized String issue()throws IOException{
        if(!directory.isDirectory()&&!directory.mkdirs())throw new IOException("camera_cache_unavailable");
        clearOrphans();
        String name="photo-"+UUID.randomUUID().toString().replace("-","")+".jpg";
        File file=new File(directory,name);
        if(!file.createNewFile())throw new IOException("camera_capture_not_unique");
        issued.put(name,Phase.WRITING);return name;
    }
    synchronized void review(String name){
        if(issued.get(name)==Phase.WRITING)issued.put(name,Phase.REVIEW);
    }
    synchronized boolean ready(String name){
        try{long bytes=file(name).length();return issued.get(name)==Phase.REVIEW&&bytes>0&&bytes<=IMAGE_INPUT_BYTES;}
        catch(IOException unavailable){return false;}
    }
    synchronized boolean sealedReady(String name){
        try{long bytes=file(name).length();return issued.get(name)==Phase.SEALED&&bytes>0&&bytes<=IMAGE_INPUT_BYTES;}
        catch(IOException unavailable){return false;}
    }
    synchronized boolean discard(String name){
        if(!nameAllowed(name)||issued.remove(name)==null)return false;
        new File(directory,name).delete();return true;
    }
    synchronized File open(String name,boolean internal,String mode)throws IOException{
        File file=file(name);Phase phase=issued.get(name);
        if((internal&&phase!=Phase.SEALED)||(!internal&&phase!=Phase.WRITING)||
            (internal&&!"r".equals(mode)))throw new FileNotFoundException("camera_capture_phase");
        if(!"r".equals(mode)&&!"w".equals(mode)&&!"wt".equals(mode)&&!"rw".equals(mode)&&!"rwt".equals(mode))
            throw new FileNotFoundException("camera_mode_not_allowed");
        return file;
    }
    synchronized File metadata(String name,boolean internal)throws IOException{
        File file=file(name);
        if(!internal&&issued.get(name)!=Phase.WRITING)throw new FileNotFoundException("camera_capture_phase");
        return file;
    }
    /**
     * After review, copy a bounded snapshot to a separate inode before
     * measurement. Atomic replacement prevents any externally retained
     * descriptor from changing the photo consumed by native analysis.
     */
    synchronized void freeze(String name,BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");if(sealedReady(name))return;
        if(!ready(name))throw new IOException("camera_capture_not_reviewed");
        File original=file(name);
        File snapshot=new File(directory,"snapshot-"+UUID.randomUUID().toString().replace("-","")+".tmp");
        byte[] buffer=new byte[65536];
        try{
            if(!snapshot.createNewFile())throw new IOException("camera_snapshot_not_unique");
            long bytes=0;
            try(FileInputStream in=new FileInputStream(original);FileOutputStream out=new FileOutputStream(snapshot)){
                int count;
                while((count=in.read(buffer))!=-1){
                    if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
                    bytes+=count;if(bytes>IMAGE_INPUT_BYTES)throw new IOException("camera_image_input_budget");
                    out.write(buffer,0,count);
                }
                if(bytes==0)throw new IOException("camera_capture_empty");
                out.flush();
            }
            if(cancelled.getAsBoolean())throw new InterruptedException("user_cancelled");
            Files.move(snapshot.toPath(),original.toPath(),StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
            issued.put(name,Phase.SEALED);
        }finally{Arrays.fill(buffer,(byte)0);snapshot.delete();}
    }
}
