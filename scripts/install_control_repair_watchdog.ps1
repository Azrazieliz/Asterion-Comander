# Install/repair the original minute watchdog WITHOUT displaying a PowerShell window.
# The scheduled task runs wscript.exe, not a console-hosted powershell.exe.
# No worker restart, credential reset, desktop control or installer invocation.
$ErrorActionPreference='Stop'
$launcher=(Resolve-Path (Join-Path $PSScriptRoot 'control_watchdog_hidden.vbs')).Path
$task='Asterion Control Self-Healing Worker'
# A broken script must never replace a functioning recovery task.
$watchdog=Join-Path $PSScriptRoot 'control_repair_watchdog.ps1'
$tokens=$null;$errors=$null
[void][System.Management.Automation.Language.Parser]::ParseFile($watchdog,[ref]$tokens,[ref]$errors)
if(@($errors).Count -gt 0){throw 'Watchdog PowerShell syntax invalid'}
$cmd='wscript.exe //B //Nologo "'+$launcher+'"'
& schtasks.exe /Create /F /SC MINUTE /MO 1 /TN $task /TR $cmd | Out-Null
if($LASTEXITCODE -ne 0){throw 'Could not install hidden Windows watchdog'}
$observed=Get-ScheduledTask -TaskName $task -ErrorAction Stop
# Re-registration through schtasks resets Task Scheduler to a 72-hour limit
# and IgnoreNew with no missed-run recovery. One hung watchdog could suppress
# every subsequent minute-level check. Explicitly keep a bounded run and
# recover missed triggers while preserving the existing action and trigger.
$settings=$observed.Settings
$settings.ExecutionTimeLimit='PT45S'
$settings.StartWhenAvailable=$true
$settings.MultipleInstances=2 # IgnoreNew: one recovery invocation at a time
$settings.DisallowStartIfOnBatteries=$false
$settings.StopIfGoingOnBatteries=$false
Set-ScheduledTask -TaskName $task -Settings $settings -ErrorAction Stop | Out-Null
$observed=Get-ScheduledTask -TaskName $task -ErrorAction Stop
if($observed.Settings.ExecutionTimeLimit -ne 'PT45S' -or
   -not $observed.Settings.StartWhenAvailable -or
   [int]$observed.Settings.MultipleInstances -ne 2 -or
   $observed.Settings.DisallowStartIfOnBatteries -or $observed.Settings.StopIfGoingOnBatteries){
   throw 'Task recovery settings were not retained'
}
$action=@($observed.Actions)[0]
if($action.Execute -notmatch '(?i)wscript(?:\.exe)?$' -or
   $action.Arguments -notmatch 'control_watchdog_hidden\.vbs'){
   throw 'Task registration did not replace the console launcher'
}
& schtasks.exe /Run /TN $task | Out-Null
if($LASTEXITCODE -ne 0){throw 'Watchdog registered but test launch failed'}
Write-Output 'ASTERION_HIDDEN_WATCHDOG_INSTALLED_AND_INVOKED'
