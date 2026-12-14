package com.asterion.control;

import java.io.*;
import java.nio.file.*;
import java.security.MessageDigest;
import java.util.EnumMap;
import java.util.Map;

/** Bounded, checksummed owner-local observation journal, never live authority.
 * The original file is preserved on corruption. There is no reset-on-read. */
final class OperationalEvidenceStore {
  private static final int MAGIC=0x41534548,VERSION=1,MAX_BYTES=65536;
  private static final Object LOCK=new Object();
  private static final java.util.HashMap<String,Long> lastWritten=new java.util.HashMap<>();
  private final Path path;
  OperationalEvidenceStore(File file){path=file.toPath().toAbsolutePath().normalize();}

  private static boolean identity(String value){return value!=null&&value.matches("[a-f0-9]{64}");}
  private static byte[] hash(byte[] value)throws Exception{return MessageDigest.getInstance("SHA-256").digest(value);}

  static byte[] encode(OperationalConnectionEvidence.Snapshot snapshot)throws Exception{
    if(!identity(snapshot.pairing)||snapshot.elapsed<0||snapshot.wall<=0||
        snapshot.records.size()>OperationalConnectionEvidence.Capability.values().length)
      throw new IOException("Invalid operational evidence header");
    ByteArrayOutputStream body=new ByteArrayOutputStream();
    try(DataOutputStream out=new DataOutputStream(body)){
      out.writeInt(MAGIC);out.writeInt(VERSION);out.writeUTF(snapshot.pairing);
      out.writeLong(snapshot.elapsed);out.writeLong(snapshot.wall);out.writeInt(snapshot.records.size());
      for(Map.Entry<OperationalConnectionEvidence.Capability,OperationalConnectionEvidence.Historical> item:snapshot.records.entrySet()){
        OperationalConnectionEvidence.Historical row=item.getValue();
        if(row.wall<=0||row.freshness<=0||row.freshness>600000||!identity(row.route)||
           (row.state!=OperationalConnectionEvidence.State.AVAILABLE&&row.state!=OperationalConnectionEvidence.State.UNAVAILABLE))
          throw new IOException("Invalid operational observation");
        out.writeUTF(item.getKey().name());out.writeUTF(row.state.name());out.writeLong(row.wall);
        out.writeLong(row.freshness);out.writeUTF(OperationalConnectionEvidence.persistentSource(row.source));out.writeUTF(row.route);
      }
    }
    byte[] data=body.toByteArray();
    if(data.length+32>MAX_BYTES)throw new IOException("Operational evidence exceeds bounded history");
    body.write(hash(data));return body.toByteArray();
  }

  static OperationalConnectionEvidence.Snapshot decode(byte[] all)throws Exception{
    if(all.length<40||all.length>MAX_BYTES)throw new IOException("Invalid operational evidence extent");
    byte[] data=java.util.Arrays.copyOf(all,all.length-32);
    if(!MessageDigest.isEqual(hash(data),java.util.Arrays.copyOfRange(all,all.length-32,all.length)))
      throw new IOException("Operational evidence checksum differs");
    try(DataInputStream in=new DataInputStream(new ByteArrayInputStream(data))){
      if(in.readInt()!=MAGIC||in.readInt()!=VERSION)throw new IOException("Unsupported operational evidence schema");
      String pairing=in.readUTF();long elapsed=in.readLong(),wall=in.readLong();int count=in.readInt();
      if(!identity(pairing)||elapsed<0||wall<=0||count<0||count>OperationalConnectionEvidence.Capability.values().length)
        throw new IOException("Invalid operational evidence header");
      EnumMap<OperationalConnectionEvidence.Capability,OperationalConnectionEvidence.Historical> rows=
        new EnumMap<>(OperationalConnectionEvidence.Capability.class);
      for(int i=0;i<count;i++){
        OperationalConnectionEvidence.Capability cap=OperationalConnectionEvidence.Capability.valueOf(in.readUTF());
        OperationalConnectionEvidence.State state=OperationalConnectionEvidence.State.valueOf(in.readUTF());
        long observed=in.readLong(),fresh=in.readLong();String source=in.readUTF(),route=in.readUTF();
        if(observed<=0||fresh<=0||fresh>600000||!identity(route)||rows.containsKey(cap)||
          !source.equals(OperationalConnectionEvidence.persistentSource(source))||
          (state!=OperationalConnectionEvidence.State.AVAILABLE&&state!=OperationalConnectionEvidence.State.UNAVAILABLE))
          throw new IOException("Invalid retained observation");
        rows.put(cap,new OperationalConnectionEvidence.Historical(state,observed,fresh,source,route));
      }
      if(in.read()!=-1)throw new IOException("Trailing operational evidence bytes");
      return new OperationalConnectionEvidence.Snapshot(pairing,elapsed,wall,rows);
    }
  }

  private byte[] readBytes()throws Exception{
    if(!Files.exists(path,LinkOption.NOFOLLOW_LINKS))return null;
    if(!Files.isRegularFile(path,LinkOption.NOFOLLOW_LINKS)||Files.size(path)>MAX_BYTES)
      throw new IOException("Operational evidence file invalid");
    try(InputStream in=Files.newInputStream(path)){
      ByteArrayOutputStream data=new ByteArrayOutputStream();
      byte[] buffer=new byte[4096];
      int count;
      while((count=in.read(buffer))!=-1){
        if(data.size()+count>MAX_BYTES)throw new IOException("Operational evidence too large");
        data.write(buffer,0,count);
      }
      return data.toByteArray();
    }
  }
  OperationalConnectionEvidence.Snapshot read()throws Exception{
    synchronized(LOCK){byte[] data=readBytes();return data==null?null:decode(data);}
  }
  boolean write(OperationalConnectionEvidence.Snapshot snapshot)throws Exception{
    synchronized(LOCK){
      byte[] original=readBytes();
      // A damaged file is never silently replaced by fresh empty evidence.
      if(original!=null)decode(original);
      Long previous=lastWritten.get(path.toString());
      if(previous!=null&&snapshot.elapsed<previous)return false;
      byte[] expected=encode(snapshot);
      if(java.util.Arrays.equals(original,expected))return true;
      Files.createDirectories(path.getParent());
      Path temporary=Files.createTempFile(path.getParent(),"operational-evidence-",".incoming");
      try{
        try(FileOutputStream out=new FileOutputStream(temporary.toFile())){
          out.write(expected);out.flush();out.getFD().sync();
        }
        // Verify the exact staged encoding before replacing the sole pointer.
        decode(Files.readAllBytes(temporary));
        Files.move(temporary,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
        if(!java.util.Arrays.equals(expected,readBytes()))throw new IOException("Operational evidence readback mismatch");
        lastWritten.put(path.toString(),snapshot.elapsed);
        return true;
      }finally{Files.deleteIfExists(temporary);}
    }
  }
}
