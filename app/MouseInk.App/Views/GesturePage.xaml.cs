using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed partial class GesturePage : Page
{
    private readonly Services.ConfigService _cfg = App.Config;
    public GesturePage() { InitializeComponent(); Loaded += (_, _) => Load(); }

    private JsonObject G => _cfg.GetObject("MouseGesture");

    private void Load()
    {
        SwOpen.IsOn = G["Open"]?.GetValue<bool>() ?? true;
        SwWheel.IsOn = G["WheelSwitch"]?.GetValue<bool>() ?? true;
        SwRestore.IsOn = G["RestoreEvent"]?.GetValue<bool>() ?? false;
        SwAddMode.IsOn = G["AddMode"]?.GetValue<bool>() ?? false;
        SwDrawResult.IsOn = G["DrawResult"]?.GetValue<bool>() ?? true;
        SwDrawTrace.IsOn = G["DrawTrace"]?.GetValue<bool>() ?? true;
        SwArrow.IsOn = G["TraceArrow"]?.GetValue<bool>() ?? true;
        NumDistance.Value = G["StartDistance"]?.GetValue<double>() ?? 10;
        NumTimeout.Value = G["Timeout"]?.GetValue<double>() ?? 1000;
        NumWidth.Value = G["TraceWidth"]?.GetValue<double>() ?? 3;
        NumSensitive.Value = G["Sensitive"]?.GetValue<double>() ?? 50;
        NumFont.Value = G["FontSize"]?.GetValue<double>() ?? 16;
        NumOffset.Value = G["Offset"]?.GetValue<double>() ?? 8;
        TxtDrawColor.Text = G["DrawColor"]?.GetValue<string>() ?? "#E47542";
        TxtFailColor.Text = G["FailColor"]?.GetValue<string>() ?? "#CAD0D3";
    }

    private void Set(string key, object value) { G[key] = JsonValue.Create(value); _cfg.Save(); }
    private void SwOpen_Toggled(object s, RoutedEventArgs e) => Set("Open", SwOpen.IsOn);
    private void SwWheel_Toggled(object s, RoutedEventArgs e) => Set("WheelSwitch", SwWheel.IsOn);
    private void SwRestore_Toggled(object s, RoutedEventArgs e) => Set("RestoreEvent", SwRestore.IsOn);
    private void SwAddMode_Toggled(object s, RoutedEventArgs e) => Set("AddMode", SwAddMode.IsOn);
    private void SwDrawResult_Toggled(object s, RoutedEventArgs e) => Set("DrawResult", SwDrawResult.IsOn);
    private void SwDrawTrace_Toggled(object s, RoutedEventArgs e) => Set("DrawTrace", SwDrawTrace.IsOn);
    private void SwArrow_Toggled(object s, RoutedEventArgs e) => Set("TraceArrow", SwArrow.IsOn);
    private void NumDistance_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("StartDistance", (int)s.Value);
    private void NumTimeout_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Timeout", (long)s.Value);
    private void NumWidth_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("TraceWidth", (int)s.Value);
    private void NumSensitive_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Sensitive", (int)s.Value);
    private void NumFont_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("FontSize", (int)s.Value);
    private void NumOffset_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Offset", (int)s.Value);
    private void TxtDrawColor_TextChanged(object s, TextChangedEventArgs e) => Set("DrawColor", TxtDrawColor.Text);
    private void TxtFailColor_TextChanged(object s, TextChangedEventArgs e) => Set("FailColor", TxtFailColor.Text);
}
