package com.asterion.control;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.ConnectivityManager;
import android.net.InetAddresses;
import android.net.Network;
import android.os.SystemClock;
import org.json.JSONObject;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.DatagramSocket;
import java.net.HttpURLConnection;
import java.net.InetAddress;
import java.net.Proxy;
import java.net.URI;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.concurrent.ScheduledThreadPoolExecutor;
import java.util.concurrent.ScheduledFuture;
import java.util.concurrent.TimeUnit;

/** Service-owned renewal for a previously paired, directly attached Windows computer. */
final class PairedLanRefresh {
    private final AgentService owner;
    private final ConnectivityManager manager;
    private final ScheduledThreadPoolExecutor executor = new ScheduledThreadPoolExecutor(1);
    private ScheduledFuture<?> next;
    private long scheduleGeneration;
    private long manualRetryGeneration;
    private volatile boolean closed;
    private long retryMs = 2000;
    private String previousPath = "";
    private long nextCheck;
    private volatile HttpURLConnection active;

    PairedLanRefresh(AgentService owner) {
        this.owner = owner;
        manager = owner.getSystemService(ConnectivityManager.class);
        executor.setRemoveOnCancelPolicy(true);
    }

    synchronized void networkChanged() {
        schedule(400);
    }

    synchronized void retryNow() {
        nextCheck = 0;manualRetryGeneration++;
        schedule(0);
    }

    private synchronized void schedule(long delay) {
        if (closed) return;
        // Repeated network callbacks may advance a pending check, never
        // postpone it indefinitely. A running check may queue a successor.
        if (next != null && !next.isDone() && next.getDelay(TimeUnit.MILLISECONDS)<=delay) return;
        if (next != null) next.cancel(false);
        long generation=++scheduleGeneration;
        next = executor.schedule(()->{
            synchronized(this){
                if(closed||generation!=scheduleGeneration)return;
                next=null;
            }
            check();
        }, delay, TimeUnit.MILLISECONDS);
    }

    private boolean enabled() {
        return !closed && AgentService.listenerReady &&
            owner.getSharedPreferences("agent", Context.MODE_PRIVATE).getBoolean(AgentService.PREF_REMOTE_ENABLED, false);
    }

