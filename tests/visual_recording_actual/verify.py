"""Actual rendered original recording, multiple moving textured objects and
renewable native analysis across overlapping source-bound segments. No labels,
source positions, directions, or track IDs are provided to the native kernel."""
from PIL import Image, ImageDraw
import hashlib, json, pathlib, random, subprocess, sys
kernel=pathlib.Path(sys.argv[1]).resolve();out=pathlib.Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
W,H=224,168
rng=random.Random(137816)
world=Image.new("RGB",(W,H),(235,240,245));draw=ImageDraw.Draw(world)
for _ in range(330):
 x,y=rng.randrange(W-4),rng.randrange(H-4)
 draw.rectangle((x,y,x+rng.randrange(2,7),y+rng.randrange(2,7)),fill=tuple(rng.randrange(45,235) for _ in range(3)))
def specimen(seed):
 r=random.Random(seed);im=Image.new("RGB",(38,34),tuple(r.randrange(20,90) for _ in range(3)));d=ImageDraw.Draw(im)
 for _ in range(80):
  x,y=r.randrange(34),r.randrange(30)
  d.rectangle((x,y,x+2,y+2),fill=tuple(r.randrange(256) for _ in range(3)))
 return im
a,b=specimen(52),specimen(71)
frames=[]
for i in range(12):
 im=world.copy();j=i if i<6 else 10-i
 im.paste(a,(18+9*j,25));im.paste(b,(169-8*j,104))
 im.save(out/f"original-{i:02}.png");frames.append(im)
# Independently encode the full original raster sequence losslessly, then
# decode the complete silent recording rather than passing only the sources.
recording=out/"original-recording.mkv"
subprocess.run(["ffmpeg","-v","error","-y","-framerate","5","-i",str(out/"original-%02d.png"),"-an","-c:v","ffv1",str(recording)],check=True)
raw=subprocess.check_output(["ffmpeg","-v","error","-i",str(recording),"-map","0:v:0","-f","rawvideo","-pix_fmt","rgb24","pipe:1"])
stride=W*H*3
assert len(raw)==stride*len(frames)
decoded_frames=[Image.frombytes("RGB",(W,H),raw[i:i+stride]) for i in range(0,len(raw),stride)]
assert [im.tobytes() for im in decoded_frames]==[im.tobytes() for im in frames]
frames=decoded_frames
hashes=[hashlib.sha256(im.tobytes()).hexdigest() for im in frames]
root="original-recording:"+hashlib.sha256("".join(hashes).encode()).hexdigest()
def run(ims,first,cp=None,declared=12,grant=1800000,expected=True):
 q={"operation":"cognition.vision.temporal.sequence","recordingSourceRoot":root,"declaredOriginalFrameCount":declared,"firstOrdinal":first,"frames":[{"width":im.width,"height":im.height,"rgb":list(im.tobytes())} for im in ims],"grant":{"memoryBytes":256<<20,"patchSearchRadius":12,"patchComparisons":grant}}
 if cp is not None:q["checkpoint"]=cp
 proc=subprocess.run([kernel,"--host-continuation"],input=json.dumps(q,separators=(",",":"))+"\n",text=True,capture_output=True,check=True)
 result=json.loads(proc.stdout)
 if not expected:assert result["ok"] is False,result;return result
 assert result["ok"] is True,result
 return result["result"]
