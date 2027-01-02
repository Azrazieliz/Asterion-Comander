"""Owner-selected static artifact identity and consumer/provider interface fit.

No executable is loaded, run, disassembled, reconstructed or extracted.
Declared names/ordinals/attributes are evidence, not proof of actual loader
resolution, calling convention, layout, dynamic behavior or compatibility.
"""
from __future__ import annotations

import hashlib
import hmac
import json
import ntpath
import os
from pathlib import Path
import struct

from fastapi import HTTPException
from . import artifact_inspection, phone_bridge
from .security import require_token

IDENTITY="asterion.control.static-artifact-inventory/1"
COVERAGE="asterion.control.static-dependency-fit/1"


def _hash(value):return hashlib.sha256(value.encode("utf-8")).hexdigest()


def scope_pin(phone_key,worker_key):
    return _hash("static-artifact-review-scope/1\0"+phone_key+"\0"+worker_key)


def require_scope(authorization,expected):
    require_token(authorization)
    paired=phone_bridge.load()
    token=paired.get("token") if isinstance(paired,dict) else None
    if not isinstance(token,str) or len(token)<32 or not hmac.compare_digest(expected,scope_pin(_hash(token),_hash(authorization[7:]))):
        raise HTTPException(409,"Original reviewed artifact pairing unavailable")


def _locator(path,digest):
    return _hash("static-artifact-locator/1\0"+os.path.normcase(os.path.abspath(path))+"\0"+digest)


def _source(path,requested,digest,size):
    return {"requestedPath":requested,"canonicalPath":str(path),"name":Path(path).name,
            "sha256":digest,"size":size,"locatorSha256":_locator(path,digest)}


def _envelope(report):
    raw=json.dumps(report,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False)
    envelope={"ok":True,"schema":report["schema"],"report_json":raw,"receipt_sha256":_hash(raw)}
    if len(json.dumps(envelope,ensure_ascii=False).encode("utf-8"))>240000:
        raise ValueError("static_report_exceeds_transport_extent")
    return envelope


def _observed_bytes(data,digest):
    try:return artifact_inspection._inspect_bytes(data,digest)
    except (ValueError,struct.error) as error:
        # Keep the byte identity even when a malformed header cannot supply
        # trustworthy interface declarations. No inferred table or source.
        declared_kind="PE" if data.startswith(b"MZ") else "ELF" if data.startswith(b"\x7fELF") else "ZIP" if data.startswith(b"PK") else "unknown"
        return {"sha256":digest,"size":len(data),"format":declared_kind,"header":{},"structures":[],
                "interfaces":{"state":"unavailable","coverage":"none","reason":str(error)[:120]},
                "target_executed":False,"source_recovered":False,"coverage":"malformed_or_unavailable_structural_header"}


def _summary(report,*,dependencies=False):
    interfaces=report["interfaces"];header=report["header"]
    result={"format":report["format"],"machine":header.get("machine"),"bits":header.get("bits"),
            "endianness":header.get("endianness"),"objectType":header.get("type"),"osAbi":header.get("os_abi"),
            "binaryFlags":header.get("flags"),"declaredModule":interfaces.get("declared_module_name"),
            "soname":interfaces.get("soname"),"interfaceState":interfaces.get("state"),
            "truncated":interfaces.get("truncated"),"importsObserved":len(interfaces.get("imports",[])),
            "exportsObserved":len(interfaces.get("exports",[])),"dependenciesObserved":len(interfaces.get("dependencies",[])),
            "delayImportsPresent":interfaces.get("delay_imports_present"),"elfVersionsPresent":interfaces.get("symbol_versions_present"),
            "dynamicSymbolTablePresent":interfaces.get("dynamic_symbol_table_present")}
    if dependencies:result["declaredDependencies"]=interfaces.get("dependencies",[])
    return result


def _flags():
    return {"targetExecuted":False,"sourceRecovered":False,"loaderResolutionEstablished":False,
            "compatibilityCertified":False,"behaviorEquivalent":False,"externalEffectsAuthorized":False}


