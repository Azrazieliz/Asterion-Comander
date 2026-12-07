"""Real-time native Control stream and user-only voice lifecycle regression tests."""
from pathlib import Path
from asterion_remote.live_stream import _take_mjpeg_frame
from asterion_remote import native_routes

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/'android/app/src/main/java/com/asterion/control'

def test_mjpeg_frames_reassemble_across_boundary():
    jpeg=b'\xff\xd8hello\xff\xd9'
    piece=b'--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: 9\r\n\r\n'+jpeg+b'\r\n'
    buffer=bytearray()
    for part in (piece[:10],piece[10:45],piece[45:]):buffer.extend(part)
    assert _take_mjpeg_frame(buffer)==jpeg
    assert _take_mjpeg_frame(buffer) is None

def test_consent_and_fresh_frame_rate_contract():
    voice=(SRC/'VoiceDialogueService.java').read_text()
    agent=(SRC/'AgentService.java').read_text()
    perf=(SRC/'PerformanceManager.java').read_text()
    assert 'MainActivity.foregroundActivity()==null' in voice
    assert 'Manifest.permission.RECORD_AUDIO' in voice
    assert '"/voice/enable"' in agent and '"/voice/stop"' in agent
    assert 'Thread.sleep(125)' not in agent
    capture=(SRC/'CaptureService.java').read_text()
    # Frame identity now replaces separate wall-clock timestamps; freshness
    # uses monotonic elapsed time and the same immutable byte snapshot.
    assert 'CaptureService.Frame lastSent=null' in agent
    assert 'CaptureService.currentFrame(5000L)' in agent
    assert 'if(frame!=lastSent)' in agent and 'lastSent=frame' in agent
    assert 'out.write(frame.jpeg)' in agent
    assert 'frame.fresh(android.os.SystemClock.elapsedRealtime(),maxAgeMs)' in capture
    # Capture now borrows reusable native buffers. The same complete
    # consent/owner/reader/session identity guard must protect both the
    # borrow and the subsequent publication under FRAME_LOCK.
    guard=capture.split('private boolean currentReader(MediaProjection session,ImageReader source){',1)[1].split('}',1)[0]
    assert 'return active&&captureOwner==this&&reader==source&&projection==session;' in guard
    borrow=capture.index('raw=sparePixels;sparePixels=null;')
    publish=capture.index('published=frame;latest=frame.jpeg;')
    before_borrow=capture.rfind('synchronized(FRAME_LOCK){',0,borrow)
    before_publish=capture.rfind('synchronized(FRAME_LOCK){',0,publish)
    assert 'if(!currentReader(session,r))return;' in capture[before_borrow:borrow]
    assert 'if(!currentReader(session,r))return;' in capture[before_publish:publish]
    assert before_borrow<borrow<before_publish<publish
    policy=(SRC/'PerformancePolicy.java').read_text()
    assert 'int interval=65,quality=62;long observation=3000;' in policy
    assert 'PerformancePolicy.Budget budget=governor.update' in perf
    assert 'tune(budget.interval,budget.quality,budget.observation,mode,budget.reason)' in perf
    assert 'totalEncodeMillis+=lastEncodeDurationMs' in capture
    assert callable(native_routes.phone_voice_enable)
    assert callable(native_routes.phone_voice_stop)
