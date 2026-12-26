package __GENERATED_PACKAGE__;

import android.content.Context;
import android.util.AtomicFile;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.concurrent.*;
import org.json.*;

/** One process-wide transaction executor and private atomic state record.
 * The inferred transition is computed before durable replacement; invalid
 * input, failed evaluation and interrupted writes retain the prior record. */
final class AppStore {
    static final ExecutorService EXECUTOR=Executors.newSingleThreadExecutor();
    private static final Object LOCK=new Object();
    final AtomicFile file;final AppModel model;
    AppStore(Context c,AppModel model){this.model=model;file=new AtomicFile(new File(c.getFilesDir(),"inferred-system-state.json"));}
    JSONObject snapshot()throws Exception{
        synchronized(LOCK){try(FileInputStream in=file.openRead()){return new JSONObject(AppModel.read(in));}catch(FileNotFoundException e){if(file.getBaseFile().exists())throw e;return new JSONObject();}}
    }
    boolean initialized(JSONObject current){return model.stateField==null||current.has("state");}
    @SuppressWarnings("unchecked") Map<String,Object> lastResult(JSONObject current)throws Exception{return current.has("lastResult")?(Map<String,Object>)AppModel.fromJson(current.get("lastResult")):null;}
    Object currentState(JSONObject current)throws Exception{return current.has("state")?AppModel.fromJson(current.get("state")):null;}
    Map<String,Object> evaluate(Map<String,Object> supplied)throws Exception{return evaluateJob(supplied,-1,null);}
    Map<String,Object> evaluateJob(Map<String,Object> supplied,long expectedRevision,String jobId)throws Exception{
        synchronized(LOCK){
            JSONObject before=snapshot();
            if(jobId!=null&&jobId.equals(before.optString("lastJobId"))&&before.has("lastResult"))return lastResult(before);
            if(model.stateField!=null&&expectedRevision>=0&&before.optLong("revision")!=expectedRevision)throw new IllegalStateException("Reviewed job state changed; explicitly review a new request");
            Map<String,Object> input=new LinkedHashMap<>(supplied);
            if(model.stateField!=null&&before.has("state"))input.put(model.stateField,currentState(before));
            Map<String,Object> result=model.solve(input);
            if(model.stateField!=null){
                // The exact state port and last observed result are durably
                // committed together; no side effect occurs on engine failure.
                if(!result.containsKey(model.stateField))throw new IllegalStateException("Expected state port unavailable");
                JSONObject after=new JSONObject().put("state",AppModel.toJson(result.get(model.stateField))).put("lastResult",AppModel.toJson(result))
                    .put("revision",Math.addExact(before.optLong("revision",0),1));if(jobId!=null)after.put("lastJobId",jobId);
                byte[] bytes=after.toString().getBytes(StandardCharsets.UTF_8);if(bytes.length>2*1024*1024)throw new IOException("State document exceeds private storage limit");
                FileOutputStream out=file.startWrite();try{out.write(bytes);file.finishWrite(out);}catch(Exception failed){file.failWrite(out);throw failed;}
            }
            return result;
        }
    }
}
