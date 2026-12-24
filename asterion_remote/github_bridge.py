"""Asterion Control — private GitHub command relay. No ADB, no Desktop Commander.
The only executor is the already authenticated Asterion Control Windows API.
Only operate the private repo explicitly owned by the user; no public endpoints.
"""
import base64, hashlib, io, json, os, re, subprocess, time, urllib.request, urllib.error, urllib.parse
from pathlib import Path
from .command_contract import PC_COMMAND_MAX_CHARS
from .durable_commands import command_fingerprint
from .command_intents import native_command_id, script_binding, SCRIPT_OPS, SCRIPT_BATCH

REPO=os.environ.get('ASTERION_BRIDGE_REPO','Azrazieliz/Asterion-Control-Bridge')
GH='https://api.github.com/repos/'+REPO
PC=os.environ.get('ASTERION_CONTROL_HOST','http://192.168.1.133:8911').rstrip('/')
NAME=re.compile(r'^[A-Za-z0-9][A-Za-z0-9_.-]{2,95}$')
ALLOWED={
 'pc_status':('GET','/api/v1/health'),
 'pc_health':('GET','/api/v1/device-health'),
 'pc_diagnostic_triage':('GET','/api/v1/diagnostics/triage'),
 'pc_diagnostic_snapshot':('GET','/api/v1/diagnostics/snapshot'),
 'pc_diagnostic_coverage':('GET','/api/v1/diagnostics/coverage'),
 'pc_intelligence_capabilities':('GET','/api/v1/intelligence/capabilities'),
 'pc_intelligence_cycles':('GET','/api/v1/intelligence/cycles'),
 'pc_v2_models':('GET','/api/v1/v2/models'),
 'pc_v2_model_candidates':('GET','/api/v1/v2/models/candidates'),
 'pc_repository_context':('POST','/api/v1/v2/engineering/repository/context'),
 'pc_artifact_inspect':('POST','/api/v1/v2/laboratory/artifacts/inspect'),
 'pc_artifact_disassemble':('POST','/api/v1/v2/laboratory/artifacts/disassemble'),
 'pc_artifact_control_flow':('POST','/api/v1/v2/laboratory/artifacts/control-flow'),
 'pc_artifact_compatibility':('POST','/api/v1/v2/laboratory/artifacts/compatibility'),
 'pc_static_file_scan':('POST','/api/v1/v2/security/scan'),
 'pc_v2_skills':('GET','/api/v1/v2/skills'),
 'phone_vpn_status':('GET','/api/v1/phone/diagnostics/vpn'),
 'pc_screen':('GET','/api/v1/screen'),
 'pc_monitors':('GET','/api/v1/monitors'),
 'pc_input':('POST','/api/v1/input'),
 'pc_command':('POST','/api/v1/commands'),
 'pc_jobs':('GET','/api/v1/commands'),
 'pc_scripts':('GET','/api/v1/internal/scripts'),
 'pc_script_run':('POST','/api/v1/internal/scripts/run'),
 'pc_script_parallel':('POST','/api/v1/internal/scripts/batch'),
 'phone_status':('GET','/api/v1/phone'),
 'phone_exit_history':('GET','/api/v1/phone/diagnostics/exit-history'),
 'phone_diagnostic_events':('GET','/api/v1/phone/diagnostics/events'),
 'phone_security_status':('GET','/api/v1/phone/diagnostics/security'),
 'phone_permission_matrix':('GET','/api/v1/phone/diagnostics/permissions'),
 'phone_bridge_status':('GET','/api/v1/phone/bridge/status'),
 'phone_health':('GET','/api/v1/phone/health'),
 'phone_screen':('GET','/api/v1/phone/screen'),
 'phone_screen_status':('GET','/api/v1/phone/screen/status'),
 'phone_screen_detail':('GET','/api/v1/phone/screen/detail'),
 'phone_ui':('GET','/api/v1/phone/ui'),
 'phone_input':('POST','/api/v1/phone/input'),
 'phone_continuation_status':('GET','/api/v1/phone/continuation/status'),
 'phone_continuation_queue':('POST','/api/v1/phone/continuation/queue'),
 'phone_continuation_dispatch':('POST','/api/v1/phone/continuation/dispatch'),
 'phone_chat_new':('POST','/api/v1/phone/chat/new'),
 'phone_apps':('GET','/api/v1/phone/apps'),
 'phone_app_launch':('POST','/api/v1/phone/apps/launch'),
 'phone_continuation_ack':('POST','/api/v1/phone/continuation/ack'),
 'phone_continuation_cancel':('POST','/api/v1/phone/continuation/cancel'),
 'phone_observation_status':('GET','/api/v1/phone/observation/status'),
 'phone_observation_events':('GET','/api/v1/phone/observation/events'),
 'phone_observation_frame':('GET','/api/v1/phone/observation/frame'),
 'phone_observation_get_frame':('GET','/api/v1/phone/observation/frames'),
 'phone_observation_timeline':('GET','/api/v1/phone/observation/timeline'),
 'phone_voice_status':('GET','/api/v1/phone/voice/status'),
 'phone_voice_question':('POST','/api/v1/phone/voice/question'),
 'phone_voice_ack':('POST','/api/v1/phone/voice/ack'),
 'phone_network_status':('GET','/api/v1/phone/network/status'),
 'phone_cycle_status':('GET','/api/v1/phone/cycles/status'),
 'phone_cycle_start':('POST','/api/v1/phone/cycles/start'),
 'phone_cycle_pause':('POST','/api/v1/phone/cycles/pause'),
 'phone_cycle_resume':('POST','/api/v1/phone/cycles/resume'),
 'phone_cycle_stop':('POST','/api/v1/phone/cycles/stop'),
 'phone_cycle_confirm_new_chat':('POST','/api/v1/phone/cycles/confirm-new-chat'),
}

