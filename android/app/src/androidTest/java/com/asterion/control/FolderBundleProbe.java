package com.asterion.control;

import android.content.Context;
import java.io.*;
import java.util.*;
import java.util.zip.*;
import java.nio.charset.StandardCharsets;
import org.json.JSONArray;
import org.json.JSONObject;

/** Actual Android folder codec with isolated real files; no owner's documents. */
final class FolderBundleProbe {
    private static void require(boolean value,String label){
        if(!value)throw new AssertionError(label);
    }
    interface Checked{void run()throws Exception;}
    private static void reject(Checked action)throws Exception{
        try{action.run();throw new AssertionError("Invalid folder operation accepted");}
        catch(Exception expected){}
    }
    private static void write(File file,byte[] bytes)throws Exception{
        try(FileOutputStream output=new FileOutputStream(file)){output.write(bytes);output.getFD().sync();}
    }
    private static byte[] read(File file)throws Exception{
        try(FileInputStream input=new FileInputStream(file)){return input.readAllBytes();}
    }
    private static void delete(File file){
        File[] children=file.listFiles();if(children!=null)for(File child:children)delete(child);
        file.delete();
    }
    /** A real local-tree adapter exercises exactly the provider-independent
     * production codec. It does not claim SAF-provider/device qualification. */
    private static final class LocalTree implements FolderBundle.Destination {
        final File root;
        int creates=0;
        boolean corruptWrites=false;
        LocalTree(File root)throws Exception{this.root=root.getCanonicalFile();}
        File file(String id)throws Exception{
            File path=new File(id).getCanonicalFile();
            if(!path.equals(root)&&!path.getPath().startsWith(root.getPath()+File.separator))
                throw new IOException("Outside fixture");
            return path;
        }
        @Override public FolderBundle.Node stat(String id)throws Exception{
            File f=file(id);
            if(!f.exists())throw new IOException("Missing fixture");
            return new FolderBundle.Node(f.getPath(),f.getName(),f.isDirectory(),
                f.isDirectory()?0:f.length(),f.lastModified());
        }
        @Override public List<FolderBundle.Node> children(String id)throws Exception{
            List<FolderBundle.Node> list=new ArrayList<>();
            File[] files=file(id).listFiles();if(files==null)throw new IOException("No directory");
            for(File f:files)list.add(stat(f.getCanonicalPath()));
            return list;
        }
        @Override public InputStream read(String id)throws Exception{return new FileInputStream(file(id));}
        @Override public FolderBundle.Node create(String parent,String name,boolean directory)throws Exception{
            File child=new File(file(parent),name);
            if(!(directory?child.mkdir():child.createNewFile()))throw new IOException("Existing fixture");
            creates++;return stat(child.getCanonicalPath());
        }
        @Override public OutputStream write(String id)throws Exception{
            File target=file(id);
            OutputStream out=new FileOutputStream(target);
            if(!corruptWrites)return out;
            return new FilterOutputStream(out){
                @Override public void close()throws IOException{
                    super.close();
                    try(RandomAccessFile file=new RandomAccessFile(target,"rw")){
                        if(file.length()>0){file.seek(0);int first=file.read();file.seek(0);file.write(first^1);}
                    }
                }
            };
        }
    }
    // Python zipfile ZIP_STORED fixture, including an explicit empty folder
    // and exact binary bytes. Generated independently of the Java producer.
    private static final String WINDOWS_FIXTURE=
        "UEsDBBQAAAAAAAAAIVAAAAAAAAAAAAAAAAAPAAAAV2luZG93c0ZpeHR1cmUvUEsDBBQAAAAAAAAAIVAAAAAAAAAAAAAAAAAVAAAAV2luZG93c0ZpeHR1cmUvZW1wdHkvUEsDBBQAAAAAAAAAIVAAAAAAAAAAAAAAAAAWAAAAV2luZG93c0ZpeHR1cmUvbmVzdGVkL1BLAwQUAAAAAAAAACFQj18RQxcAAAAXAAAAHgAAAFdpbmRvd3NGaXh0dXJlL25lc3RlZC9kYXRhLmJpbndpbmRvd3MgZml4dHVyZSBieXRlcwD/UEsDBBQAAAAAAAAAIVDW9plJEwEAABMBAAAcAAAAQ09OVFJPTC1GT0xERVItTUFOSUZFU1QuanNvbnsiZm9ybWF0IjoiYXN0ZXJpb24tY29udHJvbC1mb2xkZXItdjEiLCJyb290IjoiV2luZG93c0ZpeHR1cmUiLCJlbnRyaWVzIjpbeyJwYXRoIjoiZW1wdHkiLCJraW5kIjoiZGlyZWN0b3J5In0seyJwYXRoIjoibmVzdGVkIiwia2luZCI6ImRpcmVjdG9yeSJ9LHsicGF0aCI6Im5lc3RlZC9kYXRhLmJpbiIsImtpbmQiOiJmaWxlIiwic2l6ZSI6MjMsInNoYTI1NiI6ImQyMDllZGM2ZjE4YmNiYzg5MGM3NzgwN2Y2ZDU3NTljNzk2MWNkYzc4MDcxNWFhNGQ5MzlkM2U3NWVhNTZkODgifV19UEsBAhQDFAAAAAAAAAAhUAAAAAAAAAAAAAAAAA8AAAAAAAAAAAAAAIABAAAAAFdpbmRvd3NGaXh0dXJlL1BLAQIUAxQAAAAAAAAAIVAAAAAAAAAAAAAAAAAVAAAAAAAAAAAAAACAAS0AAABXaW5kb3dzRml4dHVyZS9lbXB0eS9QSwECFAMUAAAAAAAAACFQAAAAAAAAAAAAAAAAFgAAAAAAAAAAAAAAgAFgAAAAV2luZG93c0ZpeHR1cmUvbmVzdGVkL1BLAQIUAxQAAAAAAAAAIVCPXxFDFwAAABcAAAAeAAAAAAAAAAAAAACAAZQAAABXaW5kb3dzRml4dHVyZS9uZXN0ZWQvZGF0YS5iaW5QSwECFAMUAAAAAAAAACFQ1vaZSRMBAAATAQAAHAAAAAAAAAAAAAAAgAHnAAAAQ09OVFJPTC1GT0xERVItTUFOSUZFU1QuanNvblBLBQYAAAAABQAFAFoBAAA0AgAAAAA=";

