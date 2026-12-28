# Sends to the tablet what is playing in Spotify or the browser (as reported by Windows), the weather shown
# by the taskbar, messaging notifications and the CPU and memory in use.
# From music it sends title, artist, position and the cover, cropped and reduced to 58x63 and,
# once for each song, to 174x189 for the smooth themes.
# From messages only the app, how many there are and who the last one is from: never the text.
# -Stdout writes everything to the standard output instead: the dock of this same PC starts it that way,
# and -Owner is its process: when it ends, this ends too.
# -Messages 'whatsapp' limits the apps ('' = none); -NoNames does not send who they are from.
param([string]$Tablet='',[int]$Seconds=0,[string]$Messages='whatsapp,discord',[switch]$NoNames,[switch]$Stdout,[int]$Owner=0)
$ErrorActionPreference='Stop'
if(-not $Tablet -and -not $Stdout){$Tablet=(Get-Content (Join-Path $PSScriptRoot 'tablet.txt') -TotalCount 1).Trim()}  # user@ip
if(-not $Stdout){$mutex=New-Object Threading.Mutex($false,'Local\jogakbo-sender'); try{$free=$mutex.WaitOne(0)}catch [Threading.AbandonedMutexException]{$free=$true}; if(-not $free){'already running';exit 0}}
Add-Type -AssemblyName System.Runtime.WindowsRuntime,System.Drawing,UIAutomationClient,UIAutomationTypes
$asTask=([System.WindowsRuntimeSystemExtensions].GetMethods()|?{$_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'})[0]
$asStream=[System.IO.WindowsRuntimeStreamExtensions].GetMethods()|?{$_.Name -eq 'AsStreamForRead' -and $_.GetParameters().Count -eq 1}|Select-Object -First 1
function Await($op,$type){$tk=$asTask.MakeGenericMethod($type).Invoke($null,@($op)); if($tk.Wait(3000)){$tk.Result}}
$TManager=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionManager,Windows.Media.Control,ContentType=WindowsRuntime]
$TProps=[Windows.Media.Control.GlobalSystemMediaTransportControlsSessionMediaProperties,Windows.Media.Control,ContentType=WindowsRuntime]
$TStream=[Windows.Storage.Streams.IRandomAccessStreamWithContentType,Windows.Storage.Streams,ContentType=WindowsRuntime]
$manager=Await ($TManager::RequestAsync()) $TManager
$apps='spotify|msedge|chrome|firefox|308046B0AF4A39CB|brave|opera|vivaldi|zen|youtube'
# Cut on both sides so that it is not deformed. Blue, green and red of each pixel.
function Resize($image,$width,$height){
  $scale=[math]::Min($image.Width/$width,$image.Height/$height); $cutWidth=$width*$scale; $cutHeight=$height*$scale
  $from=New-Object Drawing.RectangleF (($image.Width-$cutWidth)/2),(($image.Height-$cutHeight)/2),$cutWidth,$cutHeight
  $to=New-Object Drawing.RectangleF 0,0,$width,$height
  $format=[Drawing.Imaging.PixelFormat]::Format24bppRgb
  $small=New-Object Drawing.Bitmap $width,$height,$format
  $graphics=[Drawing.Graphics]::FromImage($small)
  $graphics.InterpolationMode='HighQualityBicubic'; $graphics.PixelOffsetMode='Half'
  $graphics.DrawImage($image,$to,$from,[Drawing.GraphicsUnit]::Pixel); $graphics.Dispose()
  $colors=New-Object byte[] ($width*$height*3)
  $data=$small.LockBits((New-Object Drawing.Rectangle 0,0,$width,$height),'ReadOnly',$format)
  for($y=0;$y -lt $height;$y++){
    [Runtime.InteropServices.Marshal]::Copy([IntPtr]($data.Scan0.ToInt64()+$y*$data.Stride),$colors,$y*$width*3,$width*3)}
  $small.UnlockBits($data); $small.Dispose()
  @{w=$width;h=$height;px=[Convert]::ToBase64String($colors)}}
# In both sizes: the small one, for the pixel themes, says which photo is its own.
function Cover($ref){
  if(-not $ref){return $null}
  try{ $ras=Await ($ref.OpenReadAsync()) $TStream; if(-not $ras){return $null}
    $net=$asStream.Invoke($null,@($ras)); $image=[Drawing.Image]::FromStream($net)
    $small=Resize $image 58 63; $photo=Resize $image 174 189
    $image.Dispose();$net.Dispose()
    $hash=[Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::ASCII.GetBytes($photo.px))
    $photo.id=$small.photo=[long][BitConverter]::ToUInt32($hash,0)
    @{small=$small;photo=$photo}
  }catch{$null}}
function Connect{
  if($Stdout){return [pscustomobject]@{HasExited=$false;StandardInput=(New-Object IO.StreamWriter([Console]::OpenStandardOutput()))}}
  $i=New-Object Diagnostics.ProcessStartInfo 'C:\Windows\System32\OpenSSH\ssh.exe',"-T -o BatchMode=yes -o ConnectTimeout=5 -o ServerAliveInterval=10 -o ServerAliveCountMax=2 $Tablet /opt/jogakbo/feed-in"
  $i.UseShellExecute=$false;$i.RedirectStandardInput=$true;$i.CreateNoWindow=$true;[Diagnostics.Process]::Start($i)}
$AE=[Windows.Automation.AutomationElement]
$isTaskbar=New-Object Windows.Automation.PropertyCondition($AE::ClassNameProperty,'Shell_TrayWnd')
$isWidgets=New-Object Windows.Automation.PropertyCondition($AE::AutomationIdProperty,'WidgetsButton')
function Weather{  # the widgets button is named, for example, "Widgets 18(degrees)C Clear"
  try{ $taskbar=$AE::RootElement.FindFirst('Children',$isTaskbar); if(-not $taskbar){return}
    $button=$taskbar.FindFirst('Descendants',$isWidgets); if(-not $button){return}
    if($button.Current.Name -match '([-\u2212]?\d+)\s*\u00b0\s*[CF]?\s+(\S.*)$'){
      $temp=[int]($Matches[1] -replace "\u2212","-"); $text=$Matches[2].Trim(); $h=[DateTime]::Now.Hour; $day=($h -ge 7 -and $h -lt 18)
      if($text -match 'solead|sunny'){$day=$true}elseif($text -match 'despejad|clear'){$day=$false}  # how Windows tells them apart
      [ordered]@{temp=$temp;text=$text;day=$day}}
  }catch{}}
$messaging=@($Messages -split '[,\s]+'|?{$_ -in 'whatsapp','discord'})
if($messaging){ try{
  $TListener=[Windows.UI.Notifications.Management.UserNotificationListener,Windows.UI.Notifications.Management,ContentType=WindowsRuntime]
  $TNotice=[Windows.UI.Notifications.UserNotification,Windows.UI.Notifications,ContentType=WindowsRuntime]
  [void][Windows.UI.Notifications.KnownNotificationBindings,Windows.UI.Notifications,ContentType=WindowsRuntime]
  $TNotices=[Collections.Generic.IReadOnlyList[Windows.UI.Notifications.UserNotification]]
  if("$($TListener::Current.GetAccessStatus())" -ne 'Allowed'){$messaging=@()}  # Settings > Privacy > Notifications
}catch{$messaging=@()} }
$ownerOf=@{}  # notice id -> app ('' = not messaging); asking for it is slow
function Notices{
  try{ $l=Await ($TListener::Current.GetNotificationsAsync('Toast')) $TNotices; if($null -eq $l){return}
    $n=@{}; $last=$null; $seen=@{}
    foreach($v in $l){ $id=$v.Id
      if(-not $ownerOf.ContainsKey($id)){ $a=''; try{$a="$($v.AppInfo.AppUserModelId)"}catch{}; $ownerOf[$id]="$($messaging|?{$a -match $_}|Select-Object -First 1)" }
      $seen[$id]=1; $app=$ownerOf[$id]; if(-not $app){continue}
      $n[$app]++; if(-not $last -or $v.CreationTime -gt $last.CreationTime){$last=$v} }
    foreach($id in @($ownerOf.Keys)){if(-not $seen.ContainsKey($id)){$ownerOf.Remove($id)}}
    $r=[ordered]@{apps=@($messaging|%{[ordered]@{app=$_;count=[int]$n[$_]}});last=$null}
    if($last){ $from=''
      if(-not $NoNames){ $b=$last.Notification.Visual.GetBinding([Windows.UI.Notifications.KnownNotificationBindings]::ToastGeneric)
        if($b){$from="$(@($b.GetTextElements())[0].Text)"}
        if($ownerOf[$last.Id] -eq 'discord'){$from=$from -replace '\s*\([^()]*#.*\)$',''} }  # without channel or server
      $r.last=[ordered]@{app=$ownerOf[$last.Id];from=$from;age=[math]::Round([math]::Max(([DateTimeOffset]::Now-$last.CreationTime).TotalSeconds,0),1)} }
    @{d=$r;key="$(($r.apps|%{$_.count}) -join ',')|$(if($last){$last.Id})"}
  }catch{ if($Seconds){"warning: $_"|Out-Host} }}
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class DockPc{
  [StructLayout(LayoutKind.Sequential)] class Mem{public uint len=64;public uint load;public ulong total,free,a,b,c,d,e;}
  [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long idle,out long kernel,out long user);
  [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx([In,Out] Mem m);
  [StructLayout(LayoutKind.Sequential)] struct LastInput{public uint len,time;}
  [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LastInput i);
  public static uint IdleMinutes(){LastInput i=new LastInput(); i.len=8; if(!GetLastInputInfo(ref i))return 0; return unchecked((uint)Environment.TickCount-i.time)/60000;}
  static long n0,t0;
  public static double Cpu(){long n,k,u; if(!GetSystemTimes(out n,out k,out u))return 0; long t=k+u,dt=t-t0,dn=n-n0; t0=t;n0=n; return dt<=0?0:Math.Max(0,Math.Min(100,100.0*(dt-dn)/dt));}
  public static double[] Memory(){Mem m=new Mem(); GlobalMemoryStatusEx(m); double g=1073741824.0; return new double[]{(m.total-m.free)/g,m.total/g};}
}
'@
[void][DockPc]::Cpu()
function Machine{ $r=[DockPc]::Memory()
  [ordered]@{cpu=[math]::Round([DockPc]::Cpu(),1);used=[math]::Round($r[0],1);total=[math]::Round($r[1],1);utc=[int][TimeZoneInfo]::Local.GetUtcOffset([DateTime]::Now).TotalMinutes;idle=[int][DockPc]::IdleMinutes()} }
function Ascii($t){[regex]::Replace($t,'[^\x20-\x7e]',{param($c)'\u{0:x4}' -f [int][char]$c.Value})}
$ssh=$null;$retryAt=[DateTime]::MinValue;$trackKey='';$changedAt=[DateTime]::Now;$cover=$null;$sent='';$sentAt=[DateTime]::MinValue;$checked=0;$lastApp='';$weatherSent='';$weatherSentAt=$weatherReadAt=$messagesSentAt=$messagesReadAt=$pcSentAt=[DateTime]::MinValue;$messagesSent=''
$end=if($Seconds){[DateTime]::Now.AddSeconds($Seconds)}else{[DateTime]::MaxValue}
try{ while([DateTime]::Now -lt $end){
  if($Owner -and -not (Get-Process -Id $Owner -ErrorAction SilentlyContinue)){break}
  try{
    $sessions=@($manager.GetSessions()|?{$_.SourceAppUserModelId -match $apps})
    $playing=@($sessions|?{"$($_.GetPlaybackInfo().PlaybackStatus)" -eq 'Playing'})
    $current=$manager.GetCurrentSession(); $currentId=if($current){$current.SourceAppUserModelId}
    $s=@($playing|?{$_.SourceAppUserModelId -eq $currentId})+$playing+@($sessions|?{$_.SourceAppUserModelId -eq $lastApp})+$sessions|Select-Object -First 1
    $now=[DateTime]::Now; $m=[ordered]@{state='none'}
    if($s){
      $props=Await ($s.TryGetMediaPropertiesAsync()) $TProps; $timeline=$s.GetTimelineProperties(); $isPlaying="$($s.GetPlaybackInfo().PlaybackStatus)" -eq 'Playing'
      if($props -and $props.Title){
        $lastApp=$s.SourceAppUserModelId; $k="$lastApp|$($props.Title)|$($props.Artist)"
        if($k -ne $trackKey){$trackKey=$k;$changedAt=$now;$checked=0}
        # the cover often arrives a bit after the title: look again at 2 and 6 s
        $age=($now-$changedAt).TotalSeconds; $due=if($age -ge 6){3}elseif($age -ge 2){2}else{1}
        if($checked -lt $due){$checked=$due;$cover=Cover $props.Thumbnail}
        $pos=$timeline.Position.TotalSeconds; if($isPlaying -and $timeline.LastUpdatedTime.Year -gt 2000){$pos+=([DateTimeOffset]::Now-$timeline.LastUpdatedTime).TotalSeconds}
        $dur=$timeline.EndTime.TotalSeconds; if($dur -gt 0){$pos=[math]::Min($pos,$dur)}
        $m=[ordered]@{state=$(if($isPlaying){'playing'}else{'paused'});app=$(if($lastApp -match 'spotify'){'Spotify'}else{'Browser'});title="$($props.Title)";artist="$($props.Artist)";pos=[math]::Round([math]::Max($pos,0),1);dur=[math]::Round($dur,1)}
      }}
    if($m.state -eq 'none'){$trackKey='';$cover=$null}
    if($ssh -and $ssh.HasExited){$ssh=$null}
    if(-not $ssh -and $now -gt $retryAt){$retryAt=$now.AddSeconds(15);$ssh=Connect;$sent='';$photoSent=$basePos=$null;$weatherSent=$messagesSent='';$weatherReadAt=[DateTime]::MinValue}
    if($ssh){
      if(($now-$weatherReadAt).TotalSeconds -ge 10){
        $weatherReadAt=$now; $c=Weather
        if($c){ $j=Ascii (ConvertTo-Json @{weather=$c} -Compress)
          if($j -ne $weatherSent -or ($now-$weatherSentAt).TotalSeconds -ge 60){$ssh.StandardInput.WriteLine($j);$ssh.StandardInput.Flush();$weatherSent=$j;$weatherSentAt=$now}}}
      if(($now-$pcSentAt).TotalSeconds -ge 2){$pcSentAt=$now;$ssh.StandardInput.WriteLine((ConvertTo-Json @{pc=Machine} -Compress));$ssh.StandardInput.Flush()}
      if($messaging -and ($now-$messagesReadAt).TotalSeconds -ge 2){
        $messagesReadAt=$now; $c=Notices
        if($c -and ($c.key -ne $messagesSent -or ($now-$messagesSentAt).TotalSeconds -ge 60)){
          $ssh.StandardInput.WriteLine((Ascii (ConvertTo-Json @{messages=$c.d} -Compress -Depth 5)));$ssh.StandardInput.Flush();$messagesSent=$c.key;$messagesSentAt=$now}}
      $key="$($m.state)|$trackKey|$(if($cover){$cover.photo.id})"
      $jumped=$false; if($m.state -eq 'playing' -and $basePos -ne $null){$jumped=[math]::Abs(($m.pos-$basePos)-($now-$sentAt).TotalSeconds) -gt 2}
      if($key -ne $sent -or $jumped -or ($now-$sentAt).TotalSeconds -ge 10){
        if($cover -and $cover.photo.id -ne $photoSent){
          $ssh.StandardInput.WriteLine((ConvertTo-Json @{photo=$cover.photo} -Compress));$photoSent=$cover.photo.id}
        $m.img=if($cover){$cover.small}
        $ssh.StandardInput.WriteLine((Ascii (ConvertTo-Json $m -Compress -Depth 4)));$ssh.StandardInput.Flush()
        $sent=$key;$sentAt=$now;$basePos=$m.pos
      }}
  }catch{ if($Seconds -and -not $Stdout){"warning: $_"}; if($ssh -and $ssh.HasExited){$ssh=$null}; if(-not $manager){$manager=Await ($TManager::RequestAsync()) $TManager} }
  Start-Sleep -Milliseconds 1000
}}finally{ if($ssh -and -not $Stdout -and -not $ssh.HasExited){try{$ssh.StandardInput.Close()}catch{};if(-not $ssh.WaitForExit(2000)){$ssh.Kill()}}; if($mutex){$mutex.ReleaseMutex()} }
