# Maintenance: restart the existing native Control Windows agent only.
# This script never invokes Desktop Commander, ADB or a second remote provider.
param([string]$RepairId='', [string]$ExpectedScope='')
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')
if($ExpectedScope){. (Join-Path $PSScriptRoot 'control_repair_evidence.ps1')}
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$state=Join-Path $env:LOCALAPPDATA 'AsterionControl'
$python=Join-Path $root '.venv\Scripts\python.exe'
$secret=Join-Path $state 'control-token.txt'
$hostFile=Join-Path $state 'agent-host.txt'
if(-not(Test-Path $secret)){throw 'Native Control pairing credential missing'}
if(-not(Test-Path $python)){throw 'Native Control Python environment missing'}
if(-not(Test-Path $hostFile)){throw 'Native Control endpoint state missing'}
$endpoint=(Get-Content $hostFile -Raw).Trim()
# Never send the Windows bearer to a saved address that is no longer local.
# If a worker is alive, only its own verified listener can recover the address.
$ip=''
$env:ASTERION_API_TOKEN=(Get-Content $secret -Raw).Trim()
$env:ASTERION_CONTROL_STATE=$state
$env:ASTERION_REMOTE_ROOT=$HOME
$env:ASTERION_ALLOW_SHELL='1'
$env:ASTERION_ENABLE_DISCOVERY='1'
Set-Location $root
$workers=@(Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" |
  Where-Object {$_.CommandLine -match 'uvicorn\s+asterion_remote\.app:app'})
