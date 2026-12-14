"""Shared target/outcome policy for durable, repeatable native workflows.

One-off explicit owner input is not a recorded skill. Repeatable mutations
need exact signed foreground identity and a distinct, dependent assertion.
No new device capability or trust is established here.
"""
from __future__ import annotations

import hashlib
import hmac
from .phone_bridge import PhoneInput, TARGET_IDENTITY_FIELDS

OBSERVATION_KINDS=frozenset(("health","wait","capture","assert_text","window",
    "assert_window","assert_package","await_package","assert_view",
    "await_partner_operation","assert_partner_capability"))
MUTATION_KINDS=frozenset(("input","partner_invoke"))

def pairing_digest(pairing):
    if not isinstance(pairing,dict) or not isinstance(pairing.get("token"),str) or len(pairing["token"])<32:
        return None
    # Match the existing scheduled pairing commitment; never store the token.
    return hashlib.sha256(("Asterion exact scheduled phone pairing v1\n"+pairing["token"]).encode()).hexdigest()

def pairing_matches(pairing,commitment):
    digest=pairing_digest(pairing)
    return isinstance(commitment,str) and digest is not None and hmac.compare_digest(digest,commitment)

def exact_view_postconditions(doc):
    """Map input indexes to independent, exact dependent view assertions.

    None means this input has no such proof obligation. Never count an input
    acknowledgement, a wait, a substring, or the pre-action view as proof.
    A subsequent mutation closes the previous action's verification window.
    """
    steps=doc["steps"]
    result={}
    for i,step in enumerate(steps):
        if step.get("kind")!="input" or (step.get("device") or doc["device"])!="phone":
            continue
        try:
            target=PhoneInput(**step.get("payload",{}))
            if target.action!="click_view":continue
            for j in range(i+1,len(steps)):
                after=steps[j]
                if after.get("kind") in MUTATION_KINDS:break
                if after.get("kind")!="assert_view" or i not in (after.get("depends_on") or []):continue
                if (after.get("device") or doc["device"])!="phone":continue
                seen=PhoneInput(**after.get("payload",{}))
                if (seen.action=="observe_view" and
                    all(getattr(seen,k)==getattr(target,k) for k in TARGET_IDENTITY_FIELDS) and
                    (seen.view_id,seen.text)!=(target.view_id,target.text)):
                    result[i]=j
                    break
        except (ValueError,TypeError):
            continue
    return result

def replay_contract(doc,*,scheduled=False):
    """Return admission metadata, never dispatch or infer authority.

    Scheduled authority is deliberately narrower than explicit manual replay:
    the existing scheduled engine only accepts exact Android view operations.
    Explicitly approved partner replay requires signed capability preflight
    and a dependent exact operation outcome observation.
    """
    steps=doc["steps"]
    postconditions=exact_view_postconditions(doc)
    requires_pairing=False
    for i,step in enumerate(steps):
        kind=step.get("kind")
        if kind in OBSERVATION_KINDS:continue
        if not doc.get("stop_on_error",True):
            return {"allowed":False,"reason":"mutation_requires_stop_on_error","requires_pairing":False}
        if kind=="input":
            if i not in postconditions:
                return {"allowed":False,"reason":"input_requires_exact_dependent_postcondition","requires_pairing":False}
            requires_pairing=True
        elif kind=="partner_invoke" and not scheduled:
            payload=step.get("payload",{})
            pre=payload.get("capability_step")
            if type(pre) is not int or not 0<=pre<i or pre not in (step.get("depends_on") or []):
                return {"allowed":False,"reason":"partner_requires_pinned_capability","requires_pairing":False}
            earlier=steps[pre]
            proof=earlier.get("payload",{})
            if (earlier.get("kind")!="assert_partner_capability" or
                (earlier.get("device") or doc["device"])!="phone" or
                (step.get("device") or doc["device"])!="phone" or
                proof.get("package")!=payload.get("package") or proof.get("action")!=payload.get("action")):
                return {"allowed":False,"reason":"partner_capability_binding_mismatch","requires_pairing":False}
            outcome=False
            for j in range(i+1,len(steps)):
                after=steps[j]
                if after.get("kind") in MUTATION_KINDS:break
                if (after.get("kind")=="await_partner_operation" and
                    (after.get("device") or doc["device"])=="phone" and
                    after.get("payload",{}).get("from_step")==i and i in (after.get("depends_on") or [])):
                    outcome=True;break
            if not outcome:
                return {"allowed":False,"reason":"partner_requires_exact_dependent_outcome","requires_pairing":False}
            requires_pairing=True
        else:
            return {"allowed":False,"reason":"unsupported_replay_mutation","requires_pairing":False}
    return {"allowed":True,"reason":None,"requires_pairing":requires_pairing}
