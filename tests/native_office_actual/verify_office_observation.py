"""Independently authored ordinary XLSX/PPTX input; actual native structural
read/revision. No formula evaluation, external retrieval or original overwrite."""
import hashlib,io,json,pathlib,subprocess,sys,zipfile
import openpyxl,pptx
from pptx.util import Inches
kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]).resolve();out.mkdir(parents=True,exist_ok=True)
cli=[str(kernel)] if '--module' in sys.argv else [str(kernel),'--host-continuation']
proc=subprocess.Popen(cli,stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def digest(b):return hashlib.sha256(b).hexdigest()
def call(q,expected=True):
 proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok']==expected,r;return r.get('result',r.get('error'))
def request(path,mime):
 b=path.read_bytes();return {'operation':'cognition.integration.office.observe','sourceRoot':'owner-reviewed-original:'+digest(b),'sha256':digest(b),'bytes':list(b),'mime':mime,'grant':{'memoryBytes':768<<20,'work':20000000}}
def same_parts(original,candidate,result):
 with zipfile.ZipFile(io.BytesIO(original)) as a,zipfile.ZipFile(io.BytesIO(candidate)) as b:
  assert set(a.namelist())==set(b.namelist()) and b.testzip() is None
  changed={r['part'] for r in result['changedParts']};unchanged={r['part']:r['sha256'] for r in result['unchangedParts']}
  assert changed.isdisjoint(unchanged) and changed|unchanged.keys()==set(a.namelist())
  for n in unchanged:assert a.read(n)==b.read(n) and digest(b.read(n))==unchanged[n]
  for n in changed:assert a.read(n)!=b.read(n)
wb=openpyxl.Workbook();sheet=wb.active;sheet.title='Inventory';sheet.append(['Part','Quantity','Active','Derived','Link','Category']);sheet.append(['A & B',42,True,'=B2*2','Reference','Stock']);sheet.append(['C',8,False,'=B3*2','Other','Stock']);sheet.append(['D',7,True,'=B4*2','Reference D','Reserved']);sheet['E2'].hyperlink='https://example.invalid/never-fetch';sheet['B2'].number_format='0';wb.create_sheet('Other')['A1']='untouched';
if '--regions' in sys.argv:
 complex=wb.create_sheet('Complex');complex['A1']='Independent tables';complex['E1']='Separate tables';
 for col,v in enumerate(['Unit','Unit Count','Zone'],1):complex.cell(3,col,v)
 for col,v in enumerate(['Book','Book Price','Genre'],5):complex.cell(3,col,v)
 for i,row in enumerate([['Box',4,'East'],['Crate',8,'East'],['Pallet',6,'West']],4):
  for col,v in enumerate(row,1):complex.cell(i,col,v)
 for i,row in enumerate([['A',12,'History'],['B',20,'Science'],['C',16,'History']],4):
  for col,v in enumerate(row,5):complex.cell(i,col,v)
xlsx=out/'independent-original.xlsx';wb.save(xlsx)
q=request(xlsx,'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet');r=call(q);cells={c['address']:c for c in r['model']['worksheets'][0]['cells']};assert cells['A2']['value']=='A & B' and cells['B2']['value']==42 and cells['C2']['value'] is True and cells['D2']['formula']=='B2*2' and not cells['D2']['formulaEvaluated']
analysis=call({**q,'operation':'cognition.integration.office.analyze','objective':'What is the sum Quantity by Category?'});assert analysis['state']=='answered',analysis;actual_values={row['group']:row['value'] for row in analysis['derivedQuery']['results']};assert actual_values=={'Stock':50,'Reserved':7},actual_values;assert all('originalCellOrRowEvidence' in w for w in analysis['observationWitnesses']);assert any(w['originalCellOrRowEvidence'].get('sourceCell',{}).get('address')=='B2' for w in analysis['observationWitnesses']);
regions=None
if '--regions' in sys.argv:
 regions=call({**q,'operation':'cognition.integration.office.analyze','objective':'What is the sum Unit Count by Zone?'});assert regions['state']=='answered',regions;assert {r['group']:r['value'] for r in regions['derivedQuery']['results']}=={'East':12,'West':6};assert len([x for x in regions['actualRegionEvidence']['regionHypotheses'] if x['sheet']=='Complex'])==2
 p2=call({**q,'operation':'cognition.integration.office.plan','objective':'Set Unit Count for part Crate to 19'});assert p2['state']=='review-required' and p2['body']['edits']==[{'sheet':'Complex','cell':'B5','expectedValue':8,'expectedKind':'number','replacement':19}],p2
edit={'sheet':'Inventory','cell':'B2','expectedValue':42,'expectedKind':'number','replacement':71}
objective='Set Quantity for part A & B to 71';plan=call({**q,'operation':'cognition.integration.office.plan','objective':objective});assert plan['state']=='review-required' and plan['body']['edits']==[edit] and not plan['candidateProduced'];candidate=call({**q,'operation':'cognition.integration.office.revise','objective':objective,'reviewedPlan':plan,'edits':[edit]});b=bytes(candidate['candidateBytes']);assert digest(b)==candidate['candidateSha256'];same_parts(xlsx.read_bytes(),b,candidate)
new=out/'independently-revised.xlsx';new.write_bytes(b);reopened=openpyxl.load_workbook(new);assert reopened['Inventory']['B2'].value==71 and reopened['Inventory']['D2'].value=='=B2*2' and reopened['Inventory']['E2'].hyperlink.target=='https://example.invalid/never-fetch' and reopened['Other']['A1'].value=='untouched'
call({**q,'operation':'cognition.integration.office.revise','edits':[{**edit,'expectedValue':999}]},False);call({**q,'operation':'cognition.integration.office.revise','edits':[{**edit,'cell':'D2','expectedValue':None,'expectedKind':'blank'}]},False);call({**q,'sha256':'0'*64},False)
assert digest(xlsx.read_bytes())==q['sha256'] and not candidate['originalModified']
deck=pptx.Presentation();slide=deck.slides.add_slide(deck.slide_layouts[6]);shape=slide.shapes.add_textbox(Inches(1),Inches(1),Inches(6),Inches(1));shape.text='Original briefing & status';other=slide.shapes.add_textbox(Inches(1),Inches(3),Inches(5),Inches(1));other.text='Keep me';ppt=out/'independent-original.pptx';deck.save(ppt)
q2=request(ppt,'application/vnd.openxmlformats-officedocument.presentationml.presentation');r2=call(q2);original_slide=r2['model']['slides'][0];original_shape=next(s for s in original_slide['shapes'] if s['text']=='Original briefing & status');assert original_shape['geometryEmu']['x'] is not None
edit2={'slideId':original_slide['slideId'],'shapeId':original_shape['shapeId'],'expectedText':'Original briefing & status','replacementText':'Revised review <complete>'}
objective2='Replace "Original briefing & status" with "Revised review <complete>"';plan2=call({**q2,'operation':'cognition.integration.office.plan','objective':objective2});assert plan2['state']=='review-required' and plan2['body']['edits']==[edit2];candidate2=call({**q2,'operation':'cognition.integration.office.revise','objective':objective2,'reviewedPlan':plan2,'edits':[edit2]});b2=bytes(candidate2['candidateBytes']);assert digest(b2)==candidate2['candidateSha256'];same_parts(ppt.read_bytes(),b2,candidate2);new2=out/'independently-revised.pptx';new2.write_bytes(b2);d=pptx.Presentation(new2);assert d.slides[0].shapes[0].text=='Revised review <complete>' and d.slides[0].shapes[1].text=='Keep me' and d.slides[0].shapes[0].left==shape.left
call({**q2,'operation':'cognition.integration.office.revise','edits':[{**edit2,'expectedText':'wrong'}]},False)
assert digest(ppt.read_bytes())==q2['sha256'];proc.stdin.close();proc.wait()
summary={'schema':'asterion.control.independent-office-structural-revision-assessment/1','actualExternallyAuthoredXlsxPptx':True,'actualNativeWorkbookObservation':r['model'],'actualNativePresentationObservation':r2['model'],'actualXlsxRevisionSha256':candidate['candidateSha256'],'actualPptxRevisionSha256':candidate2['candidateSha256'],'independentOfficeReadersReopenedBothCandidates':True,'actualUnrelatedPartBytesPreserved':True,'sourceOriginalBytesUnchanged':True,'actualNaturalObjectivesDerivedTypedEditsWithoutCellOrShapeId':True,'actualNaturalGroupedWorkbookAnalysis':analysis,'actualAnalysisIndependentTotals':actual_values,'actualIndependentMultiRegionWorksheetAnalysis':regions,'actualExactOwnerReviewPlanReplayed':True,'wrongPriorValueAndWrongHashRejected':True,'formulaNotEvaluatedOrModified':True,'externalHyperlinkPreservedNotRetrieved':True,'externalEffectsAuthorized':False,'publicationAuthorized':False,'executionMode':'isolated actual native module' if '--module' in sys.argv else 'integrated actual native dispatch','physicalAndroidExecution':False}
(out/'office-observation-assessment.json').write_text(json.dumps(summary,indent=2));print('verified actual independently authored XLSX and PPTX original reading, exact revision, external link/formula untouched, all unrelated parts byte-exact, independent reader reopen')