# Use the owner's existing locally paired Android API; avoid stale Windows proxy routes.
PHONE_NATIVE={
 'phone_app_bridges':('GET','/app-bridge/apps'),
 'phone_app_capabilities':('POST','/app-bridge/capabilities'),
 'phone_app_invoke':('POST','/app-bridge/invoke'),
 'phone_app_operation':('POST','/app-bridge/operation'),
 'phone_installed_identity':('GET','/diagnostics/installed-package'),
 'phone_logcat':('GET','/diagnostics/logcat'),
 'phone_voice_settings':('GET','/voice/settings'),
 'phone_voice_configure':('POST','/voice/settings'),
 'phone_voice_status':('GET','/voice/status'),
 'phone_voice_question':('POST','/voice/question'),
 'phone_voice_ack':('POST','/voice/ack'),
 'phone_voice_enable':('POST','/voice/enable'),
 'phone_voice_stop':('POST','/voice/stop'),
 'phone_cycle_status':('GET','/cycles/status'),
 'phone_cycle_queue':('POST','/continuation/queue'),
 'phone_cycle_dispatch':('POST','/continuation/dispatch'),
 'phone_cycle_ack':('POST','/continuation/ack'),
 'phone_cycle_cancel':('POST','/continuation/cancel'),
 'phone_continuation_status':('GET','/continuation/status'),
 'phone_continuation_queue':('POST','/continuation/queue'),
 'phone_continuation_dispatch':('POST','/continuation/dispatch'),
 'phone_continuation_ack':('POST','/continuation/ack'),
 'phone_continuation_cancel':('POST','/continuation/cancel'),
 'phone_network_status':('GET','/network/status'),
 'phone_performance_status':('GET','/performance/status'),
 'phone_performance_mode':('POST','/performance/mode'),
 'phone_performance_optimize':('POST','/performance/optimize'),
}

def git_token():
    r=subprocess.run(['git','credential','fill'],input='protocol=https\nhost=github.com\n\n',
                     text=True,capture_output=True,check=True,timeout=15)
    creds=dict(row.split('=',1) for row in r.stdout.splitlines() if '=' in row)
    value=creds.get('password','')
    if len(value)<20: raise ValueError('Windows Git credentials unavailable')
    return value

def local_token():
    home=Path(os.environ.get('LOCALAPPDATA',str(Path.home()/'AppData'/'Local')))
    for path in [home/'AsterionControl'/'control-token.txt',home/'AsterionRemote'/'token.txt']:
        if path.exists():
            key=path.read_text().strip()
            if len(key)>30: return key
    raise ValueError('Asterion Control Windows credentials unavailable')

# Keep inline results under the existing GitHub contents-read budget, but
# do not reject a valid ordinary frame merely because it exceeds 400 KB.
# An explicitly requested PC region is the exact native rectangle, not
# an automatically downscaled or silently recompressed substitute.
INLINE_PIXEL_LIMIT=640*1024

class _NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,req,fp,code,msg,headers,newurl):
        raise urllib.error.HTTPError(req.full_url,code,"Control redirect refused",headers,fp)


