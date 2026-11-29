using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Nodes;
using Microsoft.Windows.Widgets;
using Microsoft.Windows.Widgets.Providers;

namespace TallyhoWidgets;

/// Renders %LOCALAPPDATA%\Tallyho\snapshot.json (written by Tallyho every
/// minute) as Adaptive Cards. One provider serves every widget type.
[ComVisible(true)]
[ComDefaultInterface(typeof(IWidgetProvider))]
[Guid("f692ead3-33b0-48fa-816b-52b7f25782e4")]
public sealed class WidgetProvider : IWidgetProvider
{
    public static readonly ManualResetEvent EmptyWidgetListEvent = new(false);

    record WidgetState(string Kind, string Size, bool Active);
    private static readonly Dictionary<string, WidgetState> Widgets = new();
    private static readonly object Gate = new();
    private static Timer? _timer;
    private static FileSystemWatcher? _watcher;

    private static string DataDir => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Tallyho");
    private static string SnapshotPath => Path.Combine(DataDir, "snapshot.json");

    public WidgetProvider()
    {
        // Re-attach to widgets that were pinned before this process started.
        foreach (var info in WidgetManager.GetDefault().GetWidgetInfos())
            Track(info.WidgetContext, info.WidgetContext.IsActive);
        _timer ??= new Timer(_ => UpdateAll(), null, TimeSpan.FromSeconds(30), TimeSpan.FromSeconds(30));
        try
        {
            if (_watcher is null && Directory.Exists(DataDir))
            {
                _watcher = new FileSystemWatcher(DataDir, "snapshot.json")
                {
                    NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName,
                    EnableRaisingEvents = true,
                };
                _watcher.Changed += (_, _) => UpdateAll();
                _watcher.Renamed += (_, _) => UpdateAll();
            }
        }
        catch { /* the timer still refreshes */ }
    }

    static void Track(WidgetContext ctx, bool active)
    {
        lock (Gate) Widgets[ctx.Id] = new WidgetState(ctx.DefinitionId, SizeName(ctx.Size), active);
    }

    public void CreateWidget(WidgetContext ctx) { Track(ctx, true); Update(ctx.Id); }

    public void DeleteWidget(string widgetId, string customState)
    {
        lock (Gate)
        {
            Widgets.Remove(widgetId);
            if (Widgets.Count == 0) EmptyWidgetListEvent.Set();
        }
    }

    public void OnActionInvoked(WidgetActionInvokedArgs args)
    {
        if (args.Verb == "open") OpenApp();
        Update(args.WidgetContext.Id);
    }

    public void OnWidgetContextChanged(WidgetContextChangedArgs args)
    {
        Track(args.WidgetContext, args.WidgetContext.IsActive);
        Update(args.WidgetContext.Id);
    }

    public void Activate(WidgetContext ctx) { Track(ctx, true); Update(ctx.Id); }

    public void Deactivate(string widgetId)
    {
        lock (Gate)
            if (Widgets.TryGetValue(widgetId, out var w)) Widgets[widgetId] = w with { Active = false };
    }

    /// Starts (or focuses, via single-instance) the installed Tallyho app.
    static void OpenApp()
    {
        var local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string[] candidates =
        [
            Path.Combine(local, "Tallyho", "tallyho.exe"),
            Path.Combine(local, "Programs", "Tallyho", "tallyho.exe"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "Tallyho", "tallyho.exe"),
        ];
        var exe = candidates.FirstOrDefault(File.Exists);
        if (exe == null) return;
        try { Process.Start(new ProcessStartInfo(exe) { UseShellExecute = true }); } catch { }
    }

    private static string SizeName(WidgetSize s) => s switch
    {
        WidgetSize.Small => "small",
        WidgetSize.Large => "large",
        _ => "medium",
    };

    private static void UpdateAll()
    {
        string[] ids;
        lock (Gate) ids = Widgets.Where(w => w.Value.Active).Select(w => w.Key).ToArray();
        foreach (var id in ids) Update(id);
    }

    private static void Update(string id)
    {
        WidgetState? w;
        lock (Gate) Widgets.TryGetValue(id, out w);
        if (w == null) return;
        try
        {
            var card = Card.Build(LoadSnapshot(), w.Kind, w.Size);
            WidgetManager.GetDefault().UpdateWidget(new WidgetUpdateRequestOptions(id)
            {
                Template = card.ToJsonString(),
                Data = "{}",
            });
        }
        catch { /* the board retries on the next tick */ }
    }

    internal static JsonNode? LoadSnapshot()
    {
        for (int i = 0; i < 3; i++)
        {
            try { return JsonNode.Parse(File.ReadAllText(SnapshotPath)); }
            catch (FileNotFoundException) { return null; }
            catch (DirectoryNotFoundException) { return null; }
            catch (IOException) { Thread.Sleep(100); } // mid-rename
            catch (JsonException) { Thread.Sleep(100); }
        }
        return null;
    }
}