    static void run(Context context)throws Exception{
        File base=new File(context.getCacheDir(),"folder-probe-"+UUID.randomUUID());
        require(base.mkdir(),"folder fixture");
        try{
            File source=new File(base,"Source"),nested=new File(source,"nested");
            require(source.mkdir()&&nested.mkdir(),"source hierarchy");
            require(new File(source,"empty").mkdir()&&new File(nested,"empty").mkdir(),"empty source folders");
            byte[] binary=new byte[600001];new Random(7).nextBytes(binary);
            write(new File(source,"same.bin"),new byte[]{1,2});
            write(new File(nested,"same.bin"),binary);
            write(new File(nested,"zero.bin"),new byte[0]);
            File packed=new File(base,"android.control-folder.zip");
            require(packed.createNewFile(),"private archive allocation");
            LocalTree from=new LocalTree(source);
            FolderBundle.Summary summary=FolderBundle.pack(from,source.getCanonicalPath(),packed,null);
            require(summary.files==3&&summary.directories==4&&summary.bytes==binary.length+2,"actual folder manifest");
            File destination=new File(base,"Destination");require(destination.mkdir(),"destination parent");
            LocalTree dest=new LocalTree(destination);
            FolderBundle.Summary restored=FolderBundle.restore(packed,dest,destination.getCanonicalPath(),null);
            File root=new File(destination,"Source");
            require(summary.same(restored)&&Arrays.equals(binary,read(new File(root,"nested/same.bin"))),"actual restored bytes");
            require(Arrays.equals(new byte[]{1,2},read(new File(root,"same.bin"))),"duplicate basenames preserved");
            require(new File(root,"nested/zero.bin").isFile()&&new File(root,"nested/zero.bin").length()==0,"empty file");
            require(new File(root,"empty").isDirectory()&&new File(root,"nested/empty").isDirectory(),"empty directories");
            int count=dest.creates;
            reject(()->FolderBundle.restore(packed,dest,destination.getCanonicalPath(),null));
            require(dest.creates==count,"existing root not touched");

            File windows=new File(base,"windows.control-folder.zip");write(windows,Base64.getDecoder().decode(WINDOWS_FIXTURE));
            FolderBundle.Summary w=FolderBundle.restore(windows,dest,destination.getCanonicalPath(),null);
            byte[] expected="windows fixture bytes".getBytes(StandardCharsets.UTF_8);
            expected=Arrays.copyOf(expected,expected.length+2);expected[expected.length-1]=(byte)255;
            require(w.files==1&&w.directories==3&&Arrays.equals(expected,read(new File(destination,"WindowsFixture/nested/data.bin"))),
                "actual independently produced Windows-format bytes");
            require(new File(destination,"WindowsFixture/empty").isDirectory(),"Windows empty directory");

            // Corrupt the stored file without updating its manifest.
            byte[] wrong=Base64.getDecoder().decode(WINDOWS_FIXTURE);
            byte[] marker="windows fixture bytes".getBytes(StandardCharsets.UTF_8);
            int position=-1;
            for(int i=0;i<wrong.length-marker.length;i++){
                boolean match=true;for(int j=0;j<marker.length;j++)if(wrong[i+j]!=marker[j]){match=false;break;}
                if(match){position=i;break;}
            }
            require(position>=0,"binary fixture marker");wrong[position]^=1;
            File corrupted=new File(base,"corrupt.control-folder.zip");write(corrupted,wrong);
            File rejected=new File(base,"Rejected");require(rejected.mkdir(),"isolated rejection destination");
            LocalTree empty=new LocalTree(rejected);
            reject(()->FolderBundle.restore(corrupted,empty,rejected.getCanonicalPath(),null));
            require(empty.creates==0&&rejected.list().length==0,"corruption refused before any destination write");

            File changed=new File(base,"Changed");require(changed.mkdir(),"readback fixture");
            LocalTree unreliable=new LocalTree(changed);unreliable.corruptWrites=true;
            reject(()->FolderBundle.restore(packed,unreliable,changed.getCanonicalPath(),null));
            require(unreliable.creates>0&&packed.isFile(),"readback detects destination corruption, preserves bundle");

            File excessive=new File(base,"excessive.zip");
            byte[] metadata=Base64.getDecoder().decode(WINDOWS_FIXTURE);
            int end=metadata.length-22;
            metadata[end+12]=0;metadata[end+13]=0;metadata[end+14]=0;metadata[end+15]=2;
            write(excessive,metadata);
            reject(()->FolderBundle.inspect(excessive,null));
            reject(()->FolderBundle.segment(".."));reject(()->FolderBundle.segment("CON.txt"));
            reject(()->FolderBundle.segment("a/b"));reject(()->FolderBundle.segment("bad\\name"));
        }finally{delete(base);}
    }
}
