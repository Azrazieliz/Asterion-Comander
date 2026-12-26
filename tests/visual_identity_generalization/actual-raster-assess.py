"""Run actual assembly raster feedback in headless Chromium (no Android qualification)."""
from pathlib import Path
import tempfile,subprocess,re,json,html
root=Path(__file__).resolve().parents[2]/'native/control-intelligence/src/cognition/engineering/visual_output'
files=['visual_vocabulary.js','visual_constraint_graph.js','visual_assembly.js']
script='\n'.join((root/f).read_text() for f in files)
script+='''
async function verify(){const assets=[];for(const [i,name] of ['amber pod','signal mast','blue reservoir'].entries()){const canvas=document.createElement('canvas');canvas.width=canvas.height=64;const c=canvas.getContext('2d');c.fillStyle=['#b06218','#839ec9','#196182'][i];c.beginPath();c.ellipse(32,32,14+i*2,16-i,0,0,Math.PI*2);c.fill();assets.push({name,png:canvas.toDataURL('image/png').split(',')[1]});}
const stage=document.getElementById('stage'),reports=[];for(const brief of ['amber pod left of signal mast. signal mast left of blue reservoir. amber pod horizontally aligned with signal mast. signal mast horizontally aligned with blue reservoir. amber pod, signal mast and blue reservoir evenly spaced.','amber pod above signal mast. amber pod vertically aligned with signal mast. amber pod same size as signal mast. signal mast separated from blue reservoir.']){
const v=await CVAssembly.compose({brief,source:{assets,title:'Measured spatial constraints'}},stage,{width:800});reports.push({brief,observations:v.report.realRasterObservation,relations:v.report.sourceRelationVerification,sourcePins:v.report.originalAssetIntegrityPins,initialLoss:v.report.initialLoss,finalLoss:v.report.initialLoss-v.report.measuredLossReduction,pass:v.report.passMeasuredConstraints,attempts:v.report.attempts.length});}
const pre=document.getElementById('result');pre.textContent=JSON.stringify({actualBrowserCanvasMaskAssessment:true,sourceAssetsSyntheticAndOriginal:true,reports});}
verify().catch(e=>document.getElementById('result').textContent=JSON.stringify({error:String(e.stack||e)}));
'''
with tempfile.TemporaryDirectory() as d:
 p=Path(d)/'test.html';p.write_text('<meta charset="utf-8"><div id="stage"></div><pre id="result">pending</pre><script>'+script+'</script>')
 proc=subprocess.run(['chromium','--headless','--no-sandbox','--disable-gpu','--virtual-time-budget=20000','--dump-dom',p.as_uri()],capture_output=True,text=True,timeout=50)
 m=re.search(r'<pre id="result">(.*?)</pre>',proc.stdout,re.S);assert m,proc.stderr[-1000:];result=json.loads(html.unescape(m.group(1)));print(json.dumps(result,indent=2));assert 'error' not in result,result
 assert len(result['reports'])==2
 for row in result['reports']:
  assert all(len(pin['originalPngSha256'])==64 for pin in row['sourcePins'])
  assert row['finalLoss']<row['initialLoss']
