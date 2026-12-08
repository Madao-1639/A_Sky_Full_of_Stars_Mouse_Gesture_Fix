# -*- coding: utf-8 -*-
"""把手势图标组规整成「与官方英文版同序」。

## 盘面图标到底来自哪个 PNA

简体中文下有两处手势图标，各自独立：

| 位置 | 图集 | 组 |
|---|---|---|
| **设置 → 手势**（方向盘 + 图标池） | `sys_C_config_P7.pna` | 三段各 14 个：idx 9-22 / 25-38 / 41-54 |
| 游戏内划动手势（overlay） | `Sys_C_Arrow.pna` | 两段各 14 个：idx 1-14 / 17-30 |

⚠️ 这两份图集**互不相干**。改 `Sys_C_Arrow.pna` 不会影响设置页。

## 缺陷

官方英文版这三组都是**降序**（`L(k) = f(13-k)`：第 1 张是「返回到上一选项」，
第 14 张是「跳过已读」）。简体中文包把它们重打包成了**升序**（`L(k) = f(k)`）。

引擎取图写死为「第 `14-v` 张」，配英文降序正好得 `f(v)`；配中文升序得 `f(13-v)`，镜像。
9 组实测全部满足 `盘面 = f(13-动作)`，且严格互反。

## 修法

把每组 14 张**反转**成降序，与官方英文版一致。只搬图层内容，不动记录表字段。

## 版本判定

不推断方向，只比对钉死的 sha256（见 `PINS.json`）。
"""
import hashlib
import os
import struct
import sys

SLOTS = 14


class WheelError(ValueError):
    pass


# --------------------------------------------------------------------------
# GalRev 工具库定位
# --------------------------------------------------------------------------
def _galrev_home():
    env = os.environ.get('GALREV_HOME')
    if env:
        return env
    here = os.path.dirname(os.path.abspath(__file__))
    for rel in ('../../GalRev', '../../vendor/GalRev', '../GalRev', './vendor/GalRev'):
        cand = os.path.normpath(os.path.join(here, rel))
        if os.path.isdir(os.path.join(cand, 'galrev')):
            return cand
    return os.path.normpath(os.path.join(here, '..', '..', '..', 'GalRev'))


if _galrev_home() not in sys.path:
    sys.path.insert(0, _galrev_home())

from galrev.advhd import pna  # noqa: E402


def galrev_import():
    from galrev.advhd import luac53 as _l, luadis53 as _d
    return _l, _d


# --------------------------------------------------------------------------
# 归档：只读 TOC，按成员替换（支持新增成员）
# --------------------------------------------------------------------------
def _read_toc(path):
    with open(path, 'rb') as f:
        head = f.read(8)
        if len(head) < 8:
            raise WheelError('文件过短: %s' % path)
        count, table_size = struct.unpack('<II', head)
        if count == 0 or table_size == 0:
            raise WheelError('不是 AdvHD Arc 归档: %s' % path)
        table = f.read(table_size)
    if len(table) != table_size:
        raise WheelError('成员表不完整: %s' % path)
    return count, table_size, table


def _parse_entries(count, table):
    pos, slots = 0, []
    for _ in range(count):
        if pos + 10 > len(table):
            raise WheelError('成员表越界 @%d' % pos)
        size, off = struct.unpack_from('<II', table, pos)
        name_at = pos + 8
        end = name_at
        while end + 1 < len(table) and table[end:end + 2] != b'\x00\x00':
            end += 2
        if end + 1 >= len(table):
            raise WheelError('成员名未终止 @%d' % name_at)
        slots.append([table[name_at:end].decode('utf-16-le'), size, off])
        pos = end + 2
    if pos != len(table):
        raise WheelError('成员表尾部有 %d 字节未解释' % (len(table) - pos))
    return slots


def arc_members(path):
    count, _, table = _read_toc(path)
    return [s[0] for s in _parse_entries(count, table)]


def extract_member(path, member):
    count, table_size, table = _read_toc(path)
    hit = [s for s in _parse_entries(count, table) if s[0] == member]
    if not hit:
        raise WheelError('归档 %s 里没有成员 %r' % (path, member))
    _, size, off = hit[0]
    with open(path, 'rb') as f:
        f.seek(8 + table_size + off)
        blob = f.read(size)
    if len(blob) != size:
        raise WheelError('成员 %r 数据不完整 (%d/%d)' % (member, len(blob), size))
    return blob


def arc_replace(src, dst, replacements):
    """按成员替换；未点名的成员逐字节原样保留。点名但不存在 = 新增到表尾。"""
    count, table_size, table = _read_toc(src)
    slots = _parse_entries(count, table)
    present = set(s[0] for s in slots)
    appended = [n for n in replacements if n not in present]

    with open(src, 'rb') as f:
        f.seek(8 + table_size)
        data = f.read()

    out_data, entries = bytearray(), []
    for name, size, off in slots:
        blob = replacements.get(name)
        if blob is None:
            blob = data[off:off + size]
            if len(blob) != size:
                raise WheelError('成员 %r 原数据不完整' % name)
        entries.append((name, len(out_data), len(blob)))
        out_data += blob
    for name in appended:
        blob = replacements[name]
        entries.append((name, len(out_data), len(blob)))
        out_data += blob

    new_table = bytearray()
    for name, off, size in entries:
        new_table += struct.pack('<II', size, off)
        new_table += name.encode('utf-16-le') + b'\x00\x00'

    blob = (struct.pack('<II', count + len(appended), len(new_table))
            + bytes(new_table) + bytes(out_data))
    tmp = dst + '.tmp'
    with open(tmp, 'wb') as f:
        f.write(blob)
    os.replace(tmp, dst)
    return len(blob)


# --------------------------------------------------------------------------
# PNA 图层组
# --------------------------------------------------------------------------
def load_pna(blob):
    o = pna.parse(blob)
    if o.scanned:
        raise WheelError('该 PNA 以签名扫描回退解析（holes=%r），不支持重序列化'
                         % (o.holes,))
    return o


def group_indexes(o, slots=SLOTS):
    """按「连续有数据段」切分，长度 == slots 的即为一个图标组。

    `sys_C_config_P7.pna` 还含一个 4 图层的段（idx 2-5），会被长度过滤掉。
    """
    segs, cur = [], []
    for l in o.layers:
        if l.data:
            cur.append(l.index)
        elif cur:
            segs.append(cur)
            cur = []
    if cur:
        segs.append(cur)
    groups = [s for s in segs if len(s) == slots]
    if not groups:
        raise WheelError('找不到长度 %d 的图标组（实际分段长度 %s）'
                         % (slots, [len(s) for s in segs]))
    return groups


def fingerprint(blob):
    return hashlib.sha256(blob).hexdigest()[:12]


def fingerprints(blob, slots=SLOTS):
    o = load_pna(blob)
    return [[fingerprint(o.layers[i].data) for i in g]
            for g in group_indexes(o, slots)]


def reorder_to_descending(blob, slots=SLOTS):
    """把每组图层内容反转为降序（= 官方英文版那一版），返回新 blob。

    ⚠️ 一次翻转，不幂等。仅供构建期对钉死 sha256 的原件使用。
    """
    o = load_pna(blob)
    for g in group_indexes(o, slots):
        blobs = [o.layers[i].data for i in g]
        for i, data in zip(g, reversed(blobs)):
            o.layers[i].data = data
            o.layers[i].size = len(data) if data else 0
    out = pna.serialize(o)
    if pna.serialize(pna.parse(out)) != out:
        raise WheelError('重序列化不稳定，拒绝产出')
    return out
