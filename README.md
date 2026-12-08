# A Sky Full of Stars — 简体中文鼠标手势修复

修复 Steam 版[《A Sky Full of Stars》](https://store.steampowered.com/app/745960/)简体中文下
**鼠标手势改绑混乱**的问题：设置 → 手势 里拖进去的图标，和实际执行的功能对不上。

> 本补丁只修界面图标的顺序，不修改游戏内容，也不包含任何游戏本体文件。仅供已购买正版游戏的用户使用。

![Banner](https://shared.steamstatic.com/store_item_assets/steam/apps/745960/library_hero.jpg?t=1612501446)

---

## 安装

从 [Releases](../../releases) 下载 `asfs-gesture-fix.exe`，**双击运行**：

1. 它会自动找到游戏目录，确认无误按回车继续
   （找不到、或想换目录，直接把游戏文件夹拖进窗口再回车）
2. 看它列出的检查结果，按提示回答两个问题：
   - 是否先备份归档（是Y/否N，默认N）
   - 确认执行修改（是Y/否N，默认Y）
3. 完成后按任意键退出

游戏根目录一般位于 `<Steam 库>\steamapps\common\A Sky Full of Stars`。
Steam 库里右键游戏 → 管理 → 浏览本地文件 可直接打开。

进游戏 → 设置 → 手势，确认图标与动作一致即可。

## 卸载与恢复

两种方式任选：

1. Steam 库中右键游戏 → 属性 → 已安装文件 → 验证游戏文件完整性
2. 把安装时生成的备份 `zh-CN\SysGraphic.arc.bak_gesturefix` 改名回
   `zh-CN\SysGraphic.arc` 覆盖回去

## 会被修改的文件

| 文件 | 说明 |
|---|---|
| `zh-CN\SysGraphic.arc` | 简体中文语言包的图形归档，且只改其中两个手势图标成员 |

归档内其余 19 个成员**原样保留**。除这个归档外**不改动任何东西**：
不碰 `AdvHD.exe`、不碰 `Script.arc`、不写注册表、不动存档与成就。

## 与其他补丁共存

与本作的[内容还原补丁](https://github.com/Madao-1639/A_Sky_Full_of_Stars_Content_Restoration_Patch)
**完全独立、互不冲突**，可同时使用，**顺序不限**。

---

## 修复方式

简体中文包里的手势图标被重打包时排反了顺序，而引擎是按固定位置取图的。
所以每个方向取到的都是镜像的那张图 —— 功能其实一直存对了，错的只是图标。

修法就是把图标顺序调回与官方英文版一致。功能编号、脚本、执行逻辑一概不碰。

## 命令行用法

不想走交互的话：

```
asfs-gesture-fix --game "<游戏目录>" --yes
asfs-gesture-fix --dry-run         # 只检查，不写文件
asfs-gesture-fix --force           # 认不出的版本也按反转处理
asfs-gesture-fix --help
```

## 构建

依赖 Python 3.10+ 与 Rust 工具链（重编 exe 才需要）。

```bash
python script/build.py      # 编译 exe → dist/，并跑闸门
```

## 工程结构

```
resource/original/     游戏归档原件（闸门用真实原件实跑）
resource/payload/      定版成员（闸门比对基准）
resource/PINS.json     钉死的 sha256
tool/asfs-gesture-fix/ exe 源码（Rust，零第三方 crate）
tool/wheel.py          PNA 图层序与归档操作
script/{build,check}.py 构建 / 闸门
docs/technical-notes.md 根因定位与全部机制
```

交付物只有一个文件：`dist/asfs-gesture-fix.exe`（约 310 KB）。
它不内嵌任何游戏资源，定位后直接就地修改，因此体积与游戏归档大小无关。