"""Canonical saved-script intent shared by the private Bridge and native API.

No command payload or local authorization is invented by the transport.
The execution store separately retains and checks the resolved native spec.
"""
import re
from .durable_commands import fingerprint

SCRIPT_ID=re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.-]{0,79}$")
NATIVE_ID=re.compile(r"^[a-f0-9]{32}$")
SCRIPT_RUN="pc_script_run"
SCRIPT_BATCH="pc_script_parallel"
SCRIPT_OPS=frozenset((SCRIPT_RUN,SCRIPT_BATCH))


def script_intent(value):
    if not isinstance(value,dict) or set(value)-{"script_id","arguments","cwd"}:
        raise ValueError("Invalid saved script fields")
    script=value.get("script_id")
    args=value.get("arguments",[])
    cwd=value.get("cwd",".")
    if (not isinstance(script,str) or not SCRIPT_ID.fullmatch(script)
        or not isinstance(args,list) or len(args)>32
        or any(not isinstance(a,str) or len(a)>4096 or "\x00" in a for a in args)
        or not isinstance(cwd,str) or not 1<=len(cwd)<=4096 or "\x00" in cwd):
        raise ValueError("Invalid saved script intent")
    return {"script_id":script,"arguments":args,"cwd":cwd}


def script_batch_intent(value):
    if not isinstance(value,dict) or set(value)-{"jobs","mode"}:
        raise ValueError("Invalid script batch fields")
    mode=value.get("mode","parallel")
    jobs=value.get("jobs")
    if mode not in ("parallel","sequential") or not isinstance(jobs,list) or not 1<=len(jobs)<=16:
        raise ValueError("Invalid script batch")
    return {"mode":mode,"jobs":[script_intent(job) for job in jobs]}


def script_fingerprint(value,batch=False):
    return fingerprint({"kind":"saved_script_batch" if batch else "saved_script",
                        "intent":script_batch_intent(value) if batch else script_intent(value)})


def native_command_id(bridge_id,operation):
    namespace={"pc_command":"asterion-control-pc-command-v1",SCRIPT_RUN:"asterion-control-pc-script-v1",
               SCRIPT_BATCH:"asterion-control-pc-script-batch-v1"}[operation]
    return fingerprint({"namespace":namespace,"bridge_id":bridge_id})[:32]


def script_binding(bridge_id,operation,args):
    if operation not in SCRIPT_OPS or not isinstance(args,dict):
        raise ValueError("Invalid saved script operation")
    native=native_command_id(bridge_id,operation)
    if "request_id" in args and args["request_id"]!=native:
        raise ValueError("Native script identity differs from Bridge admission")
    raw={k:v for k,v in args.items() if k!="request_id"}
    batch=operation==SCRIPT_BATCH
    data=script_batch_intent(raw) if batch else script_intent(raw)
    result={"id":native,"request_fingerprint":script_fingerprint(data,batch)}
    if batch:result.update(mode=data["mode"],children_total=len(data["jobs"]))
    return result


def batch_outcome(binding,receipt):
    """Return pending/complete/error/uncertain plus checked child evidence."""
    count=binding.get("children_total")
    rows=receipt.get("jobs")
    if (receipt.get("kind")!="command_batch" or receipt.get("mode")!=binding.get("mode")
        or type(count) is not int or not 1<=count<=16 or not isinstance(rows,list) or len(rows)!=count):
        return "uncertain",[]
    checked=[]
    for i,job in enumerate(rows):
        if not isinstance(job,dict):return "uncertain",[]
        exact=fingerprint({"batch":binding["id"],"ordinal":i})[:32]
        phase=job.get("phase")
        code=job.get("exit_code")
        if (job.get("id")!=exact or job.get("durable_contract")!=1
            or phase not in ("waiting","claimed","recording","running","finished","failed","cancelled","outcome_unknown")
            or type(job.get("stop_requested")) is not bool
            or code is not None and type(code) is not int):
            return "uncertain",[]
        checked.append({"id":exact,"phase":phase,"exit_code":code,"stop_requested":job["stop_requested"]})
    phase=receipt.get("phase")
    if phase in ("claimed","running"):return "pending",checked
    if phase not in ("finished","failed","cancelled","outcome_unknown") or type(receipt.get("stop_requested")) is not bool:
        return "uncertain",checked
    if any(row["phase"] in ("waiting","claimed","recording","running","outcome_unknown") for row in checked):
        return "uncertain",checked
    good=all(row["phase"]=="finished" and row["exit_code"]==0 and not row["stop_requested"] for row in checked)
    if phase=="finished" and good and receipt["stop_requested"] is False:return "complete",checked
    if phase in ("failed","cancelled"):return "error",checked
    return "uncertain",checked
