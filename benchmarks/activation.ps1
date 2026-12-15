if (!('MediaActivation' -as [type])) {
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class MediaActivation {
 [ComImport, Guid("2E941141-7F97-4756-BA1D-9DECDE894A3D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
 interface IManager {
    void ActivateApplication();
    void ActivateForFile([MarshalAs(UnmanagedType.LPWStr)]string app, IntPtr files, [MarshalAs(UnmanagedType.LPWStr)]string verb, out uint pid);
 }
 [DllImport("shell32.dll",CharSet=CharSet.Unicode,PreserveSig=false)]
 static extern void SHCreateItemFromParsingName(string path, IntPtr ctx, ref Guid iid, out IntPtr item);
 [DllImport("shell32.dll",PreserveSig=false)]
 static extern void SHCreateShellItemArrayFromShellItem(IntPtr item, ref Guid iid, out IntPtr items);
 public static uint Open(string path) {
    var manager=(IManager)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")));
    Guid single=new Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), array=new Guid("B63EA76D-1F85-456F-A19C-48159EFA858B");
    IntPtr item=IntPtr.Zero,items=IntPtr.Zero;
    try {
      SHCreateItemFromParsingName(path,IntPtr.Zero,ref single,out item);
      SHCreateShellItemArrayFromShellItem(item,ref array,out items);
      uint pid;
      manager.ActivateForFile("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic",items,"open",out pid);
      return pid;
    } finally {
      if(items!=IntPtr.Zero) Marshal.Release(items);
      if(item!=IntPtr.Zero) Marshal.Release(item);
      Marshal.ReleaseComObject(manager);
    }
 }
}
"@
}
