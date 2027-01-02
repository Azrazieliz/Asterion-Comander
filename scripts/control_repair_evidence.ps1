# Shared evidence for automatic and force recovery. No device input, permission
# changes, credentials, or pixels persisted. The caller must own the pairing.
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')

function Get-ControlRepairDigest([string]$Value){
  $sha=[Security.Cryptography.SHA256]::Create()
  try{return ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($Value)))).Replace('-','').ToLowerInvariant()}
  finally{$sha.Dispose()}
}
# Bound repair admission is immutable and independent of the status report.
# No raw owner bearer is passed to the detached process. Old maintenance
# callers without a bound request retain their existing behavior.
function Assert-ControlRepairAuthority([string]$State,[string]$Id,[string]$Mode,[string]$ExpectedScope){
  if(!$ExpectedScope){return}
  if($Id -cnotmatch '^[0-9a-f]{32}$' -or $ExpectedScope -cnotmatch '^[0-9a-f]{64}$' -or $Mode -cnotin @('auto','force')){throw 'Original repair authorization invalid'}
  $path=Join-Path (Join-Path $State 'repair-authority') ($Id+'.json')
  $scope=Get-Content -LiteralPath $path -Raw -ErrorAction Stop | ConvertFrom-Json
  if($scope.id -cne $Id -or $scope.mode -cne $Mode -or $scope.scope_pin -cne $ExpectedScope -or
      $scope.phone_key -cnotmatch '^[0-9a-f]{64}$' -or $scope.worker_key -cnotmatch '^[0-9a-f]{64}$'){
    throw 'Original repair authorization changed'
  }
  $zero=[char]0
  $digest=Get-ControlRepairDigest ('control-full-repair-scope/1'+$zero+$Id+$zero+$Mode+$zero+$scope.phone_key+$zero+$scope.worker_key)
  if($digest -cne $ExpectedScope){throw 'Original repair authorization changed'}
  $phone=Get-Content -LiteralPath (Join-Path $State 'phone-pairing.json') -Raw -ErrorAction Stop | ConvertFrom-Json
  if(!$phone.token -or (Get-ControlRepairDigest ([string]$phone.token)) -cne $scope.phone_key){throw 'Original registered phone changed'}
  $master=(Get-Content -LiteralPath (Join-Path $State 'control-token.txt') -Raw -ErrorAction Stop).Trim()
  if((Get-ControlRepairDigest $master) -ceq $scope.worker_key){return}
  $owners=Get-Content -LiteralPath (Join-Path $State 'authorized-devices.json') -Raw -ErrorAction Stop | ConvertFrom-Json
  if(@($owners | Where-Object {$_.hash -ceq $scope.worker_key}).Count -eq 0){throw 'Original Windows authorization revoked'}
}

function Read-ControlWorkerEndpoint([string]$State) {
  $path=Join-Path $State 'agent-host.txt'
  try{
    $url=(Get-Content -LiteralPath $path -Raw -ErrorAction Stop).Trim()
    if(Test-ControlWorkerUrl $url){return $url}
  }catch{}
  return ''
}

