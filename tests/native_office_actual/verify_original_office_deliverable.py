"""Independent sparse worksheet data to actual native analysis and editable deliverables."""
import hashlib,json,pathlib,subprocess,sys
import openpyxl,pptx
kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]).resolve();out.mkdir(parents=True,exist_ok=True)
def sha(b):return hashlib.sha256(b).hexdigest()
wb=openpyxl.Workbook();w=wb.active;w.title='Distribution'
w['B2']='Original stock';w['F2']='Separate observations';
for col,val in enumerate(['Material','Mass','Depot'],2):w.cell(4,col,val)
for col,val in enumerate(['Subject','Score','Department'],6):w.cell(4,col,val)
for row,vals in enumerate([['Steel',3.5,'North'],['Glass',2.5,'North'],['Copper',9,'South'],['Paper',4,'South']],5):
 for col,v in enumerate(vals,2):w.cell(row,col,v)
for row,vals in enumerate([['Summary',12,'Science'],['Review',999,'Arts'],['Practice',1,'Arts'],['Briefing',2,'Science']],5):
 for col,v in enumerate(vals,6):w.cell(row,col,v)
w['K5']='=SUM(C5:C8)';p=out/'independent-original.xlsx';wb.save(p);raw=p.read_bytes();digest=sha(raw)
q={'operation':'cognition.integration.office.report','sourceRoot':'owner-selected-original:'+digest,'sha256':digest,'bytes':list(raw),'mime':'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet','objective':'Create a spreadsheet and presentation showing the sum Mass by Depot','grant':{'memoryBytes':768<<20,'work':20000000}}
proc=subprocess.Popen([str(kernel),'--host-continuation'] if '--module' not in sys.argv else [str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def call(q,expected=True):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok']==expected,r;return r.get('result',r.get('error'))
r=call(q);assert r['state']=='candidate-produced',r;assert r['serviceReceiptsInvented'] is False and r['originalModified'] is False and r['publicationAuthorized'] is False;assert r['originalSha256']==digest
calculated={row['group']:row['value'] for row in r['analysis']['derivedQuery']['results']};assert calculated=={'North':6,'South':13},calculated
files={}
for artifact in r['artifacts']:
 b=bytes(artifact['bytes']);assert sha(b)==artifact['sha256'];f=out/artifact['filename'];f.write_bytes(b);files[artifact['mime']]=f
spreadsheet=openpyxl.load_workbook(files['application/vnd.openxmlformats-officedocument.spreadsheetml.sheet']);derived=spreadsheet.worksheets[0];assert derived['A2'].value=='North' and derived['B2'].value==6 and derived['A3'].value=='South' and derived['B3'].value==13
witness_rows=list(spreadsheet.worksheets[1].values);witness_values={row[4]: row[2] for row in witness_rows[1:] if row[4]};assert witness_values['C5']==3.5 and witness_values['C8']==4 and 'K5' not in witness_values and 'G5' not in witness_values;assert all(row[8]==digest for row in witness_rows[1:]);assert any(row[6]=='xl/worksheets/sheet1.xml' and len(row[7])==64 for row in witness_rows[1:])
deck=pptx.Presentation(files['application/vnd.openxmlformats-officedocument.presentationml.presentation']);shapes=[s for slide in deck.slides for s in slide.shapes if s.has_text_frame];assert any(s.text=='North' for s in shapes) and any(s.text=='South' for s in shapes) and any(s.text=='6.0' or s.text=='6' for s in shapes);assert any(s.name=='Editable data bar' for s in shapes)
# An ambiguous or changed source cannot emit a report.
blocked=call({**q,'objective':'Create a spreadsheet showing the sum unknown measure by unknown group'});assert blocked['state']=='unresolved' and blocked['artifacts']==[];call({**q,'sha256':'0'*64},False)
assert sha(p.read_bytes())==digest;proc.stdin.close();proc.wait()
out.joinpath('assessment.json').write_text(json.dumps({'actualValues':calculated,'originalSha256':digest,'artifactIdentities':[{k:v for k,v in x.items() if k!='bytes'} for x in r['artifacts']],'exactOriginalWitnesses':r['analysis']['observationWitnesses'],'independentReadersReopened':True,'actualSparseSourceRegions':r['analysis']['actualRegionEvidence'],'formulaNotEvaluated':True,'sourceUnchanged':True,'noPublication':True,'serviceReceiptsInvented':False},indent=2));print('verified natural original-source derived workbook and editable presentation with actual independent values, original cell and part lineage, ambiguous source withheld')
