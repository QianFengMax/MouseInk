using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>快速开关页：22 个开关，与 SETTINGS.html switch.vue 一致（4 组）。</summary>
public sealed class QuickSwitchPage : Page
{
    public QuickSwitchPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("quick_switch"), Strings.T("quick_switch_desc")));

        var g1 = UiKit.Stack();
        g1.Children.Add(NewSwitch("mousegesture", "MouseGesture", "Open", "mousegesture_label", true));
        g1.Children.Add(NewSwitch("wheelswitch", "MouseGesture", "WheelSwitch", "wheelswitch_label", true));
        g1.Children.Add(NewSwitch("wheeledge", "WheelEdge", "Open", "wheeledge_label", true));
        g1.Children.Add(NewSwitch("corner", "HotCorner", "Open", "corner_tips", false));
        g1.Children.Add(NewSwitch("clipboardmanager", "ClipboardManager", "Open", "clipboardmanager_label", false));
        g1.Children.Add(NewSwitch("keycast", "Keycast", "Open", "keycast_label", false));
        root.Children.Add(UiKit.Card(g1));

        var g2 = UiKit.Stack();
        g2.Children.Add(NewRootSwitch("altdrag", "AltDrag", "altdrag_label", true));
        g2.Children.Add(NewRootSwitch("wheelaltcontrol", "WheelAltControl", "wheelaltcontrol_label", true));
        g2.Children.Add(NewRootSwitch("volumecontrolsound", "VolumeControlSound", "volumecontrolsound_label", true));
        g2.Children.Add(NewRootSwitch("keysound", "KeySound", "keysound_label", false));
        g2.Children.Add(NewRootSwitch("showime", "ShowIme", "showime_label", false));
        g2.Children.Add(NewRootSwitch("quickjump", "QuickJump", "quickjump_label", false));
        g2.Children.Add(NewRootSwitch("ignorefullscreen", "IgnoreFullScreen", "ignorefullscreen_label", true));
        g2.Children.Add(NewRootSwitch("showtrayicon", "ShowTrayIcon", "showtrayicon_label", true));
        root.Children.Add(UiKit.Card(g2));

        var g3 = UiKit.Stack();
        g3.Children.Add(NewRootSwitch("capslockled", "CapsLockLed", "capslockled_label", false));
        g3.Children.Add(NewRootSwitch("capsunlock", "CapsUnlock", "capsunlock_label", false));
        g3.Children.Add(NewRootSwitch("wheelthrough", "WheelThrough", "wheelthrough_label", false));
        g3.Children.Add(NewRootSwitch("wheelnatural", "WheelNatural", "wheelnatural_label", false));
        root.Children.Add(UiKit.Card(g3));

        var g4 = UiKit.Stack();
        g4.Children.Add(NewRootSwitch("autoclip", "AutoClip", "autoclip_label", false));
        g4.Children.Add(NewRootSwitch("fastpaste", "FastPaste", "fastpaste_label", true));
        g4.Children.Add(NewRootSwitch("administrator", "Administrator", "administrator_label", false));
        root.Children.Add(UiKit.Card(g4));

        Content = UiKit.Scroll(root);
    }

    /// <summary>分组配置（MouseGesture.Open 形式）</summary>
    private static UIElement NewSwitch(string titleKey, string group, string field, string labelKey, bool fallback)
    {
        var o = UiKit.Obj(group);
        var cur = UiKit.GetB(o, field, fallback);
        return UiKit.SwitchRow(Strings.T(titleKey), Strings.T(labelKey), cur, v =>
        {
            var obj = UiKit.Obj(group);
            UiKit.SetB(obj, field, v);
        });
    }

    /// <summary>顶层配置（AltDrag 形式）</summary>
    private static UIElement NewRootSwitch(string titleKey, string key, string labelKey, bool fallback)
    {
        var cur = App.Config.GetBool(key, fallback);
        return UiKit.SwitchRow(Strings.T(titleKey), Strings.T(labelKey), cur, v =>
            App.Config.Set(key, JsonValue.Create(v)));
    }
}
