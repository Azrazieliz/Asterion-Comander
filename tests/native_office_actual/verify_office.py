"""Reopen actual native editable Office outputs with independent readers."""
import hashlib,io,json,pathlib,subprocess,sys,zipfile
import openpyxl,pptx
kernel=pathlib.Path(sys.argv[1]).resolve(); source=pathlib.Path(sys.argv[2]).resolve(); out=pathlib.Path(sys.argv[3]).resolve()
prior=json.loads(source.read_text());receipts=prior['actualWorkerObservations'];objective='Create a spreadsheet and presentation about actual skills catalog and paired device resource health'
q={'objective':objective,'observations':receipts}
if len(sys.argv)>4 and sys.argv[4]=='--module':
 files=json.loads(subprocess.check_output([kernel],input=json.dumps(q).encode(),timeout=60));compiled_mode='isolated actual native module'
else:
 proc=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 q.update({'operation':'cognition.integration.report','hybridRetainedCursor':True,'grant':{'memoryBytes':768<<20,'work':50000}})
 def call():
  proc.stdin.write(json.dumps(q)+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok'],r;return r['result']
 initial=call();assert initial['state']=='suspended' and not initial.get('generatedArtifacts'),initial
 q['grant']['work']=initial['blocker']['requestedPrimitiveWork'];result=call();assert result['state']=='native-document-created' and result['actualEditableOfficeArtifactsEncoded'];files=result['generatedArtifacts'];compiled_mode='actual integrated native report with explicit resource renewal';proc.stdin.close();proc.wait()
files={f['filename']:f for f in files};out.mkdir(exist_ok=True,parents=True)
for name in ['evidence-workbook.xlsx','evidence-brief.pptx']:
 f=files[name];b=bytes(f['bytes']);assert hashlib.sha256(b).hexdigest()==f['sha256'];(out/name).write_bytes(b)
 with zipfile.ZipFile(io.BytesIO(b)) as archive:assert archive.testzip() is None
workbook=openpyxl.load_workbook(out/'evidence-workbook.xlsx');digest={r['payloadSha256'] for r in receipts};index=list(workbook['Source receipts'].values);assert {row[3] for row in index[1:]}==digest
skill_table=next(s for s in workbook if 'skills.catalog' in s.title and 'items' in s.title);rows=list(skill_table.values);labels=list(rows[0]);expected=next(r for r in receipts if r['capability']=='skills.catalog')['payload']['items'];assert len(rows)-1==len(expected)
for row,original in zip(rows[1:],expected):
 for k in ('id','version','executions','state'):assert row[labels.index(k)]==original[k]
assert skill_table.freeze_panes=='A2' and skill_table.auto_filter.ref
deck=pptx.Presentation(out/'evidence-brief.pptx');slides=[[shape.text for shape in slide.shapes if shape.has_text_frame] for slide in deck.slides];assert len(slides)>=3 and any('skills.catalog' in '\n'.join(slide) for slide in slides)
assert all(any(r['payloadSha256'] in '\n'.join(slide) for slide in slides) for r in receipts)
assert any(shape.name=='Editable data bar' for slide in deck.slides for shape in slide.shapes)
# Independent roundtrip edit/reopen (not just unzip).
skill_table['A2']='owner-edited cell'; workbook.save(out/'independently-edited-workbook.xlsx');assert openpyxl.load_workbook(out/'independently-edited-workbook.xlsx')[skill_table.title]['A2'].value=='owner-edited cell'
deck.slides[0].shapes[0].text='Owner-edited title';deck.save(out/'independently-edited-brief.pptx');assert pptx.Presentation(out/'independently-edited-brief.pptx').slides[0].shapes[0].text=='Owner-edited title'
assessment={'schema':'asterion.control.editable-office-native-assessment/1','originalOwnerObjective':objective,'executionMode':compiled_mode,'actualReceiptDigests':sorted(digest),'actualXlsxSha256':files['evidence-workbook.xlsx']['sha256'],'actualPptxSha256':files['evidence-brief.pptx']['sha256'],'actualWorkbookSheetNames':workbook.sheetnames,'actualTypedSkillRecords':len(expected),'actualPresentationSlideCount':len(deck.slides),'actualEditableChartShapes':True,'independentWorkbookAndSlideReopenedAndEdited':True,'actualProviderObservationsReplayed':True,'physicalAndroidExecution':False,'publicationAuthorized':False}
(out/'office-assessment.json').write_text(json.dumps(assessment,indent=2));print(json.dumps(assessment,indent=2))
