#!/usr/bin/env python3
"""Explicit regularly repeatable official JMdict source refresh.

This is source acquisition, never an external intelligence/model call.
Downloads from official EDRDG, verifies exact compressed/decoded provenance,
runs caller-provided native source acquisition, atomically publishes separate
CC BY-SA 4.0 original-derived data files, and retains exact original license.
Run weekly or monthly when source changes; no unattended network is invoked
by ordinary Control interactions. Use approved local paths.
"""
import argparse,gzip,hashlib,json,os,subprocess,tempfile,time,urllib.request
from pathlib import Path
SOURCE='https://www.edrdg.org/pub/Nihongo/JMdict_e.gz'
LICENSE='https://www.edrdg.org/edrdg/licence.html'
DOCUMENTATION='https://www.edrdg.org/jmdict/j_jmdict.html'
def fetch(url,dest,limit):
 h=hashlib.sha256();n=0
 with urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'Asterion-Control-JMdict-Original-Source-Update/1'}),timeout=60)as resp,dest.open('wb')as f:
  final=resp.geturl()
  if not final.startswith('https://www.edrdg.org/'):raise ValueError('Unverified source origin')
  headers=dict(resp.headers)
  while (chunk:=resp.read(1<<20)):
   n+=len(chunk)
   if n>limit:raise ValueError('Original source byte budget exceeded')
   h.update(chunk);f.write(chunk)
 return {'url':url,'resolvedUrl':final,'bytes':n,'sha256':h.hexdigest(),'lastModified':headers.get('last-modified',headers.get('Last-Modified'))}
def main():
 ap=argparse.ArgumentParser();ap.add_argument('native_acquisition',type=Path);ap.add_argument('destination',type=Path);ap.add_argument('--library-tool',type=Path,help='Build immutable seekable lexical package beside original output');a=ap.parse_args();a.destination.mkdir(parents=True,exist_ok=True)
 with tempfile.TemporaryDirectory(dir=a.destination) as tmp:
  p=Path(tmp);source=fetch(SOURCE,p/'JMdict_e.gz',32<<20);license=fetch(LICENSE,p/'LICENSE.html',1<<20);documentation=fetch(DOCUMENTATION,p/'DOCUMENTATION.html',4<<20)
  h=hashlib.sha256();n=0
  with gzip.open(p/'JMdict_e.gz','rb')as f:
   while chunk:=f.read(1<<20):
    n+=len(chunk)
    if n>256<<20:raise ValueError('Decoded source budget exceeded')
    h.update(chunk)
  meta={'source':source,'license':license,'documentation':documentation,'licenseIdentifier':'CC-BY-SA-4.0','attribution':'Electronic Dictionary Research and Development Group (EDRDG); JMdict/EDICT Project','originalDecodedBytes':n,'originalDecodedSha256':h.hexdigest(),'acquiredUtc':time.strftime('%Y-%m-%dT%H:%M:%SZ',time.gmtime()),'sourceDerivedDataLicenseSeparateFromCode':True}
  (p/'provenance.json').write_text(json.dumps(meta,indent=2))
  subprocess.run([str(a.native_acquisition.resolve()),str(p/'JMdict_e.gz'),str(p/'provenance.json'),str(p/'original-derived-records.jsonl'),str(p/'receipt.json')],check=True)
  result=json.loads((p/'receipt.json').read_text())
  if result['originalDecodedSha256']!=h.hexdigest() or result['originalDecodedBytes']!=n:raise ValueError('Native exact original-source provenance discrepancy')
  package=None
  if a.library_tool:
   cmd=[str(a.library_tool.resolve()),'pack',str(p/'original-derived-records.jsonl'),str(p/'receipt.json'),str(p/'LICENSE.html'),str(p/'DOCUMENTATION.html'),str(p/'lexical-library')]
   subprocess.run(cmd,check=True)
   package=json.loads((p/'lexical-library/library.json').read_text())['revision']
  rev=source['sha256'];out=a.destination/(rev if package is None else rev+'-indexed')
  if not out.exists():os.replace(p,out)
  pointer=a.destination/'latest.json.tmp';pointer.write_text(json.dumps({'revision':rev,'lexicalLibraryRevision':package,'lexicalLibrary':str(out/'lexical-library') if package else None,'sourceReceipt':str(out/'receipt.json'),'sourceLicense':str(out/'LICENSE.html'),'sourceDocumentation':str(out/'DOCUMENTATION.html'),'originalDerivedRecords':str(out/'original-derived-records.jsonl')},indent=2));os.replace(pointer,a.destination/'latest.json')
 print('Refreshed official original JMdict source:',rev)
if __name__=='__main__':main()
