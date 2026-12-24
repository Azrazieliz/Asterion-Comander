"""Use actual native decoded recording output as source-bound Chat evidence.
The graph does not receive original object identities or motion labels."""
import json, hashlib, pathlib, subprocess, sys
kernel=pathlib.Path(sys.argv[1]).resolve();directory=pathlib.Path(sys.argv[2])
observed=json.loads((directory/"assessment.json").read_text())
g=observed["recordingResult"]["temporalContinuity"];original=observed["encodedRecordingSha256"];root="reviewed-recording:"+original
facts=[]
def add(ident,predicate,args,hypothesis=False):
 facts.append({"id":root+":"+ident,"atom":{"predicate":predicate,"arguments":args,"negative":False},"epistemic":"hypothesis" if hypothesis else "observed","sources":[root]})
add("decoded-frame-count","recording_decoded_frame_count",[root,observed["sourceFrameCount"]])
add("continuous-track-count","recording_supported_continuity_count",[root,g["multiPairTrackCount"]])
for track in g["tracks"]:
 identity=root+":trajectory:"+str(track["trackIndex"])
 add(identity,"recording_visual_trajectory_hypothesis",[root,identity,track["firstOrdinal"],track["lastOrdinal"],track["sourcePairCount"],track["observedDirectionReversals"],*track["normalizedResidualDisplacement"]],True)
description=f"Actual original recording: {observed['sourceFrameCount']} decoded frames and {g['multiPairTrackCount']} visually supported multi-frame movement trajectories. Physical identities are not established."
source={"sourceRoot":root,"sourceRevision":original,"sourceSha256":hashlib.sha256(description.encode()).hexdigest(),"kind":"local-video-measurement","text":description,"facts":facts}
text="What visual movement trajectories are relevant across this recording?"
grant={"memoryBytes":256<<20,"transitions":16,"work":50000,"steps":16384}
q={"operation":"cognition.interact","text":text,"sourceId":"utterance:"+hashlib.sha256(text.encode()).hexdigest(),"language":"en","objectiveAnalysisAuthorized":True,"grant":grant,"reviewedSources":[source]}
p=subprocess.Popen([kernel,"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
try:
 for _ in range(150):
  p.stdin.write(json.dumps(q)+"\n");p.stdin.flush();res=json.loads(p.stdout.readline());assert res["ok"],res;d=res["result"]
  if d["state"] not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 (directory/"native-recording-relevance-answer.json").write_text(json.dumps(d,indent=2))
 ans=d["answers"];assert d["state"]=="answered" and ans["status"]=="visual-context-evidence-answered",d.get("answer")
 assert ans["worldTruthEstablished"] is False and ans["sourceRoots"]==[root]
 ids={f["id"] for f in facts}
 assert set(ans["exactWitnesses"])<=ids
 assert any(row["node"]["kind"]=="trajectory" for row in ans["matchedRegions"]),ans
 print(d["answer"])
 print(json.dumps({"actualReviewedRecording":original,"nativeGraphNodes":ans["graphNodeCount"],"nativeGraphLinks":ans["graphLinkCount"],"exactSourceWitnessCount":len(ans["exactWitnesses"]),"worldTruthEstablished":False}))
finally:p.stdin.close();p.wait()
