# Read-only Windows installed application inventory and exact registration
# resolution. The caller cannot supply a command, argument list or URI.
# No app is activated by this helper.
$ErrorActionPreference='Stop'
[Console]::InputEncoding=[Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false)
function Emit($value){[Console]::WriteLine(($value|ConvertTo-Json -Compress -Depth 8))}
function Local-Normal-Path([string]$path){
    if($path -cnotmatch '^[A-Za-z]:\\'){throw 'not_local_path'}
    $path=[IO.Path]::GetFullPath($path)
    $drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($path))
    if($drive.DriveType -ne [IO.DriveType]::Fixed){throw 'not_local_fixed_drive'}
    $current=$path
    while($current){
        $item=Get-Item -LiteralPath $current -Force
        if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'reparse_path'}
        $parent=[IO.Path]::GetDirectoryName($current)
        if(!$parent -or $parent -ceq $current){break}
        $current=$parent
    }
    return $path
}
function Program-Roots {
    foreach($folder in @([Environment+SpecialFolder]::Programs,[Environment+SpecialFolder]::CommonPrograms)){
        try {
            $value=[Environment]::GetFolderPath($folder)
            if($value){$root=Local-Normal-Path $value;if([IO.Directory]::Exists($root)){ $root }}
        } catch { }
    }
}
function Local-Link([string]$value){
    $path=Local-Normal-Path $value
    if([IO.Path]::GetExtension($path) -ine '.lnk' -or ![IO.File]::Exists($path)){throw 'not_start_shortcut'}
    $allowed=$false
    foreach($root in @(Program-Roots)){
        if($path.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){$allowed=$true}
    }
    if(!$allowed){throw 'not_start_shortcut'}
    return $path
}
function Package-Map {
    $out=@{}
    foreach($p in @(Get-AppxPackage)){
        if($p.IsFramework -or $p.IsResourcePackage -or $p.Status.ToString() -ne 'Ok'){continue}
        $family=[string]$p.PackageFamilyName
        if(!$family){continue}
        if($out.ContainsKey($family)){$out[$family]=$null}else{$out[$family]=$p}
    }
    return $out
}
function Packaged-Entries($packages){
    foreach($app in @(Get-StartApps)){
        $id=[string]$app.AppID;$label=[string]$app.Name
        if($id -cnotmatch '^([^!]+)!([^!]+)$' -or !$label){continue}
        $p=$packages[$matches[1]]
        if($null -eq $p -or $p.PackageFamilyName -cne $matches[1]){continue}
        @{kind='packaged';id=$id;label=$label;registration=[string]$p.PackageFullName}
    }
}
try {
    $request=[Console]::In.ReadToEnd()|ConvertFrom-Json
    if($request.mode -ceq 'inventory'){
        $rows=New-Object 'System.Collections.Generic.List[Object]'
        $packagedAvailable=$true;$classicAvailable=$true
        try {foreach($row in @(Packaged-Entries (Package-Map))){if($rows.Count -ge 4096){throw 'inventory_extent'};$rows.Add($row)}}catch{$packagedAvailable=$false}
        try{
            $pending=New-Object 'System.Collections.Generic.Stack[string]'
            foreach($root in @(Program-Roots)){$pending.Push($root)}
            if($pending.Count -eq 0){$classicAvailable=$false}
            $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
            while($pending.Count){
                $dir=$pending.Pop()
                if(!$seen.Add($dir)){continue}
                foreach($item in @(Get-ChildItem -LiteralPath $dir -Force -ErrorAction Stop)){
                    if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){continue}
                    if($item.PSIsContainer){$pending.Push($item.FullName);continue}
                    if($item.Extension -ine '.lnk'){continue}
                    if($rows.Count -ge 4096){throw 'inventory_extent'}
                    $rows.Add(@{kind='classic';id=$item.FullName;label=$item.BaseName;registration=$item.FullName})
                }
            }
        }catch{$classicAvailable=$false}
        Emit @{kind='inventory';entries=@($rows.ToArray());packaged_available=$packagedAvailable;classic_available=$classicAvailable}
        exit 0
    }
    if($request.mode -cne 'resolve'){throw 'unsupported_operation'}
    $entry=$request.entry
    if($entry.kind -ceq 'packaged'){
        $packages=Package-Map
        $matchesApp=@(Packaged-Entries $packages | Where-Object {$_.id -ceq $entry.id -and $_.label -ceq $entry.label -and $_.registration -ceq $entry.registration})
        if($matchesApp.Count -ne 1){throw 'registration_changed'}
        $family=([string]$entry.id).Split('!')[0];$appId=([string]$entry.id).Split('!')[1]
        $p=$packages[$family]
        $manifest=Get-AppxPackageManifest -Package $p.PackageFullName
        $declarations=@($manifest.Package.Applications.Application | Where-Object {$_.Id -ceq $appId})
        if($declarations.Count -ne 1){throw 'manifest_application_unavailable'}
        Emit @{kind='packaged';id=[string]$entry.id;label=[string]$entry.label;registration=[string]$p.PackageFullName}
        exit 0
    }
    if($entry.kind -cne 'classic'){throw 'unsupported_registration'}
    $path=Local-Link ([string]$entry.id)
    if($path -cne $entry.registration -or [IO.Path]::GetFileNameWithoutExtension($path) -cne $entry.label){throw 'registration_changed'}
    # CreateShortcut reads a selected existing Start-menu shortcut. It never
    # saves, executes, resolves an internet link, or accepts caller arguments.
    $ws=New-Object -ComObject WScript.Shell
    $link=$ws.CreateShortcut($path)
    if($link.Arguments){throw 'shortcut_arguments_not_supported'}
    $target=[string]$link.TargetPath
    if(!$target -or $target -cnotmatch '^[A-Za-z]:\\'){throw 'not_direct_local_executable'}
    $target=Local-Normal-Path $target
    if([IO.Path]::GetExtension($target) -ine '.exe' -or ![IO.File]::Exists($target)){throw 'not_direct_local_executable'}
    $work=[string]$link.WorkingDirectory
    if(!$work){$work=[IO.Path]::GetDirectoryName($target)}
    $work=Local-Normal-Path $work
    if(![IO.Directory]::Exists($work)){throw 'working_directory_unavailable'}
    Emit @{kind='classic';id=$path;label=[string]$entry.label;registration=$path;target=$target;working_directory=$work}
} catch {Emit @{kind='unavailable'};exit 1}
