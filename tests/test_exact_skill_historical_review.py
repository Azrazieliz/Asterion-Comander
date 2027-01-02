"""Actual SQLite Skill Studio exact-version review and rollback; no external actions."""
import hashlib,json,sqlite3,subprocess,shutil
from pathlib import Path
import pytest
from asterion_remote import skill_studio


def test_exact_skill_history_recovery(tmp_path,monkeypatch):
    monkeypatch.setenv('ASTERION_SKILL_STUDIO_ROOT',str(tmp_path))
    name='history-skill'
    first=skill_studio.create(name,'Original verified workflow','pc',[{'kind':'health'}],expected_version=0)
    second=skill_studio.create(name,'Changed exact workflow','pc',[{'kind':'wait','wait_ms':20}],expected_version=1)
    review=skill_studio.historical_definition(name,1)
    assert hashlib.sha256(review['definition_json'].encode()).hexdigest()==first['sha256']
    assert json.loads(review['definition_json'])['steps'][0]['kind']=='health'
    assert review['current_version']==2 and review['current_sha256']==second['sha256']
    assert skill_studio.details(name)['version']==2  # read changed no definition
    # Same bytes at a newer version must not accept a stale version review.
    third=skill_studio.create(name,'Changed exact workflow','pc',[{'kind':'wait','wait_ms':20}],expected_version=2)
    assert third['sha256']==second['sha256'] and third['version']==3
    with pytest.raises(ValueError,match='current_definition_changed'):
        skill_studio.rollback(name,1,second['sha256'],expected_current_version=2,expected_target_sha256=first['sha256'])
    with pytest.raises(ValueError,match='historical_definition_changed'):
        skill_studio.rollback(name,1,third['sha256'],expected_current_version=3,expected_target_sha256=second['sha256'])
    with pytest.raises(ValueError,match='invalid_exact_rollback_review'):
        skill_studio.rollback(name,1,third['sha256'],expected_current_version=3)
    assert skill_studio.details(name)['version']==3
    restored=skill_studio.rollback(name,1,third['sha256'],expected_current_version=3,expected_target_sha256=first['sha256'])
    assert restored['version']==4 and restored['state']=='draft' and restored['sha256']==first['sha256'] and restored['owner_approval_required']
    assert skill_studio.details(name)['approved_ms']==0
    assert [r['version'] for r in skill_studio.versions(name)['versions']]==[4,3,2,1]
    with pytest.raises(ValueError,match='definition_changed_before_approval'):
        skill_studio.approve(name,first['sha256'],expected_version=1)
    assert skill_studio.details(name)['state']=='draft'
    exact_approval=skill_studio.approve(name,first['sha256'],expected_version=4)
    assert exact_approval['version']==4 and exact_approval['state']=='approved'
    # The prior owner-authorized legacy contract remains compatible.
    legacy=skill_studio.rollback(name,2,first['sha256']);assert legacy['version']==5 and legacy['state']=='draft'
    with sqlite3.connect(tmp_path/'skills.sqlite3') as db:
        db.execute("UPDATE skill_versions SET definition='{}' WHERE id=? AND version=1",(name,))
    with pytest.raises(ValueError,match='historical_definition_integrity_failed'):
        skill_studio.historical_definition(name,1)
    with pytest.raises(ValueError,match='historical_definition_integrity_failed'):
        skill_studio.rollback(name,1,second['sha256'],expected_current_version=5,expected_target_sha256=first['sha256'])
    with sqlite3.connect(tmp_path/'skills.sqlite3') as db:
        db.execute("UPDATE skills SET definition='{}' WHERE id=?",(name,))
    with pytest.raises(ValueError,match='current_definition_integrity_failed'):
        skill_studio.historical_definition(name,2)
    with pytest.raises(ValueError,match='current_definition_integrity_failed'):
        skill_studio.rollback(name,2,second['sha256'],expected_current_version=5,expected_target_sha256=second['sha256'])


