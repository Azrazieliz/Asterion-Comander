# Select only addresses assigned to this computer. Never probe a previous
# DHCP lease with the Windows bearer after another device has acquired it.
function Test-ControlPrivateV4([string]$Address) {
  $parsed=$null
  if(-not [Net.IPAddress]::TryParse($Address,[ref]$parsed) -or
     $parsed.AddressFamily -ne [Net.Sockets.AddressFamily]::InterNetwork){return $false}
  $b=$parsed.GetAddressBytes()
  return ($b[0] -eq 10 -or ($b[0] -eq 172 -and $b[1] -ge 16 -and $b[1] -le 31) -or
    ($b[0] -eq 192 -and $b[1] -eq 168) -or ($b[0] -eq 100 -and $b[1] -ge 64 -and $b[1] -le 127))
}

function Test-ControlWorkerUrl([string]$Url) {
  if($Url -notmatch '^http://([0-9.]+):8911$'){return $false}
  $address=$Matches[1]
  if($address -eq '127.0.0.1'){return $true}
  if(-not (Test-ControlPrivateV4 $address)){return $false}
  return @((Get-NetIPAddress -AddressFamily IPv4 -IPAddress $address -ErrorAction SilentlyContinue) |
    Where-Object {$_.AddressState -eq 'Preferred'}).Count -gt 0
}

function Get-ControlWorkerAddress([string]$Previous) {
  if($env:ASTERION_LAN_IP){
    if(Test-ControlWorkerUrl ('http://'+$env:ASTERION_LAN_IP+':8911')){return $env:ASTERION_LAN_IP}
    throw 'The configured private Control address is not currently assigned'
  }
  if($Previous -ne 'http://127.0.0.1:8911' -and (Test-ControlWorkerUrl $Previous)){
    return ([Uri]$Previous).Host
  }
  $candidates=@(Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue |
    Where-Object {$_.AddressState -eq 'Preferred' -and -not $_.SkipAsSource -and (Test-ControlPrivateV4 $_.IPAddress)})
  if($candidates.Count -eq 0){return '127.0.0.1'}
  $routes=@(Get-NetRoute -AddressFamily IPv4 -DestinationPrefix '0.0.0.0/0' -ErrorAction SilentlyContinue |
    Sort-Object @{Expression={$_.RouteMetric+$_.InterfaceMetric}})
  foreach($route in $routes){
    $matched=@($candidates | Where-Object {$_.InterfaceIndex -eq $route.InterfaceIndex})
    if($matched.Count){return $matched[0].IPAddress}
  }
  return $candidates[0].IPAddress
}
