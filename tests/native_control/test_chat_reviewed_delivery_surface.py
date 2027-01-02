'''Reviewed sources preserve the actual native response and host provenance separately.'''
from pathlib import Path
import shutil
import subprocess
import pytest


def test_reviewed_delivery_surface(tmp_path):
    base=Path(__file__).resolve().parents[2]/'android/app/src/main/java/com/asterion/control'
    outcome=(base/'ControlObjectiveOutcome.java').read_text()
    presentation=(base/'ControlCognitivePresentation.java').read_text()
    session=(base/'AssistantSession.java').read_text()
    conversation=(base/'AssistantConversation.java').read_text()
    memory=(base/'ControlAssistantMemory.java').read_text()
    activity=(base/'AssistantActivity.java').read_text()
    view=outcome[outcome.index('    record View('):outcome.index('    private static View missing(')]
    communicator=outcome[outcome.index('    static boolean communicativeSurface('):outcome.index('    static boolean presentationCommunicative(')]
    reply=presentation[presentation.index('    record Reply('):presentation.index('    private static boolean fixedProfile(')]
    section=session[session.index('                        ControlCognitivePresentation.Reply shown=reply.forDelivery(stopped);',session.index('final long reviewedElapsed=')):session.index('                    return;',session.index('final long reviewedElapsed='))]
    assert 'ControlReviewedDeliverySurface.project(shown,stopped,' in section
    assert 'target.update(generation,answer,deliveryState)' in section
    assert 'response.nativeReviewedEvidenceNote=projection.sourceDetails()' in section
    assert 'response.nativeDeliveryWarning=projection.warning()' in section
    assert 'projection.exactNativeSpeech(shown,nativeSpeechText)' in section
    assert 'answer+=' not in section
    assert 'if(incompleteRetrieval)deliveryWarning+=' in section
    assert 'if(incompleteWorkRecall.get())deliveryWarning+=' in section
    assert 'status=stopped?"Stopped":projection.directMeasurement()' in section
    assert 'response.associateNativeOutcome(shown,answer)' in section
    assert 'if(!current){clearReviewedContext(target);target.update' in session
    assert 'entry.put("native_reviewed_evidence_note",m.nativeReviewedEvidenceNote)' in memory
    assert 'loaded.nativeReviewedEvidenceNote=notes' in memory
    assert 'last.nativeReviewedEvidenceNote=""' in conversation
    assert 'cloned.nativeReviewedEvidenceNote=m.nativeReviewedEvidenceNote' in conversation
    assert 'm.reviewedEvidence&&details.equals(m.nativeReviewedEvidenceNote)' in activity
    assert 'Historical host observations, not the native answer' in activity
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    harness=tmp_path/'ReviewedDeliveryHost.java'
    harness.write_text('''
package com.asterion.control;
class ControlObjectiveOutcome {
'''+view+communicator+'''
}
class ControlCognitivePresentation {
'''+reply+'''
}
class ReviewedDeliveryHost {
    static ControlObjectiveOutcome.View outcome(String processing,String state,String fulfillment,String effect,
        boolean meaningful,boolean complete,boolean valid){
        return new ControlObjectiveOutcome.View(true,valid,processing,state,fulfillment,effect,"unqualified",
            meaningful,complete,false,false,false,false,2,complete?2:1,"");
    }
    static void expect(boolean v){if(!v)throw new AssertionError();}
    public static void main(String[] args){
        String exact="Le document établit une relation conditionnelle.";
        String host="Reviewed evidence: one source.\\nOriginal passage UTF-16 [2,17).";
        String warnings="Project memory retrieval was incomplete this turn.";
        var full=new ControlCognitivePresentation.Reply(exact,"completed",
            outcome("answered","meaningful","complete","none",true,true,true),false);
        var p=ControlReviewedDeliverySurface.project(full,false,false,"",host,warnings);
        expect(p.text().equals(exact)&&p.state().equals("completed")&&p.sourceDetails().equals(host)&&p.warning().equals(warnings));
        expect(p.exactNativeSpeech(full,exact)&&!p.exactNativeSpeech(full,exact+" extra"));
        var partial=new ControlCognitivePresentation.Reply(exact,"unresolved",
            outcome("answered","partial","partial","none",false,false,true),false);
        p=ControlReviewedDeliverySurface.project(partial,false,false,"conditional observation",host,warnings);
        expect(p.text().equals(exact)&&p.state().equals("unresolved")&&p.exactNativeSpeech(partial,exact)&&!partial.objectiveComplete());
        var invalid=new ControlCognitivePresentation.Reply("could not verify","unresolved",
            outcome("unresolved","none","unresolved","none",false,false,false),false);
        p=ControlReviewedDeliverySurface.project(invalid,false,false,"measurement not established",host,warnings);
        expect(p.state().equals("unresolved")&&!p.directMeasurement()&&!p.exactNativeSpeech(invalid,p.text()));
        var suspension=new ControlCognitivePresentation.Reply("pending","suspended",
            outcome("suspended","partial","in-progress","none",false,false,true),false);
        p=ControlReviewedDeliverySurface.project(suspension,false,false,"",host,warnings);
        expect(p.state().equals("suspended")&&!p.exactNativeSpeech(suspension,p.text()));
        var proposal=new ControlCognitivePresentation.Reply("review exact action","unresolved",
            outcome("awaiting-action","partial","awaiting-action","planned",false,false,true),true);
        p=ControlReviewedDeliverySurface.project(proposal,false,true,"pixel colour",host,warnings);
        expect(p.text().equals(proposal.text())&&p.state().equals("unresolved")&&!p.directMeasurement()&&!p.exactNativeSpeech(proposal,p.text()));
        p=ControlReviewedDeliverySurface.project(partial,true,true,"pixel colour",host,warnings);
        expect(p.state().equals("cancelled")&&p.sourceDetails().isEmpty()&&p.warning().isEmpty()&&!p.directMeasurement());
        p=ControlReviewedDeliverySurface.project(invalid,false,true,"",host,warnings);
        expect(p.state().equals("unresolved")&&!p.directMeasurement());
        // Independently complete exact original pixel measurement retains its
        // earlier specialist result; do not pretend its wording is learned native speech.
        p=ControlReviewedDeliverySurface.project(invalid,false,true,"Pixel (2, 1) is #00AAFF",host,warnings);
        expect(p.state().equals("completed")&&p.directMeasurement()&&p.text().equals("Pixel (2, 1) is #00AAFF")&&p.sourceDetails().equals(host)&&!p.exactNativeSpeech(invalid,p.text()));
        System.out.println("actual reviewed delivery projection and original communicative state contracts passed");
    }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(harness),str(base/'ControlReviewedDeliverySurface.java')],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.ReviewedDeliveryHost'],check=True)
