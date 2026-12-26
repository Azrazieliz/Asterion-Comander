"""Generated runtime-law checks, not independently authored owner acceptance."""
import tempfile, pathlib
from .journal import Journal
from .application import PLAN, DEPENDENCIES, RETRY_FAILURES

def run():
    with tempfile.TemporaryDirectory() as d:
        path=pathlib.Path(d)/'law.sqlite';a=Journal(path,PLAN,DEPENDENCIES,retry_failures=RETRY_FAILURES);b=Journal(path,PLAN,DEPENDENCIES,retry_failures=RETRY_FAILURES)
        roots={k for k,v in DEPENDENCIES.items() if not v}
        # Journal scheduling and fencing laws use opaque values, not task
        # computations. Source/owner behavior must be assessed separately.
        job=a.submit({'law_only':True});done_before_fork=set();now=10
        for _ in range(len(DEPENDENCIES)):
            first=a.claim('one',1,now=now);assert first is not None
            assert set(DEPENDENCIES[first['stage']])<=done_before_fork
            second=b.claim('two',100,now=now)
            if second is not None: break
            assert a.complete(first,{'law_only':True},now=now)
            done_before_fork.add(first['stage']);now+=1
        assert second is not None and second['stage']!=first['stage']
        assert set(DEPENDENCIES[second['stage']])<=done_before_fork
        now+=2
        reclaim=b.claim('recovered',100,now=now)
        # Other fresh roots may be claimed first; continue to the expired one.
        while reclaim is not None and reclaim['stage']!=first['stage']:
            assert b.complete(reclaim,{'law_only':True},now=now);reclaim=b.claim('recovered',100,now=now)
        assert reclaim is not None and reclaim['fence']>first['fence']
        assert not a.complete(first,{'bad':'stale'},now=now)
        assert b.complete(reclaim,{'law_only':True},now=now)
        assert a.cancel(job)
        assert not b.complete(second,{'bad':'cancelled'},now=now)
        assert a.status(job)['job']['state']=='cancelled'
        # Fresh process sees committed cancellations and independent job graph.
        reopened=Journal(path,PLAN,DEPENDENCIES,retry_failures=RETRY_FAILURES)
        assert reopened.status(job)['job']['state']=='cancelled'
        job2=reopened.submit({'law_only':True});done=set()
        for n in range(len(DEPENDENCIES)):
            token=reopened.claim('law',100,now=now+100+n)
            assert token is not None and token['job']==job2 and set(DEPENDENCIES[token['stage']])<=done
            assert reopened.complete(token,{'law_only':True},now=now+100+n);done.add(token['stage'])
        assert reopened.status(job2)['job']['state']=='completed'
        return {'generatedRuntimeLawsMatched':True,'independentOriginalOwnerBehaviorEstablished':False}
if __name__=='__main__': print(run())
