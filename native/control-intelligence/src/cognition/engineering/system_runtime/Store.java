package __PACKAGE__;
import org.json.JSONObject;
public interface Store {
    JSONObject load() throws Exception;
    void commit(JSONObject state) throws Exception;
}
