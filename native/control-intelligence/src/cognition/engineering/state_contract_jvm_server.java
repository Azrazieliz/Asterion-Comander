import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;
import java.io.IOException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicBoolean;

/** Explicitly launched loopback protocol over the exact original generated
 * dispatcher and durable journal. No installation, external network use,
 * client credential or initial application data is invented. */
public final class StateContractServer {
    private final StateContractHost host;
    private final Map<String,Object> contract;
    private final Map<String,Object> operations;
    private final byte[] token;
    private final int maximumRequestBytes;
    private final boolean async;
    private final AtomicBoolean stopped = new AtomicBoolean(false);
    private StateContractServer(Path journal,Path contractPath,String credential,int maximumRequestBytes)throws Exception{
        host=new StateContractHost(journal,contractPath);
        contract=host.contractSnapshot();
        operations=StateContractValues.record(contract.get("operations"));
        token=credential.getBytes(StandardCharsets.UTF_8);
        this.maximumRequestBytes=maximumRequestBytes;
        async=Boolean.TRUE.equals(contract.get("asyncCommands"));
    }
    private boolean authorized(HttpExchange x){
        if(!x.getRemoteAddress().getAddress().isLoopbackAddress())return false;
        String supplied=x.getRequestHeaders().getFirst("Authorization");
        if(supplied==null||!supplied.startsWith("Bearer "))return false;
        return MessageDigest.isEqual(token,supplied.substring(7).getBytes(StandardCharsets.UTF_8));
    }
    private Object body(HttpExchange x)throws Exception{
        String content=x.getRequestHeaders().getFirst("Content-Type");
        if(content==null||!content.split(";",2)[0].trim().equalsIgnoreCase("application/json"))throw new IllegalArgumentException("Expected JSON");
        byte[] raw=x.getRequestBody().readNBytes(Math.addExact(maximumRequestBytes,1));
        if(raw.length>maximumRequestBytes)throw new IllegalArgumentException("Request exceeds configured admission size");
        return StateContractValues.parse(StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(raw)).toString());
    }
    private static void reply(HttpExchange x,int status,Object value)throws IOException{
        byte[] raw=StateContractValues.encode(value).getBytes(StandardCharsets.UTF_8);
        x.getResponseHeaders().set("Content-Type","application/json; charset=utf-8");
        x.getResponseHeaders().set("Cache-Control","no-store");
        x.getResponseHeaders().set("X-Content-Type-Options","nosniff");
        x.sendResponseHeaders(status,raw.length);try(var stream=x.getResponseBody()){stream.write(raw);}
    }
    private Map<String,Object> exactEnvelope(Object raw,Set<String> required,Set<String> optional){
        Map<String,Object> m=StateContractValues.record(raw);
        if(!m.keySet().containsAll(required)||m.keySet().stream().anyMatch(k->!required.contains(k)&&!optional.contains(k)))throw new IllegalArgumentException("Original protocol envelope mismatch");
        return m;
    }
    private Object command(Object raw,boolean enqueue)throws Exception{
        Map<String,Object> m=exactEnvelope(raw,Set.of("command"),Set.of("selectedStatePin"));
        Map<String,Object> command=StateContractValues.record(m.get("command"));
        if(!(command.get("operation") instanceof String operation)||!operations.containsKey(operation))throw new IllegalArgumentException("Unknown source operation");
        Object pin=m.get("selectedStatePin");if(pin!=null&&!(pin instanceof String))throw new IllegalArgumentException("Invalid selected-state pin");
        // Host validates the precise command, arguments, state revision,
        // idempotency and actual output against the original typed contract.
        return enqueue?host.enqueue(command,(String)pin):host.execute(command,(String)pin);
    }
    private String jobId(Object raw){
        Object id=exactEnvelope(raw,Set.of("id"),Set.of()).get("id");
        if(!(id instanceof String s)||s.isEmpty())throw new IllegalArgumentException("Original job identity required");return s;
    }
    private void serve(HttpExchange x)throws IOException{
        try{
            if(!authorized(x)){reply(x,401,StateContractValues.map("status","unauthorized"));return;}
            if(x.getRequestURI().getRawQuery()!=null){reply(x,400,StateContractValues.map("status","invalid-route"));return;}
            String route=x.getRequestURI().getRawPath(),method=x.getRequestMethod();
            if("GET".equals(method)&&"/contract".equals(route)){reply(x,200,contract);return;}
            if("GET".equals(method)&&"/snapshot".equals(route)){reply(x,200,host.snapshot());return;}
            if(!"POST".equals(method)){reply(x,405,StateContractValues.map("status","method-not-supported"));return;}
            Object result;int status=200;
            switch(route){
                case "/initialize" -> result=host.initialize(body(x));
                case "/execute" -> result=command(body(x),false);
                case "/jobs/submit" -> {if(!async){reply(x,404,StateContractValues.map("status","async-not-requested"));return;}result=command(body(x),true);status=202;}
                case "/jobs/observe" -> {if(!async){reply(x,404,StateContractValues.map("status","async-not-requested"));return;}result=host.observe(jobId(body(x)));if(result==null)status=404;}
                case "/jobs/retry" -> {if(!async){reply(x,404,StateContractValues.map("status","async-not-requested"));return;}result=host.retry(jobId(body(x)));}
                case "/jobs/cancel" -> {if(!async){reply(x,404,StateContractValues.map("status","async-not-requested"));return;}result=host.cancel(jobId(body(x)));}
                default -> {reply(x,404,StateContractValues.map("status","unknown-route"));return;}
            }
            reply(x,status,result);
        }catch(IllegalArgumentException rejected){reply(x,400,StateContractValues.map("status","invalid-original-request"));}
        catch(InterruptedException stopped){Thread.currentThread().interrupt();reply(x,503,StateContractValues.map("status","interrupted"));}
        catch(Exception unresolved){reply(x,409,StateContractValues.map("status","original-transition-or-storage-unresolved"));}
        finally{x.close();}
    }
    private void worker(){
        while(!stopped.get()&&!Thread.currentThread().isInterrupted()){
            try{if(host.processOne()==null)Thread.sleep(500L);}
            catch(InterruptedException stopped){Thread.currentThread().interrupt();}
            catch(Exception unavailable){try{Thread.sleep(1000L);}catch(InterruptedException interrupted){Thread.currentThread().interrupt();}}
        }
    }
    public static void main(String[] args)throws Exception{
        if(args.length<3||args.length>5)throw new IllegalArgumentException("usage: StateContractServer JOURNAL CONTRACT PORT [--worker] [maximum-request-bytes]");
        String credential=System.getenv("ASTERION_LOCAL_API_TOKEN");
        if(credential==null||credential.length()<24)throw new IllegalArgumentException("Supply an independent local API credential");
        int port=Integer.parseInt(args[2]);if(port<1||port>65535)throw new IllegalArgumentException("Explicit loopback port required");
        boolean worker=false;int maximum=8*1024*1024;
        for(int i=3;i<args.length;i++){if("--worker".equals(args[i]))worker=true;else maximum=Integer.parseInt(args[i]);}
        if(maximum<1||maximum==Integer.MAX_VALUE)throw new IllegalArgumentException("Invalid request admission size");
        StateContractServer bridge=new StateContractServer(Path.of(args[0]),Path.of(args[1]),credential,maximum);
        if(worker&&!bridge.async)throw new IllegalArgumentException("Original contract did not request asynchronous commands");
        HttpServer server=HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(),port),16);
        ThreadPoolExecutor requests=new ThreadPoolExecutor(4,4,0L,TimeUnit.MILLISECONDS,new ArrayBlockingQueue<>(64),new ThreadPoolExecutor.CallerRunsPolicy());
        ExecutorService queue=Executors.newSingleThreadExecutor();
        server.setExecutor(requests);server.createContext("/",bridge::serve);
        Runtime.getRuntime().addShutdownHook(new Thread(()->{bridge.stopped.set(true);server.stop(1);queue.shutdownNow();requests.shutdownNow();}));
        if(worker)queue.submit(bridge::worker);
        server.start();
    }
}
