"""Regression guards for ChatGPT-owned execution and Android speech fallback.
Actual speaker, microphone and cellular acceptance requires device evidence.
"""
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"
def read(name):return (SRC/name).read_text(encoding="utf-8")

def test_speaker_test_uses_offline_then_system_recognizer():
    voice=read("VoiceDialogueService.java")
    assert 'SpeechRecognizer.createOnDeviceSpeechRecognizer(this)' in voice
    assert 'SpeechRecognizer.createSpeechRecognizer(this)' in voice
    assert 'SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE' in voice
    assert 'beginRecognition(locale,id,false)' in voice
    assert 'recognizer_backend' in voice
    assert 'speakerPlaybackCompleted=true' in voice
    assert 'speakNow(prompt,locale,id)' in voice

def test_android_cycle_runner_is_disabled():
    main=read("MainActivity.java")
    agent=read("AgentService.java")
    mcp=read("AndroidMcp.java")
    assert 'Run two-turn phone cycle test' not in main
    assert 'Continuous development cycle status' in main
    assert 'ContinuationLedger.get(this).status()' in main
    cycle=(ROOT/"android/app/src/main/java/com/asterion/control/ContinuationCycle.java").read_text(encoding="utf-8")
    assert 'if(!state.optBoolean("active",false)||"paused".equals(state.optString("state")))' in cycle
    assert 'if(!ledger.status().optBoolean("enabled",false))return status();' in cycle
    assert 'if("acknowledged".equals(current))' in cycle
    assert 'controller","chatgpt"' in mcp
    assert 'control_phone_continuation_queue' in mcp

def test_voice_permission_denial_is_visible():
    main=read("MainActivity.java")
    assert 'Voice test blocked: Android microphone permission denied' in main
    assert 'runVoiceTestAfterPermission=false' in main
    assert 'Offline recognition available: ' in main
    assert 'r.optBoolean("speaker_active")?"Playing"' in main
    assert 'r.optBoolean("speaker_finished")?"Completed"' in main

def test_native_mcp_reports_real_package_version():
    mcp=read("AndroidMcp.java")
    assert 'getPackageInfo(owner.getPackageName(),0).versionName' in mcp
    assert '.put("version","0.9.2")' not in mcp


def test_multilingual_speech_uses_same_engine_and_preserves_encrypted_pending_locale():
    voice=read("VoiceDialogueService.java")
    assert 'beginRecognition(VoiceLanguageSettings.locale(this),id,offline)' in voice
    assert 'VoiceReplyPolicy.canonicalLocale(locale)' in voice
    assert 'retainOwnerSpeech(parsed.command,admittedRoute,"recognized_ambient_wake")' in voice
    assert 'PendingVoiceStore.save(this,spoken,language,route)' in voice
    assert 'pendingSpeechLocale=PendingVoiceStore.restoreLocale(this)' in voice
    assert 'sayOnly(spoken,responseLocale)' in voice
    assert 'nativeAssistant.submit(this,spoken,responseLocale' in voice
    store=read("PendingVoiceStore.java")
    assert 'cipher.updateAAD(authenticatedContext(language,route,created))' in store
    assert 'cipher.updateAAD(authenticatedContext(restoreLocale(context),route,created))' in store
    assert 'session.sendVoice(context,text,locale)' in read("VoiceNativeAssistant.java")
    assert 'This is a spoken turn recognized in ' in read("OnDeviceLlm.java")
    assistant=read("AssistantActivity.java")
    assert 'final String language=VoiceLanguageSettings.locale(this)' in assistant
    assert 'RecognizerIntent.EXTRA_LANGUAGE,language' in assistant
    assert 'draftVersion,language,false' in assistant and 'draftVersion,language,true' in assistant
