# Shared exact receipt journal. FileStream byte lock interoperates with Python msvcrt.locking.
function Enter-ControlRepairLock([string]$Path,[int]$WaitMs=0){
  $clock=[Diagnostics.Stopwatch]::StartNew()
  do{
    $stream=$null
    try{
      $stream=[IO.File]::Open($Path,[IO.FileMode]::OpenOrCreate,[IO.FileAccess]::ReadWrite,[IO.FileShare]::ReadWrite)
      if($stream.Length -eq 0){$stream.WriteByte(0);$stream.Flush($true)}
      $stream.Lock(0,1)
      return $stream
    }catch{
      if($stream){$stream.Dispose()}
      if($clock.ElapsedMilliseconds -ge $WaitMs){throw 'Repair ownership unavailable'}
      Start-Sleep -Milliseconds 100
    }
  }while($true)
}
function Read-ControlExactRepair([string]$State,[string]$Id){
  if($Id -cnotmatch '^[a-f0-9]{32}$'){throw 'Invalid repair identity'}
  $path=Join-Path (Join-Path $State 'repair-receipts') ($Id+'.json')
  $receipt=Get-Content -LiteralPath $path -Raw -ErrorAction Stop | ConvertFrom-Json
  if($receipt.id -cne $Id -or $receipt.mode -cnotin @('auto','force') -or
      $receipt.phase -cnotin @('running','restarting','verified','permission_required','link_verified','partial','failed') -or
      $null -eq $receipt.revision -or $receipt.revision -lt 1 -or $null -eq $receipt.steps){
    throw 'Invalid exact repair journal'
  }
  return $receipt
}
function Test-ControlRepairCurrent([string]$State,[string]$Id){
  try{
    $pointer=Get-Content -LiteralPath (Join-Path $State 'full-repair.json') -Raw -ErrorAction Stop | ConvertFrom-Json
    $receipt=Read-ControlExactRepair $State $Id
    return [bool]($pointer.id -ceq $Id -and $pointer.mode -ceq $receipt.mode -and
      $pointer.revision -le $receipt.revision -and $receipt.phase -cin @('running','restarting'))
  }catch{return $false}
}
function Write-ControlRepairAtomic([string]$Path,$Payload){
  $tmp=$Path+'.'+[Guid]::NewGuid().ToString('N')+'.incoming'
  $bytes=(New-Object System.Text.UTF8Encoding($false)).GetBytes(($Payload|ConvertTo-Json -Depth 10 -Compress))
  try{
    $stream=[IO.File]::Open($tmp,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try{$stream.Write($bytes,0,$bytes.Length);$stream.Flush($true)}finally{$stream.Dispose()}
    if(Test-Path -LiteralPath $Path){[IO.File]::Replace($tmp,$Path,$null)}else{[IO.File]::Move($tmp,$Path)}
  }finally{if(Test-Path -LiteralPath $tmp){Remove-Item -LiteralPath $tmp -Force}}
}
function Write-ControlRepairReceipt([string]$State,[string]$Id,[string]$Phase,[bool]$Ok,[string]$Problem,$Steps,[bool]$Safe=$false){
  $lock=Enter-ControlRepairLock (Join-Path $State 'repair-admission.lock') 10000
  try{
    $prior=Read-ControlExactRepair $State $Id
    if($prior.phase -cnotin @('running','restarting')){throw 'Terminal recovery receipt is immutable'}
    $current=Test-ControlRepairCurrent $State $Id
    $receipt=[ordered]@{id=$Id;mode=$prior.mode;phase=$Phase;ok=$Ok;
      predecessor_id=$prior.predecessor_id;revision=([long]$prior.revision+1);safe_to_escalate=$Safe;
      updated=([DateTimeOffset]::UtcNow.ToUnixTimeSeconds());steps=$Steps;error=$Problem}
    Write-ControlRepairAtomic (Join-Path (Join-Path $State 'repair-receipts') ($Id+'.json')) $receipt
    # Late or orphaned finalizers keep their own outcome but cannot change a different pointer.
    if($current){Write-ControlRepairAtomic (Join-Path $State 'full-repair.json') $receipt}
  }finally{$lock.Dispose()}
}
