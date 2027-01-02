"""Source contracts for the screenshot corrective work. Runtime UI and
physical IP measurements remain distinct acceptance gates."""
from pathlib import Path
JAVA=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
def source(name):return (JAVA/name).read_text("utf8")
def method(text,start,end):return text.split(start,1)[1].split(end,1)[0]

def test_ip_button_runs_observation_and_shows_values_not_instructions():
    main=source("MainActivity.java")
    entry=method(main,"private void showVpnVerification()","private void showVpnShortMeasurement")
    assert "showVpnExitObservation();" in entry and ".setItems(" not in entry
    display=method(main,"private void showVpnExitObservation()","private boolean activeVpnRoute()")
    for item in ("ControlVpnVerification.observeExit(app)","refresh.run();","ipv4.setText(","ipv6.setText(","country.setText(","route.setText(","Current IP unavailable","Copy IP"):
        assert item in display
    assert "measureSustained(" not in display
    assert "showVpnSustainedMeasurement(" in display

def test_observation_survives_single_address_family_failure():
    vpn=method(source("ControlVpnVerification.java"),"static JSONObject observeExit(","private static final class SpeedSample")
    verify=source("ControlVpnVerification.java")
    egress=method(verify,"private static final class Egress","static JSONObject observeExit(")
    assert 'return !ipv4.isEmpty()||!ipv6.isEmpty();' in egress
    assert 'try{ipv4=fetchPublicIp(network,false);}catch(Exception unavailable){}' in egress
    assert 'try{ipv6=fetchPublicIp(network,true);}catch(Exception unavailable){}' in egress
    assert 'if(!first.any())' in vpn
    assert 'if(!ipv4.isEmpty()&&!oldIpv4.isEmpty())' in vpn
    assert 'if(!ipv6.isEmpty()&&!oldIpv6.isEmpty())' in vpn
    assert '!before.stable(after)||!first.stable(afterEgress)||!sameTunnel(tunnelBefore,tunnelAfter,active)' in vpn

def test_exit_country_label_is_historical_and_bound_to_the_actual_profile():
    vpn=method(source("ControlVpnVerification.java"),"static JSONObject observeExit(","private static final class SpeedSample")
    assert "if(!profile.isEmpty()&&ourTunnel&&fullRoute)" in vpn
    assert "recordExitObservation(context,profile" in vpn
    profile=method(source("ControlPrivateVpn.java"),"static synchronized boolean recordExitObservation(","static synchronized void rememberExit(")
    assert "sameExitProfile(observedProfile,exitProfileIdentity(c))" in profile
    assert "tunnelGeneration!=TUNNEL_GENERATION.get()" in profile and "observedUnderlay!=underlayGeneration()" in profile
    assert 'new JSONObject().put("country",country).put("observed_ms",observedMillis)' in profile
    assert '"public_ipv4"' not in profile and '"public_ipv6"' not in profile
    select=method(source("ControlPrivateVpn.java"),"static synchronized DefaultRegionalConnection prepareRegionalDefault(","static synchronized RegionalExit defaultProtectedAlternative(")
    assert 'regionCandidates(owner)' in select and 'selectRegionalExit(owner,best)' in select
    assert 'directCountry.equals(seen.optString("country"))' in select


def test_sustained_observation_never_treats_an_unstable_address_family_as_replacement():
    source_text=source("ControlVpnVerification.java")
    vpn=method(source_text,"static JSONObject measureSustained(","static JSONObject measureBidirectional(")
    assert "first.stable(end)" in vpn and "sameTunnel(vpn,after,active)" in vpn
    assert "boolean route=stable&&initial.fullTunnelRoute()" in vpn
    assert 'putString("long_ipv6",first.ipv6)' in vpn
    assert "VpnEvidencePolicy.exitReplaced(comparable,route,peer,previous6,first.ipv6)" in vpn
    assert 'complete&&comparable&&"both_public_addresses_changed".equals(dualStack)&&ratio>=0.75' in vpn
    snapshots=method(source_text,"private static final class RouteSnapshot","static boolean installedFullRoute(")
    assert "dnsRoutesCovered&&VpnEvidencePolicy.fullRoute(vpn,validated,covered4,covered6,dns)" in snapshots

