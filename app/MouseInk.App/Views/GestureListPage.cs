using Windows.Foundation;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Shapes;
using MouseInk.App.Localization;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed class GestureListPage : Page
{
    private readonly ItemsControl _items = new();
    public GestureListPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("gesture_list"), Strings.T("no_gesture")));
        var wrap = new ItemsPanelTemplate(() => new WrapPanel2());
        _items.ItemsPanel = wrap;
        root.Children.Add(UiKit.Card(_items));
        Loaded += (_, _) => Reload();
        Content = UiKit.Scroll(root);
    }

    private void Reload()
    {
        _items.Items.Clear();
        var arr = App.config_gestures();
        foreach (var g in arr)
        {
            var sign = g?["Sign"]?.GetValue<string>() ?? "";
            var data = g?["Data"]?.AsArray();
            if (data == null) continue;
            var card = new Border
            {
                Width = 140, Height = 168, Margin = new Thickness(6),
                Background = UiKit.CardBg, BorderBrush = UiKit.CardStroke, BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(8), Padding = new Thickness(8),
            };
            var sp = new StackPanel { Spacing = 6 };
            // 轨迹预览
            var canvas = new Canvas { Width = 120, Height = 100, Background = new SolidColorBrush(Microsoft.UI.Colors.Transparent) };
            var pts = new List<(double, double)>();
            for (int i = 0; i + 1 < data.Count; i += 2)
                pts.Add((data[i]!.GetValue<double>(), data[i + 1]!.GetValue<double>()));
            if (pts.Count >= 2)
            {
                var poly = new Polyline
                {
                    Stroke = new SolidColorBrush(Windows.UI.Color.FromArgb(255, 228, 117, 66)),
                    StrokeThickness = 2.5,
                    StrokeLineJoin = PenLineJoin.Round,
                };
                foreach (var (x, y) in pts) poly.Points.Add(new Windows.Foundation.Point(x * 1.1 + 5, y * 0.9 + 5));
                canvas.Children.Add(poly);
            }
            sp.Children.Add(canvas);
            sp.Children.Add(new TextBlock { Text = sign, FontSize = 13, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, HorizontalAlignment = HorizontalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis });
            card.Child = sp;
            _items.Items.Add(card);
        }
        if (_items.Items.Count == 0)
            _items.Items.Add(new TextBlock { Text = Strings.T("no_gesture"), Foreground = UiKit.Secondary });
    }
}

/// <summary>简易 Wrap 面板</summary>
public sealed class WrapPanel2 : Panel
{
    protected override Size MeasureOverride(Size availableSize)
    {
        double x = 0, y = 0, rowH = 0, maxW = availableSize.Width;
        foreach (var c in Children)
        {
            c.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            var d = c.DesiredSize;
            if (x + d.Width > maxW && x > 0) { x = 0; y += rowH; rowH = 0; }
            x += d.Width; rowH = Math.Max(rowH, d.Height);
        }
        return new Size(maxW, y + rowH);
    }
    protected override Size ArrangeOverride(Size finalSize)
    {
        double x = 0, y = 0, rowH = 0;
        foreach (var c in Children)
        {
            var d = c.DesiredSize;
            if (x + d.Width > finalSize.Width && x > 0) { x = 0; y += rowH; rowH = 0; }
            c.Arrange(new Rect(x, y, d.Width, d.Height));
            x += d.Width; rowH = Math.Max(rowH, d.Height);
        }
        return finalSize;
    }
}
