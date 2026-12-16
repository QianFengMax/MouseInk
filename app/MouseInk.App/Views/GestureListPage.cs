using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using MouseInk.App.Localization;
using System.Collections.Generic;
using System.Text.Json.Nodes;
using Windows.Foundation;

namespace MouseInk.App.Views;

/// <summary>手势列表：以轨迹缩略图展示全部已定义手势（对应 SETTINGS.html list.vue）。</summary>
public sealed class GestureListPage : Page
{
    private readonly StackPanel _wrap = new() { Spacing = 8 };

    public GestureListPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("gesture_list"), Strings.T("no_gesture")));
        root.Children.Add(UiKit.Card(_wrap));
        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private void Reload()
    {
        _wrap.Children.Clear();
        var arr = App.Config.GetArray("Gestures");
        if (arr.Count == 0)
        {
            _wrap.Children.Add(new TextBlock { Text = Strings.T("no_gesture"), Foreground = UiKit.Secondary });
            return;
        }
        // 按行排列（每行 5 个，随可用宽度自适应可后续加 measure）
        var row = NewRow();
        int n = 0;
        foreach (var node in arr)
        {
            if (node is not JsonObject g) continue;
            var sign = g["Sign"]?.GetValue<string>() ?? "";
            var data = g["Data"] as JsonArray;
            if (data == null) continue;
            row.Children.Add(BuildCard(sign, data));
            if (++n % 5 == 0) { row = NewRow(); }
        }
        if (n % 5 != 0) { /* 最后一行已加入 */ }
    }

    private StackPanel NewRow()
    {
        var r = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8 };
        _wrap.Children.Add(r);
        return r;
    }

    private static Border BuildCard(string sign, JsonArray data)
    {
        var canvas = new Canvas { Width = 110, Height = 92 };
        var pts = new List<Point>();
        for (int i = 0; i + 1 < data.Count; i += 2)
        {
            var x = data[i]?.GetValue<double>() ?? 0;
            var y = data[i + 1]?.GetValue<double>() ?? 0;
            pts.Add(new Point(x * 1.0 + 5, y * 0.85 + 5));
        }
        if (pts.Count >= 2)
        {
            var poly = new Polyline
            {
                Stroke = new SolidColorBrush(Windows.UI.Color.FromArgb(255, 228, 117, 66)),
                StrokeThickness = 2.5,
                StrokeLineJoin = PenLineJoin.Round,
            };
            foreach (var p in pts) poly.Points.Add(p);
            canvas.Children.Add(poly);
        }
        var sp = new StackPanel { Spacing = 4 };
        sp.Children.Add(canvas);
        sp.Children.Add(new TextBlock
        {
            Text = sign,
            FontSize = 12,
            FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
            HorizontalAlignment = HorizontalAlignment.Center,
            TextTrimming = TextTrimming.CharacterEllipsis,
            MaxWidth = 110,
        });
        return new Border
        {
            Width = 130,
            Margin = new Thickness(0, 0, 0, 0),
            Background = UiKit.CardBg,
            BorderBrush = UiKit.CardStroke,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(6),
            Padding = new Thickness(6),
            Child = sp,
        };
    }
}
