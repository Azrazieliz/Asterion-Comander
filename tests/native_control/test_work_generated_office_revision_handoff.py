"""Check only the owner-visible handoff to existing exact Office machinery."""
from pathlib import Path
JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_generated_office_work_attaches_to_same_isolated_revision_engine():
    activity=(JAVA/"ControlCognitionActivity.java").read_text()
    flow=activity[activity.index('    private static boolean generatedOfficeReviewAvailable('):activity.index('    private void browseGeneratedSystem(')]
    assert '"Analyze or revise generated Office file…"' in activity
    assert 'AssistantNativeOfficePublication.fromResult(reopened,objective)' in flow
    assert 'objective=request.optString("text","")' in flow and 'objective.isBlank()' in flow
    assert 'selected.exactResult(ControlCognitiveTasks.requestSha256(result))' in flow
    assert 'currentRuntime.reviewGeneratedWorkSnapshot(owner.id(),owner.exactResultDigest(),project,conversation)' in flow
    assert 'currentRuntime.generatedWorkSnapshotCurrent(owner.id(),owner.exactResultDigest(),project,conversation)' in flow
    assert 'choice.receiptDigest().equals(AssistantNativeOfficePublication.receipt(publication))' in flow
    assert 'AssistantNativeOfficePublication.selected(publication,choice)' in flow
    assert 'choice.sha256().equals(artifact.digest())' in flow and 'choice.mime().equals(artifact.mime)' in flow
    assert 'officeRevisionPanel().startGenerated(artifact,choice.sha256(),current)' in flow
    assert 'setItems(labels,' in flow and 'evidenceDialogs.containsValue(sheet)' in flow
    guard=flow[flow.index('BooleanSupplier current='):flow.index('reads.execute(')]
    assert 'started' not in guard and 'owner.current(state)' not in guard # exact durable source across output picker
    assert 'startActivityForResult' not in flow and 'runtime.execute(' not in flow and 'submit(' not in flow
    panel=(JAVA/"ControlOfficeRevisionPanel.java").read_text()
    assert 'generatedCurrent=current' in panel and 'sha.equals(NexusLibraryProtocol.hash(raw))' in panel
    assert 'ControlPrivateLabSkill.portableLocalDestination' in panel and 'NexusVerifiedStream.verify' in panel
