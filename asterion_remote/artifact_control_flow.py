"""Static control-flow recovery on the exact authorized decoded window.

Only instruction-boundary evidence is used. No target execution, dynamic
linking, inferred source, arbitrary memory access, or guessed indirect edges.
"""
import hashlib
import json
import re
from collections import defaultdict, deque

def _target(operand):
    # Capstone's direct immediate and GNU raw decoder address representations.
    token=operand.strip().split(",")[-1].strip()
    if re.fullmatch(r"(?:#|\$)?(?:0x[0-9a-fA-F]+|[0-9]+)",token):
        token=token.lstrip("#$")
        return int(token,16) if token.lower().startswith("0x") else int(token)
    return None

def _flow(arch,mnemonic,operands):
    m=mnemonic.lower().strip()
    if arch.startswith("x86"):
        if m.startswith(("ret","iret","lret")):return "return",None
        if m in ("hlt","ud2","int3"):return "terminal",None
        if m.startswith("call"):return "call",_target(operands)
        if m in ("jmp","jmpq","ljmp"):return "jump",_target(operands)
        if m.startswith("j") or m.startswith("loop"):return "conditional",_target(operands)
    elif arch=="aarch64":
        if m in ("ret","eret","retaa","retab"):return "return",None
        if m in ("brk","hlt","udf"):return "terminal",None
        if m in ("bl","blr","blraa","blrab"):return "call",_target(operands)
        if m in ("b","br","braa","brab"):return "jump",_target(operands)
        if m.startswith("b.") or m in ("cbz","cbnz","tbz","tbnz"):return "conditional",_target(operands)
    return "regular",None