def pixel_receipt(raw,mime):
    from PIL import Image
    media=mime.split(";",1)[0].strip().lower()
    expected={"image/jpeg":"JPEG","image/png":"PNG"}.get(media)
    if expected is None:
        raise ValueError("Unexpected screen content type")
    if not raw or len(raw)>INLINE_PIXEL_LIMIT:
        raise ValueError("Pixel response exceeds inline limit; request a smaller explicit region")
    try:
        with Image.open(io.BytesIO(raw)) as im:
            if im.format!=expected:
                raise ValueError("Screen image format mismatch")
            width,height=im.size
            if width<1 or height<1 or width*height>32_000_000:
                raise ValueError("Invalid screen raster size")
            im.load()
    except (OSError,ValueError,Image.DecompressionBombError) as exc:
        raise ValueError("Invalid or incomplete screen image") from exc
    payload=base64.b64encode(raw).decode("ascii")
    result={"mime":media,"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest(),
            "width":width,"height":height,"image_b64":payload,"decoded_pixels_verified":True}
    # Retain the original receipt contract for existing JPEG readers.
    if media=="image/jpeg":
        result["jpeg_b64"]=payload
        # Avoid storing the same image twice in the GitHub receipt.
        del result["image_b64"]
    return result


def http(url,token,method='GET',body=None,control=False,binary=False):
    hdr={'Authorization':'Bearer '+token,'User-Agent':'Asterion-Control-Private-Bridge/0.1',
         'Accept':('image/jpeg,image/png' if binary else 'application/json') if control else 'application/vnd.github+json'}
    data=None
    if body is not None:
        data=json.dumps(body,ensure_ascii=False).encode('utf-8')
        hdr['Content-Type']='application/json'
    req=urllib.request.Request(url,data=data,headers=hdr,method=method)
    # Never follow a redirected local Control response with its bearer.
    # GitHub's established HTTPS request flow remains unchanged.
    opener=urllib.request.build_opener(urllib.request.ProxyHandler({}),_NoRedirect()) if control else None
    opened=opener.open(req,timeout=20) if opener is not None else urllib.request.urlopen(req,timeout=20)
    with opened as rsp:
        limit=INLINE_PIXEL_LIMIT if binary else 400000
        out=rsp.read(limit+1)
        if len(out)>limit:
            raise ValueError("Pixel response exceeds inline limit; request a smaller explicit region" if binary else "Response too large")
        if binary:
            return pixel_receipt(out,rsp.headers.get('Content-Type',''))
        return json.loads(out)

def gh(path,key,method='GET',body=None):
    return http(GH+path,key,method,body)

def pc(path,key,method='GET',body=None,binary=False):
    if not path.startswith('/api/v1/') or '..' in path: raise ValueError('Invalid Control path')
    return http(PC+path,key,method,body,control=True,binary=binary)

def phone_native(path,method='GET',body=None):
    # Reuse the original paired native WSS-first transport. The old direct
    # private-LAN-only call silently defeated cellular and failed after handover.
    from .phone_bridge import request
    return request(path,method,body,timeout=10.0).json()

_PARTNER_PACKAGE=re.compile(r'[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*){1,12}')
_PARTNER_ACTION=re.compile(r'[a-z][a-z0-9_.-]{0,79}')
_PARTNER_ID=re.compile(r'[A-Za-z0-9_.:-]{8,100}')

def validate_partner_operation(op,args):
    if op=='phone_app_bridges':
        if args:raise ValueError('Discovery takes no arguments')
        return
    allowed={
        'phone_app_capabilities':{'package'},
        'phone_app_invoke':{'package','action','request_id','payload'},
        'phone_app_operation':{'package','request_id','cancel'},
    }[op]
    if set(args)-allowed:raise ValueError('Unsupported partner argument')
    pkg=args.get('package')
    if not isinstance(pkg,str) or not _PARTNER_PACKAGE.fullmatch(pkg):
        raise ValueError('Invalid partner package')
    if op=='phone_app_capabilities':return
    identity=args.get('request_id')
    if not isinstance(identity,str) or not _PARTNER_ID.fullmatch(identity):
        raise ValueError('Invalid durable partner request ID')
    if op=='phone_app_invoke':
        action=args.get('action')
        if not isinstance(action,str) or not _PARTNER_ACTION.fullmatch(action):
            raise ValueError('Invalid signed partner action')
        payload=args.get('payload',{})
        if not isinstance(payload,dict) or len(json.dumps(payload,ensure_ascii=False))>4096:
            raise ValueError('Invalid bounded partner payload')
    elif type(args.get('cancel',False)) is not bool:
        raise ValueError('Cancellation requires explicit boolean consent')

