"""Independent supplied original history checks. Execute explicitly in a local
sandbox. Expected outcomes are not read by the application runtime."""
import json
import tempfile
from pathlib import Path
from event_journal import EventJournal

def main():
    document=json.loads(Path(__file__).with_name("independent_event_journal_acceptance.json").read_text())
    binding=document["actualOriginalPublicRoleBinding"]
    for case_number,case in enumerate(document["actualIndependentHistories"]):
        source=case["input"]
        context={key:source[key] for key in binding["actualOriginalContextRoles"]}
        initial=source[binding["actualOriginalInitialStateRole"]]
        events=source[binding["actualOriginalEventInputRole"]]
        history=[] if binding["actualOriginalStateHistoryExcludesInitialState"] else [initial]
        with tempfile.TemporaryDirectory() as work:
            database=Path(work)/"journal.sqlite"
            journal=EventJournal(database)
            session=f"independent-history-{case_number}"
            journal.initialize(session,{"value":initial,"index":0,"prefix":[],"context":context})
            for index,event in enumerate(events):
                identity=f"event-{index}"
                sequence=journal.submit(session,identity,event)
                # Reopen between every independently authored event and its
                # processing, then again before observing committed state.
                journal=EventJournal(database)
                outcome=journal.process_one(session)
                assert outcome["phase"]=="completed", outcome
                history.append(outcome["result"])
                journal=EventJournal(database)
                snapshot=journal.snapshot(session)
                assert snapshot["state"]["value"]==history[-1]
                assert snapshot["version"]==index+1
                assert journal.submit(session,identity,event)==sequence
                assert journal.process_one(session) is None
            final=journal.snapshot(session)["state"]["value"]
            actual={key:final if mode=="state" else final[mode.split(":",1)[1]] if mode.startswith("state-field:") else history for key,mode in binding["actualOriginalOutputRoleProjection"].items()}
            assert actual==case["expected"], {"case":case_number,"actual":actual}
if __name__=="__main__":
    main()
