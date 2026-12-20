using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed class GestureSettingsPage : Page
{
    public GestureSettingsPage()
    {
        var mg = UiKit.Obj("MouseGesture");
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("gesture_settings")));

        // 基础设置
        var g1 = UiKit.Stack();
        g1.Children.Add(UiKit.GroupTitle(Strings.T("basic")));
        g1.Children.Add(Bool(mg, "Open", "mousegesture", "mousegesture_label"));
        g1.Children.Add(Bool(mg, "WheelSwitch", "wheelswitch", "wheelswitch_label"));
        g1.Children.Add(Bool(mg, "AddMode", "addmode", null));
        g1.Children.Add(Bool(mg, "RestoreEvent", "restore_event", "restore_event_label"));
        root.Children.Add(UiKit.Card(g1));

        // 视觉设置
        var g2 = UiKit.Stack();
        g2.Children.Add(UiKit.GroupTitle(Strings.T("visual")));
        g2.Children.Add(UiKit.ColorRow(Strings.T("gesture_color"), UiKit.GetS(mg, "DrawColor", "#E47542"), v => UiKit.SetS(mg, "DrawColor", v)));
        g2.Children.Add(Bool(mg, "RandColor", "rand_color", null));
        g2.Children.Add(Bool(mg, "DrawResult", "draw_result", "draw_result_label"));
        g2.Children.Add(Bool(mg, "DrawTrace", "draw_trace", "draw_trace_label"));
        g2.Children.Add(Bool(mg, "TraceArrow", "trace_arrow", "trace_arrow_label"));
        g2.Children.Add(UiKit.NumberRow(Strings.T("trace_width"), UiKit.GetI(mg, "TraceWidth", 3), 1, 20, v => UiKit.SetI(mg, "TraceWidth", (int)v)));
        g2.Children.Add(UiKit.ColorRow(Strings.T("fail_color"), UiKit.GetS(mg, "FailColor", "#CAD0D3"), v => UiKit.SetS(mg, "FailColor", v)));
        root.Children.Add(UiKit.Card(g2));

        // 样式设置
        var g3 = UiKit.Stack();
        g3.Children.Add(UiKit.GroupTitle(Strings.T("style")));
        g3.Children.Add(UiKit.NumberRow(Strings.T("start_distance"), UiKit.GetI(mg, "StartDistance", 16), 1, 100, v => UiKit.SetI(mg, "StartDistance", (int)v), "px"));
        g3.Children.Add(UiKit.NumberRow(Strings.T("timeout"), UiKit.GetI(mg, "Timeout", 1000), 100, 10000, v => UiKit.SetI(mg, "Timeout", (int)v), "ms"));
        g3.Children.Add(UiKit.NumberRow(Strings.T("sensitive"), UiKit.GetI(mg, "Sensitive", 50), 0, 100, v => UiKit.SetI(mg, "Sensitive", (int)v)));
        g3.Children.Add(UiKit.NumberRow("字体大小", UiKit.GetI(mg, "FontSize", 26), 8, 72, v => UiKit.SetI(mg, "FontSize", (int)v)));
        g3.Children.Add(UiKit.NumberRow("结果偏移", UiKit.GetI(mg, "Offset", 150), 30, 500, v => UiKit.SetI(mg, "Offset", (int)v), "px"));
        root.Children.Add(UiKit.Card(g3));

        Content = UiKit.Scroll(root);
    }

    private static UIElement Bool(JsonObject o, string key, string titleKey, string? labelKey)
    {
        return UiKit.SwitchRow(Strings.T(titleKey), labelKey == null ? null : Strings.T(labelKey),
            UiKit.GetB(o, key), v => UiKit.SetB(o, key, v));
    }
}
