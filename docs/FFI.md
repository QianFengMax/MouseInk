# Rust Core ↔ C# UI FFI 契约（C ABI）

所有导出函数/回调均为 `cdecl`。字符串为 UTF-8、NUL 结尾；Rust 分配的字符串必须用 `mi_free_string` 释放。

## 导出函数
| 函数 | 签名 | 说明 |
|---|---|---|
| mi_version | () -> const char* | 静态版本串，勿释放 |
| mi_init | (config_json: const char*) -> i32 | 初始化并加载配置；0=成功 |
| mi_set_callbacks | (cbs: const MiCallbacks*) -> void | 注册回调（按值拷贝） |
| mi_start | () -> i32 | 启动钩子线程与轨迹窗口 |
| mi_stop | () -> void | 停止 |
| mi_get_config_json | () -> char* | 返回配置 JSON，用 mi_free_string 释放 |
| mi_set_config_json | (json: const char*) -> i32 | 更新配置并写盘 |
| mi_recognize | (pts: const MiPoint*, len: i32, sensitive: i32) -> MiRecognition* | 纯识别 |
| mi_execute_action | (action_json: const char*) -> i32 | 执行一个动作数组 |
| mi_free_string | (p: char*) -> void | — |
| mi_free_recognition | (p: MiRecognition*) -> void | — |

## 类型（C）
```c
typedef struct { int32_t x, y; } MiPoint;
typedef struct { const char* sign; const char* name; float confidence; } MiRecognition;
typedef struct {
  void (*on_gesture_started)(void);
  void (*on_gesture_recognized)(const char* sign, const char* name);
  void (*on_gesture_failed)(void);
  void (*on_internal)(const char* command_json);
  void (*on_capture)(const char* action_json);
  void (*on_error)(int32_t code, const char* message);
} MiCallbacks;
```
