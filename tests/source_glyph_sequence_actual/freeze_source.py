"""Freeze a distinct existing original document, independent visual text layer
oracle and actual pixel crops. No text layer content enters native recognition.
Crop location is supplied by original PDF text geometry; this specifically
qualifies recognition, not autonomous whole-page localization.
"""
from pathlib import Path
import fitz, json, hashlib, argparse
import numpy as np
from PIL import Image
HERE=Path(__file__).resolve().parent
REPO=HERE.parents[1]
P=REPO/'docs/control-native-intelligence/evidence/20261226-actual-rendered-visuals/Harbor-Archive-Audience-Briefing.pdf'
def sha(b):return hashlib.sha256(b).hexdigest()
def main():
 a=argparse.ArgumentParser();a.add_argument('out',type=Path);args=a.parse_args();d=args.out;d.mkdir(parents=True,exist_ok=True)
 raw=P.read_bytes();doc=fitz.open(stream=raw,filetype='pdf');rows=[];oracle=[];page_receipts=[]
 # Different source from the museum matrix: actual archive briefing document.
 # Four source pages, including comparison chart, evidence qualification,
 # source headings, multiword labels and implementation sequence.
 for number in [2,4,5,6]:
  page=doc[number-1];scale=.88;pix=page.get_pixmap(matrix=fitz.Matrix(scale,scale),colorspace=fitz.csRGB,alpha=False);rgb=np.frombuffer(pix.samples,dtype=np.uint8).reshape(pix.height,pix.width,3);page_receipts.append({'page':number,'actualOriginalPageRgbSha256':sha(pix.samples),'actualRenderedDimensions':[pix.width,pix.height]})
  blocks=page.get_text('dict',flags=fitz.TEXT_PRESERVE_LIGATURES|fitz.TEXT_PRESERVE_WHITESPACE)['blocks']
  for b in blocks:
   for line in b.get('lines',[]):
    text=''.join(s['text']for s in line['spans']).strip()
    if len(text)<4 or len(text)>92 or not any(c.isalpha() for c in text):continue
    box=line['bbox'];x0=max(0,int(np.floor(box[0]*scale))-1);y0=max(0,int(np.floor(box[1]*scale))-1);x1=min(pix.width,int(np.ceil(box[2]*scale))+1);y1=min(pix.height,int(np.ceil(box[3]*scale))+1)
    crop=rgb[y0:y1,x0:x1].astype(np.int16);bg=np.median(crop,axis=(0,1));contrast=np.max(abs(crop-bg),axis=2);top=float(np.quantile(contrast[contrast>14],.90)) if np.any(contrast>14) else 0
    if top<20:continue
    mask=np.where(contrast>=17,np.clip(contrast/max(top,1)*255,0,255),0).astype(np.uint8);i=len(rows)+1
    # Preserve the actual pixel-derived foreground, plus a disclosed rotated
    # orientation transfer for every seventh source line. Same-asset transfer,
    # not a second independent document.
    orientation='upright'
    if i%7==0:mask=np.rot90(mask,1).copy();orientation='original-crop-rotated-counterclockwise'
    rows.append({'id':f'line-{i}','width':int(mask.shape[1]),'height':int(mask.shape[0]),'ink':mask.tobytes().hex(),'inkSha256':sha(mask.tobytes())})
    oracle.append({'id':f'line-{i}','actualSourcePage':number,'actualSourcePixelCrop':[x0,y0,x1,y1],'actualOriginalSourcePixelCropSha256':sha(crop.astype(np.uint8).tobytes()),'exactOriginalPdfTextLayerOracle':text,'sourceOrientationTransfer':orientation,'actualDerivedInkSha256':sha(mask.tobytes())})
 (d/'pixel-only-crops.json').write_text(json.dumps({'originalPdfSha256':sha(raw),'originalPageRasters':page_receipts,'actualSourceCropInputs':rows},separators=(',',':'))+'\n')
 (d/'withheld-oracle.json').write_text(json.dumps({'schema':'asterion.control.frozen-distinct-crop-recognition-oracle/1','originalExistingSource':'docs/control-native-intelligence/evidence/20261226-actual-rendered-visuals/Harbor-Archive-Audience-Briefing.pdf','originalPdfSha256':sha(raw),'actualSourcePageRasters':page_receipts,'actualSourceTextLines':oracle,'textLayerGeometryUsedOnlyForCropLocation':True,'textLayerWordsWithheldFromNativeRecognition':True,'sameDocumentRotatedCropTransferNotIndependentDocument':True},indent=2)+'\n')
 print('frozen distinct pixels',len(rows),'crops; source',sha(raw),'input',sha((d/'pixel-only-crops.json').read_bytes()),'oracle',sha((d/'withheld-oracle.json').read_bytes()))
if __name__=='__main__':main()
