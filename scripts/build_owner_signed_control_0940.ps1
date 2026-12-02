# Build the exact integrated candidate in the existing isolated D: checkout.
param(
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-f]{40}$')][string]$ExpectedCommit,
  [Parameter(Mandatory=$true)][string]$Jdk,
  [Parameter(Mandatory=$true)][string]$Gradle,
  [Parameter(Mandatory=$true)][string]$GradleHome,
  [Parameter(Mandatory=$true)][string]$Baseline,
  [Parameter(Mandatory=$true)][string]$CellularProfile,
  [Parameter(Mandatory=$true)][string]$Model,
  [Parameter(Mandatory=$true)][string]$NativeLibrary,
  [Parameter(Mandatory=$true)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$NativeSha256,
  [Parameter(Mandatory=$true)][string]$OutDirectory
)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$code=940
$version='0.9.40'
if(!$root.StartsWith('D:\',[StringComparison]::OrdinalIgnoreCase)){
  throw 'Use the isolated D: Control checkout'
}
if((git -C $root rev-parse HEAD).Trim() -ne $ExpectedCommit -or
    @(git -C $root status --porcelain --untracked-files=no).Count -ne 0){
  throw 'The integrated Control source must match the reviewed revision'
}
$release=Get-Content -LiteralPath (Join-Path $root 'android\app\build.gradle') -Raw
if($release -notmatch "versionCode $code\b" -or $release -notmatch "versionName '$version'" -or
    $release -notmatch "applicationId 'com\.asterion\.control'"){
  throw 'Unexpected Android package or version'
}
$env:JAVA_HOME=(Resolve-Path -LiteralPath $Jdk).Path
$env:GRADLE_USER_HOME=(Resolve-Path -LiteralPath $GradleHome).Path
$env:ANDROID_HOME=Join-Path $env:LOCALAPPDATA 'Android\Sdk'
$key=Join-Path $env:USERPROFILE '.android\debug.keystore'
if(!(Test-Path -LiteralPath $key -PathType Leaf)){throw 'Original signer unavailable'}
$env:ASTERION_OWNER_KEYSTORE_PATH=$key
$signer=Join-Path $env:ANDROID_HOME 'build-tools\35.0.1\apksigner.bat'
$aapt=Join-Path $env:ANDROID_HOME 'build-tools\35.0.1\aapt.exe'
function Get-Signer([string]$File){
  $text=& $signer verify --print-certs $File
  if($LASTEXITCODE -ne 0){throw 'APK signer verification failed'}
  $digests=@($text | Select-String -Pattern '^Signer #[0-9]+ certificate SHA-256 digest: ([0-9a-f]{64})$')
  if($digests.Count -ne 1){throw 'Expected exactly one APK signer'}
  return $digests[0].Matches[0].Groups[1].Value.ToLowerInvariant()
}
$expectedSigner='9bc439712a0a460cc4703ebf254aaaf9bf3cc6e67b0ced6fc12162ed3ca3b9ad'
if((Get-Signer $Baseline) -ne $expectedSigner){throw 'Installed baseline signer mismatch'}
$installed=(& $aapt dump badging $Baseline) -join "`n"
if($LASTEXITCODE -ne 0 -or $installed -notmatch "package: name='com\.asterion\.control' versionCode='939'"){
  throw 'Expected the original 0.9.39 baseline'
}

$weightName='Qwen3-0.6B-Q4_K_M.gguf'
$weightHash='373db06783953f0981572d008f183eb2167b93304f5adbf7c4ce6ed6a91ee437'
if(!(Test-Path -LiteralPath $Model -PathType Leaf)){throw 'The actual bundled GGUF is missing'}
if((Get-Item -LiteralPath $Model).Length -ne 484220288 -or
    (Get-FileHash -LiteralPath $Model -Algorithm SHA256).Hash -ine $weightHash){
  throw 'The actual bundled GGUF SHA mismatch'
}
if(!(Test-Path -LiteralPath $NativeLibrary -PathType Leaf)){
  throw 'The native inference library not compiled'
}
if((Get-FileHash -LiteralPath $NativeLibrary -Algorithm SHA256).Hash -ine $NativeSha256){
  throw 'Native inference library SHA mismatch'
}
if(!(Test-Path -LiteralPath $CellularProfile -PathType Leaf) -or
    (Get-Item -LiteralPath $CellularProfile).Length -lt 1){
  throw 'Existing private cellular profile unavailable'
}
$profileHash=(Get-FileHash -LiteralPath $CellularProfile -Algorithm SHA256).Hash
$main=Join-Path $root 'android\app\src\main'
$assets=Join-Path $main 'assets'
$weights=Join-Path $assets 'models'
$jni=Join-Path $main 'jniLibs\arm64-v8a'
foreach($directory in @($weights,$jni,$OutDirectory)){
  New-Item -ItemType Directory -Force -Path $directory | Out-Null
}
$env:TEMP=Join-Path $OutDirectory 'temp'
$env:TMP=$env:TEMP
New-Item -ItemType Directory -Force -Path $env:TEMP | Out-Null
Copy-Item -LiteralPath $Model -Destination (Join-Path $weights $weightName) -Force
Copy-Item -LiteralPath $NativeLibrary -Destination (Join-Path $jni 'libasterion_llm.so') -Force
Copy-Item -LiteralPath $CellularProfile -Destination (Join-Path $assets 'control-cellular-endpoint.json') -Force

$log=Join-Path $OutDirectory 'assemble-release-0940.log'
Push-Location (Join-Path $root 'android')
try{
  $ErrorActionPreference='Continue'
  & $Gradle :app:assembleRelease --no-daemon --max-workers=1 --console=plain *> $log
  $result=$LASTEXITCODE
}finally{
  $ErrorActionPreference='Stop'
  Pop-Location
}
if($result -ne 0){
  Get-Content -LiteralPath $log -Tail 35
  throw 'Owner-signed Android compilation or packaging failed'
}
$apk=Join-Path $root 'android\app\build\outputs\apk\release\app-release.apk'
$cert=Get-Signer $apk
if($cert -ne $expectedSigner){throw 'Candidate signer differs from the installed APK signer'}
$metadata=(& $aapt dump badging $apk) -join "`n"
if($LASTEXITCODE -ne 0 -or $metadata -notmatch "package: name='com\.asterion\.control' versionCode='$code' versionName='$version'" -or
    $metadata -match 'application-debuggable'){throw 'Invalid candidate package, version or release variant'}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$archive=[IO.Compression.ZipFile]::OpenRead($apk)
try{
  $profile=$archive.GetEntry('assets/control-cellular-endpoint.json')
  $native=$archive.GetEntry('lib/arm64-v8a/libasterion_llm.so')
  $tor=$archive.GetEntry('lib/arm64-v8a/libtor.so')
  $modelEntry=$archive.GetEntry('assets/models/'+$weightName)
  if(!$profile -or !$native -or $native.Length -eq 0 -or !$tor -or $tor.Length -eq 0 -or
      !$modelEntry -or $modelEntry.Length -ne 484220288 -or
      $modelEntry.CompressedLength -ne $modelEntry.Length){
    throw 'Required ARM64, Tor, uncompressed model or private endpoint bytes are absent'
  }
  $digest=[Security.Cryptography.SHA256]::Create()
  $stream=$profile.Open()
  try{
    $packagedProfile=[BitConverter]::ToString($digest.ComputeHash($stream)).Replace('-','')
    if($packagedProfile -ne $profileHash){throw 'Private cellular profile changed during packaging'}
  }finally{$stream.Dispose();$digest.Dispose()}
}finally{$archive.Dispose()}

$dest=Join-Path $OutDirectory 'Asterion-Control-v0.9.40-candidate-release.apk'
Copy-Item -LiteralPath $apk -Destination $dest -Force
$receipt=[ordered]@{
  source=$ExpectedCommit;package='com.asterion.control';version=$version;version_code=$code
  apk_bytes=(Get-Item -LiteralPath $dest).Length
  apk_sha256=(Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant()
  signer_sha256=$cert;native_input_sha256=$NativeSha256.ToLowerInvariant()
  private_cellular_profile_preserved=$true;embedded_tor_packaged=$true
  model_role='legacy_offline_fallback';physically_verified=$false
}
$json=$receipt|ConvertTo-Json -Compress
[IO.File]::WriteAllText((Join-Path $OutDirectory 'candidate-0940.json'),$json)
Write-Output $json
