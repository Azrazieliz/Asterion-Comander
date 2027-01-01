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
                     "this::promptPhoneBatch", "this::showFolderTransferActions", "this::checkLastTransfer", "this::reviewLastBatch",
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
    assert '.setPositiveButton("Receive"' in destination and "submitPhoneExport(id,path,resumeId,binding)" in destination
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
    assert submit.count("pcTransferRequest(")==2  # one identity read, then one reviewed dispatch
    assert '"/api/v1/phone/exports/identity","POST"' in submit
    identity=submit.index('retainResolvedPhoneReceive(id,parent,pair)')
    dispatch=submit.index('dispatchResolvedPhoneExport(exportId,pcPath,id,binding,pair,parent,scope,false)')
    assert identity<dispatch and 'request.put("expected_id",id).put("destination_parent_key",parent).put("scope_pin",scope)' in submit
    assert 'beginTransferPolling(id,true)' in submit and 'publishPhoneExportLookup(' not in submit
    assert 'putString("phone_receive_pair_v1:"+id,pair)' in lookup and 'putString("phone_receive_parent_v1:"+id,parent)' in lookup
    assert 'putBoolean("transfer_submission_uncertain",true).commit()' in lookup
    form=section("private void promptPhoneExportDestination(","private String readPhoneExportReceipt(")
    assert '.setNeutralButton("Check receipt"' in form


def test_windows_picker_scope_is_bound_before_selection_and_dispatch(tmp_path):
    import shutil
    import subprocess
    import pytest
    java, javac = shutil.which("java"), shutil.which("javac")
    if not java or not javac:
        pytest.skip("JDK required")
    helper = section("  /** A picker lease is only", "  private void promptWindowsBatch(){")
    # Include the exact opening comment delimiter so extracted Java remains valid.
    helper = "  /** A picker lease is only" + helper
    path = "  static String windowsDestination(" + section(
        "  static String windowsDestination(", "  private void promptPhoneExportDestinationManual(")
    assert 'WindowsFilePicker.Mode.FILE' in section("private void promptWifiTransfer(", "private void promptResumeTransfer(")
    assert 'WindowsFilePicker.Mode.FILES' in section("private void promptWindowsBatch(", "private void promptPhoneBatch(")
    assert 'WindowsFilePicker.Mode.DIRECTORY' in section("private void promptPhoneExportDestination(", "private String readPhoneExportReceipt(")
    assert 'WindowsFilePicker.Mode.DIRECTORY' in section("private void promptPhoneBatch(", "private void promptPhoneBatchDestinationManual(")
    transport = section("private JSONObject pcTransferRequest(", "private static final class TransferRequestFailure")
    assert 'binding.url()' in transport and 'binding.token()' in transport
    assert 'binding!=null&&!pickerPairingCurrent(binding)' in transport
    fixture = tmp_path / "PickerBindingHost.java"
    fixture.write_text(r'''
import java.util.*;
import java.util.function.*;
class PickerBindingHost {
    boolean destroyed,transferSubmitting,policy=true,finishing;
    String activeTransferId;long hostPairingGeneration=1;
    Object io=new Object();int browseCalls,selectedCalls,manualCalls;
    String notice="";
    static class JSONObject{}
    static class Prefs extends HashMap<String,String>{
        String getString(String key,String fallback){return getOrDefault(key,fallback);}
    }
    Prefs prefs=new Prefs();
    static class FolderLocalOperation{static boolean running;static boolean active(){return running;}}
    boolean transferPolicyAllowsWrites(){return policy;}
    boolean isFinishing(){return finishing;}
    boolean transferReady(){return policy&&!transferSubmitting&&activeTransferId==null&&!FolderLocalOperation.active();}
    void toast(String message){notice=message;}
    static class WindowsFilePicker{
        enum Mode{FILE,FILES,DIRECTORY}
        interface Browse{JSONObject request(JSONObject query)throws Exception;}
        static BooleanSupplier current;static Browse browse;static Consumer<List<String>> committed;static Runnable manual;
        static void show(PickerBindingHost owner,Object worker,BooleanSupplier valid,Browse route,Mode mode,Consumer<List<String>> accept,Runnable fallback){
            current=valid;browse=route;committed=accept;manual=fallback;
        }
    }
    JSONObject pcTransferRequest(String route,String method,JSONObject query,TransferPickerBinding binding){
        if(!"/api/v1/phone/file-picker".equals(route)||!"POST".equals(method)||!pickerPairingCurrent(binding))throw new AssertionError();
        browseCalls++;return query;
    }
''' + helper + path + r'''
    static void require(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        PickerBindingHost h=new PickerBindingHost();
        h.prefs.put("url","https://original");h.prefs.put("token","original-key");
        var binding=h.captureTransferPicker();require(binding!=null&&h.pickerCanSelect(binding));
        h.openWindowsPicker(binding,WindowsFilePicker.Mode.FILE,paths->{require(paths.equals(List.of("original-file")));h.selectedCalls++;},()->h.manualCalls++);
        JSONObject query=new JSONObject();require(WindowsFilePicker.browse.request(query)==query&&h.browseCalls==1&&h.selectedCalls==0);
        WindowsFilePicker.committed.accept(List.of("original-file"));require(h.selectedCalls==1);
        WindowsFilePicker.manual.run();require(h.manualCalls==1);
        h.prefs.put("token","changed");require(!WindowsFilePicker.current.getAsBoolean());
        try{WindowsFilePicker.browse.request(query);throw new AssertionError();}catch(SecurityException expected){}
        WindowsFilePicker.committed.accept(List.of("original-file"));WindowsFilePicker.manual.run();
        require(h.browseCalls==1&&h.selectedCalls==1&&h.manualCalls==1);
        h.prefs.put("token","original-key");h.hostPairingGeneration++;
        require(!h.pickerPairingCurrent(binding));
        var fresh=h.captureTransferPicker();h.transferSubmitting=true;
        require(!h.pickerCanSelect(fresh)&&h.pickerPairingCurrent(fresh));
        h.policy=false;require(!h.pickerPairingCurrent(fresh));
        require(windowsDestination("Downloads","résumé.txt").equals("Downloads\\résumé.txt"));
        require(windowsDestination("C:\\","report.txt").equals("C:\\report.txt"));
        require(windowsDestination("Folder","..")==null&&windowsDestination("Folder","../escape")==null);
        require(windowsDestination("Folder","bad:name")==null&&windowsDestination("Folder\n","ok")==null);
        System.out.println("Original pairing, stale selection and scoped Windows destination checks passed");
    }
}
''', encoding="utf-8")
    subprocess.run([javac, "-d", str(tmp_path), str(fixture)], check=True)
    subprocess.run([java, "-cp", str(tmp_path), "PickerBindingHost"], check=True)
