package com.asterion.control;

/** Renderer callbacks are observations about individual WebViews, not
 * independent process crashes or evidence of any particular root cause. */
final class BrowserRendererEvidence {
    private BrowserRendererEvidence(){}
    static String exitReason(Boolean didCrash){
        return didCrash==null?"renderer_exit_unspecified":didCrash?"renderer_reported_crash":"renderer_terminated";
    }
    static boolean restorePending(boolean manual,int expected,int actual,Object marker,boolean bundle){
        return manual&&expected>0&&expected==actual&&(bundle?Integer.valueOf(1).equals(marker):Boolean.TRUE.equals(marker));
    }
    static String completedReason(boolean pending,String saved,String completed){
        if(!pending||completed==null||!BrowserNavigationPolicy.isWeb(completed))return "";
        return BrowserNavigationPolicy.isWeb(saved)&&saved.equals(completed)?"saved_location_reopened":"different_location_completed";
    }
    static String detail(String kind,String stage,String reason,String state){
        if(!"webview_renderer".equals(stage))return "";
        if("browser_renderer_view_failure".equals(kind)&&"failed".equals(state))return switch(reason){
            case "renderer_reported_crash" -> "Android WebView reported that this ordinary tab's renderer crashed. Other tab callbacks may refer to the same renderer. No crash cause was established; unfinished work was not retried.";
            case "renderer_terminated" -> "Android WebView reported renderer termination without reporting a crash. This does not establish a low-memory cause; unfinished work was not retried.";
            case "renderer_exit_unspecified" -> "An ordinary Browser tab lost its renderer. Android did not provide a usable crash classification.";
            default -> "";
        };
        if("browser_renderer_recovery".equals(kind)&&"completed".equals(state))return switch(reason){
            case "saved_location_reopened" -> "The exact saved page address reached a confirmed page completion in the replacement tab. In-progress forms and earlier page state were not restored.";
            case "different_location_completed" -> "A different page reached confirmed completion after the tab's renderer failed. This does not establish restoration of the previous page.";
            default -> "";
        };
        if("browser_renderer_recovery_failure".equals(kind)&&"failed".equals(state)&&"completion_invalidated".equals(reason))
            return "A later main-document failure invalidated the earlier page completion. The previous manual recovery checkpoint was retained.";
        return "";
    }
}
