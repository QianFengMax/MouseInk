using MouseInk.App.Native;
using System.Text.Json;
using System.Text.Json.Nodes;
using Microsoft.UI.Dispatching;
using System;

namespace MouseInk.App.Services;

/// <summary>动作执行与 Rust 回调路由。</summary>
public sealed class ActionService
{
    public void Initialize()
    {
        // 诊断日志：宿主侧异常写到 exe 同目录 host.log（与 Rust 的 core.log 并列，方便排查）
        CoreApi.LogDiag = msg =>
        {
            try
            {
                System.IO.File.AppendAllText(
                    System.IO.Path.Combine(AppContext.BaseDirectory, "host.log"),
                    DateTime.Now.ToString("HH:mm:ss.fff") + " " + msg + "\r\n");
            }
            catch { }
        };
        CoreApi.SetCallbacks(
            started: null,
            recognized: (sign, name) => { },
            failed: null,
            internalCmd: HandleInternal,
            capture: HandleCapture,
            error: (code, msg) => System.Diagnostics.Debug.WriteLine($"[core:{code}] {msg}"));
        CoreApi.SetOcrHandler(OcrService.Recognize);
        CoreApi.SetBrightnessHandler(BrightnessService.OnCoreRequest);
        System.Threading.Tasks.Task.Run(() => CoreApi.mi_start());
    }

    public void Execute(JsonArray actions) => CoreApi.ExecuteAction(actions.ToJsonString());
    public void Execute(string json) => CoreApi.ExecuteAction(json);

    private void HandleInternal(string json)
    {
        App.MainWindow?.DispatcherQueue.TryEnqueue(() =>
        {
            try
            {
                using var doc = JsonDocument.Parse(json);
                var en = doc.RootElement.EnumerateArray();
                var arr = new System.Collections.Generic.List<JsonElement>();
                foreach (var e in en) arr.Add(e);
                if (arr.Count == 0) return;
                var cmd = arr[0].GetString() ?? "";
                switch (cmd.ToLowerInvariant())
                {
                    case "settings": App.OpenSettings(); break;
                    case "exit":
                        // 先卸载鼠标/键盘钩子、移除托盘图标，再退出进程，避免残留钩子
                        try { CoreApi.mi_stop(); } catch { }
                        Environment.Exit(0);
                        break;
                    case "pause": {
                        var val = arr.Count > 1 && bool.TryParse(arr[1].GetString(), out var b) ? b : true;
                        CoreApi.mi_pause(val ? 1 : 0); break;
                    }
                    case "showtips": {
                        var title = arr.Count > 1 ? arr[1].GetString() ?? "" : "";
                        var text = arr.Count > 2 ? arr[2].GetString() ?? "" : title;
                        App.ShowNotice(title, text); break;
                    }
                    case "reload": App.Config.Load(); break;
                    case "icon": App.Tray?.ToggleIcon(); break;
                }
            }
            catch { }
        });
    }

    private void HandleCapture(JsonElement arg)
    {
        // 阶段 2：截图 / 贴图 / 画中画 / OCR 由 CaptureService 接管
        System.Diagnostics.Debug.WriteLine("capture: " + arg.GetRawText());
    }
}
