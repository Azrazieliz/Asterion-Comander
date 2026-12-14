# Shared exact process ownership checks. PID reuse is not authority.
. (Join-Path $PSScriptRoot 'control_repair_journal.ps1')
# PROCESS_TERMINATE, PROCESS_QUERY_LIMITED_INFORMATION and SYNCHRONIZE
# on the SAME retained kernel handle; no second lookup by reusable PID.
if(-not ('Asterion.Control.OwnedProcess' -as [type])){
  Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
namespace Asterion.Control {
  public sealed class OwnedProcess : IDisposable {
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern IntPtr OpenProcess(uint access,bool inherit,uint pid);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool GetProcessTimes(IntPtr process,out long creation,out long exit,out long kernel,out long user);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool TerminateProcess(IntPtr process,uint code);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern uint WaitForSingleObject(IntPtr handle,uint milliseconds);
    [DllImport("kernel32.dll",SetLastError=true)]
    static extern bool CloseHandle(IntPtr handle);
    private IntPtr handle;
    public OwnedProcess(int pid,double created){
      if(pid<=0||created<=0||Double.IsNaN(created)||Double.IsInfinity(created))throw new ArgumentException("Missing identity");
      handle=OpenProcess(0x00101001,false,(uint)pid);
      if(handle==IntPtr.Zero)throw new Win32Exception(Marshal.GetLastWin32Error());
      try{
        long c,e,k,u;
        if(!GetProcessTimes(handle,out c,out e,out k,out u))throw new Win32Exception(Marshal.GetLastWin32Error());
        double actual=(DateTime.FromFileTimeUtc(c)-new DateTime(1970,1,1,0,0,0,DateTimeKind.Utc)).TotalSeconds;
        if(Math.Abs(actual-created)>0.1||HasExited)throw new InvalidOperationException("Process identity changed");
      }catch{Dispose();throw;}
    }
    public bool HasExited {
      get {
        uint result=WaitForSingleObject(handle,0);
        if(result==0)return true;
        if(result==258)return false;
        throw new Win32Exception(Marshal.GetLastWin32Error());
      }
    }
    public void Kill(){
      if(!HasExited&&!TerminateProcess(handle,1))throw new Win32Exception(Marshal.GetLastWin32Error());
    }
    public bool WaitForExit(int ms){
      uint result=WaitForSingleObject(handle,(uint)ms);
      if(result==0)return true;
      if(result==258)return false;
      throw new Win32Exception(Marshal.GetLastWin32Error());
    }
    public void Dispose(){if(handle!=IntPtr.Zero){CloseHandle(handle);handle=IntPtr.Zero;}}
  }
}
'@ -ErrorAction Stop
}
function Get-ControlOwnedProcess([int]$ProcessId,[double]$Created){
  return New-Object -TypeName Asterion.Control.OwnedProcess -ArgumentList @($ProcessId,$Created)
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

function Read-ControlRelayOwner([string]$State){
  $owner=Get-Content -LiteralPath (Join-Path $State 'native-wss-owner.json') -Raw -ErrorAction Stop |
    ConvertFrom-Json -ErrorAction Stop
  if($owner.schema -ne 2 -or $owner.id -cnotmatch '^[a-f0-9]{32}$' -or
      $owner.admission_started -isnot [bool] -or $owner.state -ne [IO.Path]::GetFullPath($State)){
    throw 'Current native relay descriptor unavailable'
  }
  return $owner
}
function Stop-ControlUnadmittedRelay([string]$State,[int]$MinimumAgeSeconds=120){
  $lock=Enter-ControlRepairLock (Join-Path $State 'native-wss-startup.lock') 0
  $process=$null
  try{
    $owner=Read-ControlRelayOwner $State
    if($owner.admission_started -or
        ([datetimeoffset]::UtcNow.ToUnixTimeMilliseconds()/1000.0-[double]$owner.process_created) -lt $MinimumAgeSeconds){
      return $false
    }
    $process=Get-ControlOwnedProcess ([int]$owner.pid) ([double]$owner.process_created)
    $info=Get-CimInstance Win32_Process -Filter ('ProcessId='+$owner.pid) -ErrorAction Stop
    if(-not $info -or $info.CommandLine -notmatch 'uvicorn\s+asterion_remote\.native_phone_relay:app'){return $false}
    Stop-ControlOwnedProcess $process
    return $true
  }finally{if($process){$process.Dispose()};$lock.Dispose()}
}
function Stop-ControlDrainedRelay([string]$State,[string]$CooldownPath){
  $url='http://127.0.0.1:8995'
  $lock=$null
  $process=$null
  $terminated=$false
  $body=$null
  $headers=$null
  try{
    if(-not(Test-ControlRecoveryCooldown $CooldownPath)){return $false}
    $owner=Read-ControlRelayOwner $State
    $sockets=@(Get-NetTCPConnection -State Listen -LocalPort 8995 -ErrorAction Stop |
      Where-Object {$_.LocalAddress -eq '127.0.0.1' -and $_.OwningProcess -eq $owner.pid})
    if($sockets.Count -ne 1){return $false}
    $process=Get-ControlOwnedProcess ([int]$owner.pid) ([double]$owner.process_created)
    $info=Get-CimInstance Win32_Process -Filter ('ProcessId='+$owner.pid) -ErrorAction Stop
    if(-not $info -or $info.CommandLine -notmatch 'uvicorn\s+asterion_remote\.native_phone_relay:app'){return $false}
    $token=(Get-Content -LiteralPath (Join-Path $State 'control-token.txt') -Raw -ErrorAction Stop).Trim()
    if($token.Length -lt 32){return $false}
    $lock=Enter-ControlRepairLock (Join-Path $State 'native-wss-restart.lock') 0
    $lease=[Guid]::NewGuid().ToString('N')
    $body=@{epoch=$owner.id;lease=$lease}|ConvertTo-Json -Compress
    $headers=@{Authorization=('Bearer '+$token)}
    $health=Invoke-RestMethod ($url+'/healthz') -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop
    if($health.restart_contract -ne 2 -or $health.epoch -cne $owner.id -or $health.phone_connected){return $false}
    $ready=Invoke-RestMethod ($url+'/api/v1/supervision/drain') -Method Post -Body $body -ContentType 'application/json' -Headers $headers -MaximumRedirection 0 -TimeoutSec 5 -ErrorAction Stop
    if($ready.ready -ne $true -or $ready.epoch -cne $owner.id -or $ready.lease -cne $lease -or
       $ready.pid -ne $owner.pid -or [math]::Abs([double]$ready.process_created-[double]$owner.process_created) -gt 0.1){return $false}
    $latest=Read-ControlRelayOwner $State
    if($latest.id -cne $owner.id -or $latest.restart_lease -cne $lease){return $false}
    Set-ControlRecoveryAttempt $CooldownPath
    Stop-ControlOwnedProcess $process
    $terminated=$true
    return $true
  }finally{
    if($lock){$lock.Dispose()}
    if($lock -and $body -and $process -and -not $terminated -and -not $process.HasExited){
      try{Invoke-RestMethod ($url+'/api/v1/supervision/release') -Method Post -Body $body -ContentType 'application/json' -Headers $headers -MaximumRedirection 0 -TimeoutSec 3 -ErrorAction Stop|Out-Null}catch{}
    }
    if($process){$process.Dispose()}
  }
}
