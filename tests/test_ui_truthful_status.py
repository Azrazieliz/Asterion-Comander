"""Regression checks: Control never turns a partial receipt into a false green status.

Source-level verification complements, not replaces, Android on-device UI
acceptance and actual delivery verification.
"""
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
MAIN=(ROOT/"android/app/src/main/java/com/asterion/control/MainActivity.java").read_text(encoding="utf-8")

def test_screen_not_labeled_streaming_without_fresh_frames():
    assert 'CaptureService.Frame observedFrame=CaptureService.currentFrame(5000L);' in MAIN
    assert 'boolean captureFresh=observedFrame!=null;' in MAIN
    assert 'captureConnection.setText(!CaptureService.active?"Off":captureFresh?' in MAIN
    assert 'captureFresh?"LOCAL CAPTURE LIVE"' in MAIN
    assert "CaptureService.latestAtMs" not in MAIN
    assert '"Fresh frames on phone"' in MAIN
    assert '"Capture active · frames stale"' in MAIN
    assert 'captureConnection.setText(CaptureService.active?"Streaming":"Off")' not in MAIN

def test_phone_service_not_labeled_full_remote_connection():
    assert '"Phone listener active · Windows link checked separately"' in MAIN
    assert '"Phone agent starting · listener unverified"' in MAIN
    assert '"LOCAL CAPTURE LIVE"' in MAIN
    assert 'headerStatus.setText(AgentService.running?"SHARING ON"' not in MAIN

def test_private_relay_recent_receipts_not_historical_connected_claim():
    assert '"Enabled · historical success only"' in MAIN
    assert '"Recently active · live connection not guaranteed"' in MAIN
    assert '"Connected to private queue"' not in MAIN

def test_pairing_and_transfer_do_not_promise_unverified_delivery():
    assert '"Windows paired; checking device registration"' in MAIN
    assert '"Phone registration accepted by Windows · testing live reachability"' in MAIN
    assert '"Transfer accepted · awaiting first progress"' in MAIN
    codec=(ROOT/"android/app/src/main/java/com/asterion/control/TransferReceiptCodec.java").read_text("utf8")
    monitor=MAIN.split("private void pollWifiTransfer(",1)[1].split("private void offerVerifiedControlUpdate(",1)[0]
    assert 'TransferReceiptCodec.single(job,id,expected)' in monitor
    assert 'value instanceof Integer||value instanceof Long' in codec
    assert 'sent!=total||integer(result,"size")!=total||!bool(result,"verified")' in codec
    assert '!matchesBinding(job,digest)||!digest.equals(text(result,"sha256"))' in codec
    assert 'digest.matches("[a-f0-9]{64}")' in codec
    assert 'if(!readOnly)offerVerifiedControlUpdate(receipt)' in monitor
    assert monitor.index("if(file.publication!=null)")<monitor.index("offerVerifiedControlUpdate(receipt)")
    assert 'job.optLong("bytes_sent"' not in monitor
    assert '"Completion receipt incomplete: file publication not verified."' in MAIN
    assert '"Submission outcome unknown. No automatic resend.' in MAIN
    assert '"active_transfer_id"' in MAIN
    assert 'generation!=transferPollGeneration' in MAIN
    assert '"Saved to "+receipt.optString("location")' not in MAIN

def test_checkpoint_open_preserves_existing_chat():
    checkpoint=MAIN.split("private void openChatGptCheckpoint(){",1)[1].split("private void showBatterySetup(){",1)[0]
    assert "access.requestChatForeground()" in checkpoint
    assert "getLaunchIntentForPackage" not in checkpoint
    assert "startActivity(launch)" not in checkpoint

def test_static_success_claims_removed():
    assert "The app teams have been asked to add it" not in MAIN
    assert 'healthActionStatus=t("Automatic management is active"' not in MAIN
    cycle=MAIN.split("private void showCycleStatus(){",1)[1].split("private void manageCurrentCycle(){",1)[0]
    assert 'ContinuationCycle.get(this).status()' in cycle
    assert '"Current turn · "+cycle.optInt("index")' in cycle
    assert '"    Verified replies · "+cycle.optInt("ack_count")' in cycle
    assert 'ledger.optBoolean("enabled")' in cycle
    assert 'cycle.optBoolean("active")?"Active":"Not running"' in cycle
    assert 'Action performance targets' not in cycle


def test_remote_view_never_displays_internal_error_document_as_dashboard():
    page=MAIN.split("public void onPageFinished(WebView view,String url)",1)[1].split("@Override public void onReceivedError",1)[0]
    guard='if(!"true".equals(verified))'
    assert "document.querySelector('#token')" in page
    assert "document.querySelector('#connect')" in page
    assert "generation!=remotePageGeneration" in page
    assert "!remoteBindingCurrent()" in page
    assert page.index(guard)<page.index("remoteReady=true")
    assert page.index(guard)<page.index("String token=remoteLoadedToken")
    load=MAIN.split("private void connectRemote(boolean force){",1)[1].split("private void updateEmbeddedScreenVisibility()",1)[0]
    assert "generation==remotePageGeneration&&webStarted&&!remoteReady" in load
    assert 'remoteUnavailable("Dashboard timed out"' in load
    assert "},12000);" in load

def test_explicit_remote_view_retry_can_use_existing_native_pc_display():
    retry=MAIN.split("private void retryRemoteView(){",1)[1].split("private void showRemoteSection(String section)",1)[0]
    assert '!remoteReady&&!authenticatedNativeRoute().isEmpty()' in retry
    assert 'showRemoteSection("desktop");return;' in retry
    assert 'refresh.setOnClickListener(w->retryRemoteView())' in MAIN
    assert 'this::retryRemoteView' in MAIN

def test_unreachable_lan_health_uses_authenticated_read_only_fallback():
    host=MAIN.split("private void checkHost(){",1)[1].split("private void startAgent()",1)[0]
    assert 'catch(Exception lanFailure)' in host
    assert 'if(effectiveReverse||authenticatedNativeRoute().isEmpty())throw lanFailure;' in host
    assert '"/api/v1/device-health",true,2400,2600,500000' in host
    assert '"/api/v1/phone",effectiveReverse,2800,4500,16384' in host
    assert '(!effectiveReverse||"native_wss".equals(p.optString("transport")))' in host
    assert 'verifiedReverse=effectiveReverse' in host
    assert 'verifiedReverse?"Windows worker online via relay' in host
