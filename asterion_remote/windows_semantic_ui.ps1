# Fixed Windows UI Automation client. Requests are typed data on stdin; no
# command, script, path, selector expression, process or arbitrary window is
# supplied by the caller. Always use the actual foreground window.
$ErrorActionPreference = 'Stop'
[Console]::InputEncoding = [System.Text.UTF8Encoding]::new($false)
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AsterionForegroundWindow {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@
$walker = [System.Windows.Automation.TreeWalker]::ControlViewWalker
$dispatched = $false
function Emit($value) {
    [Console]::WriteLine(($value | ConvertTo-Json -Depth 14 -Compress))
}
function Runtime($element) {
    return (($element.GetRuntimeId() | ForEach-Object {[string]$_}) -join ',')
}
function Window {
    $handle = [AsterionForegroundWindow]::GetForegroundWindow()
    if ($handle -eq [IntPtr]::Zero) { throw 'foreground_unavailable' }
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($handle)
    if ($null -eq $root) { throw 'foreground_unavailable' }
    $pidValue = $root.Current.ProcessId
    $started = (Get-Process -Id $pidValue).StartTime.ToUniversalTime().Ticks.ToString()
    return @{
        element=$root
        identity=[ordered]@{
            hwnd=$handle.ToInt64().ToString()
            pid=$pidValue
            process_started=$started
            runtime=(Runtime $root)
        }
    }
}
function Same-Window($a,$b) {
    return ($a.hwnd -ceq $b.hwnd -and $a.pid -eq $b.pid -and
            $a.process_started -ceq $b.process_started -and $a.runtime -ceq $b.runtime)
}
function Find-Child($parent,[string]$runtime) {
    $child=$walker.GetFirstChild($parent)
    while($null -ne $child) {
        if ((Runtime $child) -ceq $runtime) { return $child }
        $child=$walker.GetNextSibling($child)
    }
    throw 'semantic_element_unavailable'
}
function Resolve-Path($root,$steps) {
    $element=$root
    foreach($runtime in $steps) { $element=Find-Child $element ([string]$runtime) }
    return $element
}
function Clip([string]$value) {
    if($value.Length -gt 1024){
        $extent=1024
        if([char]::IsHighSurrogate($value[$extent-1])){$extent--}
        return $value.Substring(0,$extent)
    }
    return $value
}
function Has-Pattern($element,$pattern) {
    $instance=$null
    return $element.TryGetCurrentPattern($pattern,[ref]$instance)
}
function Node($element) {
    $c=$element.Current
    $patterns=New-Object 'System.Collections.Generic.List[string]'
    $toggle=$null
    $valueHash=$null
    if(!$c.IsPassword -and !$c.IsOffscreen -and $c.IsEnabled) {
        if($c.IsKeyboardFocusable){$patterns.Add('focus')}
        if(Has-Pattern $element ([System.Windows.Automation.InvokePattern]::Pattern)){$patterns.Add('invoke')}
        if(Has-Pattern $element ([System.Windows.Automation.TogglePattern]::Pattern)){
            $patterns.Add('toggle')
            $toggle=$element.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Current.ToggleState.ToString()
        }
        if(Has-Pattern $element ([System.Windows.Automation.ValuePattern]::Pattern)){
            $valuePattern=$element.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
            if(!$valuePattern.Current.IsReadOnly){
                # Retain only an internal value digest, never the existing
                # field text. Refuse a stale overwrite if that value changes.
                try {
                    $valueHasher=[System.Security.Cryptography.SHA256]::Create()
                    try {$valueHash=([BitConverter]::ToString($valueHasher.ComputeHash([Text.Encoding]::UTF8.GetBytes([string]$valuePattern.Current.Value)))).Replace('-','').ToLowerInvariant()}
                    finally {$valueHasher.Dispose()}
                    $patterns.Add('set_value')
                } catch {}
            }
        }
    }
    # Bind the complete observed identity and action-relevant state, while
    # exposing bounded visible labels. Password fields provide no content.
    # The existing editable value is hashed only to avoid stale overwrite;
    # neither that value nor its digest is included in any public receipt.
    $name=if($c.IsPassword){''}else{[string]$c.Name}
    $automationId=if($c.IsPassword){''}else{[string]$c.AutomationId}
    $fingerprintData=[ordered]@{
        runtime=(Runtime $element)
        pid=$c.ProcessId
        name=$name
        automation_id=$automationId
        control_type=$c.ControlType.ProgrammaticName
        enabled=$c.IsEnabled
        offscreen=$c.IsOffscreen
        password=$c.IsPassword
        patterns=@($patterns.ToArray())
        toggle=$toggle
        value_hash=$valueHash
    }
    $sha=[System.Security.Cryptography.SHA256]::Create()
    try {
        $pin=([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes(($fingerprintData|ConvertTo-Json -Depth 5 -Compress))))).Replace('-','').ToLowerInvariant()
    } finally {$sha.Dispose()}
    return [ordered]@{
        runtime=$fingerprintData.runtime
        pin=$pin
        pid=$c.ProcessId
        name=(Clip $name)
        automation_id=(Clip $automationId)
        truncated=($name.Length -gt 1024 -or $automationId.Length -gt 1024)
        control_type=$c.ControlType.ProgrammaticName
        enabled=$c.IsEnabled
        offscreen=$c.IsOffscreen
        password=$c.IsPassword
        actions=@($patterns.ToArray())
        toggle=$toggle
        children=($null -ne $walker.GetFirstChild($element))
    }
}
try {
    $request=[Console]::In.ReadToEnd()|ConvertFrom-Json
    $window=Window
    if($null -ne $request.window -and !(Same-Window $window.identity $request.window)){throw 'foreground_changed'}
    $element=Resolve-Path $window.element @($request.path)
    if($request.mode -ceq 'observe') {
        $parent=Node $element
        if($null -ne $request.pin -and $parent.pin -cne $request.pin){throw 'semantic_element_changed'}
        $child=$walker.GetFirstChild($element)
        if($null -ne $request.after) {
            $last=Find-Child $element ([string]$request.after)
            $child=$walker.GetNextSibling($last)
        }
        $children=New-Object 'System.Collections.Generic.List[Object]'
        while($null -ne $child -and $children.Count -lt [int]$request.page_size) {
            $children.Add((Node $child))
            $child=$walker.GetNextSibling($child)
        }
        if(!(Same-Window $window.identity (Window).identity)){throw 'foreground_changed'}
        Emit @{kind='observation';window=$window.identity;parent=$parent;children=@($children.ToArray());more=($null -ne $child)}
        exit 0
    }
    if($request.mode -cne 'action'){throw 'unsupported_operation'}
    $before=Node $element
    if($before.pin -cne $request.pin -or $request.action -cnotin @($before.actions)){throw 'semantic_element_changed'}
    # Final foreground and target read immediately before invoking one exact
    # previously observed semantic pattern. Never fall back to a click/key.
    if(!(Same-Window $window.identity (Window).identity)){throw 'foreground_changed'}
    if((Node $element).pin -cne $request.pin){throw 'semantic_element_changed'}
    $verified=$false
    $observed=$null
    switch -CaseSensitive ($request.action) {
        'focus' {
            $dispatched=$true;$element.SetFocus()
            $focused=[System.Windows.Automation.AutomationElement]::FocusedElement
            $verified=($null -ne $focused -and (Runtime $focused) -ceq $before.runtime)
        }
        'invoke' {
            $pattern=$element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
            $dispatched=$true;$pattern.Invoke()
            # Invocation receipt proves submission, not application outcome.
        }
        'toggle' {
            $pattern=$element.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern)
            if($pattern.Current.ToggleState.ToString() -cne $before.toggle){throw 'semantic_toggle_changed'}
            $dispatched=$true;$pattern.Toggle()
            try {
                $observed=$pattern.Current.ToggleState.ToString()
                $verified=($observed -cne $before.toggle)
            } catch {}
        }
        'set_value' {
            $pattern=$element.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern)
            if($pattern.Current.IsReadOnly){throw 'semantic_value_read_only'}
            $dispatched=$true;$pattern.SetValue([string]$request.value)
            try {$verified=($pattern.Current.Value -ceq [string]$request.value)}catch {}
        }
        default {throw 'unsupported_action'}
    }
    Emit @{kind='action';submitted=$dispatched;effect_verified=$verified;observed_toggle=$observed}
} catch {
    # Never print application exceptions, names, entered text or environment.
    # If pattern execution started, an exception cannot prove no effect.
    Emit @{kind='error';submitted=$dispatched;error='Windows semantic operation was refused or became uncertain'}
}
