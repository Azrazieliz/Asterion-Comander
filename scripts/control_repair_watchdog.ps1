# Independent full-path Control watchdog, scheduled once/minute by the owner.
# Never delete credentials, re-pair devices, touch user files or replace unrelated services.
$ErrorActionPreference='Continue'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$state=Join-Path $env:LOCALAPPDATA 'AsterionControl'
# Owner-initiated hard relay recovery: prevent the minute watchdog from
# recreating a relay while its original Git worktree is being backed up.
$gitMaintenance=Test-Path (Join-Path $state 'control-relay-maintenance.lock')
. (Join-Path $PSScriptRoot 'control_process_ownership.ps1')
$bridgeLog=Join-Path $state 'control-watchdog-recovery.log'
# Independent tick evidence does not establish phone or Windows API health.
try{
  $target=Join-Path $state 'control-watchdog-health.json'
  $tmp=$target+'.'+[Guid]::NewGuid().ToString('N')+'.incoming'
  $evidence=@{schema=1;component='independent_watchdog';observed_utc=[datetimeoffset]::UtcNow.ToString('o')}|ConvertTo-Json -Compress
  [IO.File]::WriteAllText($tmp,$evidence,(New-Object Text.UTF8Encoding($false)))
  if(Test-Path -LiteralPath $target){[IO.File]::Replace($tmp,$target,$null)}else{[IO.File]::Move($tmp,$target)}
}catch{if($tmp){Remove-Item -LiteralPath $tmp -ErrorAction SilentlyContinue}}
# Supervise the existing native phone relay independently. The Windows
# command API and the phone's TLS ingress are separate failure domains.
# Never revive a historical public forwarding/tunnel from a retained flag.
$env:ASTERION_CONTROL_STATE=$state
$nativeRelayOk=$false
$nativeLastRestartFile=Join-Path $state 'native-wss-last-restart.txt'
try {
  $probe=Invoke-RestMethod 'http://127.0.0.1:8995/healthz' -TimeoutSec 2
  $nativeRelayOk=($probe.ok -and $probe.service -eq 'asterion-native-phone-wss')
}catch{}
if(-not $nativeRelayOk){
  $occupied=@(Get-NetTCPConnection -State Listen -LocalPort 8995 -ErrorAction SilentlyContinue)
  $launching=@(Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" -ErrorAction SilentlyContinue |
    Where-Object {$_.CommandLine -match 'asterion_remote\.native_phone_relay:app'})
  if($occupied.Count -eq 0 -and $launching.Count -gt 0){
    try{if(Stop-ControlUnadmittedRelay $state){Add-Content $bridgeLog ('Stalled unadmitted native relay terminated; next tick restarts '+(Get-Date -Format o))}}catch{Add-Content $bridgeLog ('Native relay startup identity unavailable; no unsafe restart '+(Get-Date -Format o))}
  }
  # An existing launch may not have bound its port yet. Never start a second
  # instance, and do not touch an unknown process occupying the private port.
  if($occupied.Count -eq 0 -and $launching.Count -eq 0 -and
      (Test-Path -LiteralPath (Join-Path $state 'phone-pairing.json'))){
    $python=Join-Path $root '.venv\Scripts\python.exe'
    if(Test-Path -LiteralPath $python){
      Start-Process -FilePath $python -ArgumentList @('-m','uvicorn',
        'asterion_remote.native_phone_relay:app','--host','127.0.0.1','--port','8995') `
        -WorkingDirectory $root -WindowStyle Hidden `
        -RedirectStandardOutput (Join-Path $state 'native-wss.stdout.log') `
        -RedirectStandardError (Join-Path $state 'native-wss.stderr.log')|Out-Null
    }
  }
}

# Monitor the private command relay independently of Windows API health.
# A live process is NOT proof it has fetched or acknowledged a command.
# This block must run BEFORE API failure branches that exit this watchdog.
if(-not $gitMaintenance){
$bridge=@(Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" -ErrorAction SilentlyContinue |
  Where-Object {$_.CommandLine -match '(?i)(^|\s)-m\s+asterion_remote\.github_bridge_git(\s|$)'})
# On Windows, a venv python.exe launcher can keep its real python.exe child
# alive under the SAME -m module invocation. That is ONE logical relay, not
# two independent workers. Only collapse a directly related, nearly
# simultaneous parent/child pair. Preserve the duplicate-worker guard for
# unrelated processes and for any other process topology.
if($bridge.Count -eq 2){
  $child=@($bridge | Where-Object {$bridge.ProcessId -contains $_.ParentProcessId})
  if($child.Count -eq 1){
    $parent=@($bridge | Where-Object {$_.ProcessId -eq $child[0].ParentProcessId})
    if($parent.Count -eq 1){
      $startGap=[math]::Abs(($child[0].CreationDate-$parent[0].CreationDate).TotalSeconds)
      # Windows venv launcher -> executing Python child can take tens of
      # seconds to initialize. A five-second gap falsely classified the
      # owner's verified 26-second parent/child pair as duplicate relays.
      # Still require exact parent PID, known module and bounded launch gap.
      if($startGap -le 120){
        # Prefer the executing child for safe idle-only restart: the waiting
        # venv launcher and existing supervisor will observe its termination.
        $bridge=@($child[0])
      }
    }
  }
}
$bridgeHealthFile=Join-Path $state 'control-git-bridge-health.json'
$bridgeRestartFile=Join-Path $state 'control-git-bridge-last-recovery.txt'
$bridgeLog=Join-Path $state 'control-watchdog-recovery.log'
$bridgeLauncher=Join-Path $PSScriptRoot 'start_git_bridge.ps1'
if($bridge.Count -eq 0){
  if(Test-Path $bridgeLauncher){
    # The existing launcher owns a mutex; never create a second relay.
    Start-Process powershell.exe -ArgumentList @('-NoProfile','-NonInteractive',
      '-ExecutionPolicy','Bypass','-File',('"'+$bridgeLauncher+'"')) `
      -WorkingDirectory $root -WindowStyle Hidden | Out-Null
    Add-Content $bridgeLog ('Git bridge missing; supervised launcher invoked '+(Get-Date -Format o))
  }
}elseif($bridge.Count -eq 1){
  $current=$bridge[0]
  $health=$null
  try {
    if(Test-Path $bridgeHealthFile){
      $health=Get-Content $bridgeHealthFile -Raw -ErrorAction Stop |
        ConvertFrom-Json -ErrorAction Stop
    }
  }catch{
    Add-Content $bridgeLog ('Git bridge heartbeat unreadable '+(Get-Date -Format o))
  }
  $ageSeconds=0.0
  if($health -and $health.heartbeat_utc){
    try{
      $ageSeconds=([datetimeoffset]::UtcNow -
        [datetimeoffset]::Parse([string]$health.heartbeat_utc)).TotalSeconds
    }catch{$ageSeconds=99999.0}
  }else{
    $ageSeconds=([datetimeoffset]::UtcNow -
      [datetimeoffset]$current.CreationDate.ToUniversalTime()).TotalSeconds
  }
  $syncAgeSeconds=0.0
  if($health -and $health.last_sync_utc){
    try{
      $syncAgeSeconds=([datetimeoffset]::UtcNow -
        [datetimeoffset]::Parse([string]$health.last_sync_utc)).TotalSeconds
    }catch{$syncAgeSeconds=99999.0}
  }elseif($ageSeconds -gt 0){$syncAgeSeconds=$ageSeconds}
  $errorCount=if($health){[int]$health.consecutive_errors}else{0}
  $stalled=($ageSeconds -ge 360)
  if(-not $stalled -and $errorCount -ge 4 -and $syncAgeSeconds -ge 600){
    Add-Content $bridgeLog ('Git dependency unavailable; live worker not restarted '+(Get-Date -Format o))
  }
  if($stalled){
    # Inflight operations may have already touched the phone or PC.
    # Never replay or terminate that worker without a durable receipt.
    $inflight=if($health){[string]$health.inflight_id}else{''}
    if(-not [string]::IsNullOrWhiteSpace($inflight)){
      Add-Content $bridgeLog ('Bridge stalled with uncertain in-flight action; NOT restarted '+(Get-Date -Format o))
    }else{
      # The Git relay and native Windows job host are separate processes.
      # Native jobs survive relay restart; accepted jobs reconcile via durable
      # receipts. Blocking on a full/unavailable native job list prevented
      # automatic recovery even when the relay had no in-flight operation.
      # The inflight_id safety guard above is unchanged.
      $cooldown=Test-ControlRecoveryCooldown $bridgeRestartFile
      $cooldownReason='recent_or_unreadable_recovery'
      if($cooldown){
        # The dispatch lock prevents the exact worker from resuming an
        # operation between an idle heartbeat read and process termination.
        $dispatch=$null
        $owned=$null
        try {
          if(-not $health -or $health.schema -ne 2 -or $health.pid -ne $current.ProcessId){
            throw 'Legacy or missing bridge ownership evidence'
          }
          $dispatch=Enter-ControlRepairLock (Join-Path $state 'control-git-bridge-dispatch.lock') 0
          $latest=Get-Content -LiteralPath $bridgeHealthFile -Raw -ErrorAction Stop | ConvertFrom-Json -ErrorAction Stop
          if($latest.pid -ne $health.pid -or $latest.process_created -ne $health.process_created -or
              -not [string]::IsNullOrWhiteSpace([string]$latest.inflight_id) -or
              $latest.phase -notin @('idle','retrying','syncing','publishing') -or
              ([datetimeoffset]::UtcNow-[datetimeoffset]::Parse([string]$latest.heartbeat_utc)).TotalSeconds -lt 360){
            throw 'Exact stale idle bridge evidence unavailable'
          }
          $owned=Get-ControlOwnedProcess ([int]$latest.pid) ([double]$latest.process_created)
          Set-ControlRecoveryAttempt $bridgeRestartFile
          Stop-ControlOwnedProcess $owned
          Add-Content $bridgeLog ('Stalled idle private Git bridge restarted '+(Get-Date -Format o))
        }catch{
          Add-Content $bridgeLog ('Bridge restart deferred: admission or process ownership unavailable '+(Get-Date -Format o))
        }finally{
          if($owned){$owned.Dispose()}
          if($dispatch){$dispatch.Dispose()}
        }
      }else{
        Add-Content $bridgeLog ('Stalled Git bridge restart deferred cooldown='+
          $cooldown+' cooldownReason='+$cooldownReason+' '+(Get-Date -Format o))
      }
    }
  }
}elseif($bridge.Count -gt 1){
  # Two relays would risk duplicate phone actions. Do not kill blindly.
  Add-Content $bridgeLog ('Multiple Git relay workers detected; manual inspection required '+(Get-Date -Format o))
}

} # Git maintenance never suppresses native relay/API supervision.

