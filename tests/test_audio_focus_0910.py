"""Music-safe Android audio contract, replacing the obsolete exclusive-focus expectation."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAIN = (ROOT / "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()
VOICE = (ROOT / "android/app/src/main/java/com/asterion/control/VoiceDialogueService.java").read_text()
RESTORE = (ROOT / "android/app/src/main/java/com/asterion/control/RestoreReceiver.java").read_text()

def test_voice_never_seizes_exclusive_media_audio_focus():
    assert "requestAudioFocus(" not in VOICE
    assert "AUDIOFOCUS_GAIN_TRANSIENT_EXCLUSIVE" not in VOICE
    assert "dispatchMediaKeyEvent" not in VOICE
    assert "preserve music/media playback" in VOICE.lower()

def test_mic_remains_opt_in_after_legacy_upgrade():
    assert 'MUSIC_SAFE_MIGRATION_PREF="voice_music_safe_migrated_v923"' in VOICE
    assert ".putBoolean(ALWAYS_ON_PREF,false)" in VOICE
    assert ".putBoolean(MUSIC_SAFE_MIGRATION_PREF,true)" in VOICE
    assert ".getBoolean(ALWAYS_ON_PREF,false)" in VOICE
    assert "VoiceDialogueService.migrateMusicSafePreferences(this);" in MAIN
    assert "VoiceDialogueService.migrateMusicSafePreferences(context);" in RESTORE
    # Opening the Control UI must never opt in to ambient recording by itself.
    resume = MAIN.split("@Override protected void onResume()", 1)[1].split("@Override public void onRequestPermissionsResult", 1)[0]
    assert ".putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,true)" not in resume
    assert "ensureOwnerRequestedAlwaysOn(this)" in resume

def test_unrequested_sticky_restart_does_not_capture_microphone():
    assert 'if(intent==null && !getSharedPreferences("voice_style",MODE_PRIVATE)' in VOICE
    assert "stopSelf();return START_NOT_STICKY;" in VOICE
    assert "startListening(request)" in VOICE  # manual opt-in still works

def test_manual_talk_and_wake_pause_are_separate_owner_intents():
    manual = MAIN.split("private void startManualTalk()", 1)[1].split("private void startVoiceQuestions()", 1)[0]
    assert 'setAction("TALK")' in manual
    assert "startVoiceQuestions()" not in manual
    startup = VOICE.split("static void ensureOwnerRequestedAlwaysOn", 1)[1].split("private void keepCpuForExchange", 1)[0]
    assert "!wakeRequested(owner)||wakePaused(owner)" in startup
    # Bound this check to the method, not the name of a later method.
    # Explicit removal of a reviewed voice record is a separate owner action.
    wake_pause = VOICE.split("JSONObject setWakePausedFromOwner(", 1)[1].split("\n  }", 1)[0]
    assert "!paused&&checkSelfPermission(Manifest.permission.RECORD_AUDIO)!=PackageManager.PERMISSION_GRANTED" in wake_pause
    # Pause must take effect even if disk writes fail. Only Resume waits
    # for persistence. The host fixture exercises both directions and retry.
    before, after = wake_pause.split(".putBoolean(OWNER_WAKE_PAUSED_PREF,paused).commit()", 1)
    assert before.index("if(paused){") < before.index("audioPausedByOwner=true;") < before.index("cancelAmbient();stopAmbientWake();")
    assert "wakePauseSaveUnconfirmed=!saved&&audioPausedByOwner;" in after
    blocked, resume = after.split("if(!paused){", 1)
    assert blocked.index("if(!saved){") < blocked.index("throw new IllegalStateException")
    for action in ("audioPausedByOwner=false;", "updateAmbientWake(", "scheduleAmbient("):
        assert action not in before + blocked
    assert resume.index("audioPausedByOwner=false;") < resume.index("if(wakeMayStart())scheduleAmbient(")
    for forbidden in ("closeRecognizer", "pendingOwnerSpeech=", "removeReviewedRecord", "stopPlayback",
                      "requestAudioStop", "retireAudio", "interruptAudioFromOwner"):
        assert forbidden not in wake_pause
    cancel = VOICE.split("void cancelAmbient(){", 1)[1].split("\n  }", 1)[0]
    ambient_only = cancel.split("if(ambientCapture){", 1)[1].split("\n    }", 1)[0]
    assert cancel.count("closeRecognizer(") == 1 and "closeRecognizer(true);" in ambient_only
