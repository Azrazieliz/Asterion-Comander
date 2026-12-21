"""Owner transfer entry points and dispatch/recreation guards.

Byte readback, lifecycle poll windows and real receipts have separate tests.
These checks do not claim installed Android UI or a paired worker transaction.
"""
from pathlib import Path


MAIN = (Path(__file__).resolve().parents[1] /
        "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()


def section(start, end):
    return MAIN.split(start, 1)[1].split(end, 1)[0]


def test_remote_more_reaches_both_existing_transfer_directions():
    assert 'action(remoteTabs,"More","settings",false,this::showRemoteWorkspaces)' in MAIN
    more = section("private void showRemoteWorkspaces(", "private void showPerformanceWorkspace(")
    assert '"File transfers"' in more and 'page.dialog.dismiss();showFileTransferWorkspace();' in more
    workspace = section("private void showFileTransferWorkspace(", "private boolean transferWritesAllowed(")
    for endpoint in ("this::promptWifiTransfer", "this::promptWindowsBatch", "pickPhoneFiles()", "this::promptPhoneExport",
                     "this::showFolderTransferActions", "this::checkLastTransfer", "this::reviewLastBatch",
                     "this::promptResumeTransfer", "this::confirmTransferCancellation"):
        assert endpoint in workspace
    assert "transferFeedback.setAccessibilityLiveRegion" in workspace
    assert "transferFeedback=null;transferCancelAction=null;" in workspace
    assert "retainBeforeDispatch" not in workspace and "pcTransferRequest(" not in workspace
    picker = section("private void pickPhoneFiles(", "private void showPhoneExport(")
    assert "Intent.ACTION_OPEN_DOCUMENT" in picker and "Intent.FLAG_GRANT_READ_URI_PERMISSION" in picker
    assert picker.index('.setPositiveButton("Prepare"') < picker.index("PhoneExportStore.prepare")
    assert MAIN.index('if(request==PHONE_EXPORT_REQUEST)') < MAIN.index('preparePhoneExports(data);')
    destination = section("private void promptPhoneExportDestination(", "private boolean transferReady(")
    assert '.setPositiveButton("Receive"' in destination and "submitPhoneExport(id,path,resumeId)" in destination
    assert '"/api/v1/phone/exports/receive"' in destination and '"/resume"' in destination


def test_recreation_and_manual_check_reopen_receipt_without_resending_or_installing():
    assert MAIN.count('out.putBoolean("file_transfer_workspace_visible",true)') == 1
    assert MAIN.count('b.getBoolean("file_transfer_workspace_visible",false)') == 1
    assert 'if(foregroundActivity()==this)showFileTransferWorkspace();' in MAIN
    check = section("private void checkLastTransfer(", "private void submitWifiTransfer(")
    assert "beginTransferPolling(id,true)" in check and "rememberTransfer(" not in check
    assert "putBoolean(" not in check
    monitor = section("private void pollWifiTransfer(", "private void offerVerifiedControlUpdate(")
    assert monitor.count('pcTransferRequest(') == 1
    assert 'pcTransferRequest("/api/v1/phone/transfers/"+id,"GET",null)' in monitor
    for line in MAIN.splitlines():
        # A plain file transfer does not route to the package-installer flow.
        if "beginTransferPolling(" in line and "private void" not in line:
            assert ",true" in line


def test_cancel_is_bound_to_current_observed_worker_and_durable_before_dispatch():
    confirm = section("private void confirmTransferCancellation(", "private void cancelWifiTransfer(")
    assert '.setPositiveButton("Request cancellation",(d,w)->cancelWifiTransfer(id))' in confirm
    cancel = section("private void cancelWifiTransfer(", "private void showUpdateFeedback(")
    assert "id.equals(activeTransferId)" in cancel and "id.equals(observedActiveTransferId)" in cancel
    assert cancel.index('putString("transfer_cancel_claim_v1",id).commit()') < cancel.index('pcTransferRequest(')
    assert cancel.count('pcTransferRequest(') == 1
    transport = section("private JSONObject pcTransferRequest(", "private static final class TransferRequestFailure")
    assert transport.index('!transferPolicyAllowsWrites()') < transport.index("WindowsReverseRpc.requestWindows")


def test_lost_reverse_receive_uses_exact_readback_not_another_receive():
    lookup=section("private String readPhoneExportReceipt(","private void submitPhoneExport(")
    submit=section("private void submitPhoneExport(","private boolean transferReady(")
    assert lookup.count("pcTransferRequest(")==1
    assert '"/api/v1/phone/exports/receipt","POST"' in lookup
    assert '"receipt_only"' in lookup and 'beginTransferPolling(id,true)' in lookup
    assert submit.count("pcTransferRequest(")==1
    assert 'if(resumeId.isEmpty()){' in submit and 'publishPhoneExportLookup(readPhoneExportReceipt(exportId,pcPath))' in submit
    form=section("private void promptPhoneExportDestination(","private String readPhoneExportReceipt(")
    assert '.setNeutralButton("Check receipt"' in form