def forward_transfer_request_id(request):
    """Stable identity only for the existing immutable private queue command."""
    identity=request.get("id")
    params=request.get("params",{})
    if not isinstance(params,dict):
        raise ValueError("Invalid transfer arguments")
    supplied=params.get("request_id")
    if "request_id" in params and (not isinstance(supplied,str) or not re.fullmatch(r"[a-f0-9]{32}",supplied)):
        raise ValueError("Invalid transfer request identity")
    if identity is None:
        return supplied
    if not isinstance(identity,str) or not NAME.fullmatch(identity):
        raise ValueError("Invalid bridge command identity")
    expected=hashlib.sha256(("control-transfer:"+identity).encode()).hexdigest()[:32]
    if supplied is not None and supplied!=expected:
        raise ValueError("Transfer request identity differs from immutable queue command")
    return expected

def batch_transfer_request_id(request):
    identity=request.get("id")
    if not isinstance(identity,str) or not NAME.fullmatch(identity):
        raise ValueError("Batch bridge command requires a stable command identity")
    expected=hashlib.sha256(("control-transfer-batch:"+identity).encode()).hexdigest()[:32]
    args=request.get("params",{})
    if not isinstance(args,dict) or ("request_id" in args and args["request_id"]!=expected):
        raise ValueError("Batch identity differs from immutable queue command")
    return expected


def batch_transfer_body(request):
    args=request.get("params",{})
    ident=batch_transfer_request_id(request)
    direction=args.get("direction")
    fields={"direction","request_id"}
    def path_ok(value):
        return isinstance(value,str) and 1<=len(value)<=2048 and not any(ord(c)<32 or ord(c)==127 for c in value)
    if direction=="pc_to_phone":
        fields.add("paths")
        values=args.get("paths")
        if not isinstance(values,list) or not 1<=len(values)<=64 or not all(path_ok(v) for v in values):
            raise ValueError("Select 1–64 authorized Windows file paths")
    elif direction=="phone_to_pc":
        fields.update(("export_ids","destination_folder"))
        values=args.get("export_ids")
        if (not path_ok(args.get("destination_folder")) or not isinstance(values,list) or
            not 1<=len(values)<=64 or not all(isinstance(v,str) and re.fullmatch(r"[a-f0-9]{32}",v) for v in values)):
            raise ValueError("Select prepared export identities and an authorized Windows folder")
    else:raise ValueError("Invalid transfer batch direction")
    if set(args)-fields or len(set(values))!=len(values):
        raise ValueError("Unsupported or duplicate batch selection")
    return dict(args,request_id=ident)


def folder_operation_request_id(request):
    identity=request.get("id")
    if not isinstance(identity,str) or not NAME.fullmatch(identity):
        raise ValueError("Folder operation requires a stable bridge command identity")
    expected=hashlib.sha256(("control-folder-operation:"+identity).encode()).hexdigest()[:32]
    args=request.get("params",{})
    if not isinstance(args,dict) or ("request_id" in args and args["request_id"]!=expected):
        raise ValueError("Folder operation identity differs from immutable queue command")
    return expected


def folder_operation_body(request):
    args=request.get("params",{})
    ident=folder_operation_request_id(request)
    if set(args)-{"request_id","action","source_path","destination_folder"} or args.get("action") not in ("prepare","restore"):
        raise ValueError("Invalid local folder operation")
    for field in ("source_path","destination_folder"):
        path=args.get(field)
        if not isinstance(path,str) or not 1<=len(path)<=2048 or any(ord(c)<32 or ord(c)==127 for c in path):
            raise ValueError("Choose exact authorized Windows paths")
    return dict(args,request_id=ident)


def pc_execution_binding(request):
    operation=request["op"];bridge_id=request.get("id")
    if not isinstance(bridge_id,str) or not NAME.fullmatch(bridge_id):
        raise ValueError("Invalid authorized Bridge command identity")
    args=request.get("params",{})
    if operation in SCRIPT_OPS:
        return script_binding(bridge_id,operation,args)
    if operation!="pc_command" or not isinstance(args,dict) or set(args)-{"command","cwd","request_id"}:
        raise ValueError("Invalid native command arguments")
    command,cwd=args.get("command"),args.get("cwd",".")
    if not isinstance(command,str) or not 1<=len(command)<=PC_COMMAND_MAX_CHARS:
        raise ValueError(f"Command must contain 1–{PC_COMMAND_MAX_CHARS} characters")
    if not isinstance(cwd,str) or not 1<=len(cwd)<=4096 or "\x00" in cwd:
        raise ValueError("Invalid authorized working directory")
    identity=native_command_id(bridge_id,operation)
    if "request_id" in args and args["request_id"]!=identity:
        raise ValueError("Native command identity differs from Bridge admission")
    return {"id":identity,"request_fingerprint":command_fingerprint(command,cwd)}


