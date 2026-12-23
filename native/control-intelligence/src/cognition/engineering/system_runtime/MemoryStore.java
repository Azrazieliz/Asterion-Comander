package __PACKAGE__;
import org.json.JSONObject;
public final class MemoryStore implements Store {
    private JSONObject data;
    public MemoryStore()throws Exception{data=DomainEngine.empty();}
    public JSONObject load()throws Exception{return new JSONObject(data.toString());}
    public void commit(JSONObject state)throws Exception{DomainEngine.validateSnapshot(state);data=new JSONObject(state.toString());}
}
