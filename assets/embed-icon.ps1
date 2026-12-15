param([string]$Exe)
if (-not ('VideoResources' -as [type])) {
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class VideoResources {
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)]
 public static extern IntPtr BeginUpdateResource(string file,bool clear);
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)]
 public static extern bool UpdateResource(IntPtr handle,IntPtr type,IntPtr id,ushort lang,byte[] data,int length);
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)]
 public static extern bool EndUpdateResource(IntPtr handle,bool discard);
}
"@
}
$ico=[IO.File]::ReadAllBytes("$PSScriptRoot\OpenVideo.ico")
$count=[BitConverter]::ToUInt16($ico,4)
$group=[IO.MemoryStream]::new()
$group.Write($ico,0,6)
$handle=[VideoResources]::BeginUpdateResource((Resolve-Path $Exe).Path,$false)
if ($handle -eq [IntPtr]::Zero) {throw 'Cannot open executable for icon update'}
$discard=$true
try {
    for ($i=0;$i -lt $count;$i++){
        $pos=6+16*$i
        $length=[BitConverter]::ToInt32($ico,$pos+8)
        $offset=[BitConverter]::ToInt32($ico,$pos+12)
        $frame=[byte[]]::new($length)
        [Array]::Copy($ico,$offset,$frame,0,$length)
        $group.Write($ico,$pos,12)
        $group.Write([BitConverter]::GetBytes([uint16]($i+1)),0,2)
        if (![VideoResources]::UpdateResource($handle,3,($i+1),0,$frame,$length)){throw 'Icon frame failed'}
    }
    if (![VideoResources]::UpdateResource($handle,14,1,0,$group.ToArray(),$group.Length)){throw 'Icon group failed'}
    $discard=$false
} finally {
    if (![VideoResources]::EndUpdateResource($handle,$discard)){throw 'Icon save failed'}
}
