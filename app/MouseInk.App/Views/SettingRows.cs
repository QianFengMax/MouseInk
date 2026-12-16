using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;

namespace MouseInk.App.Views;

/// <summary>设置页通用行：标题 + 说明 + 右侧控件。</summary>
public sealed class SettingRow : Grid
{
    public SettingRow(string title, string desc, FrameworkElement control)
    {
        ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
        var text = new StackPanel { Spacing = 2, VerticalAlignment = VerticalAlignment.Center };
        text.Children.Add(new TextBlock { Text = title, FontSize = 14 });
        if (!string.IsNullOrEmpty(desc))
            text.Children.Add(new TextBlock { Text = desc, FontSize = 12,
                Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"] });
        Children.Add(text);
        Grid.SetColumn(control, 1);
        Grid.SetRow(text, 0);
        control.VerticalAlignment = VerticalAlignment.Center;
        Children.Add(control);
        Padding = new Thickness(0, 10, 0, 10);
    }
}

public sealed class PageHeader : StackPanel
{
    public PageHeader(string title, string subtitle)
    {
        Spacing = 4;
        Margin = new Thickness(0, 0, 0, 14);
        Children.Add(new TextBlock { Text = title, FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        Children.Add(new TextBlock { Text = subtitle, FontSize = 13,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"] });
    }
}