def describe(path,requested,scope):
    data,digest=artifact_inspection._verified_bytes(path,None)
    report=_observed_bytes(data,digest)
    return _envelope({"schema":IDENTITY,"source":_source(path,requested,digest,len(data)),
                      "scopePin":scope,"structure":_summary(report,dependencies=True),
                      "limits":["Current exact structural reader: regular files up to 64 MiB.",
                                "Counts are observed declared tables, not inferred dependencies when tables are unavailable or truncated.",
                                "No binary loading, dynamic linkage, source or compatibility proof."],**_flags()})


def _pinned(path,request):
    data,digest=artifact_inspection._verified_bytes(path,request.expected_sha256)
    if not hmac.compare_digest(request.locator_sha256,_locator(path,digest)):
        raise ValueError("reviewed_artifact_locator_changed")
    source=_source(path,request.path,digest,len(data))
    return source,_observed_bytes(data,digest)


def _complete(interfaces):
    return interfaces.get("state")=="declared_tables" and interfaces.get("truncated") is False


def _symbol_names(row):
    return row.get("name"),row.get("ordinal")


def _named_path(value):
    return isinstance(value,str) and not any(c in value for c in "/\\")


def _pe_fit(consumer,provider,c_source,p_source):
    ci=consumer["interfaces"];pi=provider["interfaces"]
    basename=p_source["name"]
    declared=ci.get("dependencies",[])
    module_named=any(_named_path(value) and value.casefold()==basename.casefold() for value in declared)
    imports=[r for r in ci.get("imports",[]) if _named_path(r.get("module")) and r["module"].casefold()==basename.casefold()]
    exports=pi.get("exports",[])
    rows=[]
    for required in imports:
        name,ordinal=_symbol_names(required)
        matching=[r for r in exports if (r.get("name")==name if name is not None else r.get("ordinal")==ordinal)]
        # Named aliases may share the same ordinal/address. For an ordinal
        # observation they describe one EAT target, not multiple candidates.
        identities={(r.get("ordinal"),r.get("rva"),r.get("forwarded_to")) for r in matching}
        if not matching:
            state="absent_from_complete_declared_exports" if _complete(pi) else "unresolved_provider_table"
        elif len(identities)!=1:state="ambiguous_declared_export"
        elif not all(type(r.get("rva")) is int and r["rva"]>0 for r in matching):state="unresolved_empty_export_address"
        elif matching[0].get("forwarded_to"):state="forwarded_export_target_unresolved"
        else:state="declared_name_or_ordinal_present"
        rows.append({"name":name,"ordinal":ordinal,"state":state})
    issues=[]
    if not module_named:
        issues.append("candidate_filename_not_observed_as_consumer_dependency" if _complete(ci) else "candidate_module_not_established")
    if provider["header"].get("flags",0)&0x2000==0:issues.append("candidate_not_declared_pe_dll")
    internal=pi.get("declared_module_name")
    if internal and internal.casefold()!=basename.casefold():issues.append("candidate_export_module_name_differs_from_filename")
    if ci.get("delay_imports_present"):issues.append("delay_loaded_imports_not_decoded")
    return {"selectedModuleObserved":module_named,"candidateFilename":basename,"candidateInternalModuleName":internal,
            "otherOrdinaryDependencyCount":sum(1 for x in declared if not (_named_path(x) and x.casefold()==basename.casefold())),
            "symbolRows":rows,"knownStructuralObstacles":issues,
            "attribution":"ordinary-pe-import-descriptor-to-exact-selected-filename-only"}


