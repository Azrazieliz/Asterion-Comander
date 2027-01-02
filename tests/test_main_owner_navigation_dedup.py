'''Source-level canonical entry coverage; not visual or device qualification.'''
from pathlib import Path
MAIN=(Path(__file__).resolve().parents[1]/'android/app/src/main/java/com/asterion/control/MainActivity.java').read_text()


def section(start,end):
    return MAIN.split(start,1)[1].split(end,1)[0]


def test_owner_navigation_has_no_repeated_everyday_workspace_controls():
    home=section('private View scrollHome()', 'private TextView smallMetric(')
    tools=section('private View scrollTools()', 'private void showWorkflowWorkspace()')
    connect=section('private View scrollDevices()', 'private View scrollTools()')
    nav=section('private void buildNav()', 'private ScrollView scroll(')
    assert 'String[] names={"Home","Screen","Health","Connect","Tools"}' in nav
    assert 'slot.setOnClickListener(w->show(index))' in nav
    for route in ('this::showPhoneAiChat','this::showPhoneAiWork','new Intent(this,BrowserActivity.class)))'):
        assert route in home
        assert route not in tools
    assert 'Tools and capabilities' not in connect
    assert 'All Android authorizations' in connect and 'this::showPermissionsHub' in connect
    # Actual supplemental functions, including previously verified routes,
    # remain in Tools rather than going away with the repeated workspace rows.
    for route in ('this::showWorkflowWorkspace','this::showVpnDetails',
                  'this::showSecurityChoices','this::showWindowsFileSafety',
                  'BrowserActivity.EXTRA_OPEN_PASSWORDS','this::showPermissionsHub',
                  'this::showVoiceSettingsWorkspace','this::showAppBridgeApprovals',
                  'this::showMyAddedApps','this::showAssistantSettingsWorkspace',
                  'UpdateManager.check(this,this::showUpdateFeedback)'):
        assert route in tools


def test_remote_tabs_and_remote_tools_are_distinct():
    remote=section('private View remotePage()', 'private View scrollHealth()')
    more=section('private void showRemoteWorkspaces()', 'private void showPerformanceWorkspace()')
    for route in ('showRemoteSection("desktop")','showRemoteSection("android")'):
        assert route in remote and route not in more
    assert 'this::showRemoteWorkspaces' in remote
    for route in ('showWindowsSemanticUi()','showWindowsDesktopTasks()','showFileTransferWorkspace()'):
        assert route in more
    tasks=section('private void showWorkflowWorkspace()', 'private void showRemoteWorkspaces()')
    support=section('private void showSupportWorkspace()', 'private void showPhoneAiStatus()')
    assert 'showRemoteSection("workflows")' in tasks and 'showRemoteSection("workflows")' not in more
    assert 'WorkflowRunnerUi.show(this)' in tasks and 'AssistantScheduleUi.show(this)' in tasks
    assert 'showRemoteSection("diagnostics")' in support and 'showRemoteSection("diagnostics")' not in more
    assert 'this::showSupportWorkspace' in section('private View scrollHealth()', 'private void setSecurityModeLocally(')


def test_ip_observation_stays_explicit_in_shared_protection_workspace():
    health=section('private View scrollHealth()', 'private void setSecurityModeLocally(')
    protection=section('private void showVpnDetails()', 'private void beginAccountFreeProtection()')
    canonical='page.row("globe","Verify public IP","Check the exit seen by external sites now",()->{page.dialog.dismiss();showVpnVerification();});'
    assert canonical in protection
    assert protection.count('showVpnVerification()')==1
    assert 'showVpnVerification' not in health
    for start,end in [('private View scrollHome()','private TextView smallMetric('),
                      ('private View scrollTools()','private void showWorkflowWorkspace()')]:
        assert 'this::showVpnDetails' in section(start,end)
    assert 'this::showVpnDetails' in health
    assert 'showVpnExitObservation();' in section('private void showVpnVerification()', 'private void showVpnShortMeasurement(')
    # No automatic verification or new authority as part of opening the dialog.
    assert 'showVpnExitObservation()' not in protection
