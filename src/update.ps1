$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
Add-Type -AssemblyName System.Windows.Forms
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$repo = 'leopardface/xxii-argb'
$current = '0.10.0-beta.1'
$auto = $env:XXII_CHANNEL -like 'auto-*'
$beta = $env:XXII_CHANNEL -like '*beta'
function Rank($tag) {
    if ($tag -notmatch '^v(\d+\.\d+\.\d+)(?:-beta\.(\d+))?$') {return}
    $rev = if ($Matches[2]) {[int]$Matches[2]} else {2147483647}
    return [version]($Matches[1]+'.'+$rev)
}
function NotifyUser($text) {
    [void][Windows.Forms.MessageBox]::Show($text, 'XXII ARGB Studio | GitHub')
}
function ConfirmUpdate($text) {
    return ([Windows.Forms.MessageBox]::Show($text,'XXII ARGB Studio | GitHub','YesNo') -eq 'Yes')
}
function GetPackage($release) {
    if (!$release -or (Rank $release.tag_name) -le (Rank "v$current")) {return}
    $version = $release.tag_name.Substring(1)
    $file = "XXII-ARGB-v$version-Win64.zip"
    $asset = $release.assets | Where-Object name -eq $file | Select-Object -First 1
    if ($asset.browser_download_url -cne "https://github.com/$repo/releases/download/v$version/$file" -or $asset.digest -notmatch '^sha256:[0-9a-f]{64}$') {
        throw 'The release is missing the expected Windows ZIP or its GitHub checksum.'
    }
    return $asset
}
function CheckPackage($path,$asset) {
    if ('sha256:' + (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $asset.digest) {throw 'Download checksum mismatch.'}
}
$stage = $null
try {
    try {
        $releases = Invoke-RestMethod "https://api.github.com/repos/$repo/releases?per_page=100" -Headers @{'User-Agent'='XXII-ARGB'} -TimeoutSec 15
        $release = $releases | Where-Object { !$_.draft -and (Rank $_.tag_name) -and ($beta -or (!$_.prerelease -and $_.tag_name -notlike '*-beta.*')) } | Sort-Object { Rank $_.tag_name } -Descending | Select-Object -First 1
    } catch {
        if ($auto) {return}
        if ($_.Exception.Response.StatusCode -eq 404) {NotifyUser "No public release available for $repo.";return}
        throw
    }
    $asset = GetPackage $release
    if (!$asset) {if (!$auto) {NotifyUser "No newer matching release found for $current."};return}
    if (!(ConfirmUpdate "Download $($asset.name) from $repo, close Studio and restart with the update?")) {return}
    $dir = Split-Path -LiteralPath $env:XXII_APP
    $stage = Join-Path $dir ('.update-' + [guid]::NewGuid())
    [void][IO.Directory]::CreateDirectory($stage)
    $zip = Join-Path $stage 'package.zip'
    Invoke-WebRequest -UseBasicParsing -Uri $asset.browser_download_url -OutFile $zip -TimeoutSec 120
    CheckPackage $zip $asset
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    $files = @('XXII-ARGB.exe','iCUESDK.x64_2019.dll','WebView2Loader.dll')
    try {
        foreach ($name in $files) {
            $entry = $archive.GetEntry($name)
            if (!$entry -or $entry.Length -gt 128MB -or $entry.Length -lt 1024) {throw 'Unexpected package contents.'}
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,(Join-Path $stage $name))
        }
    } finally {$archive.Dispose()}
    $app = Get-Process -Id $env:XXII_PID -ErrorAction SilentlyContinue
    if ($app) {
        if ($app.Path -ne $env:XXII_APP) {throw 'The running application changed. Retry the update.'}
        if ($env:XXII_STUDIO -eq '1') {
            [Console]::Out.WriteLine('XXII_READY_TO_RESTART')
            [Console]::Out.Flush()
        } elseif (!$app.CloseMainWindow()) {
            throw 'Close Classic and retry.'
        }
        if (!$app.WaitForExit(15000)) {throw 'Exit Studio from the tray and retry.'}
    }
    $done = @()
    try {
        foreach ($name in $files) {
            $target = Join-Path $dir $name
            [IO.File]::Replace((Join-Path $stage $name),$target,(Join-Path $stage "$name.old"))
            $done += $name
        }
        Start-Process -FilePath $env:XXII_APP -WorkingDirectory $dir
    } catch {
        foreach ($name in $done) {
            [IO.File]::Copy((Join-Path $stage "$name.old"),(Join-Path $dir $name),$true)
        }
        throw
    }
} catch {NotifyUser ("Update failed. " + $_.Exception.Message)}
finally {if ($stage -and (Test-Path -LiteralPath $stage)) {Remove-Item -LiteralPath $stage -Recurse -Force -ErrorAction SilentlyContinue}}
