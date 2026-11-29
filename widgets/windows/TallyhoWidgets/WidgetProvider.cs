using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.Json.Nodes;
using Microsoft.Windows.Widgets;
using Microsoft.Windows.Widgets.Providers;

namespace TallyhoWidgets;

/// Renders %LOCALAPPDATA%\Tallyho\snapshot.json (written by the Token
/// Tracker app every minute) as an Adaptive Card. Cards are built directly
/// in code so progress bars can use real column weights.
[ComVisible(true)]
[ComDefaultInterface(typeof(IWidgetProvider))]
[Guid("f692ead3-33b0-48fa-816b-52b7f25782e4")]
public sealed class WidgetProvider : IWidgetProvider
{
    public static readonly ManualResetEvent EmptyWidgetListEvent = new(false);

    private static readonly Dictionary<string, (string Size, bool Active)> Widgets = new();
    private static readonly object Gate = new();
    private static Timer? _timer;
    private static FileSystemWatcher? _watcher;

    private static string SnapshotPath => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Tallyho", "snapshot.json");

    public WidgetProvider()
    {
        // Re-attach to widgets that were pinned before this process started.
        foreach (var info in WidgetManager.GetDefault().GetWidgetInfos())
        {
            lock (Gate) Widgets[info.WidgetContext.Id] = (SizeName(info.WidgetContext.Size), info.WidgetContext.IsActive);
        }
        _timer ??= new Timer(_ => UpdateAll(), null, TimeSpan.FromSeconds(30), TimeSpan.FromSeconds(60));
        try
        {
            if (_watcher is null && Directory.Exists(Path.GetDirectoryName(SnapshotPath)))
            {
                _watcher = new FileSystemWatcher(Path.GetDirectoryName(SnapshotPath)!, "snapshot.json")
                {
                    NotifyFilter = NotifyFilters.LastWrite | NotifyFilters.FileName,
                    EnableRaisingEvents = true,
                };
                _watcher.Changed += (_, _) => UpdateAll();
                _watcher.Renamed += (_, _) => UpdateAll();
            }
        }
        catch { /* polling still works */ }
    }

    public void CreateWidget(WidgetContext ctx)
    {
        lock (Gate) Widgets[ctx.Id] = (SizeName(ctx.Size), true);
        Update(ctx.Id);
    }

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
        if (args.Verb == "refresh") Update(args.WidgetContext.Id);
    }

    public void OnWidgetContextChanged(WidgetContextChangedArgs args)
    {
        var ctx = args.WidgetContext;
        lock (Gate) Widgets[ctx.Id] = (SizeName(ctx.Size), ctx.IsActive);
        Update(ctx.Id);
    }

    public void Activate(WidgetContext ctx)
    {
        lock (Gate) Widgets[ctx.Id] = (SizeName(ctx.Size), true);
        Update(ctx.Id);
    }

    public void Deactivate(string widgetId)
    {
        lock (Gate)
            if (Widgets.TryGetValue(widgetId, out var w)) Widgets[widgetId] = (w.Size, false);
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
        string size;
        lock (Gate)
        {
            if (!Widgets.TryGetValue(id, out var w)) return;
            size = w.Size;
        }
        try
        {
            var card = Card.Build(LoadSnapshot(), size);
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
