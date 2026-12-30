# Local scan only. This does not modify security settings or restore detections.
$ErrorActionPreference = "Stop"
$state = Get-MpComputerStatus
if (!$state.AntivirusEnabled) { throw "Defender Antivirus unavailable. Scan not performed." }
$targets = @(Get-ChildItem -LiteralPath $PSScriptRoot -File | Where-Object Extension -in ".exe",".dll",".zip")
$stage = Join-Path $PSScriptRoot "adapter-stage"
if (Test-Path $stage) { $targets += @(Get-ChildItem $stage -Filter *.dll) }
if (!$targets) { throw "No build files to scan" }
$targets | Get-FileHash -Algorithm SHA256 | Format-Table -AutoSize
$start = Get-Date
foreach ($item in $targets) { Start-MpScan -ScanType CustomScan -ScanPath $item.FullName }
$hits = @(Get-MpThreatDetection | Where-Object { $_.InitialDetectionTime -ge $start -or ($_.Resources -match 'XXII-ARGB|xxii_.+\.dll') })
if ($hits.Count) {
  $hits | Select-Object ThreatID,InitialDetectionTime,ActionSuccess,Resources | Format-List
  throw "Review Defender Protection History. Leave flagged items quarantined."
}
Write-Host "No matching Defender detections recorded. This does not establish that the files are safe."
