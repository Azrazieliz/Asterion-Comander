# Maintenance: restart the existing native Control Windows agent only.
# This script never invokes Desktop Commander, ADB or a second remote provider.
param([string]$StateDirectory=(Join-Path $env:LOCALAPPDATA 'AsterionControl'))
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')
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
foreach($worker in $workers){Stop-Process -Id $worker.ProcessId -Force -ErrorAction Stop}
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