if(-not (Test-ControlWorkerUrl $endpoint)){
  if($workers.Count -gt 0){
    $listeners=@(Get-NetTCPConnection -State Listen -LocalPort 8911 -ErrorAction SilentlyContinue |
      Where-Object {$workers.ProcessId -contains $_.OwningProcess})
    if($listeners.Count -ne 1){throw 'Existing worker address ambiguous; refusing risky restart'}
    $candidate='http://'+$listeners[0].LocalAddress+':8911'
    if(-not (Test-ControlWorkerHealth $candidate $env:ASTERION_API_TOKEN 3)){
      throw 'Existing worker address unverified; refusing risky restart'
    }
    $endpoint=$candidate
  }else{
    $endpoint='http://'+(Get-ControlWorkerAddress $endpoint)+':8911'
  }
}
if(-not (Test-ControlWorkerUrl $endpoint)){throw 'No currently assigned native Control endpoint'}
$ip=([Uri]$endpoint).Host
function Publish-VerifiedEndpoint {
  if(-not (Test-ControlWorkerHealth $endpoint $env:ASTERION_API_TOKEN)){return $false}
  [IO.File]::WriteAllText($hostFile+'.restart',$endpoint,(New-Object Text.UTF8Encoding($false)))
  Move-Item -LiteralPath ($hostFile+'.restart') -Destination $hostFile -Force
  return $true
}
# Owner-confirmed force recovery uses an exclusive admission fence held by
# the exact original worker, including native transfer/folder/session/skill
# and detached command/scanner evidence. Never stop from an idle snapshot.
if($RepairId){
  if(!$ExpectedScope){throw 'Exact original scoped force recovery required'}
  if($workers.Count -ne 1){throw 'Original active Windows worker is absent or ambiguous; no force stop'}
  Assert-ControlRepairAuthority $state $RepairId 'force' $ExpectedScope
  $body=@{request_id=$RepairId;scope_pin=$ExpectedScope;supervisor_pid=$PID}
  $lease=$null;$committed=$false
  function Invoke-RestartFence([string]$Verb,$Payload){
    if($Verb -cnotin @('acquire','commit','release') -or -not(Test-ControlWorkerUrl $endpoint)){
      throw 'Original local worker restart fence unavailable'
    }
    return Invoke-RestMethod ($endpoint+'/api/v1/recovery/restart-fence/'+$Verb) -Method Post -Headers @{Authorization=('Bearer '+$env:ASTERION_API_TOKEN)} -ContentType 'application/json' -Body ($Payload|ConvertTo-Json -Compress) -MaximumRedirection 0 -TimeoutSec 15 -ErrorAction Stop
  }
  function Require-IdleFence($Receipt,[string]$Phase){
    if($null -eq $Receipt -or $Receipt.ok -ne $true -or $Receipt.state -cne $Phase -or
       $Receipt.admission_closed -ne $true -or $Receipt.repair_id -cne $RepairId -or
       $Receipt.lease -cnotmatch '^[0-9a-f]{32}$' -or [int]$Receipt.worker_pid -ne [int]$workers[0].ProcessId -or
       $Receipt.worker_started -cnotmatch '^[0-9]{1,24}$'){
      $reasons=@($Receipt.blockers|ForEach-Object {[string]$_.component+': '+[string]$_.state})
      throw ('Original Windows worker not exclusively idle; no force stop. '+($reasons -join '; '))
    }
  }
  try{
    $held=Invoke-RestartFence 'acquire' $body
    if($held.ok -eq $true -and $held.lease -match '^[0-9a-f]{32}$'){$lease=[string]$held.lease}
    Require-IdleFence $held 'held'
    # Hold a Process object/handle for the exact current worker. A stale PID
    # or a successor worker can never inherit this restart receipt.
    $target=Get-Process -Id ([int]$held.worker_pid) -ErrorAction Stop
    $null=$target.Handle
    if($target.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne [string]$held.worker_started){throw 'Exact worker process changed; no force stop'}
    $body.lease=$lease
    Assert-ControlRepairAuthority $state $RepairId 'force' $ExpectedScope
    $proof=Invoke-RestartFence 'commit' $body
    Require-IdleFence $proof 'committed'
    if($proof.lease -cne $lease -or $proof.worker_started -cne $held.worker_started -or $target.HasExited -or
       $target.StartTime.ToUniversalTime().ToFileTimeUtc().ToString() -cne [string]$proof.worker_started){
      throw 'Original worker process or exclusive admission changed; no force stop'
    }
    $committed=$true
    Assert-ControlRepairAuthority $state $RepairId 'force' $ExpectedScope
    $target.Kill()
    if(-not $target.WaitForExit(5000)){throw 'Original worker exit unconfirmed'}
  }finally{
    # Pre-commit failures explicitly release. A committed fence never
    # reopens in the old worker, even if this finalizer dies: a stop might
    # already be in progress. Once stopped the replacement has a new
    # worker lifetime and no inherited fence.
    if($lease -and -not $committed){
      $body.lease=$lease
      try{Invoke-RestartFence 'release' $body|Out-Null}catch{}
    }
  }
}else{
  # Existing separately authorized local maintenance invocations have no
  # force-repair receipt. Preserve their existing script route.
  # Never interrupt a running build, transfer or other authorized Control job.
try{
  if(-not (Test-ControlWorkerUrl $endpoint)){throw 'Saved worker address no longer local'}
  $running=Invoke-RestMethod ($endpoint+'/api/v1/commands') -Headers @{
    Authorization=('Bearer '+$env:ASTERION_API_TOKEN)
  } -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop
  if($null -eq $running -or $null -eq $running.items){throw 'Native job inventory unavailable'}
  if(@($running.items | Where-Object {$_.status -eq 'running'}).Count -gt 0){
    throw 'Active Control jobs: restart must wait until they finish'
  }
}catch{
  if($_.Exception.Message -match '^Active Control jobs'){throw}
  if($workers.Count -gt 0){throw 'Cannot verify Control is idle; refusing risky restart'}
}
if($ExpectedScope){Assert-ControlRepairAuthority $state $RepairId 'force' $ExpectedScope}
foreach($worker in $workers){Stop-Process -Id $worker.ProcessId -Force -ErrorAction Stop}

}
Start-Sleep -Milliseconds 900
# A separately running Control supervisor may have already brought it back.
if(Publish-VerifiedEndpoint){Write-Output 'CONTROL_ALREADY_RECOVERED';exit 0}
if(-not (Test-ControlWorkerUrl $endpoint)){throw 'Native address changed during restart'}
# If the original worker was stopped under a current grant, preserve service
# restoration even if the request has since retired. If no worker was stopped,
# do not start a new one under a withdrawn owner scope.
if($ExpectedScope -and $workers.Count -eq 0){Assert-ControlRepairAuthority $state $RepairId 'force' $ExpectedScope}
$out=Join-Path $state 'control-worker.stdout.log'
$err=Join-Path $state 'control-worker.stderr.log'
$worker=Start-Process -FilePath $python -ArgumentList @(
  '-m','uvicorn','asterion_remote.app:app','--host',$ip,'--port','8911'
) -WorkingDirectory $root -WindowStyle Hidden -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
for($i=0;$i -lt 25;$i++){
  Start-Sleep -Milliseconds 500
  try{
    if(Publish-VerifiedEndpoint){
      Write-Output ('CONTROL_WORKER_RESTARTED PID='+$worker.Id)
      exit 0
    }
  }catch{}
}
throw 'Native Control worker failed to restart; inspect private logs'
