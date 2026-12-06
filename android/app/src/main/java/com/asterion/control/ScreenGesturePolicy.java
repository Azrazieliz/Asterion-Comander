package com.asterion.control;

/** Preview coordinates must be mapped on the phone against its current
 * consented capture geometry, never against stale Windows screen telemetry. */
final class ScreenGesturePolicy {
    private ScreenGesturePolicy(){}
    static boolean compatible(int requestedW,int requestedH,int previewW,int previewH,
                              int nativeW,int nativeH,int displayW,int displayH){
        return requestedW>0&&requestedH>0&&requestedW==previewW&&requestedH==previewH&&
            nativeW>0&&nativeH>0&&nativeW==displayW&&nativeH==displayH;
    }
    static float coordinate(double value,int source,int destination){
        if(source<1||destination<1||!Double.isFinite(value)||value<0||value>=source)
            throw new IllegalArgumentException("Remote gesture outside authorized raster");
        // Preserve the pixel-center mapping, including the final pixel.
        double mapped=(value+.5)*destination/source-.5;
        return (float)Math.max(0,Math.min(mapped,destination-1.0));
    }
}