def test_no_stale_vpn_off_label_and_screen_uses_fresh_pixels():
    main=source("MainActivity.java")
    assert "optional Asterion VPN is not active" not in main
    assert "activeVpnRoute()?" in main
    status=method(main,"private void observeRemoteScreenStatus()","private void updateHealth()")
    assert "freshFrame(image)" in status and "remoteBindingCurrent()" in status

def test_home_single_address_control_and_private_previews_not_retained():
    browser=source("BrowserActivity.java")
    assert browser.count("address=new EditText(this)")==1
    assert "add(body,addressBar)" in browser and "root.addView(addressBar,0" in browser
    assert "addShortcutGrid(body,wallpaper)" in browser
    capture=method(browser,"private void captureTabPreview(","private void showTabSwitcher()")
    assert "tab.privateProfile!=null" in capture
    assert "viewport.draw(canvas)" in capture
    assert "safeSessionUrl(tab.committedUrl)" in capture
    assert "!privateMode&&item.preview" in browser
    assert "navigateResolved(exact)" in browser


def test_browser_failure_is_visible_and_retry_does_not_repeat_unknown_work():
    browser=source("BrowserActivity.java")
    failure=method(browser,"private void recordFailedNavigation(","private void showTab(")
    assert "tab.failures.response(tab.pageUrl,failed,method,kind,status," in failure
    assert "applyNavigationFailure(tab,tab.failures.start(url," in browser
    assert "applyNavigationFailure(tab,tab.failures.finish(url," in browser
    assert "tab.committedUrl=null" in failure and "tab.savedUrl=tab.priorSavedUrl" in failure
    assert "tab.savedUrl=evidence.url" not in failure
    assert "if(!failure.retryable){focusSearch();return;}" in failure
    assert "if(failure.url.equals(tab.pageUrl))navigateResolved(failure.url);" in failure
    assert "showNavigationFailure(tab);" in browser and "setAccessibilityLiveRegion" in browser
    ssl=method(browser,"public void onReceivedSslError(","public void doUpdateVisitedHistory(")
    assert "handler.cancel()" in ssl and "handler.proceed()" not in ssl
    desktop=method(browser,"private void toggleDesktopSite()","private void showBrowserMenu()")
    assert desktop.index("if(t.failure!=null)")<desktop.index("applyViewportMode(t)")


def test_control_preserving_vpn_is_the_only_owner_connect_flow():
    main=source("MainActivity.java")
    entry=method(main,"private void requestVpnConsentAndConnect(){","private TextView serviceLine(")
    assert "requestVpnConsentAndConnect(true)" in entry
    assert "ControlPrivateVpn.connect(this,true" in entry
    assert "Strict tunnel" not in entry
    assert "Repair Windows connection" in entry
    vpn=source("ControlPrivateVpn.java")
    connect=method(vpn,"static void connect(Activity owner,","static void disconnect(Activity owner,")
    assert "if(!keepPairedLan)" in connect
    assert "proveControlAfterActivation(context,lan)" in connect
    fallback=method(connect,"if(lan==null){\n          nativeAfter=awaitNativeReturn","if(!verified){")
    assert "nativeAfter=probeNativeReturn(context,true,identity)" in fallback
    assert "if(!pairedLanStillValid(context)||activeLan!=lan)break" in fallback
    assert 'nativeAfter!=null?!nativeRouteCurrent(context,nativeAfter):lan==null' in connect
    assert "usedNativeReturn=nativeAfter!=null" in connect
    assert "instance.setState(TUNNEL,Tunnel.State.DOWN,null)" in connect
    proof=method(vpn,"private static boolean proveControlAfterActivation(","static void connect(Activity owner,")
    assert 'proof.matches(receipt.getString("proof"),"accepted"' in proof
    assert 'openPairedPc(c,new URL(lan.origin+"/api/v1/phone"))' in proof
    assert 'receipt.optBoolean("reachable")' in proof
    assert 'selectPhysicalLan(cm,ip)' in vpn