def test_historical_review_ui(tmp_path):
    node=shutil.which('node')
    if not node:pytest.skip('Node required')
    script=Path(__file__).resolve().parents[1]/'asterion_remote/static/workflow_studio.js'
    route=(script.parents[1]/'control_v2_routes.py').read_text()
    assert 'dependencies=[Depends(require_token)]' in route
    assert '@router.get("/skills/{skill_id}/versions/{version}")' in route
    assert '_owner_approval(x_owner_approval)\n    try:return skill_studio.rollback' in route
    harness=tmp_path/'historical-review.cjs'
    harness.write_text(r'''
const fs=require('node:fs'),vm=require('node:vm'),assert=require('node:assert/strict'),{webcrypto,createHash}=require('node:crypto');
class Node{constructor(tag){this.tagName=tag;this.children=[];this.handlers={};this.dataset={};this.value='';this.textContent='';this.disabled=false;this.hidden=false;this.open=false;}
 append(...nodes){this.children.push(...nodes);} replaceChildren(...nodes){this.children=[...nodes];}addEventListener(name,fn){this.handlers[name]=fn;}get selectedOptions(){return this.children.filter(n=>n.value===this.value);}}
const elements=new Map(),$=id=>{if(!elements.has(id))elements.set(id,new Node(id));return elements.get(id);};
const historical=JSON.stringify({schema_version:3,kind:'native-computation-capsule',description:'Original specialized skill'}),sha=createHash('sha256').update(historical).digest('hex'),current='a'.repeat(64),id='native-skill';
let calls=[],tamper=false;const record={id,version:2,sha256:current,state:'approved',definition:{schema_version:3,kind:'native-computation-capsule',description:'Current native skill'},manual_execution_contract:'exact_version_approval_v1'};
const context=vm.createContext({console,$,document:{createElement:tag=>new Node(tag),addEventListener:()=>{}},location:{protocol:'https:',hostname:'localhost'},state:{page:'workflows',token:'test'},confirm:()=>true,crypto:webcrypto,TextEncoder,clearTimeout,setTimeout,request:async(path,options)=>{
 calls.push({path,options});if(path.endsWith('/versions/1'))return {ok:true,id,version:1,sha256:sha,current_version:2,current_sha256:current,definition_json:tamper?historical+' ':historical,review_contract:'exact_historical_definition_v1'};
 if(path.endsWith('/rollback'))return {id,version:3,restored_from:1,sha256:sha,state:'draft',owner_approval_required:true};
 if(path.endsWith('?limit=100'))return {items:[]};if(path===`/v2/skills/${id}`)return {...record,version:3,sha256:sha,state:'draft'};
 if(path.endsWith('/versions'))return {id,current_version:3,versions:[{version:3,sha256:sha},{version:1,sha256:sha}]};if(path.endsWith('/runs'))return {items:[]};throw Error(path);
}});
vm.runInContext(fs.readFileSync(process.argv[2],'utf8'),context);context.record=record;
vm.runInContext('wfDraft(record)',context);
assert.equal($('#wf-steps').children.length,0);assert.equal($('#wf-device-editor').hidden,true);assert.equal($('#wf-typed-record').hidden,false);assert.equal($('#wf-exact-panel').open,true);assert.equal($('#wf-add').disabled,true);assert.equal($('#wf-save').disabled,true);assert.equal($('#wf-run').disabled,true);assert.equal($('#wf-auto-create').disabled,true);assert.equal($('#wf-revoke').disabled,false);
assert.throws(()=>vm.runInContext('wfBuild()',context),/specialized skill/);
const select=$('#wf-versions');const option=new Node('option');option.dataset.sha256=sha;option.value='1';select.append(option);select.value='1';vm.runInContext('wfControls()',context);assert.equal($('#wf-rollback').disabled,true);
(async()=>{
 tamper=true;await $('#wf-review-version').handlers.click();assert.equal($('#wf-rollback').disabled,true);assert.equal($('#wf-historical-panel').hidden,true);
 tamper=false;await $('#wf-review-version').handlers.click();assert.equal($('#wf-rollback').disabled,false);assert.equal($('#wf-historical-panel').open,true);assert.match($('#wf-historical-exact').textContent,/Original specialized skill/);
 select.handlers.change();assert.equal($('#wf-rollback').disabled,true);assert.equal($('#wf-historical-panel').hidden,true);
 await $('#wf-review-version').handlers.click();$('#wf-approval').value='x'.repeat(32);await $('#wf-rollback').handlers.click();const sent=calls.filter(x=>x.path.endsWith('/rollback'));assert.equal(sent.length,1);assert.equal(sent[0].options.body.current_version,2);assert.equal(sent[0].options.body.current_sha256,current);assert.equal(sent[0].options.body.target_sha256,sha);assert.equal(sent[0].options.headers['X-Owner-Approval'],'x'.repeat(32));assert.equal($('#wf-historical-panel').hidden,true);assert.equal($('#wf-rollback').disabled,true);assert.equal($('#wf-save').disabled,true);
 console.log('exact historical review UI passed');
})().catch(err=>{console.error(err);process.exitCode=1;});
''')
    res=subprocess.run([node,str(harness),str(script)],check=True,capture_output=True,text=True,timeout=30)
    assert 'exact historical review UI passed' in res.stdout