function Resolve-ControlRepairOutcome([bool]$Worker,$Phone,$Native,$Screen) {
  $ready=[bool]($Worker -and $Phone -and $Phone.paired -eq $true -and $Phone.reachable -eq $true -and $Phone.info.ok -eq $true)
  $route=if($ready -and $Phone.transport -in @('native_wss','private_lan')){[string]$Phone.transport}else{'unknown'}
  $direct=[bool]($ready -and $Native -and $Native.verified -eq $true -and $Native.transport -ceq 'native_wss')
  $link=[bool]($ready -and ($route -ne 'unknown' -or $direct))
  $accessible=[bool]($ready -and $Phone.info.accessible -eq $true)
  $capture=[bool]($ready -and $Phone.info.capture -eq $true)
  $frame=[bool]($capture -and $Screen -and $Screen.capture_authorized -eq $true -and
    $Screen.frame_verification -and $Screen.frame_verification.verified -eq $true -and
    $Screen.frame_verification.transport -in @('native_wss','private_lan') -and
    $Screen.frame_verification.width -gt 0 -and $Screen.frame_verification.height -gt 0)
  $steps=[ordered]@{
    windows_worker=$(if($Worker){'verified'}else{'unreachable'})
    phone_listener=$(if($ready){'verified'}else{'unreachable'})
    control_link=$(if($link){'roundtrip_verified'}elseif($ready){'health_verified_transport_unknown'}else{'unreachable'})
    control_transport=$route
    native_websocket=$(if($direct){'verified'}elseif($route -eq 'native_wss'){'health_verified_independent_probe_incomplete'}else{'not_verified'})
    accessibility=$(if($accessible){'active'}elseif($ready){'android_permission_required'}else{'unobserved'})
    live_video=$(if($frame){'decoded_fresh_frame_verified'}elseif($capture){'capture_active_frame_unverified'}elseif($ready){'android_media_projection_consent_required'}else{'unobserved'})
  }
  $phase='partial';$ok=$false;$error='Authenticated control link could not be verified'
  if($link){
    if(-not $accessible -or -not $capture){
      $phase='permission_required'
      $missing=@()
      if(-not $accessible){$missing+='Accessibility'}
      if(-not $capture){$missing+='screen sharing'}
      $error='Control link verified; Android approval required for '+($missing -join ' and ')
    }elseif($direct -and $frame){
      $phase='verified';$ok=$true;$error=''
    }else{
      $phase='link_verified'
      $error='Control link verified; independent native WebSocket or fresh decoded frame remains unverified'
    }
  }
  return [pscustomobject]@{phase=$phase;ok=$ok;error=$error;steps=$steps}
}

function Measure-ControlRepairLink([string]$State,[string]$Token,[int]$BudgetSeconds=30,[scriptblock]$ScopeCheck={}){
  $clock=[Diagnostics.Stopwatch]::StartNew()
  $worker=$false;$phone=$null;$native=$null;$screen=$null;$url=''
  do {
    & $ScopeCheck
    $url=Read-ControlWorkerEndpoint $State
    $worker=Test-ControlWorkerHealth $url $Token
    $phone=$null
    if($worker){
      try{
        if(Test-ControlWorkerUrl $url){
          $phone=Invoke-RestMethod ($url+'/api/v1/phone') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 4 -ErrorAction Stop
        }
      }catch{}
      & $ScopeCheck
      if($phone -and $phone.paired -eq $true -and $phone.reachable -eq $true -and $phone.info.ok -eq $true){break}
    }
    if($clock.Elapsed.TotalSeconds -lt $BudgetSeconds){Start-Sleep -Milliseconds 650}
  }while($clock.Elapsed.TotalSeconds -lt $BudgetSeconds)
  if($worker -and $phone -and $phone.paired -eq $true -and $phone.reachable -eq $true){
    & $ScopeCheck
    try{
      if(Test-ControlWorkerUrl $url){
        $status=Invoke-RestMethod ($url+'/api/v1/phone/bridge/status') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 9 -ErrorAction Stop
        $native=$status.windows_native_roundtrip
      }
    }catch{}
    & $ScopeCheck
    if($phone.info.capture -eq $true){
      try{
        if(Test-ControlWorkerUrl $url){
          $screen=Invoke-RestMethod ($url+'/api/v1/phone/screen/status?verify_frame=true') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 12 -ErrorAction Stop
        }
      }catch{}
      & $ScopeCheck
    }
    # Network/worker replacement during qualification invalidates the combined
    # result, even if an earlier response was healthy.
    if((Read-ControlWorkerEndpoint $State) -cne $url -or -not (Test-ControlWorkerHealth $url $Token)){
      $worker=$false;$phone=$null;$native=$null;$screen=$null
    }
  }
  & $ScopeCheck
  return Resolve-ControlRepairOutcome $worker $phone $native $screen
}
