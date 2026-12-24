#!/usr/bin/env python3
"""Bind only actual locally fitted, frozen and independently assessed source
heads into Control's explicit research profiles. Do not activate them as the
default or claim object detection or scene meaning.
"""
import argparse,json,hashlib,pathlib
import numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 p=argparse.ArgumentParser();p.add_argument("--fit",type=pathlib.Path,required=True);p.add_argument("--held",type=pathlib.Path,required=True);p.add_argument("--native",type=pathlib.Path,required=True);p.add_argument("--dest",type=pathlib.Path,required=True);a=p.parse_args()
 a.dest.mkdir(parents=True,exist_ok=True)
 orig=json.loads((a.held/"assessment.json").read_text());selection=json.loads((a.native/"selection-comparison-frozen.json").read_text());native=json.loads((a.native/"native-categorical-held-assessment.json").read_text());model=json.loads((a.native/"native-fit.json").read_text())["model"]
 assert orig["heldOpenedAfterSelectionFrozen"] and orig["heldPhotosDisjointFromPriorJointPhotoTest"] and not orig["heldParametersUpdated"] and not orig["externalModel"]
 assert not selection["heldOpened"]and not selection["heldParametersUpdated"]
 assert native["nativeModelDigest"]==model["modelDigest"]==selection["nativeModelDigest"] and model["labels"]==orig["sourceClassIds"] and model["featureCount"]==96
 raw=(a.fit/"weights.f32").read_bytes();assert sha(raw)==orig["weightsSha256"]
 pooled={**orig,"profile":"expanded-relation-pooled","featureMode":"pooled-288","selectionComparisonFrozenSha256":sha((a.native/"selection-comparison-frozen.json").read_bytes()),"selectedForResearchComparisonBeforeHeld":selection["selectedForResearchComparisonBeforeHeld"],"automaticActivationAuthorized":False}
 (a.dest/"original-expanded-relation-region-pooled.f32").write_bytes(raw)
 (a.dest/"original-expanded-relation-region-pooled-assessment.json").write_text(json.dumps(pooled,indent=2,sort_keys=True)+"\n")
 w=np.asarray(model["weights"],np.float64);k=len(orig["sourceClassIds"]);assert w.shape==(k,97)
 raw_native=np.concatenate([w[:,:96].T.ravel(),w[:,96]]).astype("<f4").tobytes();assert np.isfinite(np.frombuffer(raw_native,dtype="<f4")).all()
 candidate={**orig,"profile":"expanded-relation-native","featureMode":"normalized-original-embedding-96","featureCount":96,"weightsSha256":sha(raw_native),"nativeModelDigest":model["modelDigest"],"actualNativeFit":True,"nativeSelectedLearnerFamily":model["selectedLearnerFamily"],"nativeSelectedRegularization":model["selectedRegularization"],"nativeFeatureOriginalFitSourceDigest":model["fitSourceDigest"],"nativeFeatureOriginalSelectionSourceDigest":model["selectionSourceDigest"],"nativeFitGroupDigestsSha256":sha(json.dumps(model["fitGroupDigests"],sort_keys=True).encode()),"nativeSelectionGroupDigestsSha256":sha(json.dumps(model["selectionGroupDigests"],sort_keys=True).encode()),"nativeOriginalCandidateWeightDigest":model["weightsDigest"],"selection":selection["nativeCategoricalSelection"],"selectionChoices":json.loads((a.native/"native-fit.json").read_text())["selectionCandidates"],"held":native["nativeCategoricalHeld"],"nativeHeldSourceAssessment":native["nativeFeatureHeldAssessment"],"selectionComparisonFrozenSha256":sha((a.native/"selection-comparison-frozen.json").read_bytes()),"selectedForResearchComparisonBeforeHeld":selection["selectedForResearchComparisonBeforeHeld"],"qualifiedAnnotatedExpandedRegionRanking":native["nativeCategoricalHeld"]["macroTop1"]>orig["originalFitFrequencyBaseline"]["macroTop1"],"automaticActivationAuthorized":False}
 # Pooled-specific held comparison and regularization are not the native
 # model's own metrics; retain them in its separate pooled assessment.
 candidate.pop("regularizationC",None);candidate.pop("oldHeadCommonClassComparison",None)
 (a.dest/"original-expanded-relation-region-native.f32").write_bytes(raw_native)
 (a.dest/"original-expanded-relation-region-native-assessment.json").write_text(json.dumps(candidate,indent=2,sort_keys=True)+"\n")
 print(json.dumps({"pooledSha256":sha(raw),"nativeSha256":sha(raw_native),"pooledHeld":pooled["held"],"nativeHeld":candidate["held"],"nativeModelDigest":model["modelDigest"],"selectedBeforeHeld":selection["selectedForResearchComparisonBeforeHeld"],"externalModel":False}))
if __name__=="__main__":main()
