package com.asterion.control;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.function.BooleanSupplier;

/** A read-only inventory over the already authorized specialist document
 * tree. No filesystem discovery, write, build or source execution. */
final class RepositoryFolderIntake {
    private RepositoryFolderIntake(){}
    record Entry(String path,FolderBundle.Node node){}
    record Omission(String path,FolderBundle.Node node,String reason){}
    record Inventory(String root,List<Entry> files,List<Entry> directories,List<Omission> omissions,long knownBytes,int unknownExtents,long largestKnown){
        boolean same(Inventory other){
            if(other==null||!root.equals(other.root)||files.size()!=other.files.size()||
                directories.size()!=other.directories.size()||omissions.size()!=other.omissions.size())return false;
            for(int i=0;i<files.size();i++)if(!sameEntry(files.get(i),other.files.get(i)))return false;
            for(int i=0;i<directories.size();i++)if(!sameEntry(directories.get(i),other.directories.get(i)))return false;
            for(int i=0;i<omissions.size();i++){
                Omission a=omissions.get(i),b=other.omissions.get(i);
                if(!a.path().equals(b.path())||!a.reason().equals(b.reason())||!a.node().same(b.node()))return false;
            }
            return true;
        }
    }
    record Original(String text,String sha256,long bytes){}
    private static boolean sameEntry(Entry a,Entry b){return a.path().equals(b.path())&&a.node().same(b.node());}
    private static void current(BooleanSupplier active)throws InterruptedException{
        if(!active.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("Repository selection ended");
    }
    private static String segment(String name)throws IOException{
        if(name==null||name.isEmpty()||name.equals(".")||name.equals("..")||name.indexOf('/')>=0||name.indexOf('\\')>=0||
            name.codePoints().anyMatch(Character::isISOControl)||!StandardCharsets.UTF_8.newEncoder().canEncode(name))
            throw new IOException("Noncanonical document name in reviewed folder");
        return name;
    }
    private static String omission(FolderBundle.Node node){
        String name=node.name.toLowerCase(Locale.ROOT);
        if(node.directory){
            if(Set.of(".git",".hg",".svn",".ssh",".gnupg",".aws").contains(name))return "version-control or credential metadata";
            if(Set.of("node_modules",".gradle","__pycache__").contains(name))return "generated dependency/cache subtree";
            return null;
        }
        if(name.equals(".env")||name.startsWith(".env.")||name.equals(".npmrc")||name.equals(".pypirc")||
            name.startsWith("id_rsa")||name.startsWith("id_ed25519")||name.startsWith("secrets.")||
            name.endsWith(".pem")||name.endsWith(".key")||name.endsWith(".p12")||name.endsWith(".pfx")||
            name.endsWith(".jks")||name.endsWith(".keystore"))return "possible credential material; not automatically imported";
        String ext=name.contains(".")?name.substring(name.lastIndexOf('.')+1):"";
        if(Set.of("py","pyw","rs","java","kt","kts","c","h","cc","cpp","cxx","hpp","hh","hxx","cs","js","mjs","cjs","ts","tsx","mts","cts",
            "md","rst","adoc","txt","json","jsonl","yaml","yml","toml","ini","cfg","conf","properties","gradle","xml","html","css","scss","sql","sh","bash","ps1",
            "bat","cmd","cmake","mk","groovy","rb","go","swift","m","mm","lua","r","dart","scala","proto","graphql","gql","lock","csv","svg").contains(ext)
            ||Set.of("makefile","dockerfile","license","readme","notice",".gitignore",".gitattributes",".editorconfig").contains(name))return null;
        return "not a recognized textual repository source";
    }
    /** Apply exactly the existing repository exclusions to a canonical
     * generated manifest path, including every parent directory. Explicit
     * generated text sources may use unfamiliar extensions; credential and
     * cache exclusions still apply. */
    static String generatedSourceOmission(String path,boolean declaredText)throws IOException{
        if(path==null||path.isBlank())throw new IOException("Invalid generated source path");
        String[] parts=path.split("/",-1);
        for(int i=0;i<parts.length;i++){
            String name=segment(parts[i]);boolean directory=i<parts.length-1;
            String reason=omission(new FolderBundle.Node(path,name,directory,0,-1));
            if(reason!=null&&!(declaredText&&!directory&&"not a recognized textual repository source".equals(reason)))return reason;
        }
        return null;
    }
    static Inventory inventory(FolderBundle.Tree tree,String root,BooleanSupplier active)throws Exception{
        current(active);FolderBundle.Node rootNode=tree.stat(root);
        if(!rootNode.directory||!root.equals(rootNode.id))throw new IOException("Selected root is not a directory");
        if(omission(rootNode)!=null)throw new IOException("Selected root is credential or generated metadata, not an original repository source folder");
        ArrayDeque<Entry> pending=new ArrayDeque<>();pending.add(new Entry("",rootNode));
        Set<String> ids=new HashSet<>(),paths=new HashSet<>();
        ArrayList<Entry> files=new ArrayList<>(),dirs=new ArrayList<>();ArrayList<Omission> omissions=new ArrayList<>();
        long known=0,largest=0;int unknown=0;long seen=0;
        Runtime runtime=Runtime.getRuntime();
        while(!pending.isEmpty()){
            current(active);Entry directory=pending.removeFirst();
            if(!ids.add(directory.node().id))throw new IOException("Repeated document identity or directory cycle");
            dirs.add(directory);
            for(FolderBundle.Node child:tree.children(directory.node().id)){
                current(active);
                if((++seen&255)==0&&runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory())<2L*1024*1024)
                    throw new IOException("Phone memory cannot retain the complete reviewed inventory");
                String name=segment(child.name),path=directory.path().isEmpty()?name:directory.path()+"/"+name;
                if(!paths.add(path))throw new IOException("Duplicate exact repository-relative path");
                String reason=omission(child);
                if(reason!=null){if(!ids.add(child.id))throw new IOException("Repeated document identity");omissions.add(new Omission(path,child,reason));continue;}
                if(child.directory){pending.addLast(new Entry(path,child));continue;}
                if(!ids.add(child.id))throw new IOException("Repeated file identity");
                files.add(new Entry(path,child));
                if(child.size<0)unknown++;else{known=Math.addExact(known,child.size);largest=Math.max(largest,child.size);}
            }
        }
        files.sort(Comparator.comparing(Entry::path));dirs.sort(Comparator.comparing(Entry::path));omissions.sort(Comparator.comparing(Omission::path));
        return new Inventory(root,List.copyOf(files),List.copyOf(dirs),List.copyOf(omissions),known,unknown,largest);
    }
    /** Reconcile the original verified archive's eligible paths and exact
     * restored document identities without opening any omitted file. */
    static boolean matchesRestored(Inventory inventory,FolderBundle.RestoredIdentity restored){
        if(restored==null||!restored.rootId().equals(inventory.root()))return false;
        java.util.ArrayList<FolderBundle.RestoredEntry> ordered=new java.util.ArrayList<>(restored.entries().values());
        ordered.sort(Comparator.comparingInt((FolderBundle.RestoredEntry entry)->entry.path().split("/",-1).length).thenComparing(FolderBundle.RestoredEntry::path));
        java.util.HashSet<String> blocked=new java.util.HashSet<>(),expectedFiles=new java.util.HashSet<>(),expectedDirs=new java.util.HashSet<>(),expectedOmissions=new java.util.HashSet<>();
        expectedDirs.add("");
        for(var entry:ordered){
            String path=entry.path();boolean skipped=false;
            for(String parent:blocked){if(path.startsWith(parent+"/")){skipped=true;break;}}
            if(skipped)continue;
            String name=path.substring(path.lastIndexOf('/')+1);
            String reason=omission(new FolderBundle.Node(entry.documentId(),name,entry.directory(),entry.bytes(),-1));
            if(reason!=null){expectedOmissions.add(path);if(entry.directory())blocked.add(path);}
            else if(entry.directory())expectedDirs.add(path);else expectedFiles.add(path);
        }
        for(var file:inventory.files()){
            var expected=restored.entries().get(file.path());
            if(!expectedFiles.remove(file.path())||expected==null||expected.directory()||!expected.documentId().equals(file.node().id)||
                file.node().size>=0&&expected.bytes()!=file.node().size)return false;
        }
        for(var directory:inventory.directories()){
            if(!expectedDirs.remove(directory.path()))return false;
            if(!directory.path().isEmpty()){
                var expected=restored.entries().get(directory.path());
                if(expected==null||!expected.directory()||!expected.documentId().equals(directory.node().id))return false;
            }
        }
        for(var skipped:inventory.omissions()){
            var expected=restored.entries().get(skipped.path());
            if(!expectedOmissions.remove(skipped.path())||expected==null||expected.directory()!=skipped.node().directory||
                !expected.documentId().equals(skipped.node().id))return false;
        }
        return expectedFiles.isEmpty()&&expectedDirs.isEmpty()&&expectedOmissions.isEmpty();
    }
    static Original readRestored(FolderBundle.Tree tree,Entry entry,FolderBundle.RestoredIdentity restored,BooleanSupplier active)throws Exception{
        var original=read(tree,entry,active);var expected=restored.entries().get(entry.path());
        if(expected==null||expected.directory()||!expected.documentId().equals(entry.node().id)||expected.bytes()!=original.bytes()||
            !original.sha256().equals(expected.sha256()))throw new IOException("Reviewed source differs from the verified original folder manifest");
        return original;
    }
    static long currentStagingAllowance(){
        Runtime runtime=Runtime.getRuntime();
        long free=runtime.maxMemory()-(runtime.totalMemory()-runtime.freeMemory());
        // Stream one exact file at a time; Java's byte-array extent and
        // physical transient copies are the real staging limits.
        return Math.max(0,Math.min(Integer.MAX_VALUE-16L,free/10));
    }
    static Original read(FolderBundle.Tree tree,Entry entry,BooleanSupplier active)throws Exception{
        current(active);if(!entry.node().same(tree.stat(entry.node().id)))throw new IOException("Reviewed source metadata changed");
        long allowed=currentStagingAllowance();
        if(entry.node().size>allowed)throw new IOException("Source exceeds current phone staging memory");
        ByteArrayOutputStream bytes=new ByteArrayOutputStream();byte[] buffer=new byte[32768];
        try(InputStream input=tree.read(entry.node().id)){
            if(input==null)throw new IOException("Reviewed source is not readable");
            int n;while((n=input.read(buffer))!=-1){
                current(active);if(n==0||bytes.size()+(long)n>allowed)throw new IOException("Source read or physical staging allowance ended");
                bytes.write(buffer,0,n);
            }
        }
        current(active);
        if(!entry.node().same(tree.stat(entry.node().id))||(entry.node().size>=0&&entry.node().size!=bytes.size()))
            throw new IOException("Source changed during exact read");
        byte[] raw=bytes.toByteArray();
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
        StringBuilder sha=new StringBuilder(64);
        for(byte b:MessageDigest.getInstance("SHA-256").digest(raw))sha.append(String.format(Locale.ROOT,"%02x",b&255));
        return new Original(text,sha.toString(),raw.length);
    }
    /** Optional owner-confirmed Python import root, never guessed. */
    static String module(String path,String importRoot)throws IOException{
        if(importRoot==null||importRoot.isBlank()||!(path.endsWith(".py")||path.endsWith(".pyw")))return "";
        String relative=path;
        if(!importRoot.equals(".")){
            for(String part:importRoot.split("/",-1))segment(part);
            if(!path.startsWith(importRoot+"/"))return "";
            relative=path.substring(importRoot.length()+1);
        }
        relative=relative.substring(0,relative.lastIndexOf('.'));
        if(relative.equals("__init__"))return "";
        if(relative.endsWith("/__init__"))relative=relative.substring(0,relative.length()-"/__init__".length());
        for(String part:relative.split("/",-1)){
            if(part.isEmpty())return "";
            int first=part.codePointAt(0);
            if(first!='_'&&!Character.isLetter(first))return "";
            if(part.codePoints().anyMatch(c->c!='_'&&!Character.isLetterOrDigit(c)))return "";
        }
        return relative.replace('/','.');
    }
}
