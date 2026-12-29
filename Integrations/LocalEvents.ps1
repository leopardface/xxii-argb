param([string]$ClipsFolder,[switch]$Spotify,[switch]$Notifications)
$ErrorActionPreference='Stop'
function Send-Light([string]$Source,[int[]]$Rgb,[double]$Duration=1){
    $data=@{source=$Source;rgb=$Rgb;duration=$Duration}|ConvertTo-Json -Compress
    try{Invoke-RestMethod -Method Post -Uri 'http://127.0.0.1:18766/signal' -Headers @{'X-XXII-Signal'='1'} -Body $data -TimeoutSec 1 | Out-Null}catch{}
}
if(!$ClipsFolder -and !$Spotify -and !$Notifications){throw 'Choose -ClipsFolder, -Spotify or -Notifications.'}
if($ClipsFolder){
    $watch=[IO.FileSystemWatcher]::new((Resolve-Path -LiteralPath $ClipsFolder).Path)
    $watch.IncludeSubdirectories=$true
    $watch.NotifyFilter=[IO.NotifyFilters]::FileName
    foreach($op in 'Created','Renamed'){Register-ObjectEvent $watch $op -SourceIdentifier "clip$op"|Out-Null}
    $watch.EnableRaisingEvents=$true
}
if($Spotify -or $Notifications){
 Add-Type -AssemblyName System.Runtime.WindowsRuntime
 $bridge=[System.WindowsRuntimeSystemExtensions].GetMethods()|Where-Object {$_.Name -eq 'AsTask' -and $_.IsGenericMethod -and $_.GetGenericArguments().Count -eq 1 -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'}|Select-Object -First 1
 function Await-Result($op,[Type]$kind){
    $task=$bridge.MakeGenericMethod($kind).Invoke($null,@($op))
    $task.GetAwaiter().GetResult()
 }
}
if($Spotify){
 Add-Type -AssemblyName System.Drawing
 $type=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime]
 $manager=Await-Result ($type::RequestAsync()) $type
 $media=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties,Windows.Media.Control,ContentType=WindowsRuntime]
 $streamType=[Windows.Storage.Streams.IRandomAccessStreamWithContentType,Windows.Storage.Streams,ContentType=WindowsRuntime]
}
if($Notifications){
 $listener=[Windows.UI.Notifications.Management.UserNotificationListener,Windows.UI.Notifications,ContentType=WindowsRuntime]::Current
 $access=Await-Result ($listener.RequestAccessAsync()) ([Windows.UI.Notifications.Management.UserNotificationListenerAccessStatus,Windows.UI.Notifications,ContentType=WindowsRuntime])
 if([string]$access -ne 'Allowed'){throw 'Windows denied notification access.'}
 Register-ObjectEvent $listener NotificationChanged -SourceIdentifier Toast|Out-Null
}
try{
 while($true){
    $e=if($Spotify){Wait-Event -Timeout 2}else{Wait-Event}
    if($e){
      Remove-Event -EventIdentifier $e.EventIdentifier
      if($e.SourceIdentifier -like 'clip*' -and $e.SourceEventArgs.Name -match '\.(mp4|mkv|mov|png|webm)$'){Send-Light 'Galaxy Clips' @(255,12,45)}
      if($e.SourceIdentifier -eq 'Toast' -and [string]$e.SourceEventArgs.ChangeKind -eq 'Added'){
         $item=$listener.GetNotification($e.SourceEventArgs.UserNotificationId)
         if($item.AppInfo.DisplayInfo.DisplayName -like '*Discord*'){Send-Light Discord @(85,103,255)}else{Send-Light Windows @(10,150,255)}
      }
    }
    if(!$Spotify){continue}
    try{
     $session=$manager.GetCurrentSession()
     if(!$session -or $session.SourceAppUserModelId -notlike '*Spotify*' -or [string]$session.GetPlaybackInfo().PlaybackStatus -ne 'Playing'){continue}
     $props=Await-Result ($session.TryGetMediaPropertiesAsync()) $media
     $track=$props.Title+$props.Artist
     if($track -ne $last -and $props.Thumbnail){
       $raw=Await-Result ($props.Thumbnail.OpenReadAsync()) $streamType
       $stream=[System.IO.WindowsRuntimeStreamExtensions]::AsStreamForRead($raw)
       try{
        $pic=[Drawing.Bitmap]::new($stream)
        $small=[Drawing.Bitmap]::new($pic,8,8)
        $best=-1
        for($x=0;$x -lt 8;$x++){for($y=0;$y -lt 8;$y++){
           $c=$small.GetPixel($x,$y)
           $score=$c.GetSaturation()*$c.GetBrightness()
           if($score -gt $best){$best=$score;$rgb=@($c.R,$c.G,$c.B)}
        }}
        $small.Dispose();$pic.Dispose();$last=$track
       }finally{$stream.Dispose()}
     }
     if($rgb){Send-Light Spotify $rgb 3}
    }catch{Write-Warning $_.Exception.Message}
 }
}finally{if($watch){$watch.Dispose()};Get-EventSubscriber | Where-Object SourceIdentifier -in @('clipCreated','clipRenamed','Toast') | Unregister-Event}
