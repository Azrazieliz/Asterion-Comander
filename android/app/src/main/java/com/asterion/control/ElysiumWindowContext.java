package com.asterion.control;

import android.content.Context;
import android.hardware.display.DisplayManager;
import android.os.Build;
import android.view.Display;
import android.view.WindowManager;

/** The view, input geometry and metrics must belong to the same non-activity window. */
final class ElysiumWindowContext {
    private ElysiumWindowContext() {}
    static Context create(Context service) {
        if (Build.VERSION.SDK_INT < 30) return service;
        DisplayManager displays = service.getSystemService(DisplayManager.class);
        Display display = displays == null ? null : displays.getDisplay(Display.DEFAULT_DISPLAY);
        if (display == null) throw new IllegalStateException("Primary display is unavailable");
        return service.createDisplayContext(display)
                .createWindowContext(WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY, null);
    }
}
