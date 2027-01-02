# Full-path repair of the EXISTING native Windows worker -> Android agent -> direct WebSocket.
# No new MCP connector, no device re-pair, no credential rotation, no project cleanup.
param([ValidateSet('auto','force')][string]$Mode='auto',
      [ValidatePattern('^[0-9a-f]{32}$')][string]$RepairId,
      [ValidatePattern('^([0-9a-f]{64})?$')][string]$ExpectedScope='')
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_repair_evidence.ps1')
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$state=Join-Path $env:LOCALAPPDATA 'AsterionControl'
$report=Join-Path $state 'full-repair.json'
$steps=[ordered]@{}
function Write-Receipt([string]$phase,[bool]$ok,[string]$error='') {
  $object=[ordered]@{id=$RepairId;mode=$Mode;phase=$phase;ok=$ok;
    updated=([DateTimeOffset]::UtcNow.ToUnixTimeSeconds());steps=$steps;error=$error}
  $tmp=$report+'.new'
  [System.IO.File]::WriteAllText($tmp,($object|ConvertTo-Json -Depth 6 -Compress),
    (New-Object System.Text.UTF8Encoding($false)))
  Move-Item -LiteralPath $tmp -Destination $report -Force
}
try {
  $scopeCheck={Assert-ControlRepairAuthority $state $RepairId $Mode $ExpectedScope}
  & $scopeCheck
  $secret=Join-Path $state 'control-token.txt'
  $hostFile=Join-Path $state 'agent-host.txt'
  if(-not(Test-Path $secret) -or -not(Test-Path $hostFile)){
    throw 'Saved native worker pairing unavailable; credentials preserved'
  }
  $token=(Get-Content $secret -Raw).Trim()
  if($token.Length -lt 32){throw 'Saved worker authorization invalid; no reset performed'}
  $url=Read-ControlWorkerEndpoint $state
  if(-not(Test-ControlWorkerHealth $url $token)){
    $supervisors=@(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue |
      Where-Object {$_.Name -match 'powershell' -and $_.CommandLine -match '(?i)start_windows.ps1'})
    if($supervisors.Count -eq 0){
      $runner=Join-Path $PSScriptRoot 'start_windows.ps1'
      if(-not(Test-Path $runner)){throw 'Native Windows worker supervisor not installed'}
      & $scopeCheck
      Start-Process powershell.exe -ArgumentList @('-NoProfile','-NonInteractive',
        '-ExecutionPolicy','Bypass','-File',('"'+$runner+'"')) -WorkingDirectory $root -WindowStyle Hidden | Out-Null
    }
  }
  $outcome=Measure-ControlRepairLink $state $token 30 $scopeCheck
  foreach($key in $outcome.steps.Keys){$steps[$key]=$outcome.steps[$key]}
  $steps['existing_update_feed']='preserved'
  $steps['private_fallback']='untouched'
  Write-Receipt 'running' $false
  if($Mode -eq 'force'){
    # Restart the SAME authorized Windows worker independently after the repair API
    # request finishes. Existing restart script refuses to interrupt active jobs.
    $launcher=Join-Path $PSScriptRoot 'control_finalize_restart.ps1'
    if(-not(Test-Path $launcher)){throw 'Safe Windows restart finalizer not present'}
    $steps['windows_restart']='scheduled_only_when_idle'
    Write-Receipt 'restarting' $false
    & $scopeCheck
    $arguments=@('-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',('"'+$launcher+'"'),'-RepairId',$RepairId)
    if($ExpectedScope){$arguments+=@('-ExpectedScope',$ExpectedScope)}
    Start-Process powershell.exe -ArgumentList $arguments `
      -WorkingDirectory $root -WindowStyle Hidden -ErrorAction Stop | Out-Null
    exit 0
  }
  Write-Receipt $outcome.phase $outcome.ok $outcome.error
}catch{
  $steps['preservation']='No credentials, user files or app data were cleared'
  Write-Receipt 'failed' $false $_.Exception.Message
  exit 1
}
