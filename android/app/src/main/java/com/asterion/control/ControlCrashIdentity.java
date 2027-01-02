package com.asterion.control;

/** Exact known own-process identities. Unknown roles must not overwrite
 * the main-process record. A Java frame is evidence, not proof of cause. */
final class ControlCrashIdentity {
    private static final long MAX_EXIT_CORRELATION_MS=60_000L;
    private ControlCrashIdentity(){}
    static String role(String pkg,String process){
        if(pkg==null||pkg.isBlank()||process==null)return "";
        if(pkg.equals(process))return "main";
        if(process.equals(pkg+":asterion_browser"))return "browser";
        if(process.equals(pkg+":asterion_tor"))return "tor";
        if(process.equals(pkg+":asterion_vpn_setup"))return "vpn_setup";
        if(process.equals(pkg+":assistant_pdf"))return "assistant_pdf";
        return "";
    }
    static boolean knownRole(String role){
        return "main".equals(role)||"browser".equals(role)||"tor".equals(role)||
            "vpn_setup".equals(role)||"assistant_pdf".equals(role);
    }
    static String label(String role){
        return switch(role==null?"":role){
            case "main" -> "Control main / phone services";
            case "browser" -> "Browser";
            case "tor" -> "Tor browser / transport";
            case "vpn_setup" -> "IP protection setup";
            case "assistant_pdf" -> "Isolated PDF extraction";
            default -> "Other Control process";
        };
    }
    static boolean matchesJavaExit(String pkg,int reason,String exitProcess,int exitPid,long exitTime,
            String recordRole,String recordProcess,int recordPid,long recordTime){
        String expected=role(pkg,exitProcess);
        return reason==4&&!expected.isEmpty()&&expected.equals(recordRole)&&exitProcess.equals(recordProcess)&&
            exitPid>0&&exitPid==recordPid&&recordTime>0&&exitTime>=recordTime&&exitTime-recordTime<=MAX_EXIT_CORRELATION_MS;
    }
    static String safeSymbol(String value){
        return value!=null&&value.length()<=300&&value.matches("[\\p{L}\\p{N}.$_<>-]+")?value:"";
    }
    static String importantLabel(int value){
        return switch(value){
            case 100 -> "Foreground";
            case 125 -> "Foreground service";
            case 200 -> "Visible";
            case 230 -> "Perceptible";
            case 300 -> "Service";
            case 400 -> "Cached";
            case 1000 -> "Gone";
            default -> "OS importance unavailable or unclassified";
        };
    }
    static String nextAction(int reason,boolean correlated){
        return switch(reason){
            case 1 -> "The process reported a self-exit; this is not by itself a crash.";
            case 2 -> "Android records a process signal, not a confirmed source defect.";
            case 3,17 -> "Android recorded memory pressure/limiting. Inspect memory availability, then reopen the affected feature.";
            case 4 -> correlated?"A matching local Java exception and frame were recorded. Inspect that source location; the underlying cause may precede it.":
                "Android recorded a Java crash, but no matching local exception record is available.";
            case 5 -> "Android recorded a native crash. Local Java frame evidence cannot establish its cause.";
            case 6 -> "Android recorded an unresponsive process. A blocked main thread or resource contention is possible; no specific cause is established.";
            case 7 -> "Android recorded initialization failure. Review the affected feature's startup path.";
            case 8 -> "Android changed app permission state. Review the relevant permission before retrying.";
            case 9 -> "Android recorded excessive resource use. Review resource pressure in Health before repeating the operation.";
            case 10,11 -> "Android recorded a user-requested stop, not an unexpected application failure.";
            case 12 -> "Android recorded a dependency exit. Inspect the affected feature and its dependency lifecycle.";
            case 14 -> "Android recorded a process freezer termination; this does not establish a Java defect.";
            case 15,16 -> "Android recorded a package state change or update. Reopen if the feature is needed.";
            case 18 -> "Android recorded an anomaly; no precise cause is available here.";
            default -> "Android supplied no specific actionable cause. Do not infer one from status alone.";
        };
    }
}
