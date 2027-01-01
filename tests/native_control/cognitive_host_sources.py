"""Compile the shipping durable-task and signed-proposal code for pure-JVM gates.

Only the Android context, installed model and signed Binder transport are
unavailable. Fail loudly rather than returning synthetic capability evidence
if a host-only test tries to use any of them.
"""

from pathlib import Path

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def task_sources():
    return [SRC / f"{name}.java" for name in (
        "ControlAttentionPolicy", "ControlCognitiveTasks","AssistantMemorySearch","ProjectSourceIndex","ProjectSourceText","ControlTaskIdentity", "ControlNativeCognition", "ControlCorpusAcquisition","ControlRepositoryAcquisition","ControlRepositoryFocus","NativeControlKernel","ControlLanguageTrial","ControlProjectKnowledge",
        "ControlCognitiveStore", "ControlAffect", "ControlDocumentAcquisition", "ControlWorkEvidence",
        "ControlRepositoryEvidence", "ControlReviewedLocalWork", "ControlReviewedWorkflowLearning", "SourceStructureLookup", "DocumentLookup", "DocumentEvidence",
        "ControlSourceCompetence", "ControlSourceSuccession", "ControlSourceQuestions",
    )]


def presentation_sources(directory):
    stubs = {
        "android/content/Context.java": "package android.content; public class Context {}",
        "com/asterion/control/UnavailablePartnerPlatform.java": """
            package com.asterion.control;
            import android.content.Context;
            import org.json.JSONArray;
            import org.json.JSONObject;
            class AppBridge {
                static JSONObject list(Context c){throw new AssertionError("Android device required");}
                static JSONObject capabilities(Context c,String pkg){throw new AssertionError("Android device required");}
                static boolean uniqueAction(JSONArray actions,String name){throw new AssertionError("Android device required");}
            }
            class OnDeviceLlm {
                static JSONObject status(Context c){throw new AssertionError("Android device required");}
            }""",
    }
    sources = task_sources() + [SRC / f"{name}.java" for name in (
        "AssistantStructured","AssistantResearchPlan", "AssistantCapabilities", "NexusPreferenceWire", "NexusLibraryProtocol", "ControlCognitiveResult", "ControlCognitivePresentation", "ControlHybridFindings", "ControlHybridDrafts", "ControlReviewedContinuation",
    )]
    for name, body in stubs.items():
        path = directory / "host-input" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body, encoding="utf-8")
        sources.append(path)
    return sources
