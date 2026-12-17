using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using MouseInk.App.Localization;
using System.Collections.Generic;
using System.Text.Json.Nodes;
using Windows.Foundation;

namespace MouseInk.App.Views;

/// <summary>手势列表：以轨迹缩略图展示全部已定义手势（对应 SETTINGS.html list.vue）。
/// 使用 ItemsRepeater + UniformGridLayout，随窗口宽度自动换行并填满可用宽度。</summary>
public sealed class GestureListPage : Page
{
    private readonly ItemsRepeater _repeater = new();

    public GestureListPage()
    {
        var layout = new UniformGridLayout
        {
            MinItemWidth = 128,
            MinItemHeight = 150,
            MinColumnSpacing = 10,
            MinRowSpacing = 10,
            ItemsStretch = UniformGridLayoutItemsStretch.Fill,
            Orientation = ScrollOrientation.Vertical,
        };
        _repeater.Layout = layout;

        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("gesture_list"), Strings.T("no_gesture")));
        root.Children.Add(UiKit.Card(_repeater));
        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private void Reload()
    {
        var arr = App.Config.GetArray("Gestures");
        var items = new List<UIElement>();
        foreach (var node in arr)
        {
            if (node is not JsonObject g) continue;
            var sign = g["Sign"]?.GetValue<string>() ?? "";
            var data = g["Data"] as JsonArray;
            if (data == null) continue;
            items.Add(BuildCard(sign, data));
        }
        _repeater.ItemsSource = items;
    }

    private static Border BuildCard(string sign, JsonArray data)
    {
        var canvas = new Canvas { Width = 110, Height = 92, HorizontalAlignment = HorizontalAlignment.Center };
        var pts = new List<Point>();
        for (int i = 0; i + 1 < data.Count; i += 2)
        {
            var x = data[i]?.GetValue<double>() ?? 0;
            var y = data[i + 1]?.GetValue<double>() ?? 0;
            pts.Add(new Point(x + 5, y * 0.85 + 5));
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
        var sp = new StackPanel { Spacing = 6 };
        sp.Children.Add(canvas);
        sp.Children.Add(new TextBlock
        {
            Text = sign,
            FontSize = 12,
            FontWeight = Microsoft.UI.Text.FontWeights.SemiBold,
            HorizontalAlignment = HorizontalAlignment.Center,
            TextWrapping = TextWrapping.Wrap,
            TextAlignment = TextAlignment.Center,
        });
        return new Border
        {
            Background = UiKit.CardBg,
            BorderBrush = UiKit.CardStroke,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(8),
            Padding = new Thickness(8),
            HorizontalAlignment = HorizontalAlignment.Stretch,
            Child = sp,
        };
    }
}
