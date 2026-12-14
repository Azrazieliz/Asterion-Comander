# Maintenance: restart the existing native Control Windows agent only.
# This script never invokes Desktop Commander, ADB or a second remote provider.
param([string]$StateDirectory=(Join-Path $env:LOCALAPPDATA 'AsterionControl'))
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')
. (Join-Path $PSScriptRoot 'control_process_ownership.ps1')
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$state=[IO.Path]::GetFullPath($StateDirectory)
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
# Never interrupt a running build, transfer, stream, session or workflow.
# The authenticated exact process closes admission before granting readiness.
if($workers.Count -gt 0){
  $owner=Read-ControlApiOwner $state
  $listeners=@(Get-NetTCPConnection -State Listen -LocalPort 8911 -ErrorAction SilentlyContinue |
    Where-Object {$_.OwningProcess -eq $owner.pid})
  if($listeners.Count -ne 1 -or -not ($workers.ProcessId -contains $owner.pid)){
    throw 'Current API ownership or listener unavailable; refusing restart'
  }
  $candidate='http://'+$listeners[0].LocalAddress+':8911'
  if($candidate -ne $endpoint -or -not(Test-ControlWorkerUrl $candidate)){
    throw 'Exact API endpoint changed; refusing restart'
  }
  $process=Get-ControlOwnedProcess ([int]$owner.pid) ([double]$owner.process_created)
  $lease=[Guid]::NewGuid().ToString('N')
  $body=@{epoch=$owner.id;lease=$lease}|ConvertTo-Json -Compress
  $headers=@{Authorization=('Bearer '+$env:ASTERION_API_TOKEN)}
  $terminated=$false
  $restartLock=$null
  try{
    $restartLock=Enter-ControlRepairLock (Join-Path $state 'command-api-restart.lock') 0
    $health=Invoke-RestMethod ($endpoint+'/api/v1/health') -Headers $headers -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop
    if($health.restart_contract -ne 2 -or $health.command_api_epoch -cne $owner.id){
      throw 'Native restart contract unavailable'
    }
    $ready=Invoke-RestMethod ($endpoint+'/api/v1/supervision/drain') -Method Post -Body $body -ContentType 'application/json' -Headers $headers -MaximumRedirection 0 -TimeoutSec 15 -ErrorAction Stop
    if($ready.ready -ne $true -or $ready.epoch -cne $owner.id -or $ready.lease -cne $lease -or
        $ready.pid -ne $owner.pid -or [math]::Abs([double]$ready.process_created-[double]$owner.process_created) -gt 0.1){
      throw ('Native API drain refused: '+($ready.blockers -join ','))
    }
    $latest=Read-ControlApiOwner $state
    if($latest.id -cne $owner.id -or $latest.restart_lease -cne $lease){throw 'Exact drain receipt changed'}
    Stop-ControlOwnedProcess $process
    $terminated=$true
  }finally{
    if($restartLock){$restartLock.Dispose()}
    if($restartLock -and -not $terminated -and -not $process.HasExited){
      try{Invoke-RestMethod ($endpoint+'/api/v1/supervision/release') -Method Post -Body $body -ContentType 'application/json' -Headers $headers -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop|Out-Null}catch{}
    }
    $process.Dispose()
  }
}
Start-Sleep -Milliseconds 900
# A separately running Control supervisor may have already brought it back.
if(Publish-VerifiedEndpoint){Write-Output 'CONTROL_ALREADY_RECOVERED';exit 0}
if(-not (Test-ControlWorkerUrl $endpoint)){throw 'Native address changed during restart'}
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
