# Shared exact process ownership checks. PID reuse is not authority.
. (Join-Path $PSScriptRoot 'control_repair_journal.ps1')
function Get-ControlOwnedProcess([int]$ProcessId,[double]$Created){
  if($ProcessId -le 0 -or $Created -le 0){throw 'Missing process identity'}
  $process=Get-Process -Id $ProcessId -ErrorAction Stop
  try{
    # Opening Handle before inspecting StartTime retains the native object.
    $null=$process.Handle
    $actual=([datetimeoffset]$process.StartTime.ToUniversalTime()).ToUnixTimeMilliseconds()/1000.0
    if([math]::Abs($actual-$Created) -gt 0.1 -or $process.HasExited){
      throw 'Native process creation identity changed'
    }
    return $process
  }catch{$process.Dispose();throw}
}
function Stop-ControlOwnedProcess($Process){
  if($Process.HasExited){return}
  $Process.Kill()
  if(-not $Process.WaitForExit(10000)){throw 'Exact process did not exit'}
}
function Read-ControlApiOwner([string]$State){
  $owner=Get-Content -LiteralPath (Join-Path $State 'command-api-owner.json') -Raw -ErrorAction Stop |
    ConvertFrom-Json -ErrorAction Stop
  if($owner.schema -ne 2 -or $owner.id -cnotmatch '^[a-f0-9]{32}$' -or
      $owner.admission_started -isnot [bool] -or $owner.state -ne [IO.Path]::GetFullPath($State)){
    throw 'Current API owner descriptor unavailable'
  }
  return $owner
}
function Stop-ControlUnadmittedStartup([string]$State,[int]$MinimumAgeSeconds=120){
  # Startup and drain are distinct: a process that ever admitted work is
  # never stopped on the basis of missing health or a missing listener.
  $lock=Enter-ControlRepairLock (Join-Path $State 'command-api-startup.lock') 0
  $process=$null
  try{
    $owner=Read-ControlApiOwner $State
    if($owner.admission_started -or
        ([datetimeoffset]::UtcNow.ToUnixTimeMilliseconds()/1000.0-[double]$owner.process_created) -lt $MinimumAgeSeconds){
      return $false
    }
    $process=Get-ControlOwnedProcess ([int]$owner.pid) ([double]$owner.process_created)
    $info=Get-CimInstance Win32_Process -Filter ('ProcessId='+$owner.pid) -ErrorAction Stop
    if(-not $info -or $info.CommandLine -notmatch 'uvicorn\s+asterion_remote\.app:app'){return $false}
    Stop-ControlOwnedProcess $process
    return $true
  }finally{if($process){$process.Dispose()};$lock.Dispose()}
}
function Test-ControlRecoveryCooldown([string]$Path,[int]$Minutes=10){
  if(-not(Test-Path -LiteralPath $Path)){return $true}
  $now=[datetimeoffset]::UtcNow
  try{
    $last=[datetimeoffset]::Parse((Get-Content -LiteralPath $Path -Raw -ErrorAction Stop).Trim())
    if($last -le $now){return (($now-$last).TotalMinutes -ge $Minutes)}
  }catch{}
  # Corrupt/future time has a bounded fallback, not perpetual denial or
  # immediate repeated restart. Preserve the original timestamp evidence.
  $fallback=$Path+'.unreadable-observed'
  try{
    if(-not(Test-Path -LiteralPath $fallback)){
      [IO.File]::WriteAllText($fallback,$now.ToString('o'))
      return $false
    }
    $observed=[datetimeoffset]::Parse((Get-Content -LiteralPath $fallback -Raw).Trim())
    if($observed -gt $now){return $false}
    return (($now-$observed).TotalMinutes -ge $Minutes)
  }catch{return $false}
}
function Set-ControlRecoveryAttempt([string]$Path){
  [IO.File]::WriteAllText($Path,[datetimeoffset]::UtcNow.ToString('o'))
  Remove-Item -LiteralPath ($Path+'.unreadable-observed') -ErrorAction SilentlyContinue
}