if($nativeRelayOk){
  $rpcStatus=0
  try{ $rpcStatus=[int](Invoke-WebRequest 'http://127.0.0.1:8995/phone/rpc' -Method Get -UseBasicParsing -TimeoutSec 2).StatusCode }
  catch{if($_.Exception.Response){$rpcStatus=[int]$_.Exception.Response.StatusCode}}
  if($rpcStatus -eq 404){
    try{
      if(Stop-ControlDrainedRelay $state $nativeLastRestartFile){Add-Content $bridgeLog ('Native RPC route absent; exact drained relay terminated '+(Get-Date -Format o))}
      else{Add-Content $bridgeLog ('Native RPC route absent; drain deferred '+(Get-Date -Format o))}
    }catch{Add-Content $bridgeLog ('Native relay restart evidence unavailable '+(Get-Date -Format o))}
  }
}

$hostFile=Join-Path $state 'agent-host.txt'
$key=Join-Path $state 'control-token.txt'
if(-not(Test-Path -LiteralPath $key)){
  Add-Content $bridgeLog ('Existing Windows authorization missing; no credential regenerated '+(Get-Date -Format o))
  exit 1
}
$token=(Get-Content -LiteralPath $key -Raw).Trim()
if($token.Length -lt 32){exit 2}
$url=if(Test-Path -LiteralPath $hostFile){(Get-Content -LiteralPath $hostFile -Raw).Trim()}else{''}
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')
$workerOk=Test-ControlWorkerHealth $url $token