def run(request,key):
    op=request['op']
    args=request.get('params',{})
    if not isinstance(args,dict): raise ValueError('Invalid arguments')
    if op in SCRIPT_OPS or op=="pc_command" and request.get("id") is not None:
        binding=pc_execution_binding(request)
        return pc(ALLOWED[op][1],key,"POST",dict(args,request_id=binding["id"]))
    if op=="pc_script_batch_status":
        ident=args.get("batch_id")
        if set(args)!={"batch_id"} or not isinstance(ident,str) or not re.fullmatch(r"[a-f0-9]{32}",ident):
            raise ValueError("Invalid retained saved-script batch identity")
        return pc("/api/v1/internal/scripts/batch/"+ident,key)

    # Explicit Windows archive preparation/restoration. Reuse the local
    # authorized folder job; no shell, arbitrary phone URI or new transfer
    # protocol. The subsequent archive transfer is separately authorized.
    if op=="pc_folder_operation_start":
        return pc("/api/v1/phone/folder-operations",key,"POST",folder_operation_body(request))
    if op in ("pc_folder_operation_status","pc_folder_operation_cancel"):
        ident=args.get("operation_id")
        if set(args)!={"operation_id"} or not isinstance(ident,str) or not re.fullmatch(r"[a-f0-9]{32}",ident):
            raise ValueError("Invalid retained folder operation identity")
        endpoint="/api/v1/phone/folder-operations/"+ident
        return pc(endpoint+"/cancel",key,"POST",{}) if op.endswith("_cancel") else pc(endpoint,key)
    # File transfer has its own native queue and does not occupy a shell slot.
    if op=="phone_transfer_batch_start":
        return pc("/api/v1/phone/transfer-batches",key,"POST",batch_transfer_body(request))
    if op=='phone_transfer_start':
        if set(args)-{'pc_path','name','request_id'}:
            raise ValueError('Unsupported transfer arguments')
        path=args.get('pc_path')
        name=args.get('name')
        if not isinstance(path,str) or not 1<=len(path)<=2048 or any(ord(c)<32 for c in path):
            raise ValueError('Invalid authorized source path')
        if name is not None and (not isinstance(name,str) or not 1<=len(name)<=180 or
            name.startswith('.') or any(c in name for c in ('/','\\',':')) or
            any(ord(c)<32 or ord(c)==127 for c in name)):
            raise ValueError('Invalid transfer destination name')
        identity=forward_transfer_request_id(request)
        body=dict(args)
        if identity is not None:body["request_id"]=identity
        return pc('/api/v1/phone/transfers',key,'POST',body)
    # Both directions reuse the same native transfer queue and durable
    # receipts. Reverse reads require an owner-prepared, expiring phone export;
    # Windows never supplies an arbitrary Android path or content URI.
    if op=="phone_export_list":
        if args:raise ValueError("Export inventory takes no arguments")
        return pc("/api/v1/phone/exports",key)
    if op in ("phone_transfer_resume","phone_export_receive","phone_export_resume","phone_export_receipt"):
        fields={"pc_path"}
        if op not in ("phone_export_receive","phone_export_receipt"):fields.add("transfer_id")
        if op!="phone_transfer_resume":fields.add("export_id")
        if set(args)!=fields:raise ValueError("Invalid native transfer arguments")
        path=args.get("pc_path")
        if not isinstance(path,str) or not 1<=len(path)<=2048 or any(ord(c)<32 or ord(c)==127 for c in path):
            raise ValueError("Invalid authorized Windows file path")
        for field in fields-{"pc_path"}:
            value=args[field]
            if not isinstance(value,str) or not re.fullmatch(r"[a-f0-9]{32}",value):
                raise ValueError("Invalid retained transfer or export identity")
        body={k:v for k,v in args.items() if k!="transfer_id"}
        if op=="phone_transfer_resume":
            endpoint="/api/v1/phone/transfers/"+args["transfer_id"]+"/resume"
        elif op=="phone_export_resume":
            endpoint="/api/v1/phone/exports/"+args["transfer_id"]+"/resume"
        elif op=="phone_export_receipt":
            endpoint="/api/v1/phone/exports/receipt"
        else:
            endpoint="/api/v1/phone/exports/receive"
        return pc(endpoint,key,"POST",body)
    if op in ('phone_transfer_status','phone_transfer_cancel'):
        ident=args.get('transfer_id')
        if set(args)!={'transfer_id'} or not isinstance(ident,str) or not re.fullmatch('[0-9a-f]{32}',ident):
            raise ValueError('Invalid native transfer ID')
        path='/api/v1/phone/transfers/'+ident
        return pc(path+'/cancel',key,'POST',{}) if op=='phone_transfer_cancel' else pc(path,key)
    if op in ('pc_job_status','pc_job_stop'):
        ident=args.get('job_id','')
        if set(args)!={'job_id'} or not isinstance(ident,str) or not re.fullmatch('[0-9a-f]{32}',ident):
            raise ValueError('Invalid job ID')
        path='/api/v1/commands/'+ident
        if op=='pc_job_status':
            return pc(path,key)
        # Reuse the native managed-process stop API, not an arbitrary PID,
        # shell command, or extra execution slot. An acknowledgement is not
        # evidence that a command stopped; observe the exact managed job.
        before=pc(path,key)
        if not isinstance(before,dict) or before.get('id')!=ident:
            raise RuntimeError('Managed job identity not verified')
        if before.get('status')=='finished' and type(before.get('exit_code')) is int:
            return {'id':ident,'status':'finished','exit_code':before['exit_code'],
                    'already_finished':True,'stop_verified':True}
        if before.get('status')!='running' or before.get('exit_code') is not None:
            raise RuntimeError('Managed job state not verified')
        stopped=pc(path+'/stop',key,'POST',{})
        if not isinstance(stopped,dict) or stopped.get('ok') is not True:
            raise RuntimeError('Managed job stop not acknowledged')
        after=pc(path,key)
        if (not isinstance(after,dict) or after.get('id')!=ident or
                after.get('status')!='finished' or type(after.get('exit_code')) is not int):
            raise RuntimeError('Managed job stop not independently verified')
        return {'id':ident,'status':'finished','exit_code':after['exit_code'],
                'already_finished':False,'stop_verified':True}
    if op in PHONE_NATIVE:
        method,path=PHONE_NATIVE[op]
        if op in ('phone_app_bridges','phone_app_capabilities','phone_app_invoke','phone_app_operation'):
            validate_partner_operation(op,args)
        if method=='GET' and args:raise ValueError('GET takes no arguments')
        if op=='phone_voice_configure' and (
            not isinstance(args.get('rate'),(int,float)) or not 0.85<=args['rate']<=1.15
            or not isinstance(args.get('pitch'),(int,float)) or not 0.90<=args['pitch']<=1.10):
            raise ValueError('Invalid natural voice settings')
        if op=='phone_voice_question' and (not isinstance(args.get('text'),str)
            or not 1<=len(args['text'])<=700):raise ValueError('Voice question must contain 1-700 characters')
        if op=='phone_performance_mode' and args.get('mode') not in ('automatic','foreground','full','quiet'):
            raise ValueError('Invalid performance mode')
        return phone_native(path,method,args if method=='POST' else None)
    if op not in ALLOWED:raise ValueError('Unsupported operation')
    method,path=ALLOWED[op]
    if op=='pc_repository_context':
        required={'root','project','revision','scopes','operation'}
        optional={'branch','path','first_line','last_line','symbol','after','after_line','category','limit'}
        if not required<=set(args) or set(args)-required-optional:
            raise ValueError('Exact repository context arguments required')
        if not isinstance(args['revision'],str) or not re.fullmatch(r'[a-f0-9]{40}',args['revision']):
            raise ValueError('Exact committed revision required')
        if args['operation'] not in ('catalog','read','symbols','find_symbol'):
            raise ValueError('Unsupported repository context operation')
    if op=='pc_artifact_compatibility':
        if set(args)!={'left','right'} or any(not isinstance(artifact,dict) or set(artifact)!={'path','expected_sha256'} or not isinstance(artifact['path'],str) or not 1<=len(artifact['path'])<=2048 or not isinstance(artifact['expected_sha256'],str) or not re.fullmatch(r'[a-f0-9]{64}',artifact['expected_sha256']) for artifact in args.values()):
            raise ValueError('Two exact authorized artifact paths and digests required')
    if op=='pc_artifact_inspect':
        if set(args)!={'path','expected_sha256'} or not isinstance(args['path'],str) or not 1<=len(args['path'])<=2048 or not isinstance(args['expected_sha256'],str) or not re.fullmatch(r'[a-f0-9]{64}',args['expected_sha256']):
            raise ValueError('Exact authorized artifact path and digest required')
    if op in ('pc_artifact_disassemble','pc_artifact_control_flow'):
        required={'path','expected_sha256','section','offset','length'}
        if (set(args)!=required if op=='pc_artifact_disassemble' else not required<=set(args)<=required|{'entry_addresses'}) or not isinstance(args['path'],str) or not 1<=len(args['path'])<=2048 or not isinstance(args['expected_sha256'],str) or not re.fullmatch(r'[a-f0-9]{64}',args['expected_sha256']):
            raise ValueError('Exact authorized artifact path and digest required')
        if any(type(args[key]) is not int for key in ('section','offset','length')) or not (0<=args['section']<96 and 0<=args['offset']<=64*1024*1024 and 1<=args['length']<=16384):
            raise ValueError('Invalid bounded decode window')
        if 'entry_addresses' in args and (not isinstance(args['entry_addresses'],list) or not 1<=len(args['entry_addresses'])<=64 or any(type(a) is not int or a<0 for a in args['entry_addresses'])):
            raise ValueError('Invalid exact decoded entry addresses')
    if op=='pc_static_file_scan':
        if set(args)-{'path','profile'} or not isinstance(args.get('path'),str) or not 1<=len(args['path'])<=2048 or args.get('profile','auto') not in ('auto','quick','standard','deep'):
            raise ValueError('Invalid static file scan request')
    if op=='phone_diagnostic_events':
        # Authenticated native Android Control *own-process* telemetry only.
        # Query values are fixed scalar cursors, never arbitrary URLs/paths.
        if set(args)-{'since','limit'}:
            raise ValueError('Unsupported phone journal argument')
        since=args.get('since',0)
        limit=args.get('limit',60)
        if type(since) is not int or not 0<=since<2**62:
            raise ValueError('Invalid phone journal cursor')
        if type(limit) is not int or not 1<=limit<=80:
            raise ValueError('Invalid phone journal limit')
        return pc(path+'?'+urllib.parse.urlencode({'since':since,'limit':limit}),key)
    if op=='pc_diagnostic_snapshot':
        allowed={'app','lookback_minutes','limit','phone'}
        if set(args)-allowed:
            raise ValueError('Unsupported diagnostic snapshot argument')
        app=args.get('app','')
        if not isinstance(app,str) or (app and not NAME.fullmatch(app)):
            raise ValueError('Invalid diagnostic snapshot app')
        for name,minimum,maximum in (
            ('lookback_minutes',1,10080),('limit',1,3000)):
            value=args.get(name)
            if value is not None and (type(value) is not int or
                                     not minimum<=value<=maximum):
                raise ValueError('Invalid diagnostic snapshot bound '+name)
        if 'phone' in args and type(args['phone']) is not bool:
            raise ValueError('Invalid diagnostic snapshot phone flag')
        query=urllib.parse.urlencode(args)
        return pc(path+('?' + query if query else ''),key)
    if op=='pc_diagnostic_triage':
        # Explicit read-only operation; never allow arbitrary API paths or
        # unbounded results through a GitHub fallback response.
        allowed={'app','lookback_minutes','limit','stale_after_seconds'}
        if set(args)-allowed:
            raise ValueError('Unsupported diagnostic query parameter')
        app=args.get('app','')
        if not isinstance(app,str) or (app and not NAME.fullmatch(app)):
            raise ValueError('Invalid diagnostic app')
        ranges={'lookback_minutes':(1,10080),'limit':(1,3000),
                'stale_after_seconds':(30,86400)}
        for name,(minimum,maximum) in ranges.items():
            value=args.get(name)
            if value is not None and (type(value) is not int or
                                     not minimum<=value<=maximum):
                raise ValueError('Invalid diagnostic bound '+name)
        query=urllib.parse.urlencode(args)
        return pc(path+('?' + query if query else ''),key)
    if op=='pc_screen':
        # The existing screenshot route accepts a monitor and encoder
        # quality; add explicit monitor-relative native rectangle and format.
        allowed={"monitor","quality","format","left","top","width","height"}
        if set(args)-allowed:
            raise ValueError("Unsupported screenshot argument")
        for field,lo,hi in (("monitor",0,16),("quality",25,95),("left",0,32768),
                            ("top",0,32768),("width",1,16384),("height",1,16384)):
            if field in args and (type(args[field]) is not int or not lo<=args[field]<=hi):
                raise ValueError("Invalid screenshot bound "+field)
        if "format" in args and args["format"] not in ("jpeg","png"):
            raise ValueError("Invalid screenshot format")
        region={"left","top","width","height"}
        if args.keys()&region and not region<=args.keys():
            raise ValueError("Screenshot region requires left, top, width and height")
        return pc(path+("?" + urllib.parse.urlencode(args) if args else ""),key,binary=True)
    if op=='phone_screen_detail':
        fields=("left","top","width","height")
        if set(args)!=set(fields) or any(type(args[k]) is not int or not 0<=args[k]<=8192 for k in fields):
            raise ValueError("Invalid native pixel bounds")
        if (not 0<args["width"]*args["height"]<=131072 or
                args["left"]+args["width"]>8192 or args["top"]+args["height"]>8192):
            raise ValueError("Native detail region exceeds bounds")
        result=pc(path+"?"+urllib.parse.urlencode(args),key,binary=True)
        if result.get("mime")!="image/png" or (result.get("width"),result.get("height"))!=(args["width"],args["height"]):
            raise ValueError("Native detail dimensions or encoding differ from request")
        return result
    if op=='phone_observation_get_frame':
        frame=args.get("frame_id")
        if set(args)!={"frame_id"} or not isinstance(frame,str) or not re.fullmatch(r"frame-[0-9]{10,15}\.jpg",frame):
            raise ValueError("Invalid recorded phone frame identity")
        return pc(path+"/"+frame,key,binary=True)
    if method=='GET' and args:raise ValueError('GET takes no body')
    if op=='pc_command' and (not isinstance(args.get('command'),str) or
                            not 1<=len(args['command'])<=PC_COMMAND_MAX_CHARS):
        raise ValueError(f'Command must contain 1–{PC_COMMAND_MAX_CHARS} characters')
    if op=='pc_input' and args.get('action') not in ('click','double_click','right_click','move','drag',
                                                     'scroll','type','hotkey','press','mouse_down','mouse_up'):
        raise ValueError('Invalid PC action')
    if op=='phone_input' and args.get('action') not in ('tap','swipe','long_press','back','home','recents',
                                                        'notifications','type','click_text'):
        raise ValueError('Invalid Android action')
    return pc(path,key,method,args if method=='POST' else None,
              binary=op in ('pc_screen','phone_screen','phone_observation_frame'))

