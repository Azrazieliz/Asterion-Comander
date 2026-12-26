package __GENERATED_PACKAGE__;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import org.junit.Test;
import org.junit.runner.RunWith;
import static org.junit.Assert.*;
import android.content.Context;
import org.json.*;
import java.util.*;

@RunWith(AndroidJUnit4.class)
public final class OriginalAcceptanceTest {
    @SuppressWarnings("unchecked")
    @Test public void independentlyAuthoredOriginalRequirementsReachActualBackend()throws Exception{
        Context target=InstrumentationRegistry.getInstrumentation().getTargetContext();
        AppModel model=new AppModel(target);JSONArray original=new JSONArray(AppModel.read(InstrumentationRegistry.getInstrumentation().getContext().getAssets().open("independent-acceptance.json")));
        assertTrue("Independent original cases must be nonempty",original.length()>=2);
        for(int i=0;i<original.length();i++){JSONObject c=original.getJSONObject(i);Map<String,Object> input=(Map<String,Object>)AppModel.fromJson(c.get("input"));
            Object expected=AppModel.fromJson(c.get("expected"));assertEquals("Independent original objective case "+i,expected,model.solve(input));}
    }
    @Test public void originalInputPortsHaveExactlyOneEditorRoute()throws Exception{
        AppModel model=new AppModel(InstrumentationRegistry.getInstrumentation().getTargetContext());Set<String> seen=new HashSet<>();JSONArray routes=model.plan.getJSONArray("routes");
        for(int i=0;i<routes.length();i++){JSONObject r=routes.getJSONObject(i);if("input".equals(r.optString("kind"))||"initial-state".equals(r.optString("kind"))){JSONArray fields=r.getJSONArray("fields");for(int j=0;j<fields.length();j++)assertTrue("duplicate editor field",seen.add(fields.getString(j)));}}
        JSONObject expected=model.plan.getJSONObject("editableInputInterface").getJSONObject("fields");Set<String> keys=new HashSet<>();Iterator<String> it=expected.keys();while(it.hasNext())keys.add(it.next());assertEquals(keys,seen);
    }
    @SuppressWarnings("unchecked")
    @Test public void isolatedDurableStateTransactionAndInvalidInputRollback()throws Exception{
        Context target=InstrumentationRegistry.getInstrumentation().getTargetContext();AppModel model=new AppModel(target);if(model.stateField==null)return;
        Context isolated=target.createDeviceProtectedStorageContext();
        AppStore store=new AppStore(isolated,model);android.util.AtomicFile file=store.file;file.delete();
        try{JSONArray cases=new JSONArray(AppModel.read(InstrumentationRegistry.getInstrumentation().getContext().getAssets().open("independent-acceptance.json")));
            Map<String,Object> input=(Map<String,Object>)AppModel.fromJson(cases.getJSONObject(0).get("input"));Map<String,Object> first=store.evaluate(input);JSONObject saved=store.snapshot();
            assertEquals(first.get(model.stateField),store.currentState(saved));String prior=saved.toString();
            try{store.evaluate(new LinkedHashMap<>());fail("Invalid input accepted");}catch(Exception expected){assertEquals(prior,store.snapshot().toString());}
            AppStore reopened=new AppStore(isolated,model);assertEquals(first.get(model.stateField),reopened.currentState(reopened.snapshot()));
        }finally{file.delete();}
    }
}
