package com.asterion.control;
import android.content.Context;
import java.util.function.BooleanSupplier;
/** App-owned source-trained icon model, loaded locally on the phone. */
final class ControlVisualIconAsset {
    private static volatile ControlVisualGlyphModel model;
    private static final String ASSET="models/control-material-icons-int8.bin.gz";
    private ControlVisualIconAsset(){}
    private static synchronized ControlVisualGlyphModel model(Context app,BooleanSupplier cancelled)throws Exception{
        if(model!=null)return model;long free=Runtime.getRuntime().maxMemory()-(Runtime.getRuntime().totalMemory()-Runtime.getRuntime().freeMemory());
        model=ControlVisualIconRecognition.load(app.getAssets().open(ASSET),free/3,cancelled);return model;
    }
    static ControlVisualIconRecognition.Result inspect(Context app,int w,int h,byte[] rgb,ControlVisualTextLines.Result text,BooleanSupplier cancelled)throws Exception{
        return ControlVisualIconRecognition.inspect(w,h,rgb,text==null?java.util.List.of():text.lines(),model(app,cancelled),cancelled);
    }
}
