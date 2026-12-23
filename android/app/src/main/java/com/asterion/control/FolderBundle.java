package com.asterion.control;

import java.io.*;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.charset.CodingErrorAction;
import java.security.MessageDigest;
import java.text.Normalizer;
import java.util.*;
import java.util.zip.*;
import org.json.JSONArray;
import org.json.JSONObject;

/** Interoperable folder container, not an arbitrary ZIP extractor. */
final class FolderBundle {
    static final String FORMAT="asterion-control-folder-v1";
    static final String MANIFEST="CONTROL-FOLDER-MANIFEST.json";
    static final String SUFFIX=".control-folder.zip";
    static final int MAX_ENTRIES=4096, MAX_MANIFEST=4*1024*1024, MAX_CENTRAL=16*1024*1024;
    static final long MAX_BYTES=(1L<<53)-1;
    private static final int BLOCK=256*1024;

    static final class Node {
        final String id,name;
        final boolean directory;
        final long size,modified;
        Node(String id,String name,boolean directory,long size,long modified){
            this.id=id;this.name=name;this.directory=directory;this.size=size;this.modified=modified;
        }
        boolean same(Node other){
            return other!=null&&id.equals(other.id)&&name.equals(other.name)&&directory==other.directory&&
                size==other.size&&modified==other.modified;
        }
    }
    interface Tree {
        Node stat(String id)throws Exception;
        List<Node> children(String id)throws Exception;
        InputStream read(String id)throws Exception;
    }
    interface Destination extends Tree {
        Node create(String parent,String name,boolean directory)throws Exception;
        OutputStream write(String id)throws Exception;
    }
    interface Progress{void update(String phase,long bytes)throws Exception;}
    record RestoredEntry(String documentId,String path,boolean directory,long bytes,String sha256){}
    record RestoredIdentity(String rootId,String manifestSha256,Map<String,RestoredEntry> entries){}
    static final class Summary {
        final String root;
        final int files,directories;
        final long bytes;
        // Exact tree and original manifest are live metadata only; never
        // part of the transfer journal or archive serialization.
        final RestoredIdentity restored;
        Summary(String root,int files,int directories,long bytes){this(root,files,directories,bytes,null);}
        Summary(String root,int files,int directories,long bytes,RestoredIdentity restored){
            this.root=root;this.files=files;this.directories=directories;this.bytes=bytes;this.restored=restored;
        }
        String description(){return files+" files · "+directories+" folders · "+bytes+" bytes";}
        boolean same(Summary o){return root.equals(o.root)&&files==o.files&&directories==o.directories&&bytes==o.bytes;}
    }
    private static final class Entry {
        final String path;
        final boolean directory;
        final long size;
        final String sha;
        Entry(String path,boolean directory,long size,String sha){this.path=path;this.directory=directory;this.size=size;this.sha=sha;}
        JSONObject json()throws Exception{
            JSONObject row=new JSONObject().put("path",path).put("kind",directory?"directory":"file");
            if(!directory)row.put("size",size).put("sha256",sha);
            return row;
        }
    }
    private static final class Planned {
        final String path;final Node node;
        Planned(String path,Node node){this.path=path;this.node=node;}
    }
    private static final class Manifest {
        final Summary summary;final List<Entry> entries;final String rawDigest;
        Manifest(Summary s,List<Entry> e){this(s,e,"");}
        Manifest(Summary s,List<Entry> e,String digest){summary=s;entries=e;rawDigest=digest;}
    }
    static void checkpoint()throws InterruptedException{
        if(Thread.currentThread().isInterrupted())throw new InterruptedException("Folder operation cancelled");
    }
    private static IOException invalid(String message){return new IOException(message);}
    private static String key(String value){return Normalizer.normalize(value,Normalizer.Form.NFC).toLowerCase(Locale.ROOT);}
    static String segment(String value)throws Exception{
        if(value==null||value.isEmpty()||value.equals(".")||value.equals("..")||
           value.getBytes(StandardCharsets.UTF_8).length>180||!Normalizer.isNormalized(value,Normalizer.Form.NFC)||
           value.endsWith(".")||value.endsWith(" ")||!StandardCharsets.UTF_8.newEncoder().canEncode(value))
            throw invalid("Nonportable folder name; no silent renaming");
        for(int i=0;i<value.length();i++){
            char ch=value.charAt(i);
            if(ch<32||ch==127||"/\\:<>\"|?*".indexOf(ch)>=0)throw invalid("Nonportable folder name");
        }
        String stem=value.split("\\.",2)[0].stripTrailing().toUpperCase(Locale.ROOT);
        if(stem.matches("CON|PRN|AUX|NUL|CONIN\\$|CONOUT\\$|COM[1-9¹²³]|LPT[1-9¹²³]"))
            throw invalid("Reserved destination name");
        return value;
    }
    private static void relative(String path)throws Exception{
        if(path==null||path.getBytes(StandardCharsets.UTF_8).length>1024)throw invalid("Folder path too long");
        String[] parts=path.split("/",-1);
        if(parts.length<1||parts.length>32)throw invalid("Folder depth exceeds limit");
        for(String part:parts)segment(part);
    }
    private static String parent(String path){int slash=path.lastIndexOf('/');return slash<0?"":path.substring(0,slash);}
    private static String leaf(String path){return path.substring(path.lastIndexOf('/')+1);}
    private static String hex(byte[] value){
        StringBuilder text=new StringBuilder(value.length*2);
        for(byte b:value)text.append(String.format(Locale.ROOT,"%02x",b&255));
        return text.toString();
    }
    private static long integer(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof Integer||value instanceof Long))throw invalid("Invalid exact integer");
        long number=((Number)value).longValue();
        if(number<0||number>MAX_BYTES)throw invalid("Invalid file extent");
        return number;
    }
    private static String string(JSONObject row,String field)throws Exception{
        Object value=row.get(field);
        if(!(value instanceof String))throw invalid("Invalid manifest string");
        return (String)value;
    }
    private static Manifest validate(String root,List<Entry> entries)throws Exception{
        segment(root);
        if(key(root).equals(key(MANIFEST))||entries.size()>MAX_ENTRIES)throw invalid("Invalid folder root or entry count");
        Map<String,Entry> names=new HashMap<>();
        long bytes=0;int files=0,dirs=1;
        for(Entry entry:entries){
            relative(entry.path);
            if(names.put(key(entry.path),entry)!=null)throw invalid("Duplicate or case-conflicting path");
            if(entry.directory)dirs++;
            else {
                if(entry.size<0||entry.size>MAX_BYTES||entry.sha==null||!entry.sha.matches("[a-f0-9]{64}"))
                    throw invalid("Invalid file checksum or size");
                bytes=Math.addExact(bytes,entry.size);
                if(bytes>MAX_BYTES)throw invalid("Folder extent exceeded");
                files++;
            }
        }
        for(Entry entry:entries){
            String parent=parent(entry.path);
            if(!parent.isEmpty()){
                Entry found=names.get(key(parent));
                if(found==null||!found.directory||!found.path.equals(parent))throw invalid("Missing exact parent directory");
            }
        }
        return new Manifest(new Summary(root,files,dirs,bytes),entries);
    }
    private static Manifest parse(byte[] raw)throws Exception{
        String text=StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
            .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString();
        org.json.JSONTokener parser=new org.json.JSONTokener(text);
        Object parsed=parser.nextValue();
        if(!(parsed instanceof JSONObject)||parser.nextClean()!=0)throw invalid("Invalid manifest JSON");
        JSONObject obj=(JSONObject)parsed;
        if(obj.length()!=3||!FORMAT.equals(string(obj,"format")))throw invalid("Unsupported folder bundle");
        JSONArray array=obj.getJSONArray("entries");
        if(array.length()>MAX_ENTRIES)throw invalid("Folder entry budget exceeded");
        List<Entry> entries=new ArrayList<>();
        for(int i=0;i<array.length();i++){
            JSONObject row=array.getJSONObject(i);
            String path=string(row,"path"),kind=string(row,"kind");
            if("directory".equals(kind)&&row.length()==2)entries.add(new Entry(path,true,0,null));
            else if("file".equals(kind)&&row.length()==4)entries.add(new Entry(path,false,integer(row,"size"),string(row,"sha256")));
            else throw invalid("Invalid manifest entry");
        }
        Manifest verified=validate(string(obj,"root"),entries);
        return new Manifest(verified.summary,verified.entries,hex(MessageDigest.getInstance("SHA-256").digest(raw)));
    }
    private static byte[] encode(Manifest manifest)throws Exception{
        JSONArray rows=new JSONArray();
        for(Entry entry:manifest.entries)rows.put(entry.json());
        byte[] raw=new JSONObject().put("format",FORMAT).put("root",manifest.summary.root)
            .put("entries",rows).toString().getBytes(StandardCharsets.UTF_8);
        if(raw.length>MAX_MANIFEST)throw invalid("Folder manifest exceeds metadata budget");
        return raw;
    }
    private static List<Node> sorted(List<Node> nodes)throws Exception{
        if(nodes==null||nodes.size()>MAX_ENTRIES)throw invalid("Folder entry budget exceeded");
        List<Node> copy=new ArrayList<>(nodes);
        for(Node node:copy)if(node==null||node.id==null||node.id.isEmpty()||node.name==null)throw invalid("Invalid document identity");
        copy.sort(Comparator.comparing((Node n)->n.name).thenComparing(n->n.id));return copy;
    }
    private static void walk(Tree tree,Node node,String prefix,List<Planned> plans,
        Map<String,List<Node>> inventory,Set<String> seen)throws Exception{
        checkpoint();
        if(!node.directory||!node.same(tree.stat(node.id)))throw invalid("Source directory changed");
        List<Node> children=sorted(tree.children(node.id));
        inventory.put(node.id,children);
        for(Node child:children){
            checkpoint();
            String path=prefix.isEmpty()?segment(child.name):prefix+"/"+segment(child.name);
            relative(path);
            if(plans.size()>=MAX_ENTRIES||!seen.add(child.id)||!child.same(tree.stat(child.id)))
                throw invalid("Source alias, mutation or entry limit");
            plans.add(new Planned(path,child));
            if(child.directory)walk(tree,child,path,plans,inventory,seen);
        }
    }
    private static void checkSource(Tree tree,Node root,List<Planned> plans,Map<String,List<Node>> inventory)throws Exception{
        if(!root.same(tree.stat(root.id)))throw invalid("Source root changed");
        for(Planned plan:plans){
            checkpoint();if(!plan.node.same(tree.stat(plan.node.id)))throw invalid("Source entry changed");
        }
        for(Map.Entry<String,List<Node>> pair:inventory.entrySet()){
            checkpoint();List<Node> before=pair.getValue(),after=sorted(tree.children(pair.getKey()));
            if(before.size()!=after.size())throw invalid("Source directory contents changed");
            for(int i=0;i<before.size();i++)if(!before.get(i).same(after.get(i)))throw invalid("Source directory contents changed");
        }
    }
    private static void report(Progress progress,String phase,long bytes)throws Exception{if(progress!=null)progress.update(phase,bytes);}
    /** Write into an exclusively allocated private snapshot file. */
    static Summary pack(Tree tree,String rootId,File output,Progress progress)throws Exception{
        Node root=tree.stat(rootId);
        if(root==null||!root.directory)throw invalid("Select a readable folder");
        segment(root.name);
        List<Planned> plans=new ArrayList<>();
        Map<String,List<Node>> inventory=new LinkedHashMap<>();
        Set<String> seen=new HashSet<>();seen.add(root.id);
        walk(tree,root,"",plans,inventory,seen);
        List<Entry> preflight=new ArrayList<>();
        for(Planned plan:plans)preflight.add(new Entry(plan.path,plan.node.directory,
            plan.node.directory?0:Math.max(0,plan.node.size),"0".repeat(64)));
        validate(root.name,preflight);
        List<Entry> entries=new ArrayList<>();
        long total=0;
        byte[] buffer=new byte[BLOCK];
        try(FileOutputStream file=new FileOutputStream(output);ZipOutputStream zip=new ZipOutputStream(file,StandardCharsets.UTF_8)){
            zip.setLevel(0); // no expansion of compressed payloads at restore
            zip.putNextEntry(new ZipEntry(root.name+"/"));zip.closeEntry();
            for(Planned plan:plans){
                checkpoint();
                Node node=plan.node;
                if(!node.same(tree.stat(node.id)))throw invalid("Source changed before packaging");
                String name=root.name+"/"+plan.path;
                zip.putNextEntry(new ZipEntry(name+(node.directory?"/":"")));
                if(node.directory)entries.add(new Entry(plan.path,true,0,null));
                else{
                    long count=0;MessageDigest digest=MessageDigest.getInstance("SHA-256");
                    try(InputStream source=tree.read(node.id)){
                        if(source==null)throw invalid("Source document unavailable");
                        for(int n;(n=source.read(buffer))!=-1;){
                            checkpoint();if(n==0)continue;
                            count=Math.addExact(count,n);total=Math.addExact(total,n);
                            if(total>MAX_BYTES||(node.size>=0&&count>node.size))throw invalid("Source extent changed");
                            zip.write(buffer,0,n);digest.update(buffer,0,n);report(progress,"packing",total);
                        }
                    }
                    if((node.size>=0&&count!=node.size)||!node.same(tree.stat(node.id)))throw invalid("Source changed during packaging");
                    entries.add(new Entry(plan.path,false,count,hex(digest.digest())));
                }
                zip.closeEntry();
            }
            checkSource(tree,root,plans,inventory);
            Manifest manifest=validate(root.name,entries);
            zip.putNextEntry(new ZipEntry(MANIFEST));zip.write(encode(manifest));zip.closeEntry();
            zip.finish();zip.flush();file.getFD().sync();
        }
        Summary expected=validate(root.name,entries).summary;
        Summary checked=inspect(output,progress);
        if(!expected.same(checked))throw invalid("Prepared bundle failed verification");
        return checked;
    }
    private static int u16(RandomAccessFile file)throws Exception{
        return file.readUnsignedByte()|(file.readUnsignedByte()<<8);
    }
    private static long u32(RandomAccessFile file)throws Exception{return (long)u16(file)|((long)u16(file)<<16);}
    private static long u64(RandomAccessFile file)throws Exception{
        long low=u32(file),high=u32(file);
        if(high>0x1fffffL)throw invalid("ZIP64 extent exceeded");
        return low|(high<<32);
    }
    private static long extent(File path)throws Exception{
        try(RandomAccessFile file=new RandomAccessFile(path,"r")){
            long length=file.length(),end=length-22;
            if(length<22||length>MAX_BYTES)throw invalid("Invalid archive extent");
            file.seek(end);
            if(u32(file)!=0x06054b50L||u16(file)!=0||u16(file)!=0)throw invalid("Unsupported ZIP end record");
            int local=u16(file),count16=u16(file);
            long count=count16,size=u32(file),offset=u32(file);
            if(local!=count16||u16(file)!=0)throw invalid("Unsupported ZIP end record");
            boolean locator=false;
            if(end>=20){file.seek(end-20);locator=u32(file)==0x07064b50L;}
            if(locator){
                if(end<76||u32(file)!=0)throw invalid("Invalid ZIP64 locator");
                long count32=count,size32=size,offset32=offset;
                long pos=u64(file);
                if(pos!=end-76||u32(file)!=1)throw invalid("Invalid ZIP64 locator");
                file.seek(pos);
                if(u32(file)!=0x06064b50L||u64(file)!=44)throw invalid("Unsupported ZIP64 record");
                u16(file);u16(file);
                if(u32(file)!=0||u32(file)!=0)throw invalid("Unsupported ZIP64 disk");
                long local64=u64(file);count=u64(file);size=u64(file);offset=u64(file);
                if(local64!=count||(count32!=0xffffL&&count32!=count)||
                   (size32!=0xffffffffL&&size32!=size)||(offset32!=0xffffffffL&&offset32!=offset))
                    throw invalid("Inconsistent ZIP64 end record");
                end=pos;
            }else if(count==0xffffL||size==0xffffffffL||offset==0xffffffffL)
                throw invalid("Required ZIP64 metadata missing");
            if(count<2||count>MAX_ENTRIES+2||size<1||size>MAX_CENTRAL||offset<0||offset+size!=end)
                throw invalid("Archive central directory exceeds bounded format");
            return offset;
        }
    }
    private static void checkEntry(ZipEntry entry,boolean directory,long size)throws Exception{
        if(entry==null||entry.isDirectory()!=directory||entry.getSize()!=size||
           !(entry.getMethod()==ZipEntry.STORED||entry.getMethod()==ZipEntry.DEFLATED)||
           entry.getCompressedSize()<size)throw invalid("Unexpected archive entry size, type or compression");
    }
    private static long copy(InputStream input,long size,String sha,OutputStream output,
        Progress progress,String phase,long previous)throws Exception{
        if(input==null)throw invalid("Entry unavailable");
        MessageDigest hash=MessageDigest.getInstance("SHA-256");
        long total=0;byte[] buffer=new byte[BLOCK];
        for(int n;(n=input.read(buffer))!=-1;){
            checkpoint();if(n==0)continue;
            total=Math.addExact(total,n);if(total>size)throw invalid("Entry exceeds declared size");
            hash.update(buffer,0,n);if(output!=null)output.write(buffer,0,n);
            report(progress,phase,Math.addExact(previous,total));
        }
        if(total!=size||!hex(hash.digest()).equals(sha))throw invalid("Entry checksum or size mismatch");
        return total;
    }
    private static Manifest inspect(ZipFile zip,long dataExtent,Progress progress)throws Exception{
        if(zip.size()<2||zip.size()>MAX_ENTRIES+2)throw invalid("Archive entry budget exceeded");
        Map<String,ZipEntry> actual=new HashMap<>();
        Enumeration<? extends ZipEntry> iterator=zip.entries();
        long compressed=0;
        while(iterator.hasMoreElements()){
            ZipEntry entry=iterator.nextElement();
            if(entry.getCompressedSize()<0)throw invalid("Unknown archive entry extent");
            compressed=Math.addExact(compressed,entry.getCompressedSize());
            if(compressed>dataExtent)throw invalid("Archive payload exceeds physical container");
            if(actual.put(entry.getName(),entry)!=null)throw invalid("Duplicate ZIP entry");
        }
        ZipEntry header=actual.get(MANIFEST);
        if(header==null||header.getSize()<1||header.getSize()>MAX_MANIFEST)throw invalid("Not a Control folder bundle");
        checkEntry(header,false,header.getSize());
        byte[] raw;
        try(InputStream input=zip.getInputStream(header)){raw=input.readNBytes(MAX_MANIFEST+1);}
        if(raw.length!=header.getSize())throw invalid("Incomplete manifest");
        Manifest manifest=parse(raw);
        String root=manifest.summary.root;
        Set<String> expected=new HashSet<>();expected.add(MANIFEST);expected.add(root+"/");
        checkEntry(actual.get(root+"/"),true,0);
        for(Entry entry:manifest.entries){
            checkpoint();
            String name=root+"/"+entry.path+(entry.directory?"/":"");expected.add(name);
            checkEntry(actual.get(name),entry.directory,entry.size);
        }
        if(!expected.equals(actual.keySet()))throw invalid("Unlisted archive content");
        long checked=0;
        for(Entry entry:manifest.entries)if(!entry.directory){
            try(InputStream input=zip.getInputStream(actual.get(root+"/"+entry.path))){
                checked+=copy(input,entry.size,entry.sha,null,progress,"verifying",checked);
            }
        }
        return manifest;
    }
    static Summary inspect(File file,Progress progress)throws Exception{
        long dataExtent=extent(file);
        try(ZipFile zip=new ZipFile(file,StandardCharsets.UTF_8)){return inspect(zip,dataExtent,progress).summary;}
    }
    private static Node checkedCreate(Destination dest,Node parent,String name,boolean directory,Set<String> created)throws Exception{
        checkpoint();
        Node current=dest.stat(parent.id);
        if(current==null||!current.directory||!current.id.equals(parent.id)||!current.name.equals(parent.name))
            throw invalid("Destination directory changed");
        List<Node> before=sorted(dest.children(parent.id));
        for(Node n:before)if(key(n.name).equals(key(name)))throw invalid("Destination exists; no merge or overwrite");
        Node node=dest.create(parent.id,name,directory);
        if(node==null||node.directory!=directory||!name.equals(node.name)||!created.add(node.id))
            throw invalid("Provider did not create an exact new destination");
        for(Node n:before)if(n.id.equals(node.id))throw invalid("Provider returned an existing document");
        List<Node> after=sorted(dest.children(parent.id));
        if(after.stream().noneMatch(n->n.id.equals(node.id)&&n.name.equals(name)&&n.directory==directory))
            throw invalid("Created document is not in the authorized parent");
        return node;
    }
    /** The selected destination is a parent. Create one new exact root only. */
    static Summary restore(File file,Destination dest,String parentId,Progress progress)throws Exception{
        long dataExtent=extent(file);
        try(ZipFile zip=new ZipFile(file,StandardCharsets.UTF_8)){
            Manifest manifest=inspect(zip,dataExtent,progress); // no destination writes before full validation
            Node parent=dest.stat(parentId);
            if(parent==null||!parent.directory)throw invalid("Select a writable destination folder");
            Set<String> created=new HashSet<>();created.add(parent.id);
            Node root=checkedCreate(dest,parent,manifest.summary.root,true,created);
            Map<String,Node> nodes=new LinkedHashMap<>();nodes.put("",root);
            Map<String,Set<String>> expected=new HashMap<>();expected.put("",new HashSet<>());
            List<Entry> entries=new ArrayList<>(manifest.entries);
            entries.sort(Comparator.comparingInt((Entry e)->e.path.split("/",-1).length).thenComparing(e->e.path));
            long restored=0;
            for(Entry entry:entries){
                checkpoint();String parentPath=parent(entry.path),name=leaf(entry.path);
                Node node=checkedCreate(dest,nodes.get(parentPath),name,entry.directory,created);
                nodes.put(entry.path,node);expected.get(parentPath).add(name);
                if(entry.directory)expected.put(entry.path,new HashSet<>());
                else{
                    try(InputStream input=zip.getInputStream(zip.getEntry(manifest.summary.root+"/"+entry.path));
                        OutputStream output=dest.write(node.id)){
                        if(output==null)throw invalid("Destination write unavailable");
                        restored+=copy(input,entry.size,entry.sha,output,progress,"restoring",restored);
                        output.flush();
                    }
                }
            }
            // Verify every actual restored file after all writes, and every
            // actual directory, including empty ones, before claiming success.
            long checked=0;
            for(Entry entry:entries)if(!entry.directory){
                Node node=nodes.get(entry.path),actual=dest.stat(node.id);
                if(actual==null||actual.directory||!actual.name.equals(node.name)||
                   (actual.size>=0&&actual.size!=entry.size))throw invalid("Restored file identity changed");
                try(InputStream input=dest.read(node.id)){checked+=copy(input,entry.size,entry.sha,null,progress,"checking restored bytes",checked);}
                // Creation metadata predates the write. Keep the verified extent
                // and the timestamp observed at readback for the final inventory.
                nodes.put(entry.path,new Node(node.id,node.name,false,entry.size,actual.modified));
            }
            for(Map.Entry<String,Set<String>> expectedDir:expected.entrySet()){
                Node node=nodes.get(expectedDir.getKey()),actual=dest.stat(node.id);
                if(actual==null||!actual.directory||!node.name.equals(actual.name))throw invalid("Restored directory identity changed");
                Map<String,String> actualNames=new HashMap<>();
                for(Node child:sorted(dest.children(node.id))){
                    String childPath=expectedDir.getKey().isEmpty()?child.name:expectedDir.getKey()+"/"+child.name;
                    Node expectedChild=nodes.get(childPath);
                    if(expectedChild==null||!expectedChild.id.equals(child.id)||expectedChild.directory!=child.directory||
                       actualNames.put(child.name,child.id)!=null)throw invalid("Restored directory differs from manifest");
                    if(!child.directory&&((child.size>=0&&child.size!=expectedChild.size)||
                       (child.modified>=0&&expectedChild.modified>=0&&child.modified!=expectedChild.modified)))
                        throw invalid("Restored file changed before completion");
                }
                if(!actualNames.keySet().equals(expectedDir.getValue()))throw invalid("Restored directory differs from manifest");
            }
            if(sorted(dest.children(parent.id)).stream().noneMatch(n->n.id.equals(root.id)&&n.name.equals(root.name)&&n.directory))
                throw invalid("Restored root is no longer in destination");
            Map<String,RestoredEntry> verifiedEntries=new LinkedHashMap<>();
            for(Entry entry:manifest.entries){
                Node exact=nodes.get(entry.path);
                verifiedEntries.put(entry.path,new RestoredEntry(exact.id,entry.path,entry.directory,entry.size,entry.sha));
            }
            Summary original=manifest.summary;
            return new Summary(original.root,original.files,original.directories,original.bytes,
                new RestoredIdentity(root.id,manifest.rawDigest,Map.copyOf(verifiedEntries)));
        }
    }
}
