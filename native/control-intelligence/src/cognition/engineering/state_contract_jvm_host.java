import java.io.*;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.channels.FileLock;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

/** Target-native transaction/queue shell around the actual generated domain
 * dispatcher. Uses an owner-selected local file, stale-state pinning, atomic
 * durable state+receipt+job publication and explicit worker invocation. */
public final class StateContractHost {
    private static final Map<Path,Object> LOCKS=new ConcurrentHashMap<>();
    private final Path path,lock;
    private final Map<String,Object> contract;
    private final String contractPin;
    public StateContractHost(Path path,Path contractPath)throws Exception{
        this.path=path.toAbsolutePath().normalize();
        if(this.path.getParent()==null||!Files.isDirectory(this.path.getParent()))throw new IOException("Original storage parent must exist");
        lock=this.path.resolveSibling("."+this.path.getFileName()+".lock");
        String text=Files.readString(contractPath,StandardCharsets.UTF_8);
        contract=StateContractValues.record(StateContractValues.parse(text));contractPin=StateContractValues.hash(text);
        if(!"asterion.control.original-state-contract-command-interface/1".equals(contract.get("schema")))throw new IOException("Original state contract interface required");
        if(!"__ORIGINAL_CONTRACT_SHA256__".equals(contractPin))throw new IOException("Original contract source identity changed");
    }
    /** Return the already independently pinned original interface, not a second file read. */
    public Map<String,Object> contractSnapshot(){return StateContractValues.record(StateContractValues.parse(StateContractValues.encode(contract)));}
    interface Action<T>{T run()throws Exception;}
    private <T>T locked(Action<T> action)throws Exception{
        synchronized(LOCKS.computeIfAbsent(lock,p->new Object())){
            try(FileChannel f=FileChannel.open(lock,StandardOpenOption.CREATE,StandardOpenOption.WRITE);FileLock ignored=f.lock()){return action.run();}
        }
    }
    private Map<String,Object> load()throws Exception{
        if(!Files.exists(path))return null;
        Map<String,Object> db=StateContractValues.record(StateContractValues.parse(Files.readString(path,StandardCharsets.UTF_8)));
        if(!"asterion.state-journal/1".equals(db.get("schema"))||!contractPin.equals(db.get("contractSha256")))throw new IOException("Original state journal revision/schema changed");
        Map<String,Object> state=StateContractValues.record(db.get("state"));if(!validJournal(state))throw new IOException("Original journal invariant invalid");
        StateContractValues.record(db.get("jobs"));return db;
    }
    private Map<String,Object> required()throws Exception{Map<String,Object> db=load();if(db==null)throw new IOException("Original initial state required");return db;}
    private void save(Map<String,Object> db)throws Exception{
        if(Thread.currentThread().isInterrupted())throw new InterruptedException();
        byte[] bytes=StateContractValues.encode(db).getBytes(StandardCharsets.UTF_8);
        Path temporary=Files.createTempFile(path.getParent(),".asterion-state-",".tmp");
        try{
            try(FileChannel out=FileChannel.open(temporary,StandardOpenOption.WRITE,StandardOpenOption.TRUNCATE_EXISTING)){
                ByteBuffer b=ByteBuffer.wrap(bytes);while(b.hasRemaining())out.write(b);out.force(true);
            }
            if(Thread.currentThread().isInterrupted())throw new InterruptedException();
            // Never silently fall back to a non-atomic destructive replacement.
            Files.move(temporary,path,StandardCopyOption.ATOMIC_MOVE,StandardCopyOption.REPLACE_EXISTING);
            // Directory sync is filesystem/OS dependent; exact power-loss
            // durability therefore remains a target qualification obligation.
            try(FileChannel parent=FileChannel.open(path.getParent(),StandardOpenOption.READ)){parent.force(true);}catch(IOException|UnsupportedOperationException ignored){}
        }finally{Files.deleteIfExists(temporary);}
    }
    private boolean validJournal(Map<String,Object> state){
        try{
            if(!StateContractValues.matches(StateContractValues.record(StateContractValues.record(contract.get("inputShape")).get("fields")).get("state"),state))return false;
            List<Object> receipts=StateContractValues.array(state.get("receipts"));if(StateContractValues.revision(state)!=receipts.size())return false;
            Set<String> ids=new HashSet<>();for(int i=0;i<receipts.size();i++){Map<String,Object> r=StateContractValues.record(receipts.get(i));if(!(r.get("id") instanceof String id)||id.isEmpty()||!ids.add(id)||StateContractValues.revision(r)!=i+1||StateContractValues.integer(r.get("expectedRevision")).longValueExact()!=i)return false;}return true;
        }catch(RuntimeException invalid){return false;}
    }
    private void command(Map<String,Object> cmd){
        Object shape=StateContractValues.record(StateContractValues.record(contract.get("inputShape")).get("fields")).get("command");
        if(!StateContractValues.matches(shape,cmd)||!(cmd.get("id") instanceof String id)||id.isEmpty())throw new IllegalArgumentException("Invalid original command");
    }
    public Object initialize(Object data)throws Exception{return locked(()->{
        if(load()!=null)throw new IOException("Original state already initialized");
        if(!StateContractValues.matches(contract.get("stateShape"),data))throw new IllegalArgumentException("Complete original initial state required");
        Map<String,Object> state=StateContractValues.map("data",data,"revision",0L,"receipts",new ArrayList<>());
        if(!validJournal(state))throw new IOException("Original initial state invariant");
        save(StateContractValues.map("schema","asterion.state-journal/1","contractSha256",contractPin,"state",state,"jobs",new LinkedHashMap<String,Object>()));return state;
    });}
    public Object snapshot()throws Exception{return locked(()->required().get("state"));}
    private Map<String,Object> response(Map<String,Object> db,Map<String,Object> cmd,String selectedPin)throws Exception{
        command(cmd);Map<String,Object> state=StateContractValues.record(db.get("state"));
        boolean prior=StateContractValues.array(state.get("receipts")).stream().map(StateContractValues::record).anyMatch(r->r.get("id").equals(cmd.get("id")));
        if(!prior&&selectedPin!=null&&!selectedPin.equals(StateContractValues.pin(state)))return rejection(state,"selected-state-conflict");
        Map<String,Object> input=StateContractValues.map("state",state,"command",cmd);
        if(!StateContractValues.matches(contract.get("inputShape"),input))throw new IllegalArgumentException("Original input contract mismatch");
        Object argShape=StateContractValues.record(contract.get("operations")).get(cmd.get("operation"));
        if(argShape!=null&&!prior&&StateContractValues.revision(state)==StateContractValues.integer(cmd.get("expectedRevision")).longValueExact()&&!StateContractValues.matches(argShape,cmd.get("arguments")))return rejection(state,"invalid-arguments");
        // Source graph, not host-specific operation vocabulary, defines domains.
        Map<String,Object> out=StateContractValues.record(source_program.solve(input));
        if(!StateContractValues.matches(contract.get("outputShape"),out))throw new IOException("Original typed transition output mismatch");
        Object status=out.get("status"),resultShape=StateContractValues.record(contract.get("operationResults")).get(cmd.get("operation"));
        if(("committed".equals(status)||"replayed".equals(status))&&(resultShape==null||!StateContractValues.matches(resultShape,out.get("result"))))throw new IOException("Original typed operation result mismatch");
        if("committed".equals(status)){Map<String,Object> revised=StateContractValues.record(out.get("state"));if(StateContractValues.revision(revised)!=Math.addExact(StateContractValues.revision(state),1L)||!validJournal(revised))throw new IOException("Original revision/receipt invariant");db.put("state",revised);}
        else if(!StateContractValues.same(out.get("state"),state))throw new IOException("Rejected/replayed original state changed");
        return out;
    }
    private static Map<String,Object> rejection(Map<String,Object> state,String status){return StateContractValues.map("state",state,"status",status,"revision",StateContractValues.revision(state),"result",null,"error",status);}
    public Object execute(Map<String,Object> cmd,String pin)throws Exception{return locked(()->{Map<String,Object> db=required();Map<String,Object> out=response(db,cmd,pin);if("committed".equals(out.get("status")))save(db);return out;});}
    public Object enqueue(Map<String,Object> cmd,String pin)throws Exception{return locked(()->{
        command(cmd);Map<String,Object> db=required();Map<String,Object> jobs=StateContractValues.record(db.get("jobs"));String id=(String)cmd.get("id");
        Object old=jobs.get(id);if(old!=null){Map<String,Object> row=StateContractValues.record(old);if(!StateContractValues.same(row.get("command"),cmd)||!Objects.equals(row.get("selectedStatePin"),pin))throw new IOException("Original command identity conflict");return row;}
        long seq=0;for(Object v:jobs.values())seq=Math.max(seq,StateContractValues.integer(StateContractValues.record(v).get("sequence")).longValueExact());
        Map<String,Object> job=StateContractValues.map("id",id,"sequence",Math.addExact(seq,1),"command",cmd,"selectedStatePin",pin,"status","pending","result",null,"error",null);
        jobs.put(id,job);save(db);return job;
    });}
    public Object jobsSnapshot()throws Exception{return locked(()->new ArrayList<>(StateContractValues.record(required().get("jobs")).values()));}
    public Object observe(String id)throws Exception{return locked(()->StateContractValues.record(required().get("jobs")).get(id));}
    public Object retry(String id)throws Exception{return alter(id,"failed","pending");}
    public Object cancel(String id)throws Exception{return alter(id,"pending","cancelled");}
    private Object alter(String id,String expected,String next)throws Exception{return locked(()->{Map<String,Object> db=required(),jobs=StateContractValues.record(db.get("jobs"));Map<String,Object> row=StateContractValues.record(jobs.get(id));if(!expected.equals(row.get("status")))throw new IOException("Original job state conflict");row.put("status",next);row.put("error",null);save(db);return row;});}
    public Object processOne()throws Exception{return locked(()->{
        Map<String,Object> db=required();Map<String,Object> jobs=StateContractValues.record(db.get("jobs"));Map<String,Object> job=null;
        for(Object value:jobs.values()){Map<String,Object> row=StateContractValues.record(value);if(!"pending".equals(row.get("status"))&&!"failed".equals(row.get("status")))continue;if(job==null||StateContractValues.integer(row.get("sequence")).compareTo(StateContractValues.integer(job.get("sequence")))<0)job=row;}
        if(job==null||"failed".equals(job.get("status")))return null;
        String id=(String)job.get("id");Map<String,Object> result;
        try{result=response(db,StateContractValues.record(job.get("command")),(String)job.get("selectedStatePin"));}
        catch(InterruptedException stopped){throw stopped;}catch(Exception failure){
            // Reopen the last committed journal: source computation cannot
            // commit state if it failed before the atomic publication.
            db=required();job=StateContractValues.record(StateContractValues.record(db.get("jobs")).get(id));job.put("status","failed");job.put("error",failure.getClass().getName()+": "+failure.getMessage());save(db);return job;
        }
        job.put("status","completed");job.put("result",result);save(db);return job;
    });}
}
