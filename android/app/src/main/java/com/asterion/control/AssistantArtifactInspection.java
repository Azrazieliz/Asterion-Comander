package com.asterion.control;

import java.io.EOFException;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Map;
import java.util.TreeMap;
import org.json.JSONObject;

/**
 * Read-only artifact inventory for development, migration and compatibility.
 * Operates on an explicitly selected seekable file, without extraction,
 * execution, modification, network access, disassembly or permission changes.
 */
final class AssistantArtifactInspection {
    private AssistantArtifactInspection(){}
    private static final long DIGEST_BUDGET=2L*1024*1024*1024;
    private static final int DIRECTORY_BUDGET=32*1024*1024;
    private static long u32(ByteBuffer b,int offset){return Integer.toUnsignedLong(b.getInt(offset));}
    private static int u16(ByteBuffer b,int offset){return Short.toUnsignedInt(b.getShort(offset));}
    private static int u8(ByteBuffer b,int offset){return Byte.toUnsignedInt(b.get(offset));}
    private static ByteBuffer read(FileChannel file,long offset,int count,long size)throws IOException{
        if(offset<0||count<0||offset>size||count>size-offset)throw new EOFException("artifact_range_invalid");
        ByteBuffer b=ByteBuffer.allocate(count).order(ByteOrder.LITTLE_ENDIAN);
        long at=offset;
        while(b.hasRemaining()){
            int n=file.read(b,at);
            if(n<=0)throw new EOFException("artifact_read_incomplete");
            at+=n;
        }
        b.flip();return b;
    }
    private static String hex(byte[] bytes){
        StringBuilder out=new StringBuilder(bytes.length*2);
        for(byte b:bytes)out.append(Character.forDigit((b&255)>>>4,16)).append(Character.forDigit(b&15,16));
        return out.toString();
    }
    private static String prefix(ByteBuffer b,int count){
        byte[] raw=new byte[count];
        for(int i=0;i<count;i++)raw[i]=b.get(i);
        return new String(raw,StandardCharsets.US_ASCII);
    }
    private static String machine(int value,boolean pe){
        if(pe)return switch(value){case 0x14c->"x86";case 0x8664->"x86-64";case 0xaa64->"ARM64";case 0x1c4->"ARM";default->"unknown";};
        return switch(value){case 3->"x86";case 40->"ARM";case 62->"x86-64";case 183->"ARM64";case 243->"RISC-V";default->"unknown";};
    }
    static JSONObject inspect(FileChannel file)throws Exception{
        long size=file.size();
        if(size<1)throw new IOException("empty_or_nonseekable_artifact");
        ByteBuffer header=read(file,0,(int)Math.min(112,size),size);
        JSONObject out=new JSONObject().put("bytes",size).put("analysis","read_only_artifact_inventory")
            .put("execution_performed",false).put("signature_verified",false)
            .put("snapshot_note","Header and directory observations are not a validated executable or immutable snapshot.");
        if(size>=16&&u8(header,0)==0x7f&&u8(header,1)==69&&u8(header,2)==76&&u8(header,3)==70)
            elf(header,out);
        else if(size>=8&&prefix(header,4).equals("dex\n"))
            dex(header,size,out);
        else if(size>=64&&prefix(header,2).equals("MZ"))
            pe(file,header,size,out);
        else if(size>=4&&(header.getInt(0)==0x04034b50||header.getInt(0)==0x06054b50))
            zip(file,size,out);
        else out.put("format","unrecognized").put("inventory_complete",false);
        // Identity is measured from the selected open descriptor, not a path
        // supplied by the language model. Large files retain useful metadata.
        if(size<=DIGEST_BUDGET){
            MessageDigest hash=MessageDigest.getInstance("SHA-256");
            ByteBuffer block=ByteBuffer.allocate(128*1024);long at=0;
            while(at<size){
                if(Thread.currentThread().isInterrupted())throw new InterruptedException("inspection_cancelled");
                block.clear();block.limit((int)Math.min(block.capacity(),size-at));
                int n=file.read(block,at);if(n<=0)throw new EOFException("artifact_digest_incomplete");
                hash.update(block.array(),0,n);at+=n;
            }
            if(file.size()!=size)throw new IOException("artifact_size_changed");
            out.put("sha256",hex(hash.digest())).put("hash_complete",true);
        }else out.put("hash_complete",false).put("hash_note","File exceeds local full-hash budget; metadata only.");
        return out;
    }
    private static void elf(ByteBuffer h,JSONObject out)throws Exception{
        int kind=u8(h,4),encoding=u8(h,5);
        if((kind!=1&&kind!=2)||(encoding!=1&&encoding!=2)||u8(h,6)!=1||
            h.capacity()<(kind==1?52:64))throw new IOException("invalid_elf_header");
        h.order(encoding==1?ByteOrder.LITTLE_ENDIAN:ByteOrder.BIG_ENDIAN);
        out.put("format","ELF").put("architecture",machine(u16(h,18),false))
            .put("bits",kind==1?32:64).put("byte_order",encoding==1?"little":"big")
            .put("object_type",switch(u16(h,16)){case 1->"relocatable";case 2->"executable";case 3->"shared_or_pie";case 4->"core";default->"other";})
            .put("header_parsed",true).put("inventory_complete",false);
    }
    private static void dex(ByteBuffer h,long size,JSONObject out)throws Exception{
        String version=prefix(h,7).substring(4);
        if(!version.matches("[0-9]{3}")||u8(h,7)!=0)throw new IOException("invalid_dex_magic");
        out.put("format","DEX").put("version",version).put("inventory_complete",false);
        if(h.capacity()<112||!java.util.Set.of("035","037","038","039","040").contains(version)){
            out.put("header_note","Version-specific header not parsed");return;
        }
        if(u32(h,36)!=112||u32(h,40)!=0x12345678L||u32(h,32)!=size)
            throw new IOException("invalid_dex_header");
        int[] offsets={56,64,72,80,88,96};int[] widths={4,4,12,8,8,32};
        String[] keys={"string_ids","type_ids","prototype_ids","field_ids","method_ids","class_definitions"};
        for(int i=0;i<offsets.length;i++){
            long count=u32(h,offsets[i]),start=u32(h,offsets[i]+4);
            if(count>0&&(start<112||start>size||count*widths[i]>size-start))
                throw new IOException("invalid_dex_table_range");
            out.put(keys[i],count);
        }
        out.put("header_parsed",true);
    }
    private static void pe(FileChannel file,ByteBuffer h,long size,JSONObject out)throws Exception{
        long offset=u32(h,60);
        if(offset<64||offset>size-24)throw new IOException("invalid_pe_header_offset");
        ByteBuffer coff=read(file,offset,24,size);
        if(coff.getInt(0)!=0x00004550)throw new IOException("invalid_pe_signature");
        int sections=u16(coff,6),optional=u16(coff,20);
        if(sections<1||sections>96||optional<2||offset+24L+optional+sections*40L>size)
            throw new IOException("invalid_pe_section_table");
        int magic=u16(read(file,offset+24,2,size),0);
        out.put("format","PE").put("architecture",machine(u16(coff,4),true))
            .put("bits",magic==0x10b?32:magic==0x20b?64:0)
            .put("sections",sections).put("dll",(u16(coff,22)&0x2000)!=0)
            .put("header_parsed",true).put("inventory_complete",false);
    }
    private static void zip(FileChannel file,long size,JSONObject out)throws Exception{
        out.put("format","ZIP").put("inventory_complete",false);
        if(size<22)throw new IOException("zip_directory_missing");
        int tailBytes=(int)Math.min(size,65557);
        ByteBuffer tail=read(file,size-tailBytes,tailBytes,size);
        int eocd=-1;
        for(int i=tailBytes-22;i>=0;i--)
            if(tail.getInt(i)==0x06054b50&&i+22+u16(tail,i+20)==tailBytes){eocd=i;break;}
        if(eocd<0)throw new IOException("zip_directory_missing");
        int count=u16(tail,eocd+10);
        long bytes=u32(tail,eocd+12),start=u32(tail,eocd+16);
        if(u16(tail,eocd+4)!=0||u16(tail,eocd+6)!=0||u16(tail,eocd+8)!=count||
            count==0xffff||bytes==0xffffffffL||start==0xffffffffL||bytes>DIRECTORY_BUDGET){
            out.put("inventory_note","Spanned, ZIP64 or oversized directory: metadata inventory unavailable.");return;
        }
        long directoryEnd=size-tailBytes+eocd;
        if(start>directoryEnd||bytes>directoryEnd-start)throw new IOException("invalid_zip_directory_range");
        ByteBuffer directory=read(file,start,(int)bytes,size);
        int at=0,manifest=0,dex=0,assets=0,resources=0,libs=0;
        Map<String,Integer> abis=new TreeMap<>();
        java.util.HashSet<String> seen=new java.util.HashSet<>();
        for(int i=0;i<count;i++){
            if(directory.capacity()-at<46||directory.getInt(at)!=0x02014b50)
                throw new IOException("invalid_zip_directory_entry");
            int nameBytes=u16(directory,at+28),extra=u16(directory,at+30),comment=u16(directory,at+32);
            int next=at+46+nameBytes+extra+comment;
            if(nameBytes<1||next>directory.capacity())throw new IOException("invalid_zip_name_range");
            // Only ASCII standard packaging identifiers contribute to the
            // report. No path is used to open/extract an archive member.
            byte[] raw=new byte[nameBytes];
            ByteBuffer names=directory.duplicate();names.position(at+46);names.get(raw);
            String name=new String(raw,StandardCharsets.UTF_8);
            if(!seen.add(name))throw new IOException("duplicate_zip_member");
            if(name.equals("AndroidManifest.xml"))manifest++;
            if(name.matches("classes(?:[2-9]|[1-9][0-9]+)?\\.dex"))dex++;
            if(name.startsWith("assets/")&&!name.endsWith("/"))assets++;
            if((name.startsWith("res/")&&!name.endsWith("/"))||name.equals("resources.arsc"))resources++;
            if(name.matches("lib/(?:arm64-v8a|armeabi-v7a|x86|x86_64|riscv64)/[^/]+\\.so")){
                libs++;String abi=name.split("/",3)[1];abis.merge(abi,1,Integer::sum);
            }
            at=next;
        }
        if(at!=directory.capacity())throw new IOException("zip_directory_length_mismatch");
        out.put("format",manifest==1?"APK_candidate":"ZIP").put("archive_members",count).put("manifest_present",manifest==1)
            .put("dex_files",dex).put("asset_entries",assets).put("resource_entries",resources)
            .put("native_libraries",libs).put("native_abi_counts",new JSONObject(abis))
            .put("inventory_complete",true);
    }
}