def recover(report, entry_addresses=None):
    if (report.get("target_executed") is not False or report.get("source_recovered") is not False
            or report.get("coverage")!="bounded_linear_static_decode"):
        raise ValueError("exact_static_decode_required")
    rows=report.get("instructions",[])
    if not rows:raise ValueError("empty_static_decode_window")
    arch=report["architecture"]
    if arch not in ("x86","x86_64","aarch64"):raise ValueError("unsupported_control_flow_architecture")
    by_address={i["address"]:i for i in rows};start=rows[0]["address"]
    if len(by_address)!=len(rows):raise ValueError("duplicate_instruction_address")
    end=rows[-1]["address"]+rows[-1]["size"]
    roots=entry_addresses if entry_addresses is not None else [start]
    if not isinstance(roots,list) or not 1<=len(roots)<=64 or any(type(a) is not int or a not in by_address for a in roots):
        raise ValueError("entry_must_be_exact_decoded_instruction_boundary")
    if len(set(roots))!=len(roots):raise ValueError("duplicate_entry_boundary")
    leaders=set(roots)|{start};branch={};unresolved=[]
    for row in rows:
        a=row["address"];next_a=a+row["size"];kind,target=_flow(arch,row["mnemonic"],row["operands"])
        branch[a]=(kind,target,next_a)
        if kind in ("call","jump","conditional"):
            if target in by_address:leaders.add(target)
            else:unresolved.append({"instruction":a,"kind":kind,"target":target,"reason":"indirect_or_unresolved_operand" if target is None else ("outside_decoded_window" if not start<=target<end else "not_decoded_instruction_boundary")})
        if kind!="regular" and next_a in by_address:leaders.add(next_a)
    blocks=[];members={};working=[]
    for row in rows:
        if row["address"] in leaders and working:
            blocks.append(working);working=[]
        working.append(row["address"])
    if working:blocks.append(working)
    graph={}
    for block in blocks:
        root=block[0];graph[root]={"address":root,"endExclusive":by_address[block[-1]]["address"]+by_address[block[-1]]["size"],"instructionCount":len(block),"terminator":branch[block[-1]][0],"successors":[]}
        for a in block:members[a]=root
    for block in blocks:
        root=block[0];last=block[-1];kind,target,nxt=branch[last]
        def edge(a,relationship):
            destination=members.get(a)
            if destination is not None:graph[root]["successors"].append({"target":destination,"kind":relationship,"instruction":last})
            else:unresolved.append({"instruction":last,"kind":relationship,"target":a,"reason":"outside_decoded_window"})
        if kind in ("jump","conditional","call") and target in by_address:edge(target,{"jump":"branch","conditional":"taken","call":"call-target"}[kind])
        if kind in ("regular","conditional","call"):edge(nxt,{"regular":"fallthrough","conditional":"not-taken","call":"possible-return-continuation"}[kind])
    reachable=set();work=deque(roots)
    while work:
        a=work.popleft()
        if a in reachable:continue
        reachable.add(a);work.extend(e["target"] for e in graph[a]["successors"])
    reachable_edges=[(a,e) for a in sorted(reachable) for e in graph[a]["successors"]]
    call_edges=[{"callerBlock":a,**e} for a,e in reachable_edges if e["kind"]=="call-target"]
    # Strongly connected components of reachable non-call edges describe
    # possible loops, without proving termination or branch feasibility.
    adj={a:[e["target"] for e in graph[a]["successors"] if e["kind"]!="call-target"] for a in reachable}
    reverse=defaultdict(list)
    for a,items in adj.items():
        for b in items:reverse[b].append(a)
    visited=set();order=[]
    for start_node in sorted(reachable):
        if start_node in visited:continue
        stack=[(start_node,False)]
        while stack:
            a,done=stack.pop()
            if done:order.append(a);continue
            if a in visited:continue
            visited.add(a);stack.append((a,True));stack.extend((b,False) for b in adj[a] if b not in visited)
    visited=set();loops=[]
    for a in reversed(order):
        if a in visited:continue
        component=[];stack=[a]
        while stack:
            b=stack.pop()
            if b in visited:continue
            visited.add(b);component.append(b);stack.extend(c for c in reverse[b] if c not in visited)
        if len(component)>1 or a in adj[a]:loops.append(sorted(component))
    result={"schema":"asterion.control.static-control-flow/1","sha256":report["sha256"],"windowSha256":report["window_sha256"],"decodeReceiptSha256":report["receipt_sha256"],"architecture":arch,"addressKind":report["address_kind"],"entryAssumptions":roots,"coverage":"reachable_direct_instruction_boundary_control_flow_only","blocks":[{**graph[a],"reachableUnderEntryAssumptions":a in reachable} for a in sorted(graph)],"reachableBlockCount":len(reachable),"callEdges":call_edges,"possibleLoopComponents":loops,"unresolvedEdges":[{**row,"sourceReachable":members.get(row["instruction"]) in reachable} for row in unresolved],"targetExecuted":False,"originalSourceRecovered":False,"completeProgramGraph":False,"branchFeasibilityEstablished":False,"limitations":["Linear decoder boundaries and owner-selected entry assumptions, not proof of actual dynamic control flow.","Indirect calls/jumps, exceptions, dynamic loading, self-modifying instructions and out-of-window targets unresolved.","Call continuations are possible, not guaranteed returns. No ABI signature or source semantics inferred."]}
    result["receiptSha256"]=hashlib.sha256(json.dumps(result,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    return result

def compare_declared_interfaces(left,right):
    """Check comparable *declared* ABI surfaces. Symbol names are evidence,
    not proof of calling convention, struct layouts, semantics or compatibility."""
    for side in (left,right):
        if side.get("target_executed") is not False or side.get("source_recovered") is not False:
            raise ValueError("exact_static_artifact_observation_required")
    compatible_format=left.get("format")==right.get("format") in ("PE","ELF")
    same_machine=left.get("header",{}).get("machine")==right.get("header",{}).get("machine")
    same_bits=left.get("header",{}).get("bits")==right.get("header",{}).get("bits")
    def index(side,name):
        table=side.get("interfaces",{})
        if table.get("state")!="declared_tables" or table.get("truncated") is not False:return None
        indexed={}
        for row in table.get(name,[]):
            if "name" in row:key=(row.get("module",""),row["name"])
            else:key=(row.get("module",""),"#ordinal:"+str(row.get("ordinal")))
            if key in indexed:return None
            indexed[key]=row
        return indexed
    changes=[];complete=True
    for interface in ("exports","imports"):
        a=index(left,interface);b=index(right,interface)
        if a is None or b is None:complete=False;changes.append({"table":interface,"state":"unavailable_or_duplicate"});continue
        for key in sorted(set(a)|set(b)):
            l=a.get(key);r=b.get(key);status="declared-identity-retained" if l is not None and r is not None else "declared-identity-removed" if l is not None else "declared-identity-added"
            changed=[]
            if l is not None and r is not None:
                for field in ("binding","type","ordinal","forwarded_to"):
                    if l.get(field)!=r.get(field):changed.append(field)
                if changed:status="declared-interface-attribute-changed"
            changes.append({"table":interface,"module":key[0],"name":key[1],"status":status,"changedAttributes":changed,"left":l,"right":r})
    requirements=[]
    if not (compatible_format and same_machine and same_bits):requirements.append("different-or-unestablished-binary-format-machine-width")
    if not complete:requirements.append("incomplete-declared-interface-table")
    if any(r.get("status")=="declared-identity-removed" and r["table"]=="exports" for r in changes):requirements.append("removed-declared-export")
    if any(r.get("status")=="declared-interface-attribute-changed" for r in changes):requirements.append("changed-declared-interface-attribute")
    result={"schema":"asterion.control.static-artifact-compatibility-map/1","leftArtifactSha256":left["sha256"],"rightArtifactSha256":right["sha256"],"sameFormat":compatible_format,"sameMachine":same_machine,"sameBitWidth":same_bits,"completeDeclaredTableComparison":complete,"declaredInterfaceChanges":changes,"knownStructuralObstacles":requirements,"compatibilityCertified":False,"behaviorEquivalent":False,"sourceRecovered":False,"targetExecuted":False,"limitations":["Declared dynamic imports/exports only. Names, widths and static graph shape cannot establish signature, calling convention, layout or behavior.","Identical declared export names are not binary compatibility. Missing or truncated tables are unresolved."]}
    result["receiptSha256"]=hashlib.sha256(json.dumps(result,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    return result
