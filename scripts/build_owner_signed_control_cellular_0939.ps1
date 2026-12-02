param(
  [Parameter(Mandatory=$true)][string]$ExpectedCommit,
  [Parameter(Mandatory=$true)][string]$BaselineRoot,
  [Parameter(Mandatory=$true)][string]$ProvisionedAsset
)

$ErrorActionPreference='Stop'
$root=(Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if(-not $root.StartsWith('D:\',[StringComparison]::OrdinalIgnoreCase)){
  throw 'Use an isolated D drive checkout'
}
$head=(git -C $root rev-parse HEAD).Trim()
if($LASTEXITCODE -ne 0 -or $head -ne $ExpectedCommit -or
    @(git -C $root status --porcelain --untracked-files=no).Count -ne 0){
  throw 'Expected a clean checkout of the exact cellular source'
}

$baseline=Join-Path $BaselineRoot 'dist\Asterion-Control-v0.9.38-release.apk'
$installedSha='31c10e86409c9183fa952c5079401eadddc879bed28f8f3c74c4f45de2440f7a'
$installedSigner='9bc439712a0a460cc4703ebf254aaaf9bf3cc6e67b0ced6fc12162ed3ca3b9ad'
if((Get-FileHash $baseline -Algorithm SHA256).Hash.ToLowerInvariant() -ne $installedSha){
  throw 'Original signed Android baseline digest differs'
}

$key=Join-Path $HOME '.android\debug.keystore'
if(-not(Test-Path -LiteralPath $key -PathType Leaf)){throw 'Original signer unavailable'}
$env:ASTERION_OWNER_KEYSTORE_PATH=$key
$env:JAVA_HOME='C:\Program Files\Android\Android Studio\jbr'
$env:ANDROID_HOME=Join-Path $env:LOCALAPPDATA 'Android\Sdk'
if(-not(Test-Path (Join-Path $env:ANDROID_HOME 'platforms\android-35\android.jar'))){
  throw 'Baseline Android SDK missing'
}
$env:GRADLE_USER_HOME=Join-Path $BaselineRoot '_v6_gradle_user_home'
$env:TEMP=Join-Path $root 'build-temp'
$env:TMP=$env:TEMP
$null=New-Item -ItemType Directory -Force -Path $env:TEMP
$gradle=Get-ChildItem (Join-Path $HOME '.gradle\wrapper\dists') -Filter gradle.bat -File -Recurse |
    Where-Object {$_.FullName -match 'gradle-8\.13\\bin\\gradle\.bat$'} | Select-Object -First 1
$tools=Get-ChildItem (Join-Path $env:ANDROID_HOME 'build-tools') -Directory |
    Where-Object {(Test-Path (Join-Path $_.FullName 'apksigner.bat')) -and (Test-Path (Join-Path $_.FullName 'aapt.exe'))} |
    Sort-Object Name -Descending | Select-Object -First 1
if(-not($gradle -and $tools)){throw 'Required original Android build tools unavailable'}
$signer=Join-Path $tools.FullName 'apksigner.bat'
$aapt=Join-Path $tools.FullName 'aapt.exe'

function Get-Signer([string]$apk) {
  $fingerprint=@(& $signer verify --print-certs $apk |
      Select-String '^Signer #1 certificate SHA-256 digest:')
  if($LASTEXITCODE -ne 0 -or $fingerprint.Count -ne 1){throw 'Cannot verify APK certificate'}
  return ($fingerprint[0].Line -split ': ',2)[1].Trim().ToLowerInvariant()
}
if((Get-Signer $baseline) -ne $installedSigner){throw 'Original APK signer differs'}

$app=Join-Path $root 'android\app\src\main'
$reference=Join-Path $BaselineRoot 'android\app\src\main'
$relativeModel='assets\models\Qwen3-0.6B-Q4_K_M.gguf'
$model=Join-Path $reference $relativeModel
if((Get-FileHash $model -Algorithm SHA256).Hash.ToLowerInvariant() -ne
    '373db06783953f0981572d008f183eb2167b93304f5adbf7c4ce6ed6a91ee437'){
  throw 'Original bundled model digest differs'
}
$jni=Join-Path $reference 'jniLibs\arm64-v8a\libasterion_llm.so'
if((Get-Item $jni).Length -lt 100000){throw 'Verified baseline native engine unavailable'}
$null=New-Item -ItemType Directory -Force -Path (Join-Path $app 'assets\models'),
    (Join-Path $app 'jniLibs\arm64-v8a')
Copy-Item $model (Join-Path $app $relativeModel) -Force
Copy-Item $jni (Join-Path $app 'jniLibs\arm64-v8a\libasterion_llm.so') -Force
$endpoint=Join-Path $app 'assets\control-cellular-endpoint.json'
Copy-Item -LiteralPath $ProvisionedAsset -Destination $endpoint -Force
if((Get-Item $endpoint).Length -gt 16384){throw 'Invalid provisioned endpoint size'}

$log=Join-Path $root 'cellular-owner-build.log'
Push-Location (Join-Path $root 'android')
try{
  & $gradle.FullName :app:assembleRelease --no-daemon --max-workers=2 --console=plain *> $log
  if($LASTEXITCODE -ne 0){Get-Content $log -Tail 30; throw 'Cellular release build failed'}
}finally{Pop-Location}

$artifact=Join-Path $root 'android\app\build\outputs\apk\release\app-release.apk'
if((Get-Signer $artifact) -ne $installedSigner){throw 'Cellular release signer differs'}
$badging=(& $aapt dump badging $artifact) -join "`n"
if($LASTEXITCODE -ne 0 -or $badging -notmatch "package: name='com\.asterion\.control'.*versionCode='939'" -or
    $badging -match 'application-debuggable'){
  throw 'Cellular release package or version differs'
}
Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip=[IO.Compression.ZipFile]::OpenRead($artifact)
try{
  $pin=$zip.GetEntry('assets/control-cellular-endpoint.json')
  if(-not($pin -and $zip.GetEntry('lib/arm64-v8a/libasterion_llm.so') -and
      $zip.GetEntry('assets/models/Qwen3-0.6B-Q4_K_M.gguf'))){throw 'Release packaging verification failed'}
  $stream=$pin.Open()
  try{
    $hash=[Security.Cryptography.SHA256]::Create()
    try{$packed=[BitConverter]::ToString($hash.ComputeHash($stream)).Replace('-','')}
    finally{$hash.Dispose()}
  }finally{$stream.Dispose()}
  if($packed -ne (Get-FileHash $endpoint -Algorithm SHA256).Hash){throw 'Bundled TLS endpoint differs'}
}finally{$zip.Dispose()}
$output=Join-Path $root 'Asterion-Control-v0.9.39-cellular-release.apk'
Copy-Item -LiteralPath $artifact -Destination $output
[ordered]@{
  source=$head
  versionCode=939
  package='com.asterion.control'
  ownerSignerSha256=$installedSigner
  sha256=(Get-FileHash $output -Algorithm SHA256).Hash.ToLowerInvariant()
  bytes=(Get-Item $output).Length
  endpointVerified=$true
} | ConvertTo-Json -Compress