    private void check() {
        long later = 30000;
        final long retryGeneration;
        synchronized(this){retryGeneration=manualRetryGeneration;}
        try {
            if (!enabled() || manager == null) return;
            SharedPreferences prefs = owner.getSharedPreferences("control", Context.MODE_PRIVATE);
            String saved = prefs.getString("url", "").replaceAll("/+$", "");
            String token = prefs.getString("token", "");
            if (saved.isEmpty() || token.length() < 32) return;
            URI origin = URI.create(saved);
            String hostname = origin.getHost();
            if (hostname == null || origin.getUserInfo() != null || origin.getQuery() != null ||
                origin.getFragment() != null || !origin.getPath().isEmpty() || origin.getPort() < 1 ||
                !("http".equals(origin.getScheme()) || "https".equals(origin.getScheme()))) return;
            if (hostname.startsWith("[") && hostname.endsWith("]"))
                hostname = hostname.substring(1, hostname.length() - 1);
            if (!InetAddresses.isNumericAddress(hostname) || hostname.contains("%")) return;
            InetAddress host = InetAddresses.parseNumericAddress(hostname);
            ControlPrivateVpn.RenewalRoute route=ControlPrivateVpn.pairedRenewalRoute(owner,saved,host);
            if (route==null) {
                previousPath = "";
                return;
            }
            Network network=route.network;
            String source;
            try (DatagramSocket probe = new DatagramSocket()) {
                network.bindSocket(probe);
                probe.connect(host, origin.getPort());
                if (!VpnRouteScope.pairedPrivateHost(probe.getLocalAddress().getAddress())) return;
                source = LanRenewalProof.hex(probe.getLocalAddress().getAddress());
            }
            String path = network.getNetworkHandle() + "/" + saved + "/" + source +
                "/" + route.generation + "/" + route.identity + "/" + route.requiresReauthentication;
            long now = SystemClock.elapsedRealtime();
            synchronized (this) {
                if (!path.equals(previousPath)) { retryMs = 2000; previousPath = path; }
                else if (now < nextCheck) { later = nextCheck - now; return; }
            }
            LanRenewalProof proof = new LanRenewalProof(token, AgentService.token(owner));
            String nonce = UUID.randomUUID().toString().replace("-", "");
            URL target = new URL(saved + "/api/v1/pair/renew-address");
            JSONObject message = new JSONObject().put("grant", proof.grant).put("nonce", nonce)
                .put("proof", proof.sign("hello", source, nonce, ""));
            JSONObject offer = post(route, target, message);
            String challenge = offer.getString("challenge");
            if (!challenge.matches("[a-f0-9]{32}") ||
                !proof.matches(offer.getString("proof"), "challenge", source, nonce, challenge))
                throw new IOException("Windows identity could not be verified");
            if (!saved.equals(prefs.getString("url", "").replaceAll("/+$", "")) ||
                !token.equals(prefs.getString("token", ""))) return;
            message.put("challenge", challenge).put("proof", proof.sign("confirm", source, nonce, challenge));
            JSONObject receipt = post(route, target, message);
            if (!proof.matches(receipt.getString("proof"), "accepted", source, nonce, challenge))
                throw new IOException("Unverified address receipt");
            if(!enabled()||!ControlPrivateVpn.acceptPairedRenewal(owner,route))
                throw new IOException("Paired network changed during confirmation");
            if(!ControlPrivateVpn.verifyRenewalReturn(owner,route))
                throw new IOException("Windows return connection not verified after renewal");
            later = 180000;
            retryMs = 2000;
        } catch (Exception failure) {
            later = retryMs;
            retryMs = Math.min(120000, retryMs * 2);
        } finally {
            synchronized (this) {
                // A network callback during the exchange already queued the next check.
                if(retryGeneration==manualRetryGeneration)nextCheck=SystemClock.elapsedRealtime()+later;
                if(next==null)schedule(retryGeneration==manualRetryGeneration?later:0);
            }
        }
    }

    private JSONObject post(ControlPrivateVpn.RenewalRoute route, URL target, JSONObject message) throws Exception {
        if (!enabled() || !ControlPrivateVpn.renewalRouteCurrent(owner,route) ||
            !target.toString().equals(route.origin+"/api/v1/pair/renew-address"))
            throw new IOException("Paired network changed");
        HttpURLConnection conn = (HttpURLConnection) route.network.openConnection(target, Proxy.NO_PROXY);
        active = conn;
        try {
            if (!enabled()||!ControlPrivateVpn.renewalRouteCurrent(owner,route))
                throw new IOException("Phone access or paired network changed");
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(2500);
            conn.setReadTimeout(3000);
            conn.setRequestMethod("POST");
            conn.setDoOutput(true);
            conn.setRequestProperty("Content-Type", "application/json");
            byte[] body = message.toString().getBytes(StandardCharsets.UTF_8);
            conn.setFixedLengthStreamingMode(body.length);
            try (OutputStream out = conn.getOutputStream()) { out.write(body); }
            if (conn.getResponseCode() != 200) throw new IOException("Address renewal unavailable");
            try (InputStream in = conn.getInputStream()) {
                byte[] result = in.readNBytes(1025);
                if (result.length > 1024) throw new IOException("Address receipt too large");
                return new JSONObject(new String(result, StandardCharsets.UTF_8));
            }
        } finally { conn.disconnect(); active = null; }
    }

    synchronized void close() {
        closed = true;
        if (next != null) next.cancel(false);
        executor.shutdownNow();
        HttpURLConnection conn = active;
        if (conn != null) conn.disconnect();
    }
}