$missesFile=Join-Path $state 'control-watchdog-misses.txt'
$misses=0
if($workerOk){
  Set-Content -LiteralPath $missesFile -Value '0' -NoNewline -Encoding ASCII
}else{
  if(Test-Path $missesFile){[void][int]::TryParse((Get-Content $missesFile -Raw).Trim(),[ref]$misses)}
  $misses=[math]::Min(99,$misses+1)
  Set-Content -LiteralPath $missesFile -Value ([string]$misses) -NoNewline -Encoding ASCII
  if($misses -lt 3){exit 0} # Transient outage: avoid unnecessary restarts.
  $listener=Get-NetTCPConnection -State Listen -LocalPort 8911 -ErrorAction SilentlyContinue|Select-Object -First 1
  if($listener){
    $actual='http://'+$listener.LocalAddress+':8911'
    if($actual -ne $url -and (Test-ControlWorkerUrl $actual)){
      # An obsolete address file is not grounds to kill a live worker.
      $owner=Get-CimInstance Win32_Process -Filter ('ProcessId='+$listener.OwningProcess) -ErrorAction SilentlyContinue
      if(-not $owner -or $owner.CommandLine -notmatch 'uvicorn\s+asterion_remote\.app:app'){exit 3}
      try{
        if(Test-ControlWorkerHealth $actual $token 3){
          [IO.File]::WriteAllText($hostFile+'.repair',$actual,(New-Object Text.UTF8Encoding($false)))
          Move-Item -LiteralPath ($hostFile+'.repair') -Destination $hostFile -Force
          exit 0
        }
      }catch{}
    }
    $owner=Get-CimInstance Win32_Process -Filter ('ProcessId='+$listener.OwningProcess) -ErrorAction SilentlyContinue
    # Explicitly target the known Asterion worker only, never an unknown listener.
    if(-not $owner -or $owner.CommandLine -notmatch 'uvicorn\s+asterion_remote\.app:app'){exit 3}
    # A missing response does not prove admitted actions are idle.
    Add-Content $bridgeLog ('API listener unresponsive; exact drain required, no forced termination '+(Get-Date -Format o))
    exit 0
  }
  $launching=@(Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" -ErrorAction SilentlyContinue | Where-Object {$_.CommandLine -match 'uvicorn\s+asterion_remote\.app:app'})
  if($launching.Count -gt 0){
    try{if(-not(Stop-ControlUnadmittedStartup $state)){Add-Content $bridgeLog ('API has admitted work or is still starting; no unsafe restart '+(Get-Date -Format o));exit 0}}catch{Add-Content $bridgeLog ('API startup identity unverified; no unsafe restart '+(Get-Date -Format o));exit 0}
  }
  $supervisor=@(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue|
    Where-Object {$_.Name -match 'powershell' -and $_.CommandLine -match '(?i)start_windows.ps1'})
  if($supervisor.Count -eq 0){
    $launcher=Join-Path $PSScriptRoot 'start_windows.ps1'
    if(-not(Test-Path $launcher)){exit 4}
    Start-Process powershell.exe -ArgumentList @('-NoProfile','-NonInteractive','-ExecutionPolicy','Bypass','-File',('"'+$launcher+'"')) -WindowStyle Hidden -WorkingDirectory $root|Out-Null
  }
  exit 0 # The next scheduled check verifies actual startup, never assume success.
}
# Private Git bridge liveness is checked above, before native API recovery exits.

# Native WSS recovery: a running process alone is not proof of a usable phone link.
# Only intervene after two real phone-side handshake rejections while the phone
# remains reachable. Never alter Android permissions, keys, pairing or other services.
$nativeFailuresFile=Join-Path $state 'native-wss-handshake-failures.txt'
try{
  if(-not (Test-ControlWorkerUrl $url)){throw 'Windows address no longer belongs to this computer'}
  $phone=Invoke-RestMethod ($url+'/api/v1/phone') -Headers @{Authorization=('Bearer '+$token)} -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop
  $direct=$phone.info.remote_transport.direct_mcp
  $rejected=[bool]($nativeRelayOk -and $phone.reachable -and $direct -and
    -not $direct.connected -and $direct.last_stage -eq 'wss_upgrade' -and
    $direct.last_error_detail -match 'WSS handshake rejected|WSS upgrade HTTP (400|502)')
  $failures=0
  if($rejected){
    if(Test-Path $nativeFailuresFile){
      [void][int]::TryParse((Get-Content $nativeFailuresFile -Raw).Trim(),[ref]$failures)
    }
    $failures=[math]::Min(99,$failures+1)
    if($failures -ge 2){
      if(Stop-ControlDrainedRelay $state $nativeLastRestartFile){
        Add-Content $bridgeLog ('Repeated native WSS rejection; exact drained relay terminated '+(Get-Date -Format o))
        $failures=0
      }else{
        Add-Content $bridgeLog ('Repeated native WSS rejection; cooldown or active relay blocks restart '+(Get-Date -Format o))
      }
    }
  }
  Set-Content -LiteralPath $nativeFailuresFile -Value ([string]$failures) -NoNewline -Encoding ASCII
}catch{
  # A failed health probe is not permission to reset credentials or the phone.
}

exit 0
