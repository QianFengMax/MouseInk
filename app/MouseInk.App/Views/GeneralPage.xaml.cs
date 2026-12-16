using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;

namespace MouseInk.App.Views;

public sealed partial class GeneralPage : Page
{
    private readonly Services.ConfigService _cfg = App.Config;
    public GeneralPage() { InitializeComponent(); Loaded += (_, _) => Load(); }

    private void Load()
    {
        SwShowTray.IsOn = _cfg.GetBool("ShowTrayIcon", true);
        SwIgnoreFull.IsOn = _cfg.GetBool("IgnoreFullScreen", true);
        SwAltDrag.IsOn = _cfg.GetBool("AltDrag", true);
        SwWheelAlt.IsOn = _cfg.GetBool("WheelAltControl", true);
        SwAutoClip.IsOn = _cfg.GetBool("AutoClip", false);
        SwFastPaste.IsOn = _cfg.GetBool("FastPaste", true);
        SwKeySound.IsOn = _cfg.GetBool("KeySound", false);
        SwVolSound.IsOn = _cfg.GetBool("VolumeControlSound", true);
        SwWheelThrough.IsOn = _cfg.GetBool("WheelThrough", false);
        SwWheelNatural.IsOn = _cfg.GetBool("WheelNatural", false);
        SwCapsLed.IsOn = _cfg.GetBool("CapsLockLed", false);
        SwCapsUnlock.IsOn = _cfg.GetBool("CapsUnlock", false);
        SwAdmin.IsOn = _cfg.GetBool("Administrator", false);
        CbLang.SelectedIndex = _cfg.GetString("Language", "auto") switch
        {
            "zh-CN" => 1, "zh-TW" => 2, "en-US" => 3, _ => 0
        };
    }

    private void Toggle(string key, bool value) => _cfg.Set(key, value);
    private void SwShowTray_Toggled(object s, RoutedEventArgs e) => Toggle("ShowTrayIcon", SwShowTray.IsOn);
    private void SwIgnoreFull_Toggled(object s, RoutedEventArgs e) => Toggle("IgnoreFullScreen", SwIgnoreFull.IsOn);
    private void SwAltDrag_Toggled(object s, RoutedEventArgs e) => Toggle("AltDrag", SwAltDrag.IsOn);
    private void SwWheelAlt_Toggled(object s, RoutedEventArgs e) => Toggle("WheelAltControl", SwWheelAlt.IsOn);
    private void SwAutoClip_Toggled(object s, RoutedEventArgs e) => Toggle("AutoClip", SwAutoClip.IsOn);
    private void SwFastPaste_Toggled(object s, RoutedEventArgs e) => Toggle("FastPaste", SwFastPaste.IsOn);
    private void SwKeySound_Toggled(object s, RoutedEventArgs e) => Toggle("KeySound", SwKeySound.IsOn);
    private void SwVolSound_Toggled(object s, RoutedEventArgs e) => Toggle("VolumeControlSound", SwVolSound.IsOn);
    private void SwWheelThrough_Toggled(object s, RoutedEventArgs e) => Toggle("WheelThrough", SwWheelThrough.IsOn);
    private void SwWheelNatural_Toggled(object s, RoutedEventArgs e) => Toggle("WheelNatural", SwWheelNatural.IsOn);
    private void SwCapsLed_Toggled(object s, RoutedEventArgs e) => Toggle("CapsLockLed", SwCapsLed.IsOn);
    private void SwCapsUnlock_Toggled(object s, RoutedEventArgs e) => Toggle("CapsUnlock", SwCapsUnlock.IsOn);
    private void SwAdmin_Toggled(object s, RoutedEventArgs e) => Toggle("Administrator", SwAdmin.IsOn);
    private void CbLang_SelectionChanged(object s, SelectionChangedEventArgs e)
    {
        if (CbLang.SelectedIndex < 0) return;
        var v = CbLang.SelectedIndex switch { 1 => "zh-CN", 2 => "zh-TW", 3 => "en-US", _ => "auto" };
        _cfg.Set("Language", v);
    }
}