def test_assistant_layout_preserves_encrypted_conversation_and_send():
    a=source("AssistantActivity.java")
    assert 'iconControl("menu","Conversation history",this::history)' in a
    assert 'actions.addView(composer,new LinearLayout.LayoutParams(0,-2,1))' in a
    assert 'session.sendDraft(this,owner,exactDraft)' in a
    drawer=method(a,"private void historyPage(String query,","private void deleteConversation(){")
    assert "window.setGravity(Gravity.START|Gravity.TOP)" in drawer
    assert "ControlAssistantMemory.searchHistory(this,query,after,scope)" in drawer
    assert "ControlAssistantMemory.loadConversation(this,id)" in drawer
    assert "preserveBeforeSwitch()" in drawer and "confirmDraftChange(" in drawer
    assert "historyPage(query,nextCursor[0]," in drawer

def test_vpn_reauth_rechecks_real_worker_return_and_expires_evidence():
    vpn=source("ControlPrivateVpn.java")
    renewal=source("PairedLanRefresh.java")
    assert "ControlPrivateVpn.acceptPairedRenewal(owner,route)" in renewal
    assert "ControlPrivateVpn.verifyRenewalReturn(owner,route)" in renewal
    assert renewal.index("ControlPrivateVpn.acceptPairedRenewal(owner,route)")<renewal.index("ControlPrivateVpn.verifyRenewalReturn(owner,route)")
    verify=method(vpn,"static boolean verifyRenewalReturn(","static void connect(Activity owner,")
    assert "verifyPairedReturn(c,lan)" in verify
    assert "new CoexistenceProof(lan,route.generation)" in verify
    assert "coexistenceProof=null" in verify
    assert "route.generation==TUNNEL_GENERATION.get()" in verify
    assert "VpnEvidencePolicy.currentCoexistenceProof(" in vpn
    assert 'control_coexistence_age_ms' in vpn
    main=source("MainActivity.java")
    screen=method(main,"private void showVpnConnectionEvidence(","private String exitCountryName(")
    assert 'tunnel.optBoolean("control_coexistence_roundtrip_verified")' in screen
    assert 'Waiting for a verified Windows return connection.' in screen


def test_browser_action_sheet_keeps_page_actions_bound_to_the_visible_document():
    browser=source("BrowserActivity.java")
    menu=method(browser,"private final class BrowserActions{","private void focusSearch()")
    assert "privateTab?BrowserActivity.this::newPrivateTab" in menu
    assert "void page(" in menu and "tab.navigationEpoch!=epoch" in menu
    assert "url.equals(currentCommittedPageLink())" in menu
    assert 'if(!privateTab)page("storage","Save bookmark"' in menu
    assert 'showEntryList("history","Recent history")' in menu
    assert 'render(BrowserActionSection.SETTINGS)' in menu
    assert 'render(BrowserActionSection.RESEARCH)' in menu
    assert 'setMinimumHeight(dp(48))' in menu
    assert 'getDisplayMetrics().heightPixels*2/3' in menu


def test_pairing_form_remains_editable_after_rejection_and_waits_for_durable_success():
    main=source("MainActivity.java")
    prompt=method(main,"private void showPairingPrompt(","private void pairingFormFeedback(")
    assert 'setPositiveButton("Connect",null).create()' in prompt
    assert 'if(failure==null){dialog.dismiss();return;}' in prompt
    assert 'code.setEnabled(true);code.setError(failure)' in prompt
    submit=method(main,"private boolean completePairing(","private void setPairingFeedback(")
    assert "if(pairingInProgress)" in submit
    assert "PAIRING_REQUEST_ACTIVE.compareAndSet(false,true)" in submit
    assert "PAIRING_IO.execute(" in submit and "PAIRING_REQUEST_ACTIVE.set(false)" in submit
    assert "configurePairingCode(serverToken)" in main
    assert "TYPE_NUMBER_VARIATION_PASSWORD" in main
    assert submit.index('.putString("token",token).commit()') < submit.index("if(result!=null)result.accept(null)")
    assert submit.count("toggleAdvancedSetup()")==1
    assert "if(result!=null)result.accept(message)" in submit


