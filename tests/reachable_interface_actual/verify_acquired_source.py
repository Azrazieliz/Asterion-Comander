"""No action interfaces or screen design supplied. UI must derive its interaction
model from an actual prior Control-generated source and replay examples. A
history-sensitive original is also independently built; it must NOT be adapted.
Usage: verify_acquired_source.py KERNEL PRIOR_CANDIDATE ORIGINAL_PYTHON OUTPUT_DIR CHROMIUM"""
import functools,hashlib,http.server,importlib.util,json,pathlib,subprocess,sys,threading
from playwright.sync_api import sync_playwright,expect
kernel,prior,oracle_file,out,browser_exe=map(lambda x:pathlib.Path(x).resolve(),sys.argv[1:]);out.mkdir(parents=True,exist_ok=True)
def invoke(q,ok=True):
 p=subprocess.run([kernel,'--host-continuation'],input=json.dumps(q)+'\n',text=True,capture_output=True,check=True)
 x=json.loads(p.stdout.splitlines()[0]);assert x['ok']==ok,x.get('error',str(x)[:150]);return x['result'] if ok else x['error']
# Strip absolutely all supplied port, learned action, label and architecture
# declarations. Retain the actual generated pure source and its observed examples.
p=json.loads(prior.read_bytes());project={k:p[k] for k in ('program','mechanismDigest','sourceRoot')};project['prospectiveEvaluation']=[{k:r[k] for k in ('input','actual')} for r in p['prospectiveEvaluation'][:3]]
initial={k:False if isinstance(v,bool) else 0 for k,v in project['prospectiveEvaluation'][0]['input']['initial'].items()}
q={'operation':'cognition.engineering.interface.from-application-source','project':project,'sourceRoot':'owned-local-source','initialState':initial,'goalState':{'balance':119,'version':3},'title':'Register notebook','objective':'Inspect and revise a local register until it reaches the stated target.','grant':{'states':8,'calls':400,'stepsPerCall':20000,'workPerCall':200000,'memoryBytes':128<<20}}
r=invoke(q);facts=r['acquiredInteractionSource'];assert facts['inferredEventInput']=='events' and facts['inferredActionDiscriminator']=='kind' and facts['inferredStateInput']=='initial' and facts['inferredTracePath']==''
assert facts['individualOriginalTransitionsComparedWithUninterruptedTrace']>=50 and not facts['screenMapProvided'] and not facts['sourceActionsCatalogProvided']
assert r['evidence']['unsampledSuccessorEdgesAtLimit']>0 and not r['evidence']['sampledArgumentGraphClosed'];assert len(r['interfacePlan']['actions'])==5
for f in r['generatedFiles']:
 dest=out/f['path'];dest.parent.mkdir(exist_ok=True,parents=True);dest.write_bytes(f['source'].encode());assert hashlib.sha256(dest.read_bytes()).hexdigest()==f['sha256']
spec=importlib.util.spec_from_file_location('original_oracle',oracle_file);oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
# An independent source whose invisible global event position changes the result.
# Visible output has the "right" shape; full-vs-step execution disproves it.
def prog(b):return {'schema':'asterion.program/1','numericPolicy':'strict-reference-v1','functions':{},'body':b}
bad=prog({'op':'map','value':{'op':'input','path':'/stream'},'itemName':'x','indexName':'position','body':{'op':'record','fields':{'counter':{'op':'var','name':'position'}}}})
pin=invoke({'operation':'cognition.engineering.mechanism.emit','language':'javascript','program':bad})['programDigest']
bad_rows=[]
for order in (['east','west','west','east'],['west','east','east','west']):
 data={'start':{'counter':0},'stream':[{'kind':v,'amount':1} for v in order]}
 bad_rows.append({'input':data,'actual':[{'counter':j} for j in range(len(order))]})
reject=invoke({**q,'project':{'program':bad,'sourceRoot':'original-history-sensitive','mechanismDigest':pin,'prospectiveEvaluation':bad_rows},'initialState':{'counter':0},'goalState':{'counter':2}},False)
assert 'insufficient to resume' in reject,reject
class Quiet(http.server.SimpleHTTPRequestHandler):
 def log_message(self,*a):pass
server=http.server.ThreadingHTTPServer(('127.0.0.1',0),functools.partial(Quiet,directory=str(out)));thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
events=[{'kind':'credit','amount':140,'limit':500},{'kind':'debit','amount':14,'limit':800},{'kind':'debit','amount':7,'limit':400}]
try:
 with sync_playwright() as pw:
  br=pw.chromium.launch(executable_path=str(browser_exe),args=['--no-sandbox']);page=br.new_page(viewport={'width':390,'height':750},is_mobile=True,has_touch=True);page.goto('http://127.0.0.1:'+str(server.server_port));expect(page.locator('#heading')).to_have_text('Choose your next step')
  assert page.locator('form[data-action]').count()==5
  expected=oracle.run_workflow(initial,events)
  for n,e in enumerate(events):
   form=page.locator('form[data-action="'+e['kind']+'"]');form.get_by_label('amount').fill(str(e['amount']));form.get_by_label('limit').fill(str(e['limit']));form.locator('button').click()
   page.wait_for_function('(v)=>[...document.querySelectorAll("#facts dt")].some(dt=>dt.textContent==="version"&&dt.nextElementSibling?.textContent===String(v))',arg=n+1)
   shown=page.locator('#facts dt').evaluate_all('(dt)=>Object.fromEntries(dt.map(d=>[d.textContent,d.nextElementSibling.textContent]))')
   for k,v in expected[n].items():assert shown[k.replace('_',' ')]==(str(v).lower() if isinstance(v,bool) else str(v)),(k,v,shown)
  expect(page.locator('#heading')).to_have_text('Goal reached');assert page.evaluate('document.documentElement.scrollWidth===innerWidth')
  page.screenshot(path=str(out/'learned-source-mobile.png'));br.close()
finally:server.shutdown();server.server_close();thread.join(2)
assessment={'actualNativeOriginalRetainedProgram':p['mechanismDigest'],'actualReplay':facts,'originalPerActionSourceOrUiSchemaProvided':False,'originalProjectContractProvided':False,'actualStandaloneGeneratedWorkerAndChromiumExecution':True,'actualNovelInputsAgainstIndependentOriginalPython':len(events),'freshFinalState':expected[-1],'actualStateInsufficientToResumeSourceRejected':True,'goalUnavailableInBoundedPlanRecognizedDuringLiveInteraction':not r['evidence']['goalReachableInWitnessGraph'],'actualBoundedSearchDisclosedUnknownEdges':r['evidence']['unsampledSuccessorEdgesAtLimit'],'realWorldAccountOrService':False,'androidDeviceExecuted':False,'arbitrarySourceUnderstandingClaimed':False}
(out/'assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment),flush=True)
