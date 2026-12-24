"""Native ordinary Chat over original raster-derived evidence.
No source table strings, coordinates or expected values are sent to Control.
"""
import json,pathlib,subprocess,hashlib,sys
k=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]);e=json.loads((out/'evidence.json').read_text())
p=subprocess.Popen([k,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
grant={'memoryBytes':768<<20,'transitions':16,'work':50000,'steps':16384}
def call(text):
    q={'operation':'cognition.interact','text':text,'sourceId':'utterance:'+hashlib.sha256(text.encode()).hexdigest(),'language':'en','objectiveAnalysisAuthorized':True,'grant':grant,'reviewedSources':[e]}
    for _ in range(150):
        p.stdin.write(json.dumps(q)+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');d=res['result']
        if d['state'] not in ('suspended','in_progress'):return d
        q={'operation':'cognition.interact','checkpoint':d['checkpoint'],'grant':grant}
    raise RuntimeError('native table continuation incomplete')
try:
    result=call('Describe the table and its columns.')
    assert result['state']=='answered' and result['answers']['status']=='visual-table-structure-answered',result.get('answer')
    a=result['answers'];g=a['grid'];assert a['sourceRoot']==e['sourceRoot'] and not a['sourceAssertionsEstablished'] and not g['documentTruthEstablished']
    assert len(g['columns'])==4 and len(g['rows'])>=6,(len(g['columns']),len(g['rows']))
    # Only actual OCR line witnesses and original candidate spellings are
    # allowed. Missing/incomplete cells cannot be auto-filled by table logic.
    raw={f['atom']['arguments'][0]:f['atom']['arguments'][1] for f in e['facts'] if f['atom']['predicate']=='local_ocr_candidate_text'}
    for row in g['rows']:
        for cell in row['cells']:
            if cell is not None:assert raw[cell['witness']]==cell['text']
    (out/'native-table-description.json').write_text(json.dumps(result,indent=2));print(result['answer'],flush=True)
    total=call('What is the sum of column 2 in the table?')
    assert total['answers']['status']=='visual-table-structure-answered'
    reply=total['answers']['interpretation']
    if reply['state']=='answered':
        # The independent original fixture has a true sum of 159.
        assert reply['result']==159 and len(reply['sourceCells'])==6,reply
    else:
        assert reply['state']=='unresolved' and 'missing or unqualified' in reply['reason'],reply
    (out/'native-table-arithmetic.json').write_text(json.dumps(total,indent=2));print(total['answer'],flush=True)
    print(json.dumps({'actualRaster':True,'sourceRoot':a['sourceRoot'],'columns':len(g['columns']),'rows':len(g['rows']),'occupiedCells':g['occupiedCells'],'partialOrMissingReadingRemainsConditional':True,'numericOperation':reply,'externalModel':False}),flush=True)
finally:
    p.stdin.close();p.wait()