def test_assistant_keeps_owner_approval_visible_and_never_sends_from_pending_context():
    assistant=source("AssistantActivity.java")
    primary=method(assistant,"private void refreshSendAction()","private void updateStatus(")
    assert "composerOwner==session.conversation" in primary
    assert "!textAttachment.pending()" in primary and "dictationAttempt.active()==null" in primary
    assert 'send.setEnabled(stopping||ready)' in primary
    assert 'control("Review proposed action"' in assistant and 'control("Review schedule"' in assistant
    overflow=method(assistant,"private void addMessageOverflow(","private void copyMessage(")
    assert "session.conversation==owner&&owner.messages.contains(message)" in overflow
    assert "transcript.fullScroll(View.FOCUS_DOWN)" not in assistant


def test_browser_separates_page_consent_from_device_grants():
    browser=source("BrowserActivity.java")
    permissions=method(browser,"private void showSitePermissions(){","private void confirmDownload")
    assert '"Page decisions"' in permissions
    assert 'Previously approved here, not a usage indicator' in permissions
    assert 'These device settings allow the browser to ask. They do not grant access to this site.' in permissions
    assert '"Android permissions"' in permissions and '"Off in private tabs"' in permissions
    assert "tab.navigationEpoch!=epoch" in permissions and "url.equals(currentCommittedPageLink())" in permissions
    assert "closeTab(tabs.indexOf(tab))" in permissions


def test_voice_stop_ui_requests_a_real_stop_and_keeps_review_evidence():
    main=source("MainActivity.java")
    stop=method(main,"private void requestVoiceStop(){","private void setWakeListeningFromOwner(")
    assert "VoiceDialogueService.stopFromOwnerApi(this)" in stop
    assert "retained_voice_requires_review" in stop
    voice=source("VoiceDialogueService.java")
    stop_api=method(voice,"private static boolean prepareOwnerStop(","synchronized JSONObject ask(")
    assert "holdForOwnerStop(owner)" in stop_api
    assert "owner.stopService" in stop_api and "PendingVoiceStore.clear(" not in stop_api


def test_vpn_privacy_leads_with_observed_public_location_and_distinguishes_warp():
    main=source("MainActivity.java")
    screen=method(main,"private void showVpnDetails(){","private void showVpnConnectionEvidence(")
    assert 'rowTitle(privacy,"Public IP and location"' in screen
    assert 'button(privacy,"Connect"' in screen
    assert 'Choose a country profile' not in screen and 'Free VPN for IP privacy' not in screen
    assert 'Settings.ACTION_LOCATION_SOURCE_SETTINGS' in screen
    attempt=method(main,"private void beginDefaultRegionalExit(","private void clearPendingExitCheck(")
    assert 'ControlVpnVerification.observeExit(getApplicationContext())' in attempt
    assert '"normal_baseline".equals(direct.optString("exit_comparison"))' in attempt
    finish=method(main,"private void finishVpnExitCheck(","private TextView serviceLine(")
    assert 'observed.optLong("direct_evidence_epoch",-1)!=directEpoch' in finish
    assert 'state.optLong("tunnel_generation",-1)!=generation' in finish
    assert 'Requested country not reached' in finish and 'GPS was not changed or hidden' in finish


def test_browser_can_block_device_location_without_claiming_ip_concealment():
    browser=source("BrowserActivity.java")
    assert 'getBoolean("block_site_location_v1",true)' in browser
    assert "setGeolocationEnabled(privateProfile==null&&!locationBlocked())" in browser
    assert "if(locationBlocked()||tab.privateProfile!=null){callback.invoke(origin,false,false);return;}" in browser
    policy=method(browser,"private void setLocationBlocked(","private void focusSearch(")
    assert 'tab.siteGrants.contains("Location")' in policy and 'closeTab(index)' in policy
    assert 'Sites can still infer location from your IP or account.' in browser


def test_control_home_keeps_main_tools_and_uses_native_remote_routing():
    main=source("MainActivity.java")
    home=method(main,"private View scrollHome(){","private TextView smallMetric(")
    assert '"Assistant"' in home and '"Browser"' in home
    assert '()->showRemoteSection("desktop")' in home
    assert 'this::showVpnDetails' in home
    assert 'homeThermal' not in home and 'homeMemory' not in home

