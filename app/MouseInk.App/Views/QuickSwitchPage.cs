using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;

namespace MouseInk.App.Views;

public sealed class QuickSwitchPage : Page
{
    public QuickSwitchPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("quick_switch"), Strings.T("quick_switch_desc")));

        // 组 1：手势相关
        var g1 = UiKit.Stack();
        g1.Children.Add(Switch("mousegesture", "MouseGesture.Open", "mousegesture_label", v => !IsOn("MouseGesture")));
        g1.Children.Add(Switch("wheelswitch", "MouseGesture.WheelSwitch", "wheelswitch_label", null, () => IsOn("MouseGesture")));
        g1.Children.Add(Switch("wheeledge", "WheelEdge.Open", "wheeledge_label", null));
        g1.Children.Add(Switch("corner", "HotCorner.Open", "corner_tips", null));
        g1.Children.Add(Switch("clipboardmanager", "ClipboardManager.Open", "clipboardmanager_label", null));
        g1.Children.Add(Switch("keycast", "Keycast.Open", "keycast_label", null));
        root.Children.Add(UiKit.Card(g1));

        // 组 2：鼠标增强
        var g2 = UiKit.Stack();
        g2.Children.Add(Switch("altdrag", "AltDrag", "altdrag_label", null));
        g2.Children.Add(Switch("wheelaltcontrol", "WheelAltControl", "wheelaltcontrol_label", null));
        g2.Children.Add(Switch("volumecontrolsound", "VolumeControlSound", "volumecontrolsound_label", null));
        g2.Children.Add(Switch("keysound", "KeySound", "keysound_label", null));
        g2.Children.Add(Switch("showime", "ShowIme", "showime_label", null));
        g2.Children.Add(Switch("quickjump", "QuickJump", "quickjump_label", null));
        g2.Children.Add(Switch("ignorefullscreen", "IgnoreFullScreen", "ignorefullscreen_label", null));
        g2.Children.Add(Switch("showtrayicon", "ShowTrayIcon", "showtrayicon_label", null));
        root.Children.Add(UiKit.Card(g2));

        // 组 3：系统与输入
        var g3 = UiKit.Stack();
        g3.Children.Add(Switch("capslockled", "CapsLockLed", "capslockled_label", null));
        g3.Children.Add(Switch("capsunlock", "CapsUnlock", "capsunlock_label", null));
        g3.Children.Add(Switch("wheelthrough", "WheelThrough", "wheelthrough_label", null));
        g3.Children.Add(Switch("wheelnatural", "WheelNatural", "wheelnatural_label", null));
        root.Children.Add(UiKit.Card(g3));

        // 组 4：复制与权限
        var g4 = UiKit.Stack();
        g4.Children.Add(Switch("autoclip", "AutoClip", "autoclip_label", null));
        g4.Children.Add(Switch("fastpaste", "FastPaste", "fastpaste_label", null));
        g4.Children.Add(Switch("administrator", "Administrator", "administrator_label", null));
        root.Children.Add(UiKit.Card(g4));

        Content = UiKit.Scroll(root);
    }

    private static bool IsOn(string key)
    {
        if (key.Contains('.'))
        {
            var parts = key.Split('.');
            var o = UiKit.Obj(parts[0]);
            return UiKit.GetB(o, parts[1], true);
        }
        return App.Config.GetBool(key, false);
    }

    private static UIElement Switch(string titleKey, string model, string labelKey, Func<bool>? disabledFn, Func<bool>? enabledFn = null)
    {
        var title = Strings.T(titleKey);
        var desc = Strings.T(labelKey);
        bool cur;
        if (model.Contains('.'))
        {
            var p = model.Split('.');
            var o = UiKit.Obj(p[0]);
            cur = UiKit.GetB(o, p[1], true);
        }
        else cur = App.Config.GetBool(model, false);

        Action<bool> onChange = v =>
        {
            if (model.Contains('.'))
            {
                var p = model.Split('.');
                var o = UiKit.Obj(p[0]);
                UiKit.SetB(o, p[1], v);
            }
            else App.Config.Set(model, JsonValue.Create(v));
        };
        var row = UiKit.SwitchRow(title, desc, cur, onChange);
        return row;
    }
}
