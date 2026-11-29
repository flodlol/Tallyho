// Out-of-proc COM server hosting the widget provider. The Widget Board
// starts this exe (via the manifest's ComServer entry) when one of our
// widgets is pinned, and it exits once no widgets remain.
using System.Runtime.InteropServices;
using Microsoft.Windows.Widgets.Providers;
using TallyhoWidgets;

// Debug: `TallyhoWidgets.exe --print medium` prints the card JSON.
if (args.Length == 2 && args[0] == "--print")
{
    Console.WriteLine(Card.Build(WidgetProvider.LoadSnapshot(), Card.Usage, args[1]).ToJsonString(new System.Text.Json.JsonSerializerOptions { WriteIndented = true }));
    return;
}

WinRT.ComWrappersSupport.InitializeComWrappers();

var clsid = typeof(WidgetProvider).GUID;
ClassObject.Register(clsid, new WidgetProviderFactory<WidgetProvider>(), out uint cookie);

if (Native.GetConsoleWindow() != IntPtr.Zero)
{
    Console.WriteLine("Widget provider registered. Press Enter to exit.");
    Console.ReadLine();
}
else
{
    WidgetProvider.EmptyWidgetListEvent.WaitOne();
}
ClassObject.Revoke(cookie);

static class Native
{
    [DllImport("kernel32.dll")]
    public static extern IntPtr GetConsoleWindow();
}

static class ClassObject
{
    [DllImport("ole32.dll")]
    private static extern int CoRegisterClassObject(
        [MarshalAs(UnmanagedType.LPStruct)] Guid rclsid,
        [MarshalAs(UnmanagedType.IUnknown)] object pUnk,
        uint dwClsContext, uint flags, out uint lpdwRegister);

    [DllImport("ole32.dll")]
    private static extern int CoRevokeClassObject(uint dwRegister);

    public static void Register(Guid clsid, object pUnk, out uint cookie)
    {
        const uint CLSCTX_LOCAL_SERVER = 0x4, REGCLS_MULTIPLEUSE = 0x1;
        int hr = CoRegisterClassObject(clsid, pUnk, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE, out cookie);
        if (hr != 0) Marshal.ThrowExceptionForHR(hr);
    }

    public static int Revoke(uint cookie) => CoRevokeClassObject(cookie);
}

[ComImport, ComVisible(false), InterfaceType(ComInterfaceType.InterfaceIsIUnknown),
 Guid("00000001-0000-0000-C000-000000000046")]
interface IClassFactory
{
    [PreserveSig] int CreateInstance(IntPtr pUnkOuter, ref Guid riid, out IntPtr ppvObject);
    [PreserveSig] int LockServer(bool fLock);
}

class WidgetProviderFactory<T> : IClassFactory where T : IWidgetProvider, new()
{
    private static readonly Guid IUnknown = Guid.Parse("00000000-0000-0000-C000-000000000046");

    public int CreateInstance(IntPtr pUnkOuter, ref Guid riid, out IntPtr ppvObject)
    {
        ppvObject = IntPtr.Zero;
        if (pUnkOuter != IntPtr.Zero) return unchecked((int)0x80040110); // CLASS_E_NOAGGREGATION
        if (riid == typeof(T).GUID || riid == IUnknown)
        {
            ppvObject = WinRT.MarshalInspectable<IWidgetProvider>.FromManaged(new T());
            return 0;
        }
        return unchecked((int)0x80004002); // E_NOINTERFACE
    }

    public int LockServer(bool fLock) => 0;
}