def content_get(folder,name,key):
    item=gh('/contents/'+folder+'/'+urllib.parse.quote(name)+'?ref=main',key)
    raw=base64.b64decode(item['content'])
    if len(raw)>24000:raise ValueError('Command too large')
    return json.loads(raw)

def content_put(folder,name,value,key,sha=None):
    body={'message':'Asterion Control '+folder+': '+name,
          'content':base64.b64encode(json.dumps(value,ensure_ascii=False,separators=(',',':')).encode()).decode(),
          'branch':'main'}
    if sha:body['sha']=sha
    return gh('/contents/'+folder+'/'+name,key,'PUT',body)

def cycle(github,local):
    """Two directory reads per scan; no O(N) per-command GitHub requests.

    The previous implementation requested a separate result for *every* historical
    command on *every* poll, rapidly exhausted GitHub API quotas, and starved
    new Control requests. Existing result files remain the durable execution log.
    """
    try:
        items=gh('/contents/commands?ref=main',github)
    except urllib.error.HTTPError as exc:
        if exc.code==404:return 0
        raise
    try:
        prior=gh('/contents/results?ref=main',github)
    except urllib.error.HTTPError as exc:
        if exc.code==404:prior=[]
        else:raise
    completed_names={entry.get('name') for entry in prior if isinstance(entry,dict)}
    completed=0
    for item in items:
        filename=item.get('name','')
        ident=filename[:-5] if filename.endswith('.json') else ''
        if not NAME.fullmatch(ident) or filename in completed_names:
            continue
        content_put('results',filename,{'id':ident,'ok':False,'status':'running'},github)
        completed_names.add(filename)
        start=time.monotonic()
        try:
            request=content_get('commands',filename,github)
            if request.get('id')!=ident or not isinstance(request.get('op'),str):
                raise ValueError('Request identity mismatch')
            result=run(request,local)
            final={'id':ident,'ok':True,'status':'complete',
                   'elapsed_ms':int((time.monotonic()-start)*1000),'result':result}
        except Exception as exc:
            final={'id':ident,'ok':False,'status':'error',
                   'elapsed_ms':int((time.monotonic()-start)*1000),
                   'error':str(exc)[:500]}
        old=gh('/contents/results/'+filename+'?ref=main',github)
        content_put('results',filename,final,github,old['sha'])
        print('Completed',ident,final['status'],flush=True)
        completed+=1
    return completed

def main():
    github=git_token()
    meta=gh('',github)
    if meta.get('full_name','').lower()!=REPO.lower() or not meta.get('private',False):
        raise ValueError('Bridge repository MUST be private and owner-authorized')
    key=local_token()
    print('Asterion Control private GitHub bridge ready:',REPO,flush=True)
    errors=0
    while True:
        try:
            cycle(github,key)
            errors=0
            time.sleep(5)
        except KeyboardInterrupt:return
        except Exception as exc:
            errors+=1
            print('Bridge temporarily unavailable:',type(exc).__name__,str(exc)[:100],flush=True)
            time.sleep(min(60,5*(errors+1)))

if __name__=='__main__':
    # Retired REST polling is not allowed to run as a competing worker.
    # It scans old command directories and hits GitHub's contents API
    # directory limits. All launched transports share the durable Git
    # worktree journal and explicit commands/active queue.
    from .github_bridge_git import main as git_main
    git_main()
