using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed partial class KeycastPage : Page
{
    private readonly Services.ConfigService _cfg = App.Config;
    public KeycastPage() { InitializeComponent(); Loaded += (_, _) => Load(); }
    private JsonObject K => _cfg.GetObject("Keycast");

    private void Load()
    {
        SwOpen.IsOn = K["Open"]?.GetValue<bool>() ?? false;
        SwIgnore.IsOn = K["IgnoreSingle"]?.GetValue<bool>() ?? false;
        NumX.Value = K["X"]?.GetValue<double>() ?? 40;
        NumY.Value = K["Y"]?.GetValue<double>() ?? 84;
        NumSpace.Value = K["Space"]?.GetValue<double>() ?? 50;
        NumFont.Value = K["FontSize"]?.GetValue<double>() ?? 32;
        NumFade.Value = K["Fade"]?.GetValue<double>() ?? 5;
        TxtText.Text = K["TextColor"]?.GetValue<string>() ?? "#FFFFFF";
        TxtShadow.Text = K["TextShadowColor"]?.GetValue<string>() ?? "#141414";
        TxtBg.Text = K["BackgroundColor"]?.GetValue<string>() ?? "#353535";
    }
    private void Set(string key, object value) { K[key] = JsonValue.Create(value); _cfg.Save(); }
    private void SwOpen_Toggled(object s, RoutedEventArgs e) => Set("Open", SwOpen.IsOn);
    private void SwIgnore_Toggled(object s, RoutedEventArgs e) => Set("IgnoreSingle", SwIgnore.IsOn);
    private void NumX_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("X", (int)s.Value);
    private void NumY_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Y", (int)s.Value);
    private void NumSpace_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Space", (int)s.Value);
    private void NumFont_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("FontSize", (int)s.Value);
    private void NumFade_ValueChanged(NumberBox s, NumberBoxValueChangedEventArgs e) => Set("Fade", (int)s.Value);
    private void TxtText_TextChanged(object s, TextChangedEventArgs e) => Set("TextColor", TxtText.Text);
    private void TxtShadow_TextChanged(object s, TextChangedEventArgs e) => Set("TextShadowColor", TxtShadow.Text);
    private void TxtBg_TextChanged(object s, TextChangedEventArgs e) => Set("BackgroundColor", TxtBg.Text);
}
