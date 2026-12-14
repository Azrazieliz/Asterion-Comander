# Finalize an explicitly requested force-reinitialize after the originating API job exits.
# Refuse restarting an in-use worker. No token rotation, clearing, or re-pairing.
param([ValidatePattern('^[0-9a-f]{32}
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_repair_evidence.ps1')
$state=[IO.Path]::GetFullPath($StateDirectory)
. (Join-Path $PSScriptRoot 'control_repair_journal.ps1')
$file=Join-Path $state 'full-repair.json'
function Save-Result([string]$phase,[bool]$ok,[string]$problem,[hashtable]$steps){
  Write-ControlRepairReceipt $state $RepairId $phase $ok $problem $steps $false
}
Start-Sleep -Seconds 8
$execution=Enter-ControlRepairLock (Join-Path $state 'repair-execution.lock') 10000
try{
  $receipt=Read-ControlExactRepair $state $RepairId
  if(-not(Test-ControlRepairCurrent $state $RepairId)){exit 2}
  if($receipt.id -ne $RepairId -or $receipt.mode -ne 'force' -or $receipt.phase -ne 'restarting'){exit 2}
  $steps=@{}
  foreach($property in $receipt.steps.PSObject.Properties){$steps[$property.Name]=$property.Value}
  Save-Result 'restarting' $false '' $steps
  & (Join-Path $PSScriptRoot 'restart_control_worker.ps1') -StateDirectory $state | Out-Null
  if($LASTEXITCODE -ne 0){throw 'Windows worker restart did not complete'}
  $steps['windows_restart']='executed; verifying'
  Save-Result 'restarting' $false '' $steps
  $token=(Get-Content (Join-Path $state 'control-token.txt') -Raw).Trim()
  $outcome=Measure-ControlRepairLink $state $token 25
  foreach($key in $outcome.steps.Keys){$steps[$key]=$outcome.steps[$key]}
  $steps['windows_restart']='completed'
  Save-Result $outcome.phase $outcome.ok $outcome.error $steps
}catch{
  $steps=@{windows_restart='blocked_or_failed';credentials='preserved'}
  Save-Result 'partial' $false $_.Exception.Message $steps
  exit 1
}
)][string]$RepairId,
      [Parameter(Mandatory=$true)][string]$StateDirectory)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'control_repair_evidence.ps1')
$state=Join-Path $env:LOCALAPPDATA 'AsterionControl'
$file=Join-Path $state 'full-repair.json'
function Save-Result([string]$phase,[bool]$ok,[string]$problem,[hashtable]$steps){
  $payload=[ordered]@{id=$RepairId;mode='force';phase=$phase;ok=$ok;
    updated=([DateTimeOffset]::UtcNow.ToUnixTimeSeconds());steps=$steps;error=$problem}
  $temp=$file+'.new'
  [IO.File]::WriteAllText($temp,($payload|ConvertTo-Json -Depth 8 -Compress),
    (New-Object System.Text.UTF8Encoding($false)))
  Move-Item $temp $file -Force
}
Start-Sleep -Seconds 8
try{
  $receipt=Get-Content $file -Raw | ConvertFrom-Json
  if($receipt.id -ne $RepairId -or $receipt.mode -ne 'force'){exit 2}
  $steps=@{}
  foreach($property in $receipt.steps.PSObject.Properties){$steps[$property.Name]=$property.Value}
  Save-Result 'restarting' $false '' $steps
  & (Join-Path $PSScriptRoot 'restart_control_worker.ps1') | Out-Null
  if($LASTEXITCODE -ne 0){throw 'Windows worker restart did not complete'}
  $steps['windows_restart']='executed; verifying'
  Save-Result 'restarting' $false '' $steps
  $token=(Get-Content (Join-Path $state 'control-token.txt') -Raw).Trim()
  $outcome=Measure-ControlRepairLink $state $token 25
  foreach($key in $outcome.steps.Keys){$steps[$key]=$outcome.steps[$key]}
  $steps['windows_restart']='completed'
  Save-Result $outcome.phase $outcome.ok $outcome.error $steps
}catch{
  $steps=@{windows_restart='blocked_or_failed';credentials='preserved'}
  Save-Result 'partial' $false $_.Exception.Message $steps
  exit 1
}finally{$execution.Dispose()}
