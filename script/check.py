# -*- coding: utf-8 -*-
"""交付闸门：校验 exe 本体 + 用真实原件跑一遍行为验证。

交付物只有 `dist/asfs-gesture-fix.exe` 一个文件，因此闸门分两段：

A. 形态面（不依赖游戏）
   1 存在且是 64 位 PE
   2 体积在合理区间（300 KB 量级；若内嵌了 arc 会膨胀到 MB 级，即失败）
   3 exe 里出现了它必须处理的成员名

B. 行为面（拿 `resource/original/` 的原件在临时目录里实跑）
   4 `--dry-run` 识别为「已知未修复」，且不写任何字节
   5 实跑后两个成员 == 定版件、其余成员逐字节不变、成员表序不变
   6 实跑后归档通过 `arc.verify`（无表尾 padding）
   7 幂等：再跑一次报「已修复」且文件不变
   8 未知版本被拒绝（退出码非 0，且文件不变）

用法:
    python script/check.py
"""
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE))

from tool import wheel  # noqa: E402

DIST = BASE / 'dist'
EXE = DIST / 'asfs-gesture-fix.exe'
ORIG = BASE / 'resource' / 'original' / 'zh-CN_SysGraphic.arc'
PINS = BASE / 'resource' / 'PINS.json'
PAYLOAD = BASE / 'resource' / 'payload'

REL = 'zh-CN/SysGraphic.arc'


def run_exe(args, cwd=None, stdin_text=""):
    """跑 exe。交互模式会等输入，统一喂空行 + 换行让它继续并走到「按任意键退出」。"""
    return subprocess.run([str(EXE)] + args, capture_output=True,
                          encoding='utf-8', errors='replace', cwd=cwd,
                          input=stdin_text, timeout=120)


def sha(b):
    return hashlib.sha256(b).hexdigest()


def check_form(problems):
    """A: 形态面。"""
    if not EXE.exists():
        problems.append('缺少 %s（先跑 script/build.py）' % EXE.name)
        return False
    blob = EXE.read_bytes()

    if len(blob) < 64 or blob[:2] != b'MZ':
        problems.append('%s 不是有效 PE' % EXE.name)
        return False
    pe = int.from_bytes(blob[0x3c:0x40], 'little')
    if pe + 6 > len(blob) or blob[pe:pe + 4] != b'PE\x00\x00':
        problems.append('%s 缺少 PE 签名' % EXE.name)
        return False
    machine = int.from_bytes(blob[pe + 4:pe + 6], 'little')
    if machine != 0x8664:
        problems.append('%s 不是 64 位（machine=0x%04x）' % (EXE.name, machine))

    # 体积：只该含逻辑代码。内嵌 arc 会到 MB 级。
    if not (150_000 <= len(blob) <= 900_000):
        problems.append('%s 体积异常（%d B）：应只含逻辑代码，不含游戏资源'
                        % (EXE.name, len(blob)))

    for name in ('sys_C_config_P7.pna', 'Sys_C_Arrow.pna'):
        if name.encode('utf-8') not in blob and name.encode('utf-16-le') not in blob:
            problems.append('%s 里找不到成员名 %s' % (EXE.name, name))

    # 交互流程必须存在：有等待按键的提示串
    if '按任意键退出'.encode('utf-8') not in blob:
        problems.append('%s 缺少「按任意键退出」提示' % EXE.name)
    if '.bak_gesturefix'.encode('utf-8') not in blob:
        problems.append('%s 缺少固定备份名 .bak_gesturefix' % EXE.name)
    # 备份名必须无时间戳：二进制里不应出现 "bak_gesturefix_"
    if b'bak_gesturefix_' in blob:
        problems.append('%s 备份名仍带时间戳' % EXE.name)
    for page in ('检查归档', '执行结果'):
        if page.encode('utf-8') not in blob:
            problems.append('%s 缺少分页标题「%s」' % (EXE.name, page))
    # 两个询问必须给出「是Y/否N」并标注默认值，不需要额外的 [Y/N]
    for mark, desc in (('（是Y/否N，默认N）', '备份询问'),
                       ('（是Y/否N，默认Y）', '执行询问')):
        if mark.encode('utf-8') not in blob:
            problems.append('%s 的%s未写出「%s」' % (EXE.name, desc, mark))
    if '[Y/N]'.encode('utf-8') in blob:
        problems.append('%s 仍残留多余的 [Y/N] 标记' % EXE.name)
    return True