def test_requested_exit_is_not_inferred_from_historical_countries_or_vpn_connection():
    main=source("MainActivity.java")
    attempt=method(main,"private void beginDefaultRegionalExit(","private void clearPendingExitCheck(")
    assert 'pendingExitProfile=plan.profile();pendingExitCountry=plan.country()' in attempt
    assert 'prepareRegionalDefault(this,country)' in attempt
    policy=source("ControlPrivateVpn.java")
    assert '.remove("requested_exit_country")' in policy
    assert '.putString("requested_exit_country",savedExitTarget(owner,name))' in policy
    observer=source("ControlVpnVerification.java")
    assert 'target.equals(ControlPrivateVpn.requestedExitCountry(context))' in observer
    assert 'VpnEvidencePolicy.locationGoal(target,country,comparison' in observer
    assert 'confirmed="foreign_exit_observed".equals(goal)' in main
    assert 'putExtra("open_public_ip_settings",true)' in source("BrowserActivity.java")

def test_exit_status_reuse_is_local_and_bound_to_live_route_profile_and_target():
    verification=source("ControlVpnVerification.java")
    retained=method(verification,"static ExitSummary currentExitSummary(","private static JSONObject summarizeExit(")
    assert 'SystemClock.elapsedRealtime()-saved.elapsed()' in retained
    assert 'age>=EXIT_SUMMARY_AGE_MS' in retained
    assert 'saved.route().stable(new RouteSnapshot(c))' in retained
    assert 'saved.profile(),saved.generation(),saved.route().underlay' in retained
    assert 'saved.summary().target().equals(ControlPrivateVpn.requestedExitCountry(c))' in retained
    assert 'latestExit!=saved' in retained and 'observeExit(' not in retained
    summary=method(verification,"record ExitSummary(","private static volatile ExitObservation latestExit")
    assert '"public_ipv4"' not in summary and '"public_ipv6"' not in summary
    main=source("MainActivity.java")
    screen=method(main,"private void showVpnDetails(){","private void showVpnConnectionEvidence(")
    assert "currentExitSummary(this)" in screen
    assert "handler.removeCallbacks(showLatest)" in screen
    assert "observeExit(" not in screen
    assert "This does not verify how a particular site sees your location." in screen

def test_default_location_has_no_profile_chooser_or_silent_setup_when_missing():
    main=source("MainActivity.java")
    assert "showVpnImportType" not in main and "showSavedVpnExits" not in main and "showFreeVpnConfigSetup" not in main
    pane=method(main,"private void showVpnDetails(){","private void showVpnConnectionEvidence(")
    assert 'Provider files' not in pane and 'VpnProviderDocument.picker()' not in pane
    assert 'else button(privacy,"Connect"' in pane
    assert 'configuredCountry(' not in pane and 'reserveManagedDefault(' not in pane
    assert 'ipify and Cloudflare before and after connecting' in pane
    flow=method(main,"private void beginDefaultRegionalExit(","private void clearPendingExitCheck(")
    assert flow.index("ManagedRegionalProvisioner.configuredCountry(")<flow.index("ControlVpnVerification.observeExit(")
    assert flow.index("prepareRegionalDefault(")<flow.index("requestVpnConsentAndConnect();")


def test_signed_in_browser_download_is_not_delegated_with_credentials():
    browser=source("BrowserActivity.java")
    flow=method(browser,"private void confirmDownload(","private void rememberDownload(")
    assert 'originTab.navigationEpoch==epoch' in flow
    assert 'origin.equals(verifiedActiveHttpsOrigin())' in flow
    assert 'addRequestHeader("Cookie"' not in flow
    assert 'BrowserOriginDownload.save(' in flow
    assert 'BrowserActivity.this::showDownloadProgress' in browser
    transfer=source("BrowserOriginDownload.java")
    assert 'connection.setInstanceFollowRedirects(false)' in transfer
    assert 'BrowserDownloadContract.authenticatedRedirect(' in transfer
    assert 'network.openConnection(new URL(source),Proxy.NO_PROXY)' in transfer
    assert 'BrowserDownloadRouteClient.matches(context,route)' in transfer
    assert 'if(signedIn)connection.setRequestProperty("Cookie",cookie)' in transfer
    assert 'BrowserDownloadContract.publicRedirect(' in transfer
    assert 'route.protectedRoute()&&network.getNetworkHandle()!=route.networkHandle()' in transfer
    assert 'signedIn||route.protectedRoute()' in flow
    assert flow.index("BrowserDownloadRouteClient.matches(this,route)")<flow.index("manager.enqueue(req)")
    assert transfer.index('IS_PENDING,1') < transfer.index('readDestination(saved,bytes,cancelled)') < transfer.index('IS_PENDING,0')
    assert 'if(!releaseAttempted)' in transfer and 'BrowserDownloadReceipts.dropStillPending(context,destination)' in transfer

