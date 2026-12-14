# Asterion Control Windows agent. Android is the primary interface.
# Private LAN/VPN Windows API. The native phone-outbound WSS is independent.
param([string]$StateDirectory=(Join-Path $env:LOCALAPPDATA 'AsterionControl'))
$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Set-Location $root
$venv='.\.venv\Scripts\python.exe'
if (-not (Test-Path $venv)) { py -3 -m venv .venv }
if (-not (Test-Path $venv)) {throw 'Python environment unavailable'}
if (-not (Test-Path '.venv\.asterion-deps-ready')) {
  & $venv -m pip install -r requirements.txt
  if ($LASTEXITCODE -ne 0) {throw 'Dependency installation failed'}
  Set-Content -Path '.venv\.asterion-deps-ready' -Value '1'
}
$settings=[IO.Path]::GetFullPath($StateDirectory)
New-Item -ItemType Directory -Path $settings -Force | Out-Null
$secret=Join-Path $settings 'control-token.txt'
if (-not (Test-Path $secret)) {
  (& $venv -c 'import secrets;print(secrets.token_urlsafe(48))') | Set-Content $secret -NoNewline
}
$env:ASTERION_API_TOKEN=(Get-Content $secret -Raw).Trim()
$env:ASTERION_CONTROL_STATE=$settings
$env:ASTERION_ENABLE_DISCOVERY='1'
if (-not $env:ASTERION_REMOTE_ROOT) {$env:ASTERION_REMOTE_ROOT=$HOME}
$env:ASTERION_ALLOW_SHELL='1'
. (Join-Path $PSScriptRoot 'control_worker_address.ps1')
. (Join-Path $PSScriptRoot 'control_process_ownership.ps1')
$hostFile=Join-Path $settings 'agent-host.txt'
$pinFile=Join-Path $settings 'pairing-code.txt'
# The separate private GitHub command/result worker is supervised by the
# existing Asterion watchdog. No MCP or SSH tunnel is launched here.
# Retired MCP/SSH ingress is intentionally disabled. The real Windows API
# and its existing authenticated Android transport require no public gateway.
# Restart the actual native agent after unexpected termination.
$failureCount=0
while($true){
  try {
    $listener=Get-NetTCPConnection -State Listen -LocalPort 8911 -ErrorAction SilentlyContinue |
      Select-Object -First 1
    if($listener){
      $owner=Get-CimInstance Win32_Process -Filter ("ProcessId="+$listener.OwningProcess) -ErrorAction Stop
      if(-not $owner -or $owner.CommandLine -notmatch 'uvicorn\s+asterion_remote\.app:app'){
        throw 'Port 8911 is owned by another process; refusing to interfere'
      }
      $existing=Get-Process -Id $owner.ProcessId -ErrorAction Stop
      try{$null=$existing.Handle;$existing.WaitForExit()}finally{$existing.Dispose()}
    }else{
      $previous=if(Test-Path -LiteralPath $hostFile){(Get-Content -LiteralPath $hostFile -Raw).Trim()}else{''}
      $bind=Get-ControlWorkerAddress $previous
      $endpoint='http://'+$bind+':8911'
      # Keep the old published address until the replacement listener responds.
      Remove-Item $pinFile -ErrorAction SilentlyContinue
      $worker=Start-Process -FilePath $venv -ArgumentList @(
        '-m','uvicorn','asterion_remote.app:app','--host',$bind,'--port','8911'
      ) -NoNewWindow -PassThru
      if(-not $worker){throw 'Native Control agent failed to launch'}
      $null=$worker.Handle
      $healthy=$false
      for($n=0;$n -lt 30;$n++){
        if($worker.HasExited){throw 'Native Control agent exited during startup'}
        if(Test-ControlWorkerUrl $endpoint){
          try{
            $health=Invoke-RestMethod ($endpoint+'/api/v1/health') -Headers @{Authorization=('Bearer '+$env:ASTERION_API_TOKEN)} -MaximumRedirection 0 -TimeoutSec 2 -ErrorAction Stop
            if($health.ok -and $health.app -eq 'Asterion Control'){
              [IO.File]::WriteAllText($hostFile+'.new',$endpoint,(New-Object Text.UTF8Encoding($false)))
              Move-Item -LiteralPath ($hostFile+'.new') -Destination $hostFile -Force
              $healthy=$true
              Write-Host ('Asterion Control Windows agent '+$endpoint)
              if(Test-Path $pinFile){Write-Host ('ONE-TIME PAIRING CODE: '+(Get-Content $pinFile -Raw))}
              break
            }
          }catch{}
        }
        Start-Sleep -Milliseconds 200
      }
      if(-not $healthy){Write-Warning 'API startup not yet verified; supervisor will monitor exact owner'}
      try{
        while(-not $worker.WaitForExit(10000)){
          if(-not $healthy){
            if(Test-ControlWorkerHealth $endpoint $env:ASTERION_API_TOKEN 3){
              [IO.File]::WriteAllText($hostFile+'.new',$endpoint,(New-Object Text.UTF8Encoding($false)))
              Move-Item -LiteralPath ($hostFile+'.new') -Destination $hostFile -Force
              $healthy=$true
            }else{
              try{$null=Stop-ControlUnadmittedStartup $settings}catch{}
            }
          }
        }
        Write-Warning ('Native Control agent stopped; restarting PID '+$worker.Id)
      }finally{$worker.Dispose()}
    }
    $failureCount=0
  }catch{
    $failureCount++
    Write-Warning ('Control recovery: '+$_.Exception.GetType().Name)
  }
  Start-Sleep -Seconds ([Math]::Min(30,3+($failureCount*3)))
}