def check_behavior(problems):
    """B: 行为面，用真实原件在临时目录实跑。"""
    if not ORIG.exists():
        problems.append('缺少原件 %s' % ORIG)
        return
    pins = json.loads(PINS.read_text(encoding='utf-8'))
    want = {k.partition('::')[2]: v for k, v in pins['members'].items()
            if k.partition('::')[0] == REL}

    tmp = Path(tempfile.mkdtemp(prefix='asfsgate_'))
    try:
        game = tmp / 'game'
        (game / 'zh-CN').mkdir(parents=True)
        shutil.copyfile(ORIG, game / 'zh-CN' / 'SysGraphic.arc')
        (game / 'AdvHD.exe').write_bytes(b'')

        before = (game / 'zh-CN' / 'SysGraphic.arc').read_bytes()
        before_members = {n: wheel.extract_member(str(game / 'zh-CN' / 'SysGraphic.arc'), n)
                          for n in wheel.arc_members(str(game / 'zh-CN' / 'SysGraphic.arc'))}

        # 4 dry-run 不写字节
        r = run_exe(['--game', str(game), '--dry-run'], stdin_text="\n\n\n")
        if r.returncode != 0:
            problems.append('--dry-run 退出码 %d：%s' % (r.returncode, (r.stdout or r.stderr).strip()[:200]))
        if (game / 'zh-CN' / 'SysGraphic.arc').read_bytes() != before:
            problems.append('--dry-run 改动了文件')
        if '待修复' not in (r.stdout or ''):
            problems.append('--dry-run 没识别出已知版本')

        # 5 实跑
        r = run_exe(['--game', str(game)], stdin_text="y\n\n\n")
        if r.returncode != 0:
            problems.append('实跑退出码 %d：%s' % (r.returncode, (r.stdout or r.stderr).strip()[:200]))
        after_path = game / 'zh-CN' / 'SysGraphic.arc'
        after_members = {n: wheel.extract_member(str(after_path), n)
                         for n in wheel.arc_members(str(after_path))}

        if list(before_members) != list(after_members):
            problems.append('成员表序变了')
        for name, meta in want.items():
            got = after_members.get(name)
            pinned = (PAYLOAD / meta['payload']).read_bytes()
            if got != pinned:
                problems.append('%s 实跑结果 != 定版件' % name)
            if sha(got or b'') != meta['fixed_sha256']:
                problems.append('%s 实跑结果 sha256 与 PINS 不符' % name)
        for name, blob in before_members.items():
            if name in want:
                continue
            if after_members.get(name) != blob:
                problems.append('成员 %r 被意外改动' % name)

        # 5b 备份：固定名 + 内容等于改动前
        bak = game / 'zh-CN' / 'SysGraphic.arc.bak_gesturefix'
        if not bak.exists():
            problems.append('没有生成 SysGraphic.arc.bak_gesturefix')
        elif bak.read_bytes() != before:
            problems.append('备份内容 != 改动前的归档')

        # 6 归档完整性
        try:
            sys.path.insert(0, os.environ.get('GALREV_HOME', ''))
            from galrev.advhd import arc as garc
            cnt, raw, tot = garc.verify(str(after_path))
            if raw != tot:
                problems.append('归档表尾有 padding（%d != %d）' % (raw, tot))
        except Exception as e:
            problems.append('归档校验失败: %s' % e)

        # 7 幂等
        snap = after_path.read_bytes()
        r = run_exe(['--game', str(game)], stdin_text="y\n\n\n")
        if after_path.read_bytes() != snap:
            problems.append('二次运行改动了文件（不幂等）')
        if '已修复' not in (r.stdout or ''):
            problems.append('二次运行没报「已修复」')

        # 8 未知版本被拒绝
        unknown = tmp / 'unknown'
        (unknown / 'zh-CN').mkdir(parents=True)
        bad = bytearray(after_members['sys_C_config_P7.pna'])
        bad[-1] ^= 0xFF
        wheel.arc_replace(str(after_path), str(unknown / 'zh-CN' / 'SysGraphic.arc'),
                          {'sys_C_config_P7.pna': bytes(bad)})
        (unknown / 'AdvHD.exe').write_bytes(b'')
        snap2 = (unknown / 'zh-CN' / 'SysGraphic.arc').read_bytes()
        r = run_exe(['--game', str(unknown)], stdin_text="\n\n\n")
        if r.returncode == 0:
            problems.append('未知版本未被拒绝（退出码 0）')
        if (unknown / 'zh-CN' / 'SysGraphic.arc').read_bytes() != snap2:
            problems.append('未知版本被拒绝但仍改动了文件')

        # 8b 默认路径（备份选 N）不应产生备份文件
        nob = tmp / 'nobackup'
        (nob / 'zh-CN').mkdir(parents=True)
        shutil.copyfile(ORIG, nob / 'zh-CN' / 'SysGraphic.arc')
        (nob / 'AdvHD.exe').write_bytes(b'')
        r = run_exe(['--game', str(nob)], stdin_text="\n\n\n")
        if (nob / 'zh-CN' / 'SysGraphic.arc.bak_gesturefix').exists():
            problems.append('默认（不备份）仍生成了备份文件')
        after_nob = wheel.extract_member(str(nob / 'zh-CN' / 'SysGraphic.arc'),
                                         'sys_C_config_P7.pna')
        if shutil.which('x'):
            pass
        if sha(after_nob) != want['sys_C_config_P7.pna']['fixed_sha256']:
            problems.append('默认路径没有真正执行修改')

        # 9 交互模式：取消（输入 n）不得改文件、不得建备份
        cancel = tmp / 'cancel'
        (cancel / 'zh-CN').mkdir(parents=True)
        shutil.copyfile(ORIG, cancel / 'zh-CN' / 'SysGraphic.arc')
        (cancel / 'AdvHD.exe').write_bytes(b'')
        snap_c = (cancel / 'zh-CN' / 'SysGraphic.arc').read_bytes()
        r = run_exe(['--game', str(cancel)], stdin_text="\nn\n\n")
        if (cancel / 'zh-CN' / 'SysGraphic.arc').read_bytes() != snap_c:
            problems.append('取消后仍改动了文件')
        if (cancel / 'zh-CN' / 'SysGraphic.arc.bak_gesturefix').exists():
            problems.append('取消后仍生成了备份')
        if '已取消' not in (r.stdout or ''):
            problems.append('取消路径没有提示')
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    problems = []
    if check_form(problems):
        check_behavior(problems)

    if problems:
        print('闸门失败：')
        for p in problems:
            print('  -', p)
        return 1

    size = EXE.stat().st_size
    print('闸门通过（9 项）')
    print('  %-26s %8d B  64 位 PE' % (EXE.name, size))
    pins = json.loads(PINS.read_text(encoding='utf-8'))
    for key, meta in pins['members'].items():
        if key.partition('::')[0] != REL:
            continue
        print('  就地修复 %-22s %9d B -> %s…'
              % (key.partition('::')[2], meta['size'], meta['fixed_sha256'][:12]))
    return 0


if __name__ == '__main__':
    sys.exit(main())
