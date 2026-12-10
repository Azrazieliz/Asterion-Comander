param(
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-f]{40}$')][string]$Revision,
  [Parameter(Mandatory=$true)][string]$Donor,
  [Parameter(Mandatory=$true)][string]$DonorReceipt,
  [Parameter(Mandatory=$true)][string]$Work,
  [Parameter(Mandatory=$true)][string]$Gradle,
  [Parameter(Mandatory=$true)][string]$Java,
  [Parameter(Mandatory=$true)][string]$Sdk,
  [Parameter(Mandatory=$true)][string]$OriginalKeystore,
  [string]$BuildTools = '37.0.0',
  [string]$Python = 'python'
)
# Owner-only update. No device action, public release, or key copying.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$Work = [IO.Path]::GetFullPath($Work)
if ($Work.StartsWith($root + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'Use an isolated directory outside the source checkout.' }
if ((git -C $root rev-parse HEAD) -ne $Revision) { throw 'Unexpected source revision.' }
if (-not (Test-Path -LiteralPath $OriginalKeystore -PathType Leaf)) { throw 'Original signing identity is unavailable.' }
$env:JAVA_HOME = $Java
$env:ANDROID_HOME = $Sdk
$env:ANDROID_SDK_ROOT = $Sdk
$env:ASTERION_OWNER_KEYSTORE_PATH = $OriginalKeystore
$env:ASTERION_CONTROL_PACK_PYTHON = $Python
$env:ASTERION_CONTROL_APKSIGNER = Join-Path $Sdk "build-tools/$BuildTools/apksigner.bat"
$env:ASTERION_CONTROL_AAPT = Join-Path $Sdk "build-tools/$BuildTools/aapt.exe"
$env:ASTERION_CONTROL_MAINTENANCE_ROOT = Join-Path $Work 'payload'
$env:ASTERION_CONTROL_MAINTENANCE_DONOR = (Resolve-Path -LiteralPath $Donor).Path
$env:ASTERION_CONTROL_MAINTENANCE_DONOR_RECEIPT = (Resolve-Path -LiteralPath $DonorReceipt).Path
$env:ASTERION_CONTROL_MAINTENANCE_REVISION = $Revision
foreach($name in @('ASTERION_CONTROL_AI_DELIVERY_ROOT','ASTERION_CONTROL_RELEASE_VERSION_CODE','ASTERION_CONTROL_RELEASE_VERSION_NAME')) {
  Remove-Item -ErrorAction SilentlyContinue "Env:$name"
}
$pack = Join-Path $PSScriptRoot 'control_owner_maintenance.py'
$flags = @('--revision',$Revision,'--donor',$env:ASTERION_CONTROL_MAINTENANCE_DONOR,
  '--donor-receipt',$env:ASTERION_CONTROL_MAINTENANCE_DONOR_RECEIPT,'--apksigner',$env:ASTERION_CONTROL_APKSIGNER,
  '--aapt',$env:ASTERION_CONTROL_AAPT,'--staged',$env:ASTERION_CONTROL_MAINTENANCE_ROOT)
New-Item -ItemType Directory -Force -Path $Work | Out-Null
if (Test-Path -LiteralPath $env:ASTERION_CONTROL_MAINTENANCE_ROOT) {
  & $Python $pack verify-stage @flags
} else {
  & $Python $pack stage @flags
}
if ($LASTEXITCODE -ne 0) { throw 'Preserved incumbent payload could not be verified.' }
$out = Join-Path $Work 'gradle-0943.log'
# Redirect only build output, not key bytes. Windows PowerShell wraps .bat normally.
& $Gradle -p (Join-Path $root 'android') --no-daemon --max-workers=2 --console=plain ':app:assembleOwnerMaintenance' > $out 2>&1
if ($LASTEXITCODE -ne 0) {
  Get-Content -LiteralPath $out -Tail 18
  throw 'Private Android build failed.'
}
$apk = Join-Path $root 'android/app/build/outputs/apk/ownerMaintenance/app-ownerMaintenance.apk'
$receipt = & $Python $pack verify-apk @flags --apk $apk
if ($LASTEXITCODE -ne 0) { throw 'Final maintenance APK verification failed.' }
$record = $receipt | ConvertFrom-Json
$dest = Join-Path $Work 'Asterion-Control-v0.9.43-release.apk'
if (Test-Path -LiteralPath $dest) {
  if ((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash -ine $record.sha256) { throw 'Conflicting private destination; retained unchanged.' }
} else {
  Copy-Item -LiteralPath $apk -Destination $dest
}
if ((Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash -ine $record.sha256) { throw 'Private APK copy verification failed.' }
$receipt | Set-Content -LiteralPath (Join-Path $Work 'signed-maintenance.json') -Encoding UTF8
$receipt
