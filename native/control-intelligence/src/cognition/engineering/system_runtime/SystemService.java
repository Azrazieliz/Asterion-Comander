package __PACKAGE__;
import org.json.JSONObject;
public final class SystemService {
    private final Store store;private JSONObject state;
    public SystemService(Store store)throws Exception{this.store=store;state=store.load();DomainEngine.validateSnapshot(state);}
    public synchronized JSONObject snapshot()throws Exception{return new JSONObject(state.toString());}
    public synchronized JSONObject execute(JSONObject command)throws Exception{
        if("restart".equals(command.optString("action"))){
            if(!Schema.PERSISTENT)return DomainEngine.error("persistence-unavailable");
            try{JSONObject reloaded=store.load();DomainEngine.validateSnapshot(reloaded);state=reloaded;return DomainEngine.success().put("restarted",true);}
            catch(Exception failure){return DomainEngine.error("persistence-failed");}
        }
        DomainEngine.Result result="workflow".equals(command.optString("action"))?WorkflowEngine.transition(state,command):DomainEngine.transition(state,command);
        if(result.changed){
            try{store.commit(result.state);}catch(Exception failure){return DomainEngine.error("persistence-failed");}
            state=result.state;
        }return result.response;
    }
}
