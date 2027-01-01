"""Verify low-latency remote PC text input contract without typing into owner apps."""
import ctypes
import os
import sys
import pytest

from asterion_remote import windows_text_input as native


def test_powershell_switches_are_not_keyboard_layout_transformed():
    command = 'SCHTASKS /RUN /TN "ASTERION CONTROL SELFHEALING WORKER"'
    assert native._utf16_units(command) == [ord(x) for x in command]
    assert native._utf16_units("/Run /TN") != native._utf16_units(":rUN :tn")


def test_multiline_unicode_supplementary_surrogates_are_preserved():
    command = "First line\nFrench: é à ç\n日本語 😀"
    raw = command.encode("utf-16-le")
    expected = [raw[i] | (raw[i + 1] << 8) for i in range(0, len(raw), 2)]
    assert native._utf16_units(command) == expected
    assert len(expected) > len(command)


def test_request_cap_128k_text():
    with pytest.raises(ValueError, match="131072"):
        native.insert_text("x" * (native.MAX_TEXT_CHARS + 1))


def test_empty_input_is_no_side_effect():
    outcome = native.insert_text("")
    assert outcome["submitted_utf16_units"] == 0
    assert outcome["target_state_verified"] is False


def test_keyboard_events_are_unicode_not_layout_virtual_keys():
    stroke = native._keyboard_event(ord("/"), False)
    release = native._keyboard_event(ord("/"), True)
    assert stroke.type == 1
    assert stroke.u.ki.wVk == 0
    assert stroke.u.ki.wScan == ord("/")
    assert stroke.u.ki.dwFlags == native.KEYEVENTF_UNICODE
    assert release.u.ki.dwFlags & native.KEYEVENTF_KEYUP


@pytest.mark.skipif(sys.platform != "win32", reason="Native INPUT alignment only on Windows")
def test_windows_sendinput_x64_abi_alignment():
    if ctypes.sizeof(ctypes.c_void_p) == 8:
        assert ctypes.sizeof(native._INPUT) == 40


def test_source_has_no_clipboard_replacement():
    from pathlib import Path
    source = (Path(__file__).resolve().parents[1] /
              "asterion_remote/windows_text_input.py").read_text("utf-8")
    assert "OpenClipboard(" not in source
    assert "SetClipboardData(" not in source

def test_insertion_does_not_dispatch_a_second_batch_to_new_windows_focus():
    original=(10,101,21,31)
    next_control=(10,102,21,31) # Same window/process, different focused editor.
    focus=[original]
    batches=[]
    def send(size,events,abi):
        batches.append([events[index].u.ki.wScan for index in range(0,size,2)])
        return size
    def lose_focus(delay):
        focus[0]=next_control
    units=native._utf16_units("x"*(native.MAX_BATCH_UNITS-1)+"😀tail")
    with pytest.raises(RuntimeError,match=r"focus changed after 95"):
        native._send_units(units,send,lambda:focus[0],pause=lose_focus)
    assert batches==[[ord("x")]*95]


def test_native_focus_must_exist_and_remain_current_through_os_submission():
    focus=[(10,101,21,31)]
    submitted=[]
    def send(size,events,abi):
        submitted.append(size);focus[0]=None;return size
    with pytest.raises(RuntimeError,match="outcome unknown"):
        native._send_units([ord("x")],send,lambda:focus[0])
    with pytest.raises(RuntimeError,match="nothing submitted"):
        native._send_units([ord("y")],send,lambda:None)
    assert submitted==[2]


def test_french_keyboard_punctuation_exact_unicode_events():
    text="! § @ # € à ç é œ « » —\nDeuxième ligne"
    units=native._utf16_units(text)
    assert units[0]==0x21 and units[2]==0xA7
    recorded=[]
    def send(size,events,abi):
        recorded.extend((events[i].u.ki.wVk,events[i].u.ki.wScan,events[i].u.ki.dwFlags)
                        for i in range(0,size,2))
        return size
    assert native._send_units(units,send,lambda:(10,20,30,40),pause=lambda _:None)==len(units)
    assert recorded==[(0,unit,native.KEYEVENTF_UNICODE) for unit in units]

def test_native_display_message_budget_admits_full_unicode_text():
    import json
    from asterion_remote.native_desktop_relay import MAX_COMMAND
    # JSON's escaped control characters are the worst case per UTF-16 unit.
    envelope={"type":"input","id":"a"*32,"frame_id":1,
              "payload":{"action":"type","monitor":1,"text":"\u0001"*native.MAX_TEXT_CHARS}}
    assert len(json.dumps(envelope).encode("utf-8"))<=MAX_COMMAND


def test_long_text_dispatch_stops_after_session_revocation():
    batches=[]
    authorized=True
    def send(size,events,abi):
        batches.append(size//2)
        return size
    def check():
        if not authorized:raise PermissionError("Session revoked")
    def revoke(delay):
        nonlocal authorized
        authorized=False
    with pytest.raises(RuntimeError,match=r"authority ended after 96 UTF-16"):
        native._send_batches([[ord("x")] * 200],send,lambda:(10,20,30,40),
                             pause=revoke,continue_authorized=check)
    assert batches==[96]


def test_revoked_authority_before_first_batch_has_no_side_effect():
    def check():
        raise PermissionError("Session revoked")
    with pytest.raises(RuntimeError,match=r"authority ended after 0 UTF-16"):
        native._send_batches([[ord("x")]],lambda *_:pytest.fail("Unexpected injection"),
                             lambda:(10,20,30,40),continue_authorized=check)
