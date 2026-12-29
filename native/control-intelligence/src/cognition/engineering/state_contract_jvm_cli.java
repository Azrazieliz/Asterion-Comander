import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.Map;

/** Explicitly launched target-native local interface and persistent worker.
 * No daemon is installed, external action or permission is assumed. */
public final class StateContractCli {
    public static void main(String[] args)throws Exception{
        if(args.length<3)throw new IllegalArgumentException("usage: StateContractCli JOURNAL CONTRACT initialize|snapshot|execute|enqueue|observe|retry|cancel|worker [ID or state-pin]");
        StateContractHost host=new StateContractHost(Path.of(args[0]),Path.of(args[1]));
        String verb=args[2],argument=args.length>3?args[3]:null;Object out;
        switch(verb){
            case "initialize"->out=host.initialize(input());
            case "snapshot"->out=host.snapshot();
            case "execute"->out=host.execute(StateContractValues.record(input()),argument);
            case "enqueue"->out=host.enqueue(StateContractValues.record(input()),argument);
            case "observe"->out=host.observe(argument);
            case "retry"->out=host.retry(argument);
            case "cancel"->out=host.cancel(argument);
            case "worker"->{boolean watch="--watch".equals(argument);while(!Thread.currentThread().isInterrupted()){Object job=host.processOne();if(job==null){if(!watch)break;Thread.sleep(1000L);continue;}System.out.println(StateContractValues.encode(job));if("failed".equals(StateContractValues.record(job).get("status"))&&!watch)break;}return;}
            default->throw new IllegalArgumentException("Unknown local command");
        }
        System.out.println(StateContractValues.encode(out));
    }
    static Object input()throws Exception{return StateContractValues.parse(StandardCharsets.UTF_8.newDecoder().decode(java.nio.ByteBuffer.wrap(System.in.readAllBytes())).toString());}
}