def test_signed_in_download_recovers_exact_pending_or_visible_publication():
    receipts=source("BrowserDownloadReceipts.java")
    recovery=method(receipts,"static void recover(","static void recordVisible(")
    assert 'Destination destination=identity(context,uri)' in recovery
    assert 'dropStillPending(context,uri)' in recovery
    assert 'delete(scoped(uri),EXACT_PENDING,pendingArgs(context,pending))' in receipts
    assert 'recordVisible(context,output)' in recovery
    retain=method(receipts,"static void recordVisible(","static List<Row> saved(")
    assert 'pending.optBoolean("private_save",false)' in retain
    assert retain.index('pending.optBoolean("private_save",false)')<retain.index('next.put(new JSONObject()')
    ownership=method(receipts,"static Destination identity(","static void admit(")
    assert 'OWNER_PACKAGE_NAME' in ownership and 'context.getPackageName().equals(row.getString(3))' in ownership
    save=source("BrowserOriginDownload.java")
    assert save.index('BrowserDownloadReceipts.admit(context,destination,privateSave)')<save.index('files.openFileDescriptor(scoped,"w")')
    assert save.index('BrowserDownloadReceipts.beforeRelease(')<save.index('releaseAttempted=true')<save.index('files.update(scoped,visible')
    assert "Publication outcome uncertain" in save
    assert 'receipt.sha256().equals(check.sha256)' in receipts and 'sameFile(opened,regular(reopened))' in receipts
    ui=source("BrowserActivity.java")
    assert 'control("Verified Browser saves",this::showSignedInSaves)' in ui
    assert 'BrowserDownloadReceipts.verify(getApplicationContext(),row,cancelled::get)' in ui

def test_regional_vpn_import_checks_equivalent_prefix_coverage_then_installed_routes():
    vpn=source("ControlPrivateVpn.java")
    admission=method(vpn,"private static Config parseAndValidate(","static boolean directlyAttached(")
    assert 'VpnRouteScope.completeDualStack(routes)' in admission
    assert 'VpnRouteScope.privateSubnet(address,mask)' in admission
    assert 'getDnsServers().isEmpty()' in admission and 'getExcludedApplications().isEmpty()' in admission
    assert 'ControlVpnVerification.installedFullRoute(context)' in vpn

def test_schedule_controls_have_persistent_labels_and_only_use_relevant_values():
    schedules=source("AssistantScheduleUi.java")
    fields=method(schedules,"private static EditText field(","private static void chooseTask(")
    assert 'label.setLabelFor(e.getId())' in fields and 'field.setError(help)' in fields
    assert 'region.setVisibility(index==position?' in fields
    standard=method(schedules,"private static void create(Activity","static void review(")
    assert '"Run once","Repeat on an interval"' in standard
    assert 'Integer repeatMinutes=0' in standard
    assert 'if(recurrence.getSelectedItemPosition()==1)' in standard
    assert 'start,repeatMinutes,prompt.getText()' in standard and 'review(a,p,null' in standard
    conditional=method(schedules,"private static void createConditional(","private static void create(Activity")
    assert 'relevantOnly(condition,battery,0)' in conditional
    assert 'if(selected==0){level=boundedNumber(threshold,1,100' in conditional
    assert 'AssistantSchedules.createConditional' in conditional

