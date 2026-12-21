"""Regression tests for Asterion Control's dirty-receipt recovery guardrail."""
import json
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from asterion_remote import github_bridge_git as bridge


def git(root, *args):
    done=subprocess.run(['git',*args],cwd=root,text=True,capture_output=True,check=False,timeout=20)
    if done.returncode:
        raise AssertionError(f"git {args!r}: {done.stderr or done.stdout}")
    return done.stdout.strip()


class DirtyReceiptRecoveryTest(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.base=Path(self.temp.name)
        self.bare=self.base/'origin.git'
        git(self.base,'init','--bare','--initial-branch=main',str(self.bare))
        self.publisher=self.base/'publisher'
        git(self.base,'clone',str(self.bare),str(self.publisher))
        git(self.publisher,'config','user.email','test@example.invalid')
        git(self.publisher,'config','user.name','Test publisher')
        (self.publisher/'results').mkdir()
        (self.publisher/'results'/'test-job.json').write_text(
            json.dumps({'id':'test-job','ok':True,'status':'accepted'}))
        (self.publisher/'notes.txt').write_text('unchanged')
        git(self.publisher,'add','.')
        git(self.publisher,'commit','-m','Initial accepted receipt')
        git(self.publisher,'push','-u','origin','main')
        self.worker=self.base/'worker'
        git(self.base,'clone',str(self.bare),str(self.worker))
        git(self.worker,'config','user.name','Control')
        git(self.worker,'config','user.email','control@example.invalid')

    def test_dirty_receipt_recovered_and_published_without_losing_new_commands(self):
        receipt=self.worker/'results'/'test-job.json'
        complete={'id':'test-job','ok':True,'status':'complete','result':{'exit_code':0}}
        receipt.write_text(json.dumps(complete))
        # Simulate another writer pushing work while the local result is dirty.
        (self.publisher/'commands'/'active').mkdir(parents=True)
        (self.publisher/'commands'/'active'/'new-job.json').write_text('{"id":"new-job","op":"pc_status","params":{}}')
        git(self.publisher,'add','.')
        git(self.publisher,'commit','-m','Other writer command')
        git(self.publisher,'push')
        with patch.object(bridge,'ROOT',self.worker):
            bridge.sync_remote()
        self.assertEqual(json.loads(receipt.read_text()),complete)
        self.assertEqual(git(self.worker,'status','--porcelain'),'')
        self.assertTrue((self.worker/'commands'/'active'/'new-job.json').exists())
        self.assertFalse((self.base/'receipt-recovery').exists())
        git(self.publisher,'pull','--ff-only')
        self.assertEqual(json.loads((self.publisher/'results'/'test-job.json').read_text()),complete)

    def test_recover_unpublished_single_tracked_modification_keeps_status_columns(self):
        """A lone ' M results/job.json' must not lose its first path character.

        Regresses the porcelain .strip() bug which stranded finished receipts
        when an otherwise healthy worker tried to publish after an outage.
        """
        receipt=self.worker/'results'/'test-job.json'
        complete={'id':'test-job','ok':True,'status':'complete',
                  'result':{'exit_code':0}}
        receipt.write_text(json.dumps(complete),encoding='utf8')
        captured=[]
        with patch.object(bridge,'ROOT',self.worker), \
             patch.object(bridge,'publish',side_effect=lambda paths: captured.extend(paths)):
            count=bridge.recover_unpublished()
        self.assertEqual(count,1)
        self.assertEqual(captured,[Path('results/test-job.json')])
        self.assertEqual(json.loads(receipt.read_text('utf8')),complete)

    def test_untracked_incomplete_journal_is_preserved(self):
        pending=self.worker/'results'/'test-job.pending'
        pending.write_text('partial durable journal')
        with patch.object(bridge,'ROOT',self.worker):
            bridge.sync_remote()
        self.assertEqual(pending.read_text(),'partial durable journal')

    def test_unrelated_tracked_changes_remain_untouched(self):
        note=self.worker/'notes.txt'
        note.write_text('owner change')
        with patch.object(bridge,'ROOT',self.worker):
            with self.assertRaisesRegex(RuntimeError,'Unsafe local bridge change'):
                bridge.sync_remote()
        self.assertEqual(note.read_text(),'owner change')

    def test_invalid_result_is_not_reset_or_published(self):
        receipt=self.worker/'results'/'test-job.json'
        receipt.write_text('invalid-json')
        with patch.object(bridge,'ROOT',self.worker):
            with self.assertRaisesRegex(RuntimeError,'Invalid local result'):
                bridge.sync_remote()
        self.assertEqual(receipt.read_text(),'invalid-json')
        self.assertFalse((self.base/'receipt-recovery').exists())


    def test_rebase_works_without_global_or_local_git_identity(self):
        """A Windows service has no configured Git user but can rebase receipts."""
        import os
        receipt=self.worker/'results'/'test-job.json'
        receipt.write_text(json.dumps({'id':'test-job','ok':True,
            'status':'complete'}),encoding='utf8')
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Committed local receipt')
        git(self.worker,'config','--unset','user.name')
        git(self.worker,'config','--unset','user.email')
        (self.publisher/'commands'/'active').mkdir(parents=True)
        (self.publisher/'commands'/'active'/'remote-job.json').write_text(
            json.dumps({'id':'remote-job','op':'pc_status','params':{}}),encoding='utf8')
        git(self.publisher,'add','commands')
        git(self.publisher,'commit','-m','Concurrent Control command')
        git(self.publisher,'push')
        clean_global=self.base/'empty-global-git-config'
        clean_global.write_text('',encoding='utf8')
        with (patch.dict(os.environ,{'GIT_CONFIG_GLOBAL':str(clean_global),
                                    'GIT_CONFIG_NOSYSTEM':'1'}),
              patch.object(bridge,'ROOT',self.worker)):
            bridge.sync_remote()
        self.assertEqual(git(self.worker,'status','--porcelain'),'')
        self.assertTrue((self.worker/'commands'/'active'/'remote-job.json').exists())
        self.assertEqual(git(self.worker,'rev-list','--count','origin/main..HEAD'),'0')

    def test_interrupted_conflicting_rebase_recovers_commits_without_replaying(self):
        """A crashed Git rebase must not starve all subsequent Control commands."""
        receipt=self.worker/'results'/'test-job.json'
        receipt.write_text(json.dumps({'id':'test-job','ok':True,
            'status':'complete','result':{'exit_code':0}}),encoding='utf8')
        (self.worker/'results'/'worker-only.json').write_text(
            json.dumps({'id':'worker-only','ok':True,'status':'complete'}),encoding='utf8')
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Local durable Control receipts')
        original=git(self.worker,'rev-parse','HEAD')
        receipt_remote=self.publisher/'results'/'test-job.json'
        receipt_remote.write_text(json.dumps({'id':'test-job','ok':False,
            'status':'error','error':'already published'}),encoding='utf8')
        git(self.publisher,'add','results')
        git(self.publisher,'commit','-m','Competing receipt publication')
        git(self.publisher,'push')
        git(self.worker,'fetch','origin','main')
        attempt=subprocess.run(['git','rebase','origin/main'],cwd=self.worker,
            text=True,capture_output=True,check=False,timeout=20)
        self.assertNotEqual(attempt.returncode,0)
        self.assertTrue((self.worker/'.git'/'rebase-merge').exists())
        with patch.object(bridge,'ROOT',self.worker):
            bridge.sync_remote()
            bridge.sync_remote()
        self.assertFalse((self.worker/'.git'/'rebase-merge').exists())
        self.assertEqual(git(self.worker,'status','--porcelain'),'')
        self.assertEqual(git(self.worker,'rev-parse',
            'refs/asterion-recovery/aborted-'+original[:16]),original)
        self.assertEqual(json.loads(receipt.read_text('utf8'))['status'],'error')
        self.assertTrue((self.worker/'results'/'worker-only.json').exists())
        git(self.publisher,'pull','--ff-only')
        self.assertTrue((self.publisher/'results'/'worker-only.json').exists())
        self.assertEqual(json.loads(receipt_remote.read_text('utf8'))['status'],'error')


    def test_publish_with_concurrent_command_uses_safe_convergence(self):
        """Publishing a receipt must never start git rebase-merge."""
        result=self.worker/'results'/'fresh-local-result.json'
        result.write_text(json.dumps({'id':'fresh-local-result',
            'status':'complete','ok':True}),encoding='utf8')
        (self.publisher/'commands'/'active').mkdir(parents=True)
        (self.publisher/'commands'/'active'/'another-project.json').write_text(
            json.dumps({'id':'another-project','op':'pc_status','params':{}}),encoding='utf8')
        git(self.publisher,'add','commands')
        git(self.publisher,'commit','-m','Concurrent project command')
        git(self.publisher,'push')
        with patch.object(bridge,'ROOT',self.worker):
            bridge.publish([Path('results/fresh-local-result.json')])
        self.assertFalse((self.worker/'.git'/'rebase-merge').exists())
        self.assertEqual(git(self.worker,'status','--porcelain'),'')
        git(self.publisher,'pull','--ff-only')
        self.assertTrue((self.publisher/'results'/'fresh-local-result.json').exists())
        self.assertTrue((self.publisher/'commands'/'active'/'another-project.json').exists())

    def test_publish_competing_terminal_receipt_preserves_original_without_replay(self):
        """Overlapping command receipts must not hang publishing or replay jobs."""
        local=self.worker/'results'/'test-job.json'
        local.write_text(json.dumps({'id':'test-job','status':'complete',
            'ok':True,'result':{'exit_code':0}}),encoding='utf8')
        original=local.read_bytes()
        remote=self.publisher/'results'/'test-job.json'
        remote.write_text(json.dumps({'id':'test-job','status':'error',
            'ok':False,'error':'previously published terminal state'}),encoding='utf8')
        git(self.publisher,'add','results')
        git(self.publisher,'commit','-m','Concurrent final receipt')
        git(self.publisher,'push')
        with patch.object(bridge,'ROOT',self.worker):
            bridge.publish([Path('results/test-job.json')])
        self.assertFalse((self.worker/'.git'/'rebase-merge').exists())
        self.assertEqual(json.loads(local.read_text())['status'],'error')
        refs=git(self.worker,'for-each-ref','--format=%(refname)','refs/asterion-recovery/unpublished-*').splitlines()
        self.assertTrue(any(subprocess.run(['git','show',ref+':results/test-job.json'],
            cwd=self.worker,check=True,capture_output=True).stdout==original for ref in refs))
        self.assertFalse((self.base/'receipt-recovery').exists())
        self.assertEqual(git(self.worker,'status','--porcelain'),'')

    def test_normal_publish_is_fast_forward_without_recovery_copy(self):
        result=self.worker/'results'/'ordinary-receipt.json'
        result.write_text(json.dumps({'id':'ordinary-receipt','status':'complete','ok':True}))
        with patch.object(bridge,'ROOT',self.worker), patch.object(
            bridge,'_compact_unpublished_receipts',side_effect=AssertionError('unexpected compaction')):
            bridge.publish([Path('results/ordinary-receipt.json')])
        self.assertFalse((self.base/'receipt-recovery').exists())
        git(self.publisher,'pull','--ff-only')
        self.assertTrue((self.publisher/'results'/'ordinary-receipt.json').is_file())

    def test_failed_tree_creation_leaves_original_receipts_and_head_intact(self):
        receipt=self.worker/'results'/'test-job.json'
        receipt.write_text(json.dumps({'id':'test-job','status':'complete','ok':True}))
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Local result')
        old=git(self.worker,'rev-parse','HEAD')
        (self.publisher/'notes.txt').write_text('remote update')
        git(self.publisher,'add','notes.txt')
        git(self.publisher,'commit','-m','Concurrent writer')
        git(self.publisher,'push')
        actual=bridge.git
        def fail_write(*args,**kwargs):
            if args[0]=='write-tree':raise RuntimeError('simulated interrupted tree creation')
            return actual(*args,**kwargs)
        with patch.object(bridge,'ROOT',self.worker):
            with patch.object(bridge,'git',side_effect=fail_write):
                with self.assertRaisesRegex(RuntimeError,'simulated interrupted'):
                    bridge.sync_remote()
            self.assertEqual(git(self.worker,'rev-parse','HEAD'),old)
            self.assertEqual(json.loads(receipt.read_text())['status'],'complete')
            bridge.sync_remote()
        self.assertFalse((self.worker/'.git'/'asterion-reconcile-index').exists())
        self.assertFalse((self.base/'receipt-recovery').exists())
        self.assertEqual(git(self.worker,'status','--porcelain'),'')

    def _health_fixture(self):
        from contextlib import ExitStack
        ctx=ExitStack()
        self.addCleanup(ctx.close)
        self.health_file=self.base/'test-health.json'
        self.old='2026-12-10T09:30:00+00:00'
        self.now='2026-12-12T10:15:00+00:00'
        ctx.enter_context(patch.object(bridge,'ROOT',self.worker))
        ctx.enter_context(patch.object(bridge,'_RECONCILE_CURSOR',None))
        ctx.enter_context(patch.object(bridge,'HEALTH',self.health_file))
        ctx.enter_context(patch.object(bridge,'HEALTH_STATE',dict(
            phase='starting',last_publish_utc=self.old,pending_count=None,inflight_id=None,
            consecutive_errors=0,last_sync_utc=None)))
        ctx.enter_context(patch.object(bridge,'_utc_now',side_effect=lambda:self.now))
        dispatch=ctx.enter_context(patch.object(bridge,'run',side_effect=AssertionError('no native dispatch')))
        self.addCleanup(dispatch.assert_not_called)
        ctx.enter_context(patch.object(bridge,'ensure_agent',side_effect=AssertionError('no device probes')))
        self.receipt=self.worker/'results'/'test-job.json'
        self.completed={'id':'test-job','ok':True,'status':'complete','result':{'exit_code':0}}
        self.receipt.write_text(json.dumps(self.completed),encoding='utf8')

    def test_quiet_cycle_reports_only_true_recovery_publication(self):
        self._health_fixture()
        self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(json.loads(git(self.bare,'show','main:results/test-job.json')),self.completed)
        health=json.loads(self.health_file.read_text())
        self.assertEqual(health['last_publish_utc'],self.now)
        self.assertEqual(health['pending_count'],0)
        previously=self.now
        self.now='2026-12-12T11:55:00+00:00'
        self.assertEqual(bridge.cycle('offline'),0)
        health=json.loads(self.health_file.read_text())
        self.assertEqual(health['last_publish_utc'],previously)
        self.assertEqual(health['last_sync_utc'],self.now)

    def test_exhausted_push_only_records_publication_on_later_recovery(self):
        self._health_fixture()
        original=bridge.git
        def unavailable(*args,**kwargs):
            if args[0]=='push':raise RuntimeError('simulated unavailable transport')
            return original(*args,**kwargs)
        with patch.object(bridge,'git',side_effect=unavailable),patch.object(bridge.time,'sleep'):
            with self.assertRaisesRegex(RuntimeError,'simulated unavailable'):
                bridge.cycle('offline')
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],self.old)
        self.assertEqual(git(self.worker,'status','--porcelain'),'')
        self.assertEqual(git(self.worker,'rev-list','--count','origin/main..HEAD'),'1')
        self.assertEqual(json.loads(git(self.bare,'show','main:results/test-job.json'))['status'],'accepted')
        self.now='2026-12-12T11:55:00+00:00'
        self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(json.loads(git(self.bare,'show','main:results/test-job.json')),self.completed)
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],self.now)

    def test_startup_recovery_records_ack_not_time_of_later_poll(self):
        self._health_fixture()
        with patch.object(bridge,'URL',git(self.worker,'remote','get-url','origin')):
            bridge.setup()
        self.assertEqual(json.loads(git(self.bare,'show','main:results/test-job.json')),self.completed)
        recovered=self.now
        self.now='2026-12-12T11:55:00+00:00'
        self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],recovered)

    def test_competing_terminal_is_not_this_workers_publication(self):
        self._health_fixture()
        # Seed a prior terminal so no earlier job is executed. A status
        # fixture creates one more local receipt while this cycle is active.
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Initial local terminal')
        git(self.worker,'push')
        git(self.publisher,'pull','--ff-only')
        rival={'id':'already-published','status':'error','ok':False}
        local=Path('results/already-published.json')
        original=bridge.publish
        def competing(paths):
            (self.publisher/local).write_text(json.dumps(rival))
            git(self.publisher,'add','results')
            git(self.publisher,'commit','-m','Other worker terminal')
            git(self.publisher,'push')
            return original(paths)
        def local_terminal(*a,**kw):
            (self.worker/local).write_text(json.dumps(dict(self.completed,id=rival['id'])))
            return [local]
        with patch.object(bridge,'outstanding_jobs',return_value=[(self.worker/local,{'id':rival['id']})]), \
             patch.object(bridge,'ensure_agent',return_value={'ok':True}), \
             patch.object(bridge,'reconcile_jobs',side_effect=local_terminal), \
             patch.object(bridge,'publish',side_effect=competing):
            self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(json.loads((self.worker/local).read_text()),rival)
        self.assertEqual(json.loads(git(self.bare,'show','main:'+local.as_posix())),rival)
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],self.old)

    def test_lost_reply_records_origin_confirmation_without_another_push(self):
        self._health_fixture()
        original=bridge.git
        pushes=[]
        def lose_reply(*args,**kwargs):
            result=original(*args,**kwargs)
            if args[0]=='push':
                pushes.append(git(self.worker,'rev-parse','HEAD'))
                self.now='2026-12-12T10:16:00+00:00'
                raise RuntimeError('simulated dropped acknowledgement')
            return result
        with patch.object(bridge,'git',side_effect=lose_reply),patch.object(bridge.time,'sleep'):
            self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(pushes,[git(self.bare,'rev-parse','main')])
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],self.now)

    def test_terminal_appearing_after_sync_is_reported_without_waiting_for_another_poll(self):
        self._health_fixture()
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Initial local terminal')
        git(self.worker,'push')
        original=bridge.recover_unpublished
        extra=dict(self.completed,id='late-terminal')
        def late_receipt():
            (self.worker/'results'/'late-terminal.json').write_text(json.dumps(extra))
            return original()
        with patch.object(bridge,'recover_unpublished',side_effect=late_receipt):
            self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(json.loads(git(self.bare,'show','main:results/late-terminal.json')),extra)
        self.assertEqual(json.loads(self.health_file.read_text())['last_publish_utc'],self.now)

    def _submit_fixture_read(self, identity):
        # Only the disposable publisher and bare origin from setUp are used.
        git(self.publisher,'pull','--ff-only')
        active=self.publisher/'commands'/'active'
        active.mkdir(parents=True,exist_ok=True)
        (active/(identity+'.json')).write_text(json.dumps({'id':identity,'op':'pc_status'}))
        git(self.publisher,'add','commands','results')
        git(self.publisher,'commit','-m','Queue an offline fixture read')
        git(self.publisher,'push')

    def test_recovery_refreshes_queue_before_observing_a_superseded_job(self):
        self._health_fixture()
        self.receipt.write_text(json.dumps({'id':'test-job','status':'accepted','ok':True,
                                            'result':{'id':'a'*32}}))
        recover=bridge.recover_unpublished
        def during_recovery():
            git(self.publisher,'pull','--ff-only')
            (self.publisher/'results'/'test-job.json').write_text(json.dumps(self.completed))
            self._submit_fixture_read('fresh-read')
            (self.worker/'results'/'late-terminal.json').write_text(
                json.dumps(dict(self.completed,id='late-terminal')))
            return recover()
        def observe(task,key):
            if task['op']=='pc_status':return {'ok':True}
            return {'status':'finished','exit_code':1}  # Obsolete result, must not be queried.

        with patch.object(bridge,'ensure_agent',return_value={'ok':True}), \
             patch.object(bridge,'run',side_effect=observe) as dispatch:
            with patch.object(bridge,'recover_unpublished',side_effect=during_recovery):
                processed=bridge.cycle('offline')
            self.assertEqual(json.loads(self.receipt.read_text()),self.completed)
            self.assertEqual(processed,1)
            self.assertEqual(bridge.cycle('offline'),0)
            dispatch.assert_called_once_with({'id':'fresh-read','op':'pc_status'},'offline')
        self.assertEqual(json.loads(git(self.bare,'show','main:results/test-job.json')),self.completed)
        self.assertEqual(json.loads(self.health_file.read_text())['pending_count'],0)

    def test_receipt_convergence_counts_new_work_without_extending_the_dispatch_window(self):
        self._health_fixture()
        self._submit_fixture_read('first-read')
        calls=[]
        def observe(task,key):
            calls.append((task['op'],task.get('id')))
            if task.get('id')=='first-read':
                (self.publisher/'results'/'observed-job.json').write_text(json.dumps({
                    'id':'observed-job','status':'accepted','result':{'id':'a'*32}}))
                self._submit_fixture_read('second-read')
            if task['op']=='pc_status':return {'ok':True}
            return {'id':task['params']['job_id'],'status':'finished','exit_code':0}

        with patch.object(bridge,'ensure_agent',return_value={'ok':True}), \
             patch.object(bridge,'run',side_effect=observe):
            self.assertEqual(bridge.cycle('offline'),1)
            self.assertEqual(calls,[('pc_status','first-read')])
            self.assertEqual([p.stem for p in bridge.entries()],['second-read'])
            self.assertEqual(len(bridge.outstanding_jobs()),1)
            self.assertEqual(json.loads(self.health_file.read_text())['pending_count'],2)
            with patch.object(bridge,'entries',wraps=bridge.entries) as scan:
                self.assertEqual(bridge.cycle('offline'),1)
                scan.assert_called_once_with()  # No second scan on a normal push.
            self.assertEqual(bridge.cycle('offline'),0)
        self.assertEqual(calls,[('pc_status','first-read'),('pc_job_status',None),
                                ('pc_status','second-read')])
        self.assertEqual(json.loads(self.health_file.read_text())['pending_count'],0)

    def test_retry_fetch_reports_new_command_beside_already_published_receipt(self):
        self._health_fixture()
        git(self.worker,'add','results')
        git(self.worker,'commit','-m','Recovered terminal')
        git(self.worker,'push')
        self._submit_fixture_read('first-read')
        original=bridge.git
        pushes=[]
        def lost_reply(*args,**kwargs):
            result=original(*args,**kwargs)
            if args[0]=='push':
                pushes.append(1)
                if len(pushes)==1:
                    self._submit_fixture_read('second-read')
                    raise RuntimeError('simulated dropped reply')
            return result
        with patch.object(bridge,'ensure_agent',return_value={'ok':True}), \
             patch.object(bridge,'run',return_value={'ok':True}) as dispatch, \
             patch.object(bridge,'git',side_effect=lost_reply),patch.object(bridge.time,'sleep'):
            self.assertEqual(bridge.cycle('offline'),1)
            self.assertEqual(len(pushes),1)
            self.assertEqual(json.loads(self.health_file.read_text())['pending_count'],1)
            self.assertEqual(bridge.cycle('offline'),1)
            self.assertEqual(bridge.cycle('offline'),0)
            self.assertEqual(len(pushes),2)
            self.assertEqual([call.args[0]['id'] for call in dispatch.call_args_list],
                             ['first-read','second-read'])

    def test_worker_recovery_does_not_claim_idle_before_native_readiness(self):
        self._health_fixture()
        self._submit_fixture_read('waiting-read')
        observations=[]
        def ready(key):
            observations.append(json.loads(self.health_file.read_text()))
            if len(observations)==1:
                raise TimeoutError('synthetic endpoint unavailable')
        delays=[]
        def wait(delay):
            delays.append(delay)
            if len(delays)==2:
                raise KeyboardInterrupt

        with patch.object(bridge,'setup'),patch.object(bridge,'migrate'), \
             patch.object(bridge,'local_token',return_value='offline'), \
             patch.object(bridge,'ensure_agent',side_effect=ready), \
             patch.object(bridge,'run',return_value={'ok':True}) as dispatch, \
             patch.object(bridge,'time',wraps=bridge.time) as timer:
            timer.sleep.side_effect=wait
            bridge._run_owned_worker()
            dispatch.assert_called_once_with({'id':'waiting-read','op':'pc_status'},'offline')
        self.assertEqual(delays,[5,2])
        self.assertEqual([(h['phase'],h['pending_count'],h['consecutive_errors']) for h in observations],
                         [('syncing',1,0),('syncing',1,1)])
        self.assertEqual(observations[1]['error_kind'],'TimeoutError')
        final=json.loads(self.health_file.read_text())
        self.assertEqual((final['phase'],final['pending_count'],final['consecutive_errors']),('idle',0,0))
        self.assertIsNone(final['error_kind'])

if __name__=='__main__':
    unittest.main()
