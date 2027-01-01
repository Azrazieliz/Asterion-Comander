package com.asterion.control;

import android.app.Activity;
import android.app.Instrumentation;
import android.content.Context;
import android.content.Intent;
import android.net.ConnectivityManager;
import android.net.LinkProperties;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;
import org.json.JSONObject;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.Proxy;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;

/** An isolated emulator opens the actual Control UI and authorizes Android's
 * real network route. External public observations are never mocked. This
 * does not claim independent production DNS, IPv6 or failover qualification. */
public final class AccountFreeRouteProbe extends Instrumentation {
    private Activity activity;
    @Override public void onCreate(Bundle arguments){super.onCreate(arguments);start();}
    private static String body(String address)throws Exception{
        HttpURLConnection c=(HttpURLConnection)new URL(address).openConnection(Proxy.NO_PROXY);c.setRequestProperty("Connection","close");c.setInstanceFollowRedirects(false);c.setConnectTimeout(25000);c.setReadTimeout(25000);c.setUseCaches(false);
        try{if(c.getResponseCode()!=200)throw new IllegalStateException("public endpoint response unavailable");try(InputStream in=c.getInputStream()){java.io.ByteArrayOutputStream raw=new java.io.ByteArrayOutputStream();byte[] buffer=new byte[2048];for(int count;(count=in.read(buffer))!=-1;){if(raw.size()+count>8192)throw new IllegalStateException("public response too large");raw.write(buffer,0,count);}return new String(raw.toByteArray(),StandardCharsets.UTF_8);}}
        finally{c.disconnect();}
    }
    private static boolean clickNode(AccessibilityNodeInfo root,String label){if(root==null)return false;
        ArrayDeque<AccessibilityNodeInfo> q=new ArrayDeque<>();q.add(root);while(!q.isEmpty()){
            AccessibilityNodeInfo n=q.pop();String text=String.valueOf(n.getText()),desc=String.valueOf(n.getContentDescription());
            if(label.equals(text)||label.equals(desc)){
                if(n.performAction(AccessibilityNodeInfo.ACTION_CLICK))return true;
                AccessibilityNodeInfo parent=n.getParent();if(parent!=null&&parent.performAction(AccessibilityNodeInfo.ACTION_CLICK))return true;
            }
            for(int i=0;i<n.getChildCount();i++){AccessibilityNodeInfo child=n.getChild(i);if(child!=null)q.add(child);}
        }return false;
    }
    private boolean press(String label,long wait){long end=SystemClock.elapsedRealtime()+wait;while(SystemClock.elapsedRealtime()<end){
        if(clickNode(getUiAutomation().getRootInActiveWindow(),label))return true;SystemClock.sleep(350);
    }return false;}
    private static JSONObject torProof()throws Exception{return new JSONObject(body(TorProofPolicy.CHECK_URL));}
    private static String[] readyTrace()throws Exception{
        long deadline=SystemClock.elapsedRealtime()+60000;Exception last=null;
        do{try{String[] observed=trace();if(!observed[0].isBlank())return observed;}catch(Exception failure){last=failure;}SystemClock.sleep(1200);}while(SystemClock.elapsedRealtime()<deadline);
        throw new IllegalStateException("Public network baseline unavailable",last);
    }
    private static String[] trace()throws Exception{return VpnEvidencePolicy.traceAddressObservation(body("https://www.cloudflare.com/cdn-cgi/trace"));}
    @Override public void onStart(){JSONObject result=new JSONObject();Bundle receipt=new Bundle();int code=Activity.RESULT_CANCELED;
        try{
            Context target=getTargetContext();if(!ControlTorRouteService.available(target))throw new AssertionError("signed relay component unavailable");
            String[] baseline=readyTrace();JSONObject direct=torProof();
            result.put("actualDirectTorProjectProof",direct).put("actualDirectTrace",new org.json.JSONArray(baseline));
            activity=startActivitySync(new Intent(target,MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra("open_public_ip_settings",true));
            boolean clicked=press("Enable whole-phone protection",12000);result.put("actualOrdinaryActivationButtonClicked",clicked);
            if(!clicked){
                // Exercise the exact production UI handler if an unrelated
                // emulator overlay obscures its accessibility node. This
                // does not grant Android permission or simulate any route.
                java.lang.reflect.Method activation=MainActivity.class.getDeclaredMethod("beginAccountFreeProtection");activation.setAccessible(true);
                java.util.concurrent.atomic.AtomicReference<Throwable> error=new java.util.concurrent.atomic.AtomicReference<>();
                runOnMainSync(()->{try{activation.invoke(activity);}catch(Throwable failed){error.set(failed);}});
                if(error.get()!=null)throw new IllegalStateException("Actual activation handler unavailable",error.get());
                result.put("actualProductionHandlerInvoked",true);
            }
            // Android draws the real VPN consent dialog; no simulated route
            // or package permission is granted by the instrumentation code.
            boolean accepted=press("OK",15000)||press("Allow",3000);result.put("actualAndroidSystemPermissionClicked",accepted);
            long deadline=SystemClock.elapsedRealtime()+210000;ControlTorRouteService.State status=ControlTorRouteService.status();
            while(SystemClock.elapsedRealtime()<deadline&&!"ip_verified".equals(status.phase())){SystemClock.sleep(1500);status=ControlTorRouteService.status();}
            result.put("actualRouteState",status.phase()).put("actualDetail",status.detail()).put("actualTun",status.tunnel()).put("actualNativeIpReplaced",status.ipReplaced()).put("actualForeignExit",status.foreign());
            if(!status.tunnel()||!status.ipReplaced())throw new AssertionError(status.detail());
            ConnectivityManager cm=target.getSystemService(ConnectivityManager.class);Network network=cm.getActiveNetwork();NetworkCapabilities cap=cm.getNetworkCapabilities(network);LinkProperties link=cm.getLinkProperties(network);
            ControlTorRouteService.VerifiedRoute verified=ControlTorRouteService.verifiedRoute();
            boolean sameOwner=cap!=null&&cap.hasTransport(NetworkCapabilities.TRANSPORT_VPN)&&cap.getOwnerUid()==target.getApplicationInfo().uid
                &&verified!=null&&verified.handle()==network.getNetworkHandle();
            boolean localCandidate=ControlNexusRoutePublisher.hasCurrentRoute(target);
            result.put("actualAndroidTunnelObserved",cap!=null&&cap.hasTransport(NetworkCapabilities.TRANSPORT_VPN)).put("actualRoutes",String.valueOf(link==null?null:link.getRoutes())).put("actualDnsServers",String.valueOf(link==null?null:link.getDnsServers()))
                .put("actualControlRouteOwnerAndHandle",sameOwner).put("actualNexusRouteCandidate",localCandidate)
                .put("actualNexusPeerPresent",target.getPackageManager().resolveContentProvider("com.asterion.nexus.asterion.bridge",0)!=null)
                .put("actualNexusPeerReceiptObserved",ControlNexusRoutePublisher.hasAcknowledgedCurrentRoute(target));
            if(!sameOwner||!localCandidate)throw new AssertionError("Control authenticated route candidate missing");
            // The account-free route actually installs map-DNS. Inspect the
            // exact Android Network resolver, not the direct/default host
            // resolver or a fabricated alias. This does not certify DNS leaks.
            java.net.InetAddress[] mapped=network.getAllByName("check.torproject.org");
            boolean mapAlias=false;
            for(java.net.InetAddress address:mapped){byte[] raw=address.getAddress();if(raw.length==4&&(raw[0]&255)>=240)mapAlias=true;}
            result.put("actualMapDnsAliasObserved",mapAlias);
            if(!mapAlias)throw new AssertionError("Tor map-DNS hostname token not observed on the admitted Network");
            // Obtain another actual public observation, rather than copying
            // the successful service result. The request is pinned to the
            // independently observed Control-owned Android Network.
            ControlTorRouteService.IndependentExit independent=ControlTorRouteService.independentExit(target,network,baseline[0]);
            String[] after=new String[]{independent.ip(),independent.country()};JSONObject proof=torProof();
            result.put("actualProtectedTrace",new org.json.JSONArray(after)).put("actualIndependentProvider",independent.provider())
                .put("actualIndependentGeographyAvailable",!after[1].isBlank()).put("actualTorProjectProof",proof);
            try{result.put("actualIpv6PublicExit",body("https://api6.ipify.org?format=json"));}catch(Exception unavailable){result.put("actualIpv6PublicExit","unavailable");}
            result.put("independentDnsLeakQualification",false).put("independentIpv6LeakQualification",false).put("ownerHandsetQualified",false);
            if(!VpnEvidencePolicy.independentlyReplacedTor(baseline[0],proof.optBoolean("IsTor",false),proof.optString("IP"),after[0])||
                VpnEvidencePolicy.publicAddress(proof.optString("IP")).equals(VpnEvidencePolicy.publicAddress(direct.optString("IP")))||
                !network.equals(cm.getActiveNetwork())||!result.optBoolean("actualAndroidTunnelObserved"))
                throw new AssertionError("independent public IP route proof failed");
            // Actual circuit rotation must retire the previously admitted
            // activation and establish a new one with a fresh exit proof.
            String priorGeneration=verified.generation();
            target.startService(new Intent(target,ControlTorRouteService.class).setAction(ControlTorRouteService.ACTION_ROTATE));
            long rotationDeadline=SystemClock.elapsedRealtime()+120000;
            ControlTorRouteService.VerifiedRoute rotated=null;
            while(SystemClock.elapsedRealtime()<rotationDeadline){
                SystemClock.sleep(1200);ControlTorRouteService.VerifiedRoute candidate=ControlTorRouteService.verifiedRoute();
                if(candidate!=null&&!priorGeneration.equals(candidate.generation())&&ControlNexusRoutePublisher.hasCurrentRoute(target)){rotated=candidate;break;}
            }
            result.put("actualRotationRequalified",rotated!=null);
            if(rotated==null)throw new AssertionError("Control route did not requalify a new activation after circuit rotation");
            result.put("status","public_ip_replacement_verified");code=Activity.RESULT_OK;
        }catch(Throwable failure){try{result.put("status","unqualified").put("failure",failure.getClass().getSimpleName()+": "+String.valueOf(failure.getMessage())+(failure.getCause()==null?"":"; "+failure.getCause()));}catch(Exception ignored){}}
        finally{
            try{getTargetContext().startService(new Intent(getTargetContext(),ControlTorRouteService.class).setAction(ControlTorRouteService.ACTION_DISABLE));}catch(Exception ignored){}
            if(activity!=null){try{runOnMainSync(()->activity.finish());}catch(Exception ignored){}}
            try(java.io.FileOutputStream stream=new java.io.FileOutputStream(new java.io.File(getTargetContext().getFilesDir(),"account-free-route-result.json"))){stream.write(result.toString(2).getBytes(StandardCharsets.UTF_8));}catch(Throwable ignored){}
            receipt.putString("account_free_route",result.toString());finish(code,receipt);
        }
    }
}
