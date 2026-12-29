# Local visual detection. Calibrate visible Discord status icons on the current screen.
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
$points=@()
$pixel=[Drawing.Bitmap]::new(1,1)
$g=[Drawing.Graphics]::FromImage($pixel)
function Sample($point){
 $g.CopyFromScreen($point.X,$point.Y,0,0,[Drawing.Size]::new(1,1))
 $pixel.GetPixel(0,0)
}
try{
 foreach($mode in 'Speaking','Muted','Deafened','Incoming call'){
    $choice=Read-Host "Enable $mode in Discord, then enter Y to calibrate or press Enter to skip"
    if($choice -ne 'Y'){continue}
    Write-Host "Place the mouse over a pixel that lights up only when $mode is active. Sampling in 4 seconds."
    Start-Sleep -Seconds 4
    $pos=[Windows.Forms.Cursor]::Position
    $points+=@{pos=$pos;sample=(Sample $pos);mode=$mode}
 }
 if(!$points.Count){return}
 Write-Host "Watching selected pixels. Keep Discord visible. Ctrl+C stops this adapter."
 $colours=@{Speaking=@(18,255,97);Muted=@(255,25,10);Deafened=@(255,140,0);'Incoming call'=@(70,115,255)}
 while($true){
   $match=$null
   foreach($p in $points){
      $a=Sample $p.pos
      $b=$p.sample
      if(([math]::Abs($a.R-$b.R)+[math]::Abs($a.G-$b.G)+[math]::Abs($a.B-$b.B)) -lt 35){$match=$p.mode}
   }
   if($match){
      $body=@{source='Discord';rgb=$colours[$match];duration=0.6}|ConvertTo-Json -Compress
      try{Invoke-RestMethod -Method Post -Uri 'http://127.0.0.1:18766/signal' -Headers @{'X-XXII-Signal'='1'} -Body $body -TimeoutSec 1 | Out-Null}catch{}
   }
   Start-Sleep -Milliseconds 300
 }
}finally{$g.Dispose();$pixel.Dispose()}
