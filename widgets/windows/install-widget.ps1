# Builds the Windows 11 Widget Board provider and registers it for the
# current user (requires Developer Mode: Settings > System > For developers).
# Re-run after changes. Uninstall: .\install-widget.ps1 -Uninstall
param([switch]$Uninstall, [string]$Platform = $(if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "ARM64" } else { "x64" }))
$ErrorActionPreference = "Stop"
$proj = Join-Path $PSScriptRoot "TallyhoWidgets"
$deploy = Join-Path $env:LOCALAPPDATA "Tallyho\widget-package"

Get-Process TallyhoWidgets -ErrorAction SilentlyContinue | Stop-Process -Force
Get-AppxPackage Tallyho.Widgets | Remove-AppxPackage
if ($Uninstall) { Remove-Item $deploy -Recurse -Force -ErrorAction SilentlyContinue; "Widget removed."; return }

dotnet build $proj -c Release -p:Platform=$Platform
if ($LASTEXITCODE -ne 0) { throw "build failed" }
$out = Get-ChildItem (Join-Path $proj "bin\$Platform\Release") -Recurse -Filter AppxManifest.xml | Select-Object -First 1
Remove-Item $deploy -Recurse -Force -ErrorAction SilentlyContinue
Copy-Item $out.Directory.FullName $deploy -Recurse
Add-AppxPackage -Register (Join-Path $deploy "AppxManifest.xml") -ForceUpdateFromAnyVersion
"Installed. Open the Widget Board (Win+W), click +, and add 'Token usage' from Tallyho."
