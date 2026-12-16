using MouseInk.App.Native;
using System;
using System.IO;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace MouseInk.App.Services;

/// <summary>配置服务：以 Rust 核心为唯一权威，UI 只读写内存 JSON 并交给核心落盘。</summary>
public sealed class ConfigService
{
    public JsonObject Current { get; private set; } = new();

    public string FilePath => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "MouseInk", "MouseInc.json");

    public event Action? Changed;
    private bool _suppress;

    /// <summary>从 Rust 核心载入完整配置（核心负责补默认值并落盘）</summary>
    public void Load()
    {
        _suppress = true;
        try
        {
            // 1) 先读磁盘上的用户配置
            Current = new JsonObject();
            if (File.Exists(FilePath))
            {
                try
                {
                    if (JsonNode.Parse(File.ReadAllText(FilePath)) is JsonObject disk) Current = disk;
                }
                catch { }
            }
            // 2) 交给核心（核心会补齐缺失的默认字段并落盘）
            CoreApi.Init(Current.ToJsonString());
            // 3) 取核心合并后的完整配置作为 UI 的数据源
            var merged = CoreApi.GetConfigJson();
            if (!string.IsNullOrWhiteSpace(merged))
            {
                if (JsonNode.Parse(merged) is JsonObject o && o.Count > 0) Current = o;
            }
        }
        finally { _suppress = false; }
        Changed?.Invoke();
    }

    /// <summary>保存：只交给核心（核心负责写盘），避免双重写入竞态</summary>
    public void Save()
    {
        if (_suppress) return;
        CoreApi.SetConfigJson(Current.ToJsonString());
        Changed?.Invoke();
    }

    /// <summary>取子对象；不存在时返回空对象但**不写回**（等真正赋值时才创建）</summary>
    public JsonObject GetObject(string key)
    {
        if (Current[key] is JsonObject o) return o;
        var n = new JsonObject();
        Current[key] = n;
        return n;
    }

    public JsonArray GetArray(string key)
    {
        if (Current[key] is JsonArray a) return a;
        var n = new JsonArray();
        Current[key] = n;
        return n;
    }

    /// <summary>按路径取对象（支持 "A.B"）</summary>
    public JsonObject GetObjectPath(string path)
    {
        var parts = path.Split('.');
        JsonObject cur = Current;
        foreach (var p in parts)
        {
            if (cur[p] is JsonObject o) { cur = o; continue; }
            var n = new JsonObject();
            cur[p] = n;
            cur = n;
        }
        return cur;
    }

    public bool GetBool(string key, bool def = false) =>
        Current[key] is JsonValue v && v.TryGetValue<bool>(out var b) ? b : def;
    public int GetInt(string key, int def = 0) =>
        Current[key] is JsonValue v && v.TryGetValue<int>(out var i) ? i : def;
    public string GetString(string key, string def = "") =>
        Current[key] is JsonValue v && v.TryGetValue<string>(out var s) ? s : def;
    public void Set(string key, JsonNode? value) { Current[key] = value; Save(); }
}
