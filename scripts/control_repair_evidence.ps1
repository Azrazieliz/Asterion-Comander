# Shared evidence for automatic and force recovery. No device input, permission
# changes, credentials, or pixels persisted. The caller must own the pairing.
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')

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

function Measure-ControlRepairLink([string]$State,[string]$Token,[int]$BudgetSeconds=30){
  $clock=[Diagnostics.Stopwatch]::StartNew()
  $worker=$false;$phone=$null;$native=$null;$screen=$null;$url=''
  do {
    $url=Read-ControlWorkerEndpoint $State
    $worker=Test-ControlWorkerHealth $url $Token
    $phone=$null
    if($worker){
      try{
        if(Test-ControlWorkerUrl $url){
          $phone=Invoke-RestMethod ($url+'/api/v1/phone') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 4 -ErrorAction Stop
        }
      }catch{}
      if($phone -and $phone.paired -eq $true -and $phone.reachable -eq $true -and $phone.info.ok -eq $true){break}
    }
    if($clock.Elapsed.TotalSeconds -lt $BudgetSeconds){Start-Sleep -Milliseconds 650}
  }while($clock.Elapsed.TotalSeconds -lt $BudgetSeconds)
  if($worker -and $phone -and $phone.paired -eq $true -and $phone.reachable -eq $true){
    try{
      if(Test-ControlWorkerUrl $url){
        $status=Invoke-RestMethod ($url+'/api/v1/phone/bridge/status') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 9 -ErrorAction Stop
        $native=$status.windows_native_roundtrip
      }
    }catch{}
    if($phone.info.capture -eq $true){
      try{
        if(Test-ControlWorkerUrl $url){
          $screen=Invoke-RestMethod ($url+'/api/v1/phone/screen/status?verify_frame=true') -Headers @{Authorization=('Bearer '+$Token)} -MaximumRedirection 0 -TimeoutSec 12 -ErrorAction Stop
        }
      }catch{}
    }
    # Network/worker replacement during qualification invalidates the combined
    # result, even if an earlier response was healthy.
    if((Read-ControlWorkerEndpoint $State) -cne $url -or -not (Test-ControlWorkerHealth $url $Token)){
      $worker=$false;$phone=$null;$native=$null;$screen=$null
    }
  }
  return Resolve-ControlRepairOutcome $worker $phone $native $screen
}
