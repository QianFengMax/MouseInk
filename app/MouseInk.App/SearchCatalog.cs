using System.Collections.Generic;
using MouseInk.App.Localization;

namespace MouseInk.App;

/// <summary>
/// 设置搜索目录：把每个设置页（以及页内可定位的关键项）登记为可搜索条目。
/// 每次 Build 时按当前语言取标题/关键词，保证多语言下也能搜到。
/// </summary>
internal static class SearchCatalog
{
    /// <summary>一条搜索结果。Tag=目标页面 Tag；Keyword=页内定位关键字（为空则只跳到页面）。</summary>
    public sealed record Entry(string Tag, string Keyword, string Title, string Path, string Haystack)
    {
        // AutoSuggestBox 用 ToString() 显示建议项文本，这里给出「面包屑路径」
        public override string ToString() => Path;
    }

    public static List<Entry> Build()
    {
        var list = new List<Entry>();

        // 页面级：Tag -> 导航标题 key，面包屑父级 key（可空）
        Add(list, "QuickSwitch", "", "quick_switch", "", "quick_switch_desc",
            "mousegesture", "wheelswitch", "wheeledge", "corner", "clipboardmanager", "keycast",
            "altdrag", "wheelaltcontrol", "volumecontrolsound", "keysound", "showime", "quickjump",
            "ignorefullscreen", "showtrayicon", "capslockled", "capsunlock", "autoclip", "fastpaste",
            "administrator");

        Add(list, "Exclude", "", "exclude", "", null,
            "exclude_current_list", "program_name");

        Add(list, "GestureSettings", "", "gesture_settings", "mousegesture", null,
            "basic", "visual", "style", "mousegesture", "rand_color", "gesture_color",
            "draw_result", "draw_trace", "trace_arrow", "trace_width", "start_distance",
            "timeout", "restore_event", "sensitive", "addmode", "fail_color");

        Add(list, "GestureList", "", "gesture_list", "mousegesture", "no_gesture",
            "mousegesture");

        Add(list, "MatchGlobal", "", "match_global", "mousegesture", null,
            "mousegesture");

        Add(list, "MatchCustom", "", "match_custom", "mousegesture", null,
            "mousegesture");

        Add(list, "CustomMatch", "", "custom_match", "mousegesture", null,
            "mousegesture");

        Add(list, "Demo", "", "demo", "mousegesture", null,
            "mousegesture");

        Add(list, "Edge", "", "edge", "more", "wheeledge_label",
            "wheeledge");

        Add(list, "Corner", "", "corner_page", "more", "corner_tips",
            "corner");

        Add(list, "CopyMenu", "", "copy_menu", "more", null,
            "clipboardmanager");

        Add(list, "Hotkey", "", "hotkey", "more", null,
            "hotkey");

        Add(list, "Keycast", "", "keycast_page", "more", "keycast_label",
            "keycast");

        Add(list, "I18n", "", "i18n", "more", null,
            "i18n");

        Add(list, "Version", "", "version", "more", null,
            "version", "tutorial");

        return list;
    }

    private static void Add(List<Entry> list, string tag, string keyword,
        string titleKey, string parentKey, string? descKey, params string[] extraKeys)
    {
        var title = Strings.T(titleKey);
        var parent = string.IsNullOrEmpty(parentKey) ? null : ParentTitle(parentKey);
        var path = parent == null ? title : parent + " › " + title;
        var sb = new System.Text.StringBuilder();
        sb.Append(title).Append(' ');
        if (descKey != null) sb.Append(Strings.T(descKey)).Append(' ');
        foreach (var k in extraKeys) sb.Append(Strings.T(k)).Append(' ');
        // 也带上中英文名，方便跨语言搜索
        sb.Append(titleKey).Append(' ');
        var hay = sb.ToString().ToLowerInvariant();
        list.Add(new Entry(tag, keyword, title, path, hay));
    }

    private static string ParentTitle(string parentKey)
    {
        // 导航栏里两个分组的标题
        return parentKey switch
        {
            "mousegesture" => Strings.T("mousegesture"),
            "more" => Strings.T("more"),
            _ => Strings.T(parentKey),
        };
    }
}