def test_exit_country_checks_both_ip_families_independently_on_the_admitted_network():
    trace=source("VpnFamilyTrace.java")
    assert 'network.getSocketFactory().createSocket()' in trace
    assert 'address instanceof Inet6Address' in trace and 'expected.equals(trace[0])' in trace
    assert 'setEndpointIdentificationAlgorithm("HTTPS")' in trace
    assert 'HEADER_LIMIT' in trace and 'BODY_LIMIT' in trace and 'Ambiguous trace extent' in trace
    verify=source("ControlVpnVerification.java")
    assert 'network.getAllByName(VpnFamilyTrace.hostname())' in verify
    assert 'false,first.ipv4' in verify and 'true,first.ipv6' in verify
    assert 'VpnEvidencePolicy.dualCountryChange(oldCountry4,oldCountry6' in verify
    assert 'IPv4 and IPv6 report different countries' in source("MainActivity.java")

def test_other_android_vpn_can_measure_country_without_adopting_control_authority():
    verify=source("ControlVpnVerification.java")
    assert '"control_vpn":"system_vpn"' in verify
    assert 'externalVpn?VpnEvidencePolicy.observedAddressReplacement(' in verify
    assert 'if(externalVpn)return receipt.put("exit_comparison",comparison)' in verify
    assert 'if(!profile.isEmpty()&&ourTunnel&&fullRoute)' in verify
    main=source("MainActivity.java")
    assert 'boolean systemVpn=!active&&activeVpnRoute()' in main
    assert 'if(active||systemVpn)' in main
    assert 'Inspect Android’s existing connection; Control will not replace it' in main
    assert 'Public observations only. Control did not verify this provider’s privacy, GPS or Windows link.' in main

def test_stop_screen_sharing_is_bound_to_the_actual_capture_session():
    capture=source("CaptureService.java")
    assert 'PendingIntent.FLAG_IMMUTABLE|android.app.PendingIntent.FLAG_ONE_SHOT' in capture
    assert 'asterion-control://capture/stop/"+session' in capture
    assert 'sameStopSession(intent.getLongExtra(STOP_SESSION,0L),current)' in capture
    assert 'requested>0&&requested==active' in capture
    assert 'captureSession=requestedSession;active=true' in capture
    assert 'captureSession=0L;active=false' in capture
    resize=method(capture,"private void resizeCapture(","private void stopCapture(")
    assert 'captureSession=' not in resize
    hub=source("MainActivity.java")
    assert 'currentShare!=expectedShareSession' in hub
    assert 'CaptureService.stopIntent(this,expectedShareSession)' in hub

def test_regional_profile_picker_uses_recent_authenticated_dual_family_history_only():
    vpn=source("ControlPrivateVpn.java")
    choices=method(vpn,"static synchronized List<RegionalExit> regionCandidates(","static synchronized void selectRegionalExit(")
    assert '"manual_profile".equals(row.optString("source"))' in choices
    assert 'observation.optBoolean("family_conflict")' in choices
    assert 'VpnEvidencePolicy.eligibleRegionalExit(' in choices and 'observation.optBoolean("dual_family")' in choices
    assert 'when>preceding.observedMillis()' in choices
    action=method(vpn,"static synchronized void selectRegionalExit(","static synchronized void rememberExit(")
    assert 'caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)' in action
    assert 'regionCandidates(owner).contains(expected)' in action
    assert '.putString("requested_exit_country",expected.country())' in action
    assert "connect(" not in action
    page=source("MainActivity.java")
    workflow=method(page,"private void switchDefaultRegion(){","private android.widget.RadioButton scopeOption(")
    assert 'ControlPrivateVpn.defaultProtectedAlternative(this)' in workflow
    assert 'ControlPrivateVpn.switchProtected(this,choice' in workflow
    assert 'setItems(' not in workflow

