A Sky Full of Stars — 简体中文鼠标手势修复
==========================================
asfs-gesture-fix

【修的是什么】
设置 → 手势 里把功能拖到某个方向，图标显示的和实际执行的对不上，
不论怎么重设都一样。例如图标写「标题」划下去却是「配置」。

原因是简体中文语言包里的手势图标被重打包时排反了顺序。引擎按固定的
「第 14-n 张」取图，这套取法配套的是英文版的排列方向。中文包排成了
相反方向，于是每个方向取到镜像的那张图。功能其实一直都存对了，
只是图标和动作差了一次镜像。

【怎么用】
1. 完全退出游戏。
2. 双击 asfs-gesture-fix.exe
3. 它会自动找游戏目录；确认无误按回车继续
   （找不到、或想换，可以直接把游戏文件夹拖进窗口再回车）
4. 看到「将执行」的内容后，输入 y 回车确认
5. 完成后按任意键退出

游戏目录 = AdvHD.exe 所在的那一层，通常位于
  <Steam 库>\steamapps\common\A Sky Full of Stars
Steam 库里右键游戏 → 管理 → 浏览本地文件 可直接打开。

进游戏 → 设置 → 手势，确认图标与动作一致即可。

【它会做什么】
- 只改 zh-CN\SysGraphic.arc 里的两个手势图标成员，其余 19 个成员原样保留：
    sys_C_config_P7.pna   设置页盘面 / 图标池
    Sys_C_Arrow.pna       游戏内划动时飘出的提示图标
- 动手前先把整个归档备份成 zh-CN\SysGraphic.arc.bak_gesturefix
- 写完后立刻回读校验，不一致会告诉你如何还原
- 可以重复运行：已修好会直接报「无需处理」，不会重复修改
- 认不出的版本（游戏更新过、或被别的补丁改过）会拒绝，不会盲改

【怎么回原版】
两种方式任选：
  1. Steam → 库中右键游戏 → 属性 → 已安装文件 → 验证游戏文件完整性
  2. 把备份 zh-CN\SysGraphic.arc.bak_gesturefix 改名回
     zh-CN\SysGraphic.arc 覆盖回去

【命令行用法】（可选）
  asfs-gesture-fix                  交互模式（推荐双击）
  asfs-gesture-fix --game <目录>    跳过目录选择
  asfs-gesture-fix --dry-run        只检查，不写文件
  asfs-gesture-fix --force          认不出的版本也按反转处理
  asfs-gesture-fix --yes            不询问，直接执行

【注意】
- 本补丁只修界面图标顺序，不修改游戏内容，不含任何剧情资源。
- 只对简体中文有效。英文／日文模式本来就没这个问题，也不会被改动。
- 与本作的内容还原补丁完全独立、互不冲突，可同时使用，顺序不限。

----------------------------------------------------------------

A Sky Full of Stars — Simplified Chinese Mouse Gesture Fix
==========================================================
asfs-gesture-fix

What it fixes
  In Settings -> Gesture, the icon shown for a direction does not match what
  actually runs, no matter how you rebind. For example an icon labelled
  "Title" runs "Config".

  Cause: the Simplified Chinese language pack stores its gesture icons in the
  reverse order of the English release. The engine always picks layer "14 - n",
  a lookup that matches the English ordering. The Chinese pack was repacked in
  the opposite direction, so every direction resolves to the mirrored icon.
  Your binding was always saved correctly -- only icon and action were mirrored.

How to use
  1. Close the game completely.
  2. Double-click asfs-gesture-fix.exe
  3. It auto-detects the game folder; press Enter to accept
     (if not found, drag the game folder into the window and press Enter)
  4. Review the "will do" summary, type y and press Enter
  5. Press any key to exit when done

  The game folder is the one containing AdvHD.exe, usually
    <Steam library>\steamapps\common\A Sky Full of Stars

What it does
  - Only two gesture-icon members inside zh-CN\SysGraphic.arc change; the other
    19 members are left byte-identical:
      sys_C_config_P7.pna   settings wheel / icon pool
      Sys_C_Arrow.pna       in-game swipe hint icons
  - Backs up the archive to zh-CN\SysGraphic.arc.bak_gesturefix first
  - Reads back and verifies immediately after writing
  - Safe to re-run: reports "nothing to do" once already fixed
  - Refuses unrecognised versions (game updated, or altered by another patch)

How to revert
  Either:
  1. Steam -> right-click the game -> Properties -> Installed Files ->
     Verify integrity of game files
  2. Rename the backup zh-CN\SysGraphic.arc.bak_gesturefix back to
     zh-CN\SysGraphic.arc

Notes
  - Only the UI icon order is fixed. No game content, no story assets.
  - Simplified Chinese only. English / Japanese are unaffected and untouched.
  - Fully independent of this game's Content Restoration Patch; any install order.
