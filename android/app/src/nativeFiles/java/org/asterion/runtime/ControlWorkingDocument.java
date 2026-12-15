package org.asterion.runtime;

import android.content.Context;
import android.os.CancellationSignal;
import android.os.ParcelFileDescriptor;
import android.os.Process;
import android.system.ErrnoException;
import android.system.Os;
import android.system.OsConstants;
import android.system.StructStat;
import java.io.Closeable;
import java.io.File;
import java.io.FileDescriptor;
import java.io.IOException;
import java.nio.file.DirectoryStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;

/**
 * Control host code, not a change to the shared SDK. This class uses the
 * package-local descriptor opening that also serves WP09 DocumentPackage.
 * No caller-supplied paths, writable handles, staging, or additional grants.
 */
public final class ControlWorkingDocument {
    private static final String WORKSPACE="asterion-documents";
    private static final int READ=OsConstants.O_RDONLY|OsConstants.O_CLOEXEC
        |OsConstants.O_NOFOLLOW|OsConstants.O_NONBLOCK;

    // Directory timestamps can change as unrelated documents are saved.
    // For leaves, compare the selected incarnation and timestamps as well
    // as checking the native manifest/object revision again before Run.
    private record Stamp(long device,long inode,long size,long mtime,long nanos,long ctime,long changeNanos){}
    private record Location(File path,Stamp application,Stamp folder){}
    private record Folder(Location location,ParcelFileDescriptor fd) implements Closeable {
        public void close()throws IOException{fd.close();}
        File item(String name){return new File(handle(fd),name);}
    }
    private final Location location;
    private final String name;
    private final Stamp selected;
    private ControlWorkingDocument(Location location,String name,Stamp selected){
        this.location=location;this.name=name;this.selected=selected;
    }
    public String name(){return name;}

    private static void require(boolean valid){
        if(!valid)throw new SecurityException("Working document unavailable");
    }
    private static Stamp stamp(StructStat info,boolean directory){
        require(info.st_uid==Process.myUid());
        if(directory){
            require(OsConstants.S_ISDIR(info.st_mode));
            return new Stamp(info.st_dev,info.st_ino,0,0,0,0,0);
        }
        require(OsConstants.S_ISREG(info.st_mode)&&info.st_nlink==1&&info.st_size>0);
        return new Stamp(info.st_dev,info.st_ino,info.st_size,info.st_mtim.tv_sec,info.st_mtim.tv_nsec,
            info.st_ctim.tv_sec,info.st_ctim.tv_nsec);
    }
    private static Stamp at(File path,boolean directory)throws ErrnoException{
        return stamp(Os.lstat(path.getPath()),directory);
    }
    private static ParcelFileDescriptor open(File path,boolean directory,Stamp expected)throws Exception{
        require(expected.equals(at(path,directory)));
        FileDescriptor fd=Os.open(path.getPath(),READ,0);
        try{
            require(expected.equals(stamp(Os.fstat(fd),directory)));
            return ParcelFileDescriptor.dup(fd);
        }finally{Os.close(fd);}
    }
    // Only the kernel's own descriptor projection is traversed. Each real
    // child is opened one component at a time with O_NOFOLLOW.
    private static File handle(ParcelFileDescriptor fd){return new File("/proc/self/fd/"+fd.getFd());}
    private static Folder folder(Context context)throws Exception{
        File files=context.getFilesDir().getAbsoluteFile();
        Stamp app=at(files,true);
        try(ParcelFileDescriptor parent=open(files,true,app)){
            File base=files.getCanonicalFile();
            require(app.equals(at(base,true)));
            File dir=new File(handle(parent),WORKSPACE);
            Stamp stamp=at(dir,true);
            File path=new File(base,WORKSPACE);
            require(stamp.equals(at(path,true))&&path.equals(path.getCanonicalFile()));
            return new Folder(new Location(path,app,stamp),open(dir,true,stamp));
        }
    }
    private static boolean eligible(String name){
        return name.matches("[A-Za-z0-9 _-][A-Za-z0-9 ._-]{0,127}\\.(asterion|astk|asta)");
    }

    /** Called only after the owner chooses Working documents. Do not create
     * an absent workspace, traverse nested directories, or probe file contents. */
    public static List<ControlWorkingDocument> list(Context app,CancellationSignal stop)throws Exception{
        stop.throwIfCanceled();
        List<ControlWorkingDocument> items=new ArrayList<>();
        try(Folder folder=folder(app);
            DirectoryStream<Path> paths=Files.newDirectoryStream(handle(folder.fd).toPath())){
            for(Path path:paths){
                stop.throwIfCanceled();
                String name=path.getFileName().toString();
                if(!eligible(name))continue;
                try{
                    Stamp file=at(folder.item(name),false);
                    items.add(new ControlWorkingDocument(folder.location,name,file));
                }catch(SecurityException excluded){/* Not an owned regular single-link file. */}
                catch(ErrnoException missing){if(missing.errno!=OsConstants.ENOENT)throw missing;}
            }
        }catch(ErrnoException missing){
            if(missing.errno==OsConstants.ENOENT&&items.isEmpty())return List.of();
            throw missing;
        }
        items.sort(Comparator.comparing(ControlWorkingDocument::name,String.CASE_INSENSITIVE_ORDER)
            .thenComparing(ControlWorkingDocument::name));
        return List.copyOf(items);
    }

    private void verify(Folder folder)throws Exception{
        require(location.equals(folder.location)&&eligible(name));
        require(selected.equals(at(folder.item(name),false)));
        File child=new File(location.path,name);
        require(child.getParentFile().equals(location.path)&&selected.equals(at(child,false))
            &&child.getCanonicalFile().equals(child));
    }
    public interface Reader<T>{T read(NativePackage file)throws Exception;}

    /** Each inspection and each explicitly requested execution reopens the
     * pinned private file separately. Never silently adopt a replacement. */
    public <T> T read(Context app,CancellationSignal stop,Reader<T> reader)throws Exception{
        stop.throwIfCanceled();
        try(Folder folder=folder(app)){
            verify(folder);
            try(ParcelFileDescriptor descriptor=open(folder.item(name),false,selected)){
                stop.throwIfCanceled();
                T result;
                try(NativePackage file=NativePackage.openDescriptor(descriptor.getFd(),"{\"presentation\":false}")){
                    stop.throwIfCanceled();
                    result=reader.read(file);
                }
                stop.throwIfCanceled();
                require(selected.equals(stamp(Os.fstat(descriptor.getFileDescriptor()),false)));
                try(Folder current=folder(app)){verify(current);}
                return result;
            }
        }
    }
}
