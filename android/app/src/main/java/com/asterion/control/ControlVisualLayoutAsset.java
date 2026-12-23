package com.asterion.control;
import android.content.Context;
import java.util.function.BooleanSupplier;
/** Exact original-trained visual scene-layout asset, independently held
 * classification receipt. No model or image is sent to another service. */
final class ControlVisualLayoutAsset {
    private static volatile ControlVisualLayoutModel model;
    private static final String ASSET="models/control-layout-model.json.gz";
    private static final String REVISION="3b2c3334251494d5d40fb431b7b85374722cdd96bfd7cc0f89331865b96dda57";
    private ControlVisualLayoutAsset(){}
    private static synchronized ControlVisualLayoutModel model(Context app,BooleanSupplier cancelled)throws Exception{
        if(model!=null)return model;long available=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
        var candidate=ControlVisualLayoutModel.load(app.getAssets().open(ASSET),available/3,cancelled);
        if(!REVISION.equals(candidate.revision))throw new SecurityException("visual_layout_model_revision_changed");
        model=candidate;return model;
    }
    static ControlVisualLayoutModel.Result inspect(Context app,int w,int h,byte[] rgb,ControlImageMeasurements.Result measured,ControlVisualTextLines.Result text,BooleanSupplier cancelled)throws Exception{
        return model(app,cancelled).inspect(w,h,rgb,measured,text,cancelled);
    }
}