def test_in_place_vpn_switch_requires_os_lockdown_and_rechecks_before_publication():
    vpn=source("ControlPrivateVpn.java")
    assert 'instance.isAlwaysOn()&&instance.isLockdownEnabled()' in vpn
    rotation=method(vpn,"static void switchProtected(","static synchronized void rememberExit(")
    assert 'probeNativeReturn(c,true,identity)==null' in rotation
    assert 'if(!androidBlocksOutsideVpn(instance)||!profile.equals(exitProfileIdentity(c))' in rotation
    assert rotation.index('VpnEvidencePolicy.verifiedRegionalSwitch(')<rotation.index('if(!publish.commit())')
    assert 'awaitNativeReturn(c,true,identity,45000L)' in rotation
    assert 'original!=null&&androidBlocksOutsideVpn(instance)' in rotation
    assert 'Tunnel.State.DOWN' not in rotation
    always_on=method(vpn,"static void registerAndroidAlwaysOn(","static boolean canSwitchProtected(")
    assert 'profile.equals(settings.getString(LOCKDOWN_PROFILE,""))' in always_on
    assert 'if(!androidBlocksOutsideVpn(instance))return' in always_on
    assert 'registerAndroidAlwaysOn(this)' in source("ControlApplication.java")
    main=source("MainActivity.java")
    assert 'Change location' in main and 'ControlPrivateVpn.switchProtected(this,choice' in main
    assert 'Android will still block access without a VPN' in main
    assert 'ControlPrivateVpn.canSwitchProtected(this)' in main

def test_admitted_default_verification_continues_after_screen_closes_and_stops_only_its_tunnel():
    main=source("MainActivity.java")
    flow=method(main,"private void connectPreservedVpn(){","private TextView serviceLine(")
    assert 'regionalVerificationIo.execute(()->finishVpnExitCheck' in flow
    assert 'ControlPrivateVpn.connect(this,true,expectedProfile,verifyAdmitted,connectionResult)' in flow
    assert 'else ControlPrivateVpn.rejectUnverifiedDefault(getApplicationContext(),profile,generation,display)' in flow
    vpn=source("ControlPrivateVpn.java")
    rollback=method(vpn,"static void rejectUnverifiedDefault(","static void disconnect(Activity")
    assert 'generation!=TUNNEL_GENERATION.get()||!expectedProfile.equals(exitProfileIdentity(c))' in rollback
    assert 'instance.setState(TUNNEL,Tunnel.State.DOWN,null)' in rollback
    assert 'The new connection was left alone.' in rollback

def test_managed_default_uses_a_phone_key_and_exact_paired_regional_lease():
    main=source("MainActivity.java")
    flow=method(main,"private void beginDefaultRegionalExit(","private void clearPendingExitCheck(")
    assert 'prepareManagedRegionalExit(setup,relayCountry)' in flow
    assert 'ManagedRegionalProvisioner.request(getApplicationContext(),attempt,country)' in flow
    assert 'ControlPrivateVpn.acceptManagedDefault(this,attempt,admitted,country,epoch)' in flow
    wire=source("ManagedRegionalProvisioner.java")
    request=method(wire,"static Lease request(","static Lease parseLease(")
    assert '.put("attempt_id",pending.id()).put("public_key",pending.publicKey())' in request
    assert 'privateKey()' not in request
    assert 'AllowedIPs = 0.0.0.0/0, ::/0' in wire
    assert 'country.equals(directCountry)' in wire
    assert 'getPrivateKey' not in request
    private_vpn=source("ControlPrivateVpn.java")
    assert 'putString(MANAGED_PENDING,encrypt(record.toString()))' in private_vpn
    assert 'pending.pairing().equals(regionalPairing(owner))' in private_vpn
    assert 'sameDirectCountryBaseline(owner,directCountry,directEpoch)' in private_vpn
    assert 'usableManagedLease(pref(context),60000L)' in private_vpn
    assert 'default-regional' in source("WindowsReverseRpc.java")


def test_protected_switch_cannot_claim_success_returning_to_the_direct_country():
    vpn=source("ControlPrivateVpn.java")
    selection=method(vpn,"static synchronized RegionalExit defaultProtectedAlternative(","static synchronized void selectRegionalExit(")
    assert '!candidate.country().equals(directCountry)' in selection
    rotation=method(vpn,"static void switchProtected(","static synchronized void rememberExit(")
    assert 'directCountry.equals(after.country())' in rotation
    assert 'directCountry.equals(ControlVpnVerification.retainedDirectCountry(c))' in rotation
    baseline=method(source("ControlVpnVerification.java"),"static String retainedDirectCountry(","static boolean sameDirectCountryBaseline(")
    assert 'now.physicalHandle()' in baseline and '"IPv4 and IPv6".equals' in baseline
    assert 'readEgress(' not in baseline and 'readCountries(' not in baseline
