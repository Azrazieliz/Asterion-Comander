"""Durable input acknowledgements are not verified effects."""
import pytest
from asterion_remote import session_journal as journal

@pytest.fixture(autouse=True)
def isolated_receipts(tmp_path,monkeypatch):
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))

def running(ident="a"*32,steps=6):
    journal.reserve(ident,"phone",steps)
    journal.progress(ident,state="running")
    return ident

def test_acknowledgement_and_exact_postcondition_are_distinct():
    key=running()
    journal.reserve_input(key,0,"phone",2)
    assert journal.input_references(key)[0]["state"]=="dispatching"
    with pytest.raises(ValueError):journal.reserve_input(key,0,"phone",2)
    journal.record_input_outcome(key,0,"acknowledged")
    assert journal.input_references(key)[0]["state"]=="acknowledged"
    assert journal.verify_input_postcondition(key,1)==0
    assert journal.verify_input_postcondition(key,2)==1
    assert journal.input_references(key)[0]["state"]=="verified"
    with pytest.raises(ValueError):journal.record_input_outcome(key,0,"outcome_unknown")

def test_crash_retains_uncertain_reservation_and_unverified_ack(monkeypatch):
    key=running()
    journal.reserve_input(key,0,"phone",2)
    journal.record_input_outcome(key,0,"acknowledged")
    journal.reserve_input(key,3,"phone",5)
    monkeypatch.setattr(journal,"_EPOCH","new-worker")
    assert journal.get(key)["state"]=="outcome_unknown"
    assert [r["state"] for r in journal.input_references(key)]==["acknowledged","outcome_unknown"]
    assert journal.verify_input_postcondition(key,2)==0
    with pytest.raises(ValueError):journal.reserve_input(key,3,"phone",5)

def test_cancelled_session_does_not_claim_rollback():
    key=running()
    journal.reserve_input(key,0,"phone",2)
    journal.record_input_outcome(key,0,"acknowledged")
    journal.progress(key,state="cancelled",current_step=1)
    assert journal.input_references(key)[0]["state"]=="acknowledged"
    with pytest.raises(ValueError):journal.reserve_input(key,1,"phone",3)

def test_invalid_or_unadmitted_reservation_denied():
    key=running(steps=2)
    with pytest.raises(ValueError):journal.reserve_input(key,2,"phone")
    with pytest.raises(ValueError):journal.reserve_input(key,0,"phone",2)
    with pytest.raises(ValueError):journal.reserve_input(key,0,"pc",1)
    with pytest.raises(ValueError):journal.reserve_input("b"*32,0,"phone")
    assert journal.input_references(key)==[]
