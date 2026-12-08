# -*- coding: utf-8 -*-
"""构建交付物：单个 exe。

产出：`dist/asfs-gesture-fix.exe`（约 300 KB，零第三方 crate，无外部依赖）

工具**不内嵌任何预制 arc**：它定位游戏目录后直接就地反转
`zh-CN\\SysGraphic.arc` 里两个成员的手势图标顺序。因此交付物体积与游戏资源无关。

用法:
    python script/build.py           # 编译 + 跑闸门
    python script/build.py --check   # 只跑闸门
"""
import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

BASE = Path(__file__).resolve().parent.parent
CRATE = BASE / 'tool' / 'asfs-gesture-fix'
EXE_NAME = 'asfs-gesture-fix.exe'
DIST = BASE / 'dist'

#: GalRev 环境里 Rust 工具链的位置（激活环境时由 activate.d 接线）
GALREV_CARGO = Path(r'D:/miniforge3/envs/GalRev/rust/cargo')


def rust_env():
    env = dict(os.environ)
    if env.get('CARGO_HOME') and shutil.which('cargo', path=env.get('PATH', '')):
        return env
    if GALREV_CARGO.exists():
        env.setdefault('CARGO_HOME', str(GALREV_CARGO))
        env.setdefault('RUSTUP_HOME', str(GALREV_CARGO.parent / 'rustup'))
        mingw = GALREV_CARGO.parent.parent / 'mingw' / 'x64' / 'bin'
        env['PATH'] = os.pathsep.join(
            [str(GALREV_CARGO / 'bin'), str(mingw), env.get('PATH', '')])
    return env


def find_cargo(env):
    hit = shutil.which('cargo', path=env.get('PATH', ''))
    if hit:
        return hit
    p = Path(env.get('CARGO_HOME', '')) / 'bin' / 'cargo.exe'
    return str(p) if p.exists() else None


def build():
    env = rust_env()
    cargo = find_cargo(env)
    if not cargo:
        raise SystemExit(
            '找不到 cargo。\n'
            '  激活 GalRev 环境（mamba activate GalRev）后重试，或设置 CARGO_HOME / RUSTUP_HOME。')
    if not (CRATE / 'Cargo.toml').exists():
        raise SystemExit('缺少 crate: %s' % CRATE)

    print('cargo: %s' % cargo)
    r = subprocess.run([cargo, 'build', '--release', '--manifest-path',
                        str(CRATE / 'Cargo.toml')], cwd=str(CRATE), env=env)
    if r.returncode != 0:
        raise SystemExit('cargo build 失败')

    built = CRATE / 'target' / 'release' / EXE_NAME
    if not built.exists():
        raise SystemExit('没有产出 %s' % built)

    DIST.mkdir(parents=True, exist_ok=True)
    dst = DIST / EXE_NAME
    state = 'skip'
    if not dst.exists() or dst.read_bytes() != built.read_bytes():
        shutil.copyfile(built, dst)
        state = 'write'
    print('  %-28s %8d B  %s' % (EXE_NAME, dst.stat().st_size, state))
    return dst


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--check', action='store_true', help='只跑闸门，不重新编译')
    args = ap.parse_args()

    if not args.check:
        build()

    print()
    print('跑闸门 ...')
    r = subprocess.run([sys.executable, '-X', 'utf8',
                        str(BASE / 'script' / 'check.py')],
                       capture_output=True)
    out = r.stdout.decode('utf-8', 'replace')
    print(out.rstrip())
    if r.returncode != 0:
        err = r.stderr.decode('utf-8', 'replace')
        if err.strip():
            print(err.rstrip())
        raise SystemExit('闸门未通过，拒绝交付')
    return 0


if __name__ == '__main__':
    sys.exit(main())
