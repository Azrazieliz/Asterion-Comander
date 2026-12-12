"""Asterion Control phone-local tests are callable even without the Windows bridge."""
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
def java(filename):
    return (ROOT / "android/app/src/main/java/com/asterion/control" / filename).read_text()

def test_owner_can_run_local_voice_test_without_remote_plugin():
    activity=java("MainActivity.java")
    voice=java("VoiceDialogueService.java")
    assert '"Test speaker and microphone now"' in activity
    support=activity.split("private void showSupportWorkspace(){",1)[1].split("private void showPhoneAiPreferences()",1)[0]
    assert 'settingRow(advanced,"activity","Test speaker and microphone now","Run the local audio self-test",this::testVoiceDialogue);' in support
    assert "advanced.setVisibility(View.GONE)" in support
    assert "wide(advanced,voiceTestStatus)" in support
    tools=activity.split("private View scrollTools(){",1)[1].split("private void showWorkflowWorkspace(){",1)[0]
    assert "Test speaker and microphone now" not in tools
    assert 'row.setOnClickListener(w->action.run())' in activity
    # The pending test is now an exact Startup.Attempt, not a boolean.
    start=activity.split("private void testVoiceDialogue(){",1)[1].split("\n  }",1)[0]
    assert start.index("checkSelfPermission(Manifest.permission.RECORD_AUDIO)") < start.index("startForegroundService(test)")
    permission=start.split("!=PackageManager.PERMISSION_GRANTED){",1)[1].split("\n    }",1)[0]
    assert 'runVoiceTestAfterPermission=true' in permission and 'requestPermissions(' in permission
    assert permission.strip().endswith("return;")
    assert '.setAction("TEST").putExtra("test_id",id)' in start
    assert 'monitorVoiceTest(id,' in start
    request=voice.split('"TEST".equals(intent.getAction())',1)[1].split("\n  }",1)[0]
    assert 'String requested=intent.getStringExtra("test_id")' in request
    assert 'pending=startup.pending()' in request and 'pending.kind()!=VoiceTransportPolicy.Startup.Kind.TEST' in request
    assert 'if(!requested.equals(testRequestId))' in request
    assert request.index('testRequestId=requested;') < request.index('enqueueVoiceStartup(VoiceTransportPolicy.Startup.Kind.TEST,requested)')
    finish=voice.split("void completeVoiceStartup(",1)[1].split("\n  }",1)[0]
    assert 'startup.finish(exact,speakerInitializationFinished,speakerReady,' in finish
    assert 'Outcome.STALE||outcome==VoiceTransportPolicy.Startup.Outcome.WAIT)return;' in finish
    assert finish.index('Outcome.SPEAKER_FAILED') < finish.index('testReceipt(exact.testId(),"failed",') < finish.index('}else localVoiceTest(exact.testId())')
    test=voice.split("void localVoiceTest(String id){",1)[1].split("\n  }",1)[0]
    assert '!id.equals(testRequestId)' in test
    assert '!testOpen' in test and 'admitQuestion(prompt,locale,id)' in test and 'speakNow(prompt,locale,id)' in test
    ordinary=voice.split("JSONObject ask(String text,String locale,String requestId)",1)[1].split("\n  }",1)[0]
    assert ordinary.index('requestId.matches(PHONE_TEST_ID)') < ordinary.index('throw new IllegalArgumentException') < ordinary.index('return admitQuestion(text,locale,requestId)')
    assert 'requested.matches(PHONE_TEST_ID)' in request and '!testOpen' in request
    assert 'testOpen=true;testReceipt(requested,"initializing","")' in request
    assert 'SpeechRecognizer.createOnDeviceSpeechRecognizer' in voice
    monitor=activity.split("private void monitorVoiceTest(",1)[1].split("\n  }",1)[0]
    assert 'optJSONObject("local_test_receipt")' in monitor
    unmatched=monitor.split('if(report==null||!id.equals(report.optString("id"))){',1)[1].split("\n          }",1)[0]
    assert "monitorVoiceTest(id,until)" in unmatched and unmatched.strip().endswith("return;")
    assert '"answered".equals(phase)' in monitor and '"interrupted".equals(phase)' in monitor

def test_chatgpt_is_the_operator_and_android_does_not_start_local_cycles():
    activity=java("MainActivity.java")
    agent=java("AgentService.java")
    native=java("AndroidMcp.java")
    assert '"Continuous development cycle status"' in activity
    assert '"Run two-turn phone cycle test"' not in activity
    assert 'this::startPhoneCycleTest' not in activity
    cycle=(ROOT/"android/app/src/main/java/com/asterion/control/ContinuationCycle.java").read_text(encoding="utf-8")
    assert 'if(!state.optBoolean("active",false)||"paused".equals(state.optString("state")))' in cycle
    assert 'if(!ledger.status().optBoolean("enabled",false))return status();' in cycle
    assert 'if("acknowledged".equals(current))' in cycle
    assert 'Run two-turn phone cycle test' not in activity
    assert 'control_phone_continuation_queue' in native
    assert 'control_phone_continuation_dispatch' in native
    assert 'control_phone_continuation_ack' in native

def test_mobile_data_is_allowed_but_requires_real_authorization():
    bridge=java("PhoneGitBridge.java")
    transport=java("TransportConnectivity.java")
    assert "TRANSPORT_CELLULAR" in transport
    assert "TRANSPORT_VPN" in transport
    assert 'if(!enabled(owner)||busy)return;' in bridge
    assert 'Missing private GitHub credential' in bridge

def test_release_is_a_real_optimized_owner_signed_apk():
    gradle=(ROOT/"android/app/build.gradle").read_text()
    workflow=(ROOT/".github/workflows/android-continuation-branch.yml").read_text()
    import re
    code=int(re.search(r"versionCode\s+(\d+)",gradle).group(1))
    version=tuple(map(int,re.search(r"versionName\s+'(\d+)\.(\d+)\.(\d+)'",gradle).groups()))
    assert code==version[0]*10000+version[1]*100+version[2] and code>=912
    assert "debuggable false" in gradle
    assert "minifyEnabled true" in gradle
    assert "signingConfig signingConfigs.ownerRelease" in gradle
    assert ":app:assembleRelease" in workflow
    assert "Asterion-Control-v0.9.12-release.apk" in workflow
