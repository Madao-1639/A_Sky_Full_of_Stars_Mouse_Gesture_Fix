# resource/ 说明

| 文件 | 用途 | 入库 |
|---|---|---|
| `original/zh-CN_SysGraphic.arc` | Steam 版简体中文图形归档原件，构建与闸门的输入，**只读** | 是 |
| `payload/zh-CN_sys_C_config_P7.pna` | 定版成员：设置页盘面 / 图标池的手势图标集 | 是 |
| `payload/zh-CN_Sys_C_Arrow.pna` | 定版成员：游戏内划动提示图标的手势图标集 | 是 |
| `PINS.json` | 钉死的 sha256，闸门据此判定原件与定版件未被改动 | 是 |
| `README.txt` | 随包分发的玩家说明（中英双语） | 是 |

## 为什么原件入库

闸门要用**真实的游戏原件**在临时目录里实跑一遍，才能验证：

- 就地产出的两个成员 == 定版件
- 归档其余 19 个成员逐字节未变、成员表序未变
- 归档仍通过 `arc.verify`（表尾无 padding）

没有原件，这些不变量都失去参照。原件 15.6 MB，是能复现验证的最小充分输入。

`payload/` 合计约 1.2 MB（P7 约 990 KB + Arrow 约 244 KB）：既是被替换的那两个成员，
也是运行期之外闸门比对与版本判定的基准。

> 注意：exe **不内嵌**这两份定版件。它靠算法就地反转图层顺序，
> 定版件只服务于校验。

## 改动纪律

`original/` 与 `payload/` 的 sha256 钉在 `PINS.json`。改其中任何一个，闸门会失败。
若确实需要更新（例如游戏更新导致原件变化），必须同时：

1. 重新生成 `payload/` 下的定版件
2. 更新 `PINS.json` 里的 `original_sha256` / `fixed_sha256` / `size`
3. 更新 `tool/asfs-gesture-fix/src/main.rs` 里 `TARGETS` 的 `known_bad` / `known_fixed`
4. 在 `docs/technical-notes.md` 记录原因

第 3 步容易漏：exe 的版本判定用的是编译进去的常量，与 `PINS.json` 是两份独立拷贝。