def _elf_fit(consumer,provider,c_source,p_source):
    ci=consumer["interfaces"];pi=provider["interfaces"]
    declared=ci.get("dependencies",[]);basename=p_source["name"];soname=pi.get("soname")
    by_name=any(_named_path(x) and x==basename for x in declared)
    by_soname=bool(soname and any(_named_path(x) and x==soname for x in declared))
    rows=[]
    for required in ci.get("imports",[]):
        name=required.get("name")
        matching=[r for r in pi.get("exports",[]) if r.get("name")==name]
        weak=required.get("binding")=="weak"
        if not matching:
            if not _complete(pi) or not pi.get("dynamic_symbol_table_present"):state="unresolved_provider_table"
            else:state="weak_name_absent_in_candidate" if weak else "name_absent_in_candidate_unattributed"
        elif len(matching)>1:state="ambiguous_or_versioned_declared_name"
        elif required.get("type") and matching[0].get("type") and required["type"]!=matching[0]["type"]:
            state="declared_symbol_type_difference"
        else:state="declared_symbol_name_present_unattributed"
        rows.append({"name":name,"binding":required.get("binding"),"type":required.get("type"),"state":state})
    issues=[]
    if not (by_name or by_soname):issues.append("selected_candidate_not_observed_as_needed_dependency")
    if provider["header"].get("type")!=3:issues.append("candidate_not_declared_elf_et_dyn")
    if ci.get("symbol_versions_present") or pi.get("symbol_versions_present"):issues.append("elf_symbol_versions_unresolved")
    if not ci.get("dynamic_symbol_table_present") or not pi.get("dynamic_symbol_table_present"):issues.append("elf_dynamic_symbol_table_unavailable")
    issues.append("elf_undefined_symbols_not_attributed_to_one_needed_library")
    return {"selectedModuleObserved":by_name or by_soname,"candidateFilename":basename,"candidateSoname":soname,
            "dependencyFilenameMatch":by_name,"dependencySonameMatch":by_soname,
            "symbolRows":rows,"knownStructuralObstacles":issues,
            "attribution":"elf-dynamic-symbol-name-observations-only-no-per-module-or-version-binding"}


def compare(consumer_path,consumer_pin,provider_path,provider_pin,scope):
    c_source,consumer=_pinned(consumer_path,consumer_pin);p_source,provider=_pinned(provider_path,provider_pin)
    c_header=consumer["header"];p_header=provider["header"]
    same_format=consumer["format"]==provider["format"] and consumer["format"] in ("PE","ELF")
    same_machine=c_header.get("machine") is not None and c_header.get("machine")==p_header.get("machine")
    same_width=c_header.get("bits") is not None and c_header.get("bits")==p_header.get("bits")
    same_endian=c_header.get("endianness") is not None and c_header.get("endianness")==p_header.get("endianness")
    issues=[]
    if not all((same_format,same_machine,same_width,same_endian)):issues.append("different_or_unestablished_format_machine_width_byte_order")
    if not _complete(consumer["interfaces"]) or not _complete(provider["interfaces"]):issues.append("incomplete_or_unavailable_declared_tables")
    if same_format:
        detail=_pe_fit(consumer,provider,c_source,p_source) if consumer["format"]=="PE" else _elf_fit(consumer,provider,c_source,p_source)
    else:detail={"selectedModuleObserved":False,"symbolRows":[],"knownStructuralObstacles":["incompatible_or_unavailable_binary_format"],"attribution":"none"}
    issues+=detail.pop("knownStructuralObstacles")
    counts={}
    for row in detail["symbolRows"]:counts[row["state"]]=counts.get(row["state"],0)+1
    return _envelope({"schema":COVERAGE,"scopePin":scope,
        "consumer":c_source,"provider":p_source,"consumerStructure":_summary(consumer),"providerStructure":_summary(provider),
        "sameFormat":same_format,"sameMachine":same_machine,"sameBitWidth":same_width,"sameEndianness":same_endian,
        "consumerOrdinaryTableComplete":_complete(consumer["interfaces"]),"providerOrdinaryTableComplete":_complete(provider["interfaces"]),
        **detail,"counts":counts,"knownStructuralObstacles":list(dict.fromkeys(issues)),
        "limits":["Only actual ordinary PE import declarations and dynamic ELF symbol names from these exact local bytes are compared.",
                  "PE forwarding, delay imports, other modules, ELF loader search/scope/versions and actual module selection are not resolved.",
                  "No function signatures, calling convention, layouts, link success, original source or behavioral equivalence established."],**_flags()})
