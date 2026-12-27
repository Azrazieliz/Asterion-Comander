"""Independent original fake-transport dataflow and generated runtime laws.
No external network access; credential values are never required for these cases.
"""
import tempfile, pathlib
from service_graph_runtime import PLAN,STAGES,Journal

def run():
    cases=PLAN.get('actualIndependentSourceGraphDataflowEvaluation',[])
    results=[]
    for case in cases:
        with tempfile.TemporaryDirectory() as folder:
            path=pathlib.Path(folder)/'law.sqlite';j=Journal(path);ident=j.submit(case['originalRequestInput'])
            for i,held in enumerate(case['actualReadStages']):
                stage=held['stage'];now=100+i*200
                assert j.claim('unapproved',now=now) is None
                prepared=j.prepare(ident,stage)
                assert prepared['review']['exactRequest']['method']==held['expectedRequest']['method']
                assert prepared['review']['exactRequest']['url']==held['expectedRequest']['url']
                try:j.approve(ident,stage,'wrong-digest');raise AssertionError('wrong approval accepted')
                except ValueError:pass
                assert j.approve(ident,stage,prepared['approvalDigest'])
                token=j.claim('worker-one',now=now);assert token['stage']==stage
                if i==0:
                    reopened=Journal(path);assert reopened.claim('recovery',now=now+100) is None
                    assert not j.receive(token,held['originalServiceResponse'],now=now+100)
                    renewed=reopened.prepare(ident,stage);assert renewed['approvalDigest']!=prepared['approvalDigest']
                    assert reopened.approve(ident,stage,renewed['approvalDigest']);token=reopened.claim('recovery',now=now+100)
                    assert reopened.receive(token,held['originalServiceResponse'],now=now+101);j=reopened
                else:assert j.receive(token,held['originalServiceResponse'],now=now+1)
            assert j.finish(ident)==case['expectedOutput'];assert j.status(ident)['state']=='completed';results.append(True)
        if not case['actualReadStages']:continue
        with tempfile.TemporaryDirectory() as folder:
            j=Journal(pathlib.Path(folder)/'cancel.sqlite');ident=j.submit(case['originalRequestInput']);first=case['actualReadStages'][0]['stage'];review=j.prepare(ident,first);j.approve(ident,first,review['approvalDigest']);token=j.claim('cancelled-worker',now=100)
            assert j.cancel(ident);assert not j.receive(token,case['actualReadStages'][0]['originalServiceResponse'],now=101);assert j.status(ident)['state']=='cancelled'
    occurrence_replays=0
    for case in cases:
        held=case['actualReadStages'];occurrences=[r for r in held if 'actualOriginalOccurrenceOrdinal' in r]
        if len(occurrences)<2:continue
        with tempfile.TemporaryDirectory() as folder:
            j=Journal(pathlib.Path(folder)/'occurrences.sqlite');ident=j.submit(case['originalRequestInput'])
            for predecessor in [r for r in held if 'actualOriginalOccurrenceOrdinal' not in r]:
                review=j.prepare(ident,predecessor['stage']);j.approve(ident,predecessor['stage'],review['approvalDigest'])
                token=j.claim('collection-source',now=100);assert j.receive(token,predecessor['originalServiceResponse'],now=101)
            # Each original mapped layer is independently concurrent. The
            # downstream layer becomes available only after the preceding
            # layer's complete ordered gather, including across restart.
            groups={}
            for occurrence in occurrences:groups.setdefault(occurrence['actualOriginalSourceOccurrenceGroup'],[]).append(occurrence)
            for group,group_occurrences in groups.items():
                for occurrence in group_occurrences:
                    review=j.prepare(ident,occurrence['stage'])
                    assert review['review']['exactRequest']['url']==occurrence['expectedRequest']['url']
                    j.approve(ident,occurrence['stage'],review['approvalDigest'])
                tokens=[]
                for ordinal in range(len(group_occurrences)):
                    token=j.claim('occurrence-worker-'+str(ordinal),now=200);assert token;tokens.append(token)
                by_id={r['stage']:r for r in group_occurrences};j.db.close();j=Journal(pathlib.Path(folder)/'occurrences.sqlite')
                for token in reversed(tokens):assert j.receive(token,by_id[token['stage']]['originalServiceResponse'],now=201)
            assert j.finish(ident)==case['expectedOutput'];occurrence_replays+=1;j.db.close()
    return {'actualIndependentlyAuthoredOutOfOrderOccurrenceReplays':occurrence_replays,'authoredFakeTransportCasesMatched':len(results),'generatedRuntimeLawsMatched':len(results)>0,'actualExternalNetworkExecuted':False,'actualIndependentHostExecutionEstablished':False}
if __name__=='__main__':print(run())
