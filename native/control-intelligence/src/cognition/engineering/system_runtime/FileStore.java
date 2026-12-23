package __PACKAGE__;
import org.json.JSONObject;
import java.io.File;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.nio.file.StandardOpenOption;

public final class FileStore implements Store {
    private final Path path;
    public FileStore(File location){this.path=location.toPath().toAbsolutePath();}
    @Override public JSONObject load() throws Exception{
        if(!Files.exists(path))return DomainEngine.empty();
        if(Files.size(path)>64L*1024L*1024L)throw new IllegalStateException("durable store exceeds admitted extent");
        JSONObject stored=new JSONObject(new String(Files.readAllBytes(path),StandardCharsets.UTF_8));
        if(!Schema.FINGERPRINT.equals(stored.getString("schema")))throw new IllegalStateException("durable schema changed");
        JSONObject state=stored.getJSONObject("state");DomainEngine.validateSnapshot(state);return state;
    }
    @Override public void commit(JSONObject state)throws Exception{
        DomainEngine.validateSnapshot(state);Path parent=path.getParent();if(parent==null)throw new IllegalStateException("durable store location");
        byte[] raw=new JSONObject().put("schema",Schema.FINGERPRINT).put("state",state).toString().getBytes(StandardCharsets.UTF_8);
        if(raw.length>64L*1024L*1024L)throw new IllegalStateException("durable store exceeds admitted extent");
        Files.createDirectories(parent);Path temp=Files.createTempFile(parent,"domain-transaction-",".tmp");
        try{
            try(FileChannel channel=FileChannel.open(temp,StandardOpenOption.WRITE,StandardOpenOption.TRUNCATE_EXISTING)){
                ByteBuffer buffer=ByteBuffer.wrap(raw);while(buffer.hasRemaining())channel.write(buffer);channel.force(true);
            }
            // No non-atomic destructive replacement fallback.
            Files.move(temp,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
        }finally{try{Files.deleteIfExists(temp);}catch(Exception ignored){}}
    }
}