r1=run(frames[:4],0);assert r1["state"]=="awaiting-next-original-segment" and r1["nextFirstOrdinal"]==3
r2=run(frames[3:7],3,r1["checkpoint"]);assert r2["nextFirstOrdinal"]==6
r3=run(frames[6:10],6,r2["checkpoint"]);assert r3["nextFirstOrdinal"]==9
r4=run(frames[9:],9,r3["checkpoint"]);assert r4["state"]=="compared-declared-recording" and r4["allDeclaredFramesCompared"]
assert r4["checkpoint"]["body"]["originalFrameHashes"]==hashes
assert len(r4["checkpoint"]["body"]["pairs"])==11 and not r4["allDecodedOriginalRecordingFramesIndependentlyEstablished"]
g=r4["temporalContinuity"];assert g["multiPairTrackCount"]>=2,g
assert any(t["sourcePairCount"]>=3 for t in g["tracks"]),g
assert all(not t["physicalIdentityEstablished"] for t in g["tracks"])
assert all(link["sharedRasterSha256"]==hashes[link["sharedFrameOrdinal"]] for link in g["sourceLinks"])
assert any(t["observedDirectionReversals"]>0 for t in g["tracks"]),g
# Actual boundary mutation and out-of-order source segments refuse; a limited
# grant never consumes unseen frames or advances checkpoint.
wrong=frames[3].copy();ImageDraw.Draw(wrong).rectangle((1,1,6,6),fill=(255,0,0))
run([wrong,frames[4]],3,r1["checkpoint"],expected=False)
run(frames[5:7],5,r1["checkpoint"],expected=False)
retry=run(frames[3:7],3,r1["checkpoint"],grant=1000);assert retry["state"]=="renewable-resource-required" and retry["checkpoint"]==r1["checkpoint"] and retry["consumedAdditionalFrames"]==0
if "--compact" in sys.argv:
 def compact(ims,first,cp=None,end=False,expected=True):
  q={"operation":"cognition.vision.temporal.sequence_compact","recordingSourceRoot":root,"firstOrdinal":first,"frames":[{"width":im.width,"height":im.height,"rgb":list(im.tobytes())} for im in ims],"grant":{"memoryBytes":256<<20,"patchSearchRadius":12,"patchComparisons":1800000}}
  if cp is not None:q["checkpoint"]=cp
  if end:q["endOfDecodedRecording"]=True;q["actualDecodedFrameCount"]=12
  p=subprocess.run([kernel,"--host-continuation"],input=json.dumps(q,separators=(",",":"))+"\n",text=True,capture_output=True,check=True)
  reply=json.loads(p.stdout)
  if not expected:assert not reply["ok"];return
  assert reply["ok"],reply
  return reply["result"]
 cp=None;closed=[];chain=[];sizes=[]
 for a,b in [(0,4),(3,7),(6,10),(9,12)]:
  x=compact(frames[a:b],a,cp,b==12);cp=x["checkpoint"];segment=x["segmentReceipt"]
  assert segment["originalFrameHashes"]==hashes[a:b];assert segment["firstOrdinal"]==a and segment["lastOrdinal"]==b-1
  assert cp["body"]["comparedOriginalFrameCount"]==b and "pairs" not in cp["body"] and "originalFrameHashes" not in cp["body"]
  assert segment["previousTraceDigest"]==(chain[-1] if chain else "")
  chain.append(x["traceDigest"]);sizes.append(len(json.dumps(cp)));closed+=segment["closedTracks"]
 assert x["allDeclaredFramesCompared"] and x["endOfDecodedRecordingReported"] and len(closed)==x["temporalSummary"]["trackCount"]
 assert x["temporalSummary"]["multiPairTrackCount"]==g["multiPairTrackCount"]
 assert x["temporalSummary"]["directionReversalCount"]==sum(t["observedDirectionReversals"] for t in g["tracks"])
 assert x["temporalSummary"]["ambiguousLinkCount"]==len(g["unresolvedCompetingLinks"])
 assert len({t["trackIndex"] for t in closed})==len(closed)
 compact(frames[3:7],3,cp,expected=False)
 (out/"compact-assessment.json").write_text(json.dumps({"frameCount":12,"exactClosedTracks":closed,"sourceTraceDigests":chain,"compactCheckpointBytes":sizes,"summary":x["temporalSummary"],"fullResultAgreement":True},indent=2))
result={"sourceFrameCount":12,"actualLosslesslyDecodedVideo":True,"encodedRecordingSha256":hashlib.sha256(recording.read_bytes()).hexdigest(),"originalFrameHashes":hashes,"recordingResult":r4,"boundaryMutationRejected":True,"ordinalGapRejected":True,"resourceResumePreserved":True,"actualNativeProcesses":7,"externalModel":False}
(out/"assessment.json").write_text(json.dumps(result,indent=2));print(json.dumps({"frameCount":12,"pairCount":11,"trackCount":g["trackCount"],"multiPairTracks":g["multiPairTrackCount"],"sourceLinks":len(g["sourceLinks"]),"directionReversals":sum(t["observedDirectionReversals"] for t in g["tracks"])}))
