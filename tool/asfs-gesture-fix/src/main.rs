//! 《A Sky Full of Stars》简体中文鼠标手势修复（就地操作）。
//!
//! ## 干什么
//!
//! 定位游戏目录，把 `zh-CN\SysGraphic.arc` 里 `sys_C_config_P7.pna` 的三组手势图标
//! 各自反转为**降序**（= 官方英文版顺序），使「设置 → 手势」里盘面显示的图标与
//! 实际执行的功能一致。
//!
//! 只改这一个成员里的图层内容，归档其余 20 个成员与成员表原样保留。
//! 不内嵌任何预制品 —— 目标顺序由算法推出，exe 里只有逻辑代码与两个校验哈希。
//!
//! ## 为什么是 sys_C_config_P7.pna
//!
//! 中文下有两处手势图标，互不相干：
//!
//! | 位置 | 图集 | 组 |
//! |---|---|---|
//! | 设置 → 手势（盘面 / 图标池） | `sys_C_config_P7.pna` | idx 9-22 / 25-38 / 41-54 |
//! | 游戏内划动 | `Sys_C_Arrow.pna` | idx 1-14 / 17-30 |
//!
//! 本工具默认处理前者（玩家实际看到的盘面）。`--also-overlay` 一并处理后者。
//!
//! ## 为什么反转就对了
//!
//! 引擎取图写死为「第 14-v 张」，配英文降序得 `f(v)`，与执行一致。
//! 中文包被重打包成升序，于是得 `f(13-v)`，与执行镜像。
//!
//! ## 版本判定
//!
//! 不推断方向，只比对钉死的 sha256：已知版本才动手，已是修好版则报无需处理，
//! 其它（游戏更新 / 被别的补丁改过）默认拒绝，`--force` 才按反转处理。

#![windows_subsystem = "console"]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// 每个图标组的图层数。
const SLOTS: usize = 14;

/// 归档相对游戏根的路径。
const ARC_REL: [&str; 2] = ["zh-CN", "SysGraphic.arc"];

/// Steam appid。
const TARGET_APPID: &str = "745960";
/// Steam 库下 common 的目录名。
const GAME_FOLDER: &str = "A Sky Full of Stars";

/// 受管成员：显示名、成员名、原始 sha256、修好后的 sha256。
struct Target {
    member: &'static str,
    known_bad: &'static str,
    known_fixed: &'static str,
}

const TARGETS: &[Target] = &[
    Target {
        member: "sys_C_config_P7.pna",
        known_bad: "b7612fc78bc1908b105301bb5a3d99dd8cb98a44397c1e8d3d953e5ee0c6307d",
        known_fixed: "cb68efad1aea823a54e0ab20e4fd4098655a9fa808382ecd234a2e45c3e7da7d",
    },
    Target {
        member: "Sys_C_Arrow.pna",
        known_bad: "a7f71d6e0ec668c8c7398a3a4d192b8a569456ed2d95147c6eaf94a557032e33",
        known_fixed: "6a32ed1f94a5d102a6d8e3237834bdd57b3710cafe3ce7a20c94e855dc27ac5b",
    },
];

// ---------------------------------------------------------------------------
// SHA-256
// ---------------------------------------------------------------------------
mod sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    pub fn hex_digest(data: &[u8]) -> String {
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let mut msg = Vec::with_capacity(data.len() + 72);
        msg.extend_from_slice(data);
        let bit_len = (data.len() as u64).wrapping_mul(8);
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());

        for chunk in msg.chunks_exact(64) {
            let mut w = [0u32; 64];
            for (i, word) in w.iter_mut().take(16).enumerate() {
                *word = u32::from_be_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
            let (mut e, mut f, mut g, mut hh) = (h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        h.iter().map(|v| format!("{:08x}", v)).collect()
    }
}

// ---------------------------------------------------------------------------
// AdvHD Arc
// ---------------------------------------------------------------------------
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

struct Arc {
    count: u32,
    table_size: u32,
    names: Vec<String>,
    sizes: Vec<u32>,
    offsets: Vec<u32>,
}

impl Arc {
    fn read(path: &Path) -> io::Result<Arc> {
        let d = fs::read(path)?;
        if d.len() < 8 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "文件过短"));
        }
        let count = u32_at(&d, 0);
        let table_size = u32_at(&d, 4) as usize;
        if count == 0 || table_size == 0 || 8 + table_size > d.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "不是 AdvHD Arc 归档"));
        }
        let t = &d[8..8 + table_size];
        let (mut names, mut sizes, mut offsets) = (Vec::new(), Vec::new(), Vec::new());
        let mut pos = 0usize;
        for _ in 0..count {
            if pos + 10 > t.len() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "成员表越界"));
            }
            sizes.push(u32_at(t, pos));
            offsets.push(u32_at(t, pos + 4));
            let name_at = pos + 8;
            let mut end = name_at;
            while end + 1 < t.len() && !(t[end] == 0 && t[end + 1] == 0) {
                end += 2;
            }
            if end + 1 >= t.len() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "成员名未终止"));
            }
            let units: Vec<u16> = t[name_at..end]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            names.push(String::from_utf16_lossy(&units));
            pos = end + 2;
        }
        if pos != t.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "成员表尾部有残留字节"));
        }
        Ok(Arc { count, table_size: table_size as u32, names, sizes, offsets })
    }

    fn index_of(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }

    fn member(&self, path: &Path, name: &str) -> io::Result<Vec<u8>> {
        let i = self
            .index_of(name)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("没有成员 {name}")))?;
        let d = fs::read(path)?;
        let start = 8 + self.table_size as usize + self.offsets[i] as usize;
        let end = start + self.sizes[i] as usize;
        if end > d.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "成员数据越界"));
        }
        Ok(d[start..end].to_vec())
    }

    /// 替换若干成员，其余成员与表序原样保留。
    fn replace(&self, path: &Path, repl: &[(&str, Vec<u8>)]) -> io::Result<()> {
        let src = fs::read(path)?;
        let data = &src[8 + self.table_size as usize..];
        let mut body = Vec::with_capacity(data.len());
        let mut new_meta: Vec<(u32, u32)> = Vec::with_capacity(self.names.len());
        for i in 0..self.names.len() {
            let off = self.offsets[i] as usize;
            let size = self.sizes[i] as usize;
            if off + size > data.len() {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "原成员数据不完整"));
            }
            let new_off = body.len() as u32;
            match repl.iter().find(|(n, _)| *n == self.names[i]) {
                Some((_, blob)) => {
                    body.extend_from_slice(blob);
                    new_meta.push((new_off, blob.len() as u32));
                }
                None => {
                    body.extend_from_slice(&data[off..off + size]);
                    new_meta.push((new_off, size as u32));
                }
            }
        }
        let mut out = Vec::with_capacity(src.len());
        out.extend_from_slice(&self.count.to_le_bytes());
        out.extend_from_slice(&self.table_size.to_le_bytes());
        for i in 0..self.names.len() {
            out.extend_from_slice(&new_meta[i].1.to_le_bytes());
            out.extend_from_slice(&new_meta[i].0.to_le_bytes());
            for u in self.names[i].encode_utf16() {
                out.extend_from_slice(&u.to_le_bytes());
            }
            out.extend_from_slice(&[0, 0]);
        }
        if out.len() != 8 + self.table_size as usize {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "成员表大小变化"));
        }
        out.extend_from_slice(&body);
        let tmp = path.with_extension("arc.tmp");
        fs::write(&tmp, &out)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// PNA：反转各图标组
// ---------------------------------------------------------------------------
struct Rec {
    header: [u8; 40],
    data: Vec<u8>,
}

fn parse_pna(blob: &[u8]) -> io::Result<(Vec<Rec>, usize)> {
    if blob.len() < 0x14 || &blob[0..4] != b"PNAP" {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "不是 PNA 文件"));
    }
    let count = u32_at(blob, 0x10) as usize;
    let start = 0x14 + 40 * count;
    if start > blob.len() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "PNA 记录表越界"));
    }
    let mut recs = Vec::with_capacity(count);
    let mut cur = start;
    for i in 0..count {
        let at = 0x14 + i * 40;
        let mut header = [0u8; 40];
        header.copy_from_slice(&blob[at..at + 40]);
        let size = u32_at(&header, 36) as usize;
        let end = cur + size;
        if end > blob.len() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "PNA 数据块越界"));
        }
        recs.push(Rec { header, data: blob[cur..end].to_vec() });
        cur = end;
    }
    if cur != blob.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "PNA 数据区尾部有未解释字节，该文件不支持重序列化",
        ));
    }
    Ok((recs, start))
}

/// 连续有数据段中长度为 SLOTS 的，即为一个图标组。
fn find_groups(recs: &[Rec]) -> Vec<Vec<usize>> {
    let mut segs: Vec<Vec<usize>> = Vec::new();
    let mut cur: Vec<usize> = Vec::new();
    for (i, r) in recs.iter().enumerate() {
        if !r.data.is_empty() {
            cur.push(i);
        } else if !cur.is_empty() {
            segs.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        segs.push(cur);
    }
    segs.into_iter().filter(|s| s.len() == SLOTS).collect()
}

fn reverse_groups(blob: &[u8]) -> io::Result<Vec<u8>> {
    let (mut recs, _) = parse_pna(blob)?;
    let groups = find_groups(&recs);
    if groups.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("找不到 {SLOTS} 图层的图标组"),
        ));
    }
    for g in &groups {
        let blobs: Vec<Vec<u8>> = g.iter().map(|&i| recs[i].data.clone()).collect();
        for (slot, data) in g.iter().zip(blobs.into_iter().rev()) {
            let n = data.len() as u32;
            recs[*slot].data = data;
            recs[*slot].header[36..40].copy_from_slice(&n.to_le_bytes());
        }
    }
    let mut out = Vec::with_capacity(blob.len());
    out.extend_from_slice(&blob[0..0x14]);
    for r in &recs {
        out.extend_from_slice(&r.header);
    }
    for r in &recs {
        out.extend_from_slice(&r.data);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Steam 定位
// ---------------------------------------------------------------------------
mod steam {
    use super::{GAME_FOLDER, Path, PathBuf, TARGET_APPID};
    use std::os::windows::ffi::OsStringExt;

    type Hkey = isize;
    const HKEY_CURRENT_USER: isize = 0x80000001u32 as isize;
    const KEY_READ: u32 = 0x20019;
    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOpenKeyExW(hk: Hkey, sub: *const u16, opt: u32, sam: u32, out: *mut Hkey) -> i32;
        fn RegQueryValueExW(
            hk: Hkey,
            name: *const u16,
            rsv: *mut u32,
            ty: *mut u32,
            data: *mut u8,
            cb: *mut u32,
        ) -> i32;
        fn RegCloseKey(hk: Hkey) -> i32;
    }

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn steam_path() -> Option<PathBuf> {
        let sub = wide(r"Software\Valve\Steam");
        let mut key: Hkey = 0;
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut key) } != 0 {
            return None;
        }
        let name = wide("SteamPath");
        let (mut ty, mut cb) = (0u32, 0u32);
        let rc = unsafe {
            RegQueryValueExW(key, name.as_ptr(), std::ptr::null_mut(), &mut ty,
                             std::ptr::null_mut(), &mut cb)
        };
        if rc != 0 || cb == 0 {
            unsafe { RegCloseKey(key) };
            return None;
        }
        let mut buf = vec![0u8; cb as usize];
        let rc = unsafe {
            RegQueryValueExW(key, name.as_ptr(), std::ptr::null_mut(), &mut ty,
                             buf.as_mut_ptr(), &mut cb)
        };
        unsafe { RegCloseKey(key) };
        if rc != 0 || (ty != REG_SZ && ty != REG_EXPAND_SZ) {
            return None;
        }
        let units: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&u| u != 0)
            .collect();
        if units.is_empty() {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_wide(&units)))
    }

    enum Block {
        Scalar(String),
        Nested(Vec<(String, Block)>),
    }

    fn parse_block(t: &[String], pos: &mut usize) -> Block {
        let mut entries: Vec<(String, Block)> = Vec::new();
        while *pos < t.len() {
            if t[*pos] == "}" {
                *pos += 1;
                return Block::Nested(entries);
            }
            let key = t[*pos].clone();
            *pos += 1;
            if *pos >= t.len() {
                break;
            }
            if t[*pos] == "{" {
                *pos += 1;
                let nested = parse_block(t, pos);
                entries.push((key, nested));
            } else {
                entries.push((key, Block::Scalar(t[*pos].clone())));
                *pos += 1;
            }
        }
        Block::Nested(entries)
    }

    fn tokenize(text: &str) -> Vec<String> {
        let cs: Vec<char> = text.chars().collect();
        let mut out = Vec::new();
        let mut i = 0usize;
        while i < cs.len() {
            let c = cs[i];
            if c.is_whitespace() {
                i += 1;
            } else if c == '"' {
                i += 1;
                let start = i;
                while i < cs.len() && cs[i] != '"' {
                    if cs[i] == '\\' && i + 1 < cs.len() {
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                out.push(cs[start..i].iter().collect());
                i += 1;
            } else if c == '{' || c == '}' {
                out.push(c.to_string());
                i += 1;
            } else if c == '/' && i + 1 < cs.len() && cs[i + 1] == '/' {
                while i < cs.len() && cs[i] != '\n' {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        out
    }

    pub fn find_game() -> Option<PathBuf> {
        let steam = steam_path()?;
        let vdf = steam.join("steamapps").join("libraryfolders.vdf");
        let text = std::fs::read_to_string(&vdf).ok()?;
        let toks = tokenize(&text);
        let mut pos = 0usize;
        let tree = parse_block(&toks, &mut pos);

        let libs = match &tree {
            Block::Nested(e) => e.iter().find(|(k, _)| k == "libraryfolders"),
            _ => None,
        };
        let libs = match libs {
            Some((_, Block::Nested(v))) => v,
            _ => return None,
        };
        for (_, val) in libs {
            let entries = match val {
                Block::Nested(v) => v,
                _ => continue,
            };
            let mut path: Option<String> = None;
            let mut has_app = false;
            for (k, v) in entries {
                match (k.as_str(), v) {
                    ("path", Block::Scalar(s)) => path = Some(s.replace("\\\\", "\\")),
                    ("apps", Block::Nested(apps)) => {
                        has_app = apps.iter().any(|(k2, _)| k2 == TARGET_APPID);
                    }
                    _ => {}
                }
            }
            if let Some(p) = path {
                if !has_app {
                    continue;
                }
                let cand = Path::new(&p).join("steamapps").join("common").join(GAME_FOLDER);
                if cand.join("AdvHD.exe").is_file() {
                    return Some(cand);
                }
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------
fn file_locked(p: &Path) -> bool {
    match fs::OpenOptions::new().write(true).open(p) {
        Ok(_) => false,
        Err(e) => e.kind() == io::ErrorKind::PermissionDenied,
    }
}

// ---------------------------------------------------------------------------
// 界面工具
// ---------------------------------------------------------------------------
const BAR: &str = "============================================================";

fn blank() {
    println!();
}

/// 清屏（ANSI）。Windows 10+ 的控制台默认支持。
fn clear_screen() {
    print!("\x1b[2J\x1b[3J\x1b[H");
    use std::io::Write;
    let _ = io::stdout().flush();
}

/// 读一行；EOF 时返回 None。
fn read_line() -> Option<String> {
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) => None,
        Ok(_) => Some(buf.trim().to_string()),
        Err(_) => None,
    }
}

fn prompt(text: &str) -> Option<String> {
    print!("{text}");
    use std::io::Write;
    let _ = io::stdout().flush();
    read_line()
}

/// 分页之间等待用户按回车。
fn wait_enter() {
    blank();
    let _ = prompt("按回车继续 …");
}

/// 末页：等任意键退出。
fn pause_exit() {
    blank();
    let _ = prompt("按任意键退出 …");
}

/// 规范化用户输入的路径：去包裹引号与尾部斜杠，相对路径转绝对。
fn normalize_path(raw: &str) -> PathBuf {
    let t = raw.trim().trim_matches('"').trim_matches('\'').trim();
    let t = t.trim_end_matches(['\\', '/']);
    let p = PathBuf::from(t);
    if p.is_absolute() {
        p
    } else {
        std::env::current_dir().map(|c| c.join(&p)).unwrap_or(p)
    }
}

fn validate_game(dir: &Path) -> Result<(), String> {
    if !dir.is_dir() {
        return Err("这个路径不是文件夹".to_string());
    }
    if !dir.join("AdvHD.exe").is_file() {
        return Err("这个文件夹里没有 AdvHD.exe（请指向游戏根目录）".to_string());
    }
    let arc = ARC_REL.iter().fold(dir.to_path_buf(), |a, p| a.join(p));
    if !arc.is_file() {
        return Err(format!(
            "这个目录缺少 {}（说明没装简体中文语言包）",
            ARC_REL.join("\\")
        ));
    }
    Ok(())
}

fn backup_path(arc: &Path) -> PathBuf {
    PathBuf::from(format!("{}.bak_gesturefix", arc.display()))
}

fn print_help() {
    println!("asfs-gesture-fix {}", env!("CARGO_PKG_VERSION"));
    blank();
    println!("修复《A Sky Full of Stars》简体中文下鼠标手势图标与功能错位。");
    println!("就地修改 zh-CN\\SysGraphic.arc 内两个手势图标成员，其余成员原样保留。");
    blank();
    println!("用法（不带参数即为交互模式，推荐双击运行）:");
    println!("  asfs-gesture-fix                交互模式：确认目录与操作后修复");
    println!("  asfs-gesture-fix --game <目录>  跳过目录选择");
    println!("  asfs-gesture-fix --dry-run      只诊断不写文件");
    println!("  asfs-gesture-fix --force        未知版本也按反转处理");
    println!("  asfs-gesture-fix --yes          不询问，直接执行（脚本用）");
    blank();
    println!("想回原版：Steam → 属性 → 已安装文件 → 验证游戏文件完整性；");
    println!("          或用本程序生成的 .bak_gesturefix 备份覆盖回 zh-CN\\SysGraphic.arc。");
}

// ---------------------------------------------------------------------------
// 三个分页
// ---------------------------------------------------------------------------

/// 第 1 页：标题 + 游戏目录（自动检测 / 手动输入）。
fn page_locate() -> Option<PathBuf> {
    clear_screen();
    println!("{BAR}");
    println!("  A Sky Full of Stars — 简体中文鼠标手势修复  v{}",
             env!("CARGO_PKG_VERSION"));
    println!("{BAR}");
    blank();

    let auto = steam::find_game();
    match auto {
        Some(ref d) if validate_game(d).is_ok() => {
            println!("自动检测到游戏目录：");
            blank();
            println!("  {}", d.display());
            blank();
            println!("  按回车 = 使用这个目录");
            println!("  输入其它路径 = 改用该目录（可直接把游戏文件夹拖进来）");
            println!("  输入 q = 退出");
            blank();
            match prompt("目录> ") {
                None => None,
                Some(v) => {
                    let v = v.trim().to_string();
                    if v.eq_ignore_ascii_case("q") {
                        return None;
                    }
                    if v.is_empty() {
                        return Some(d.clone());
                    }
                    let p = normalize_path(&v);
                    match validate_game(&p) {
                        Ok(()) => Some(p),
                        Err(e) => {
                            blank();
                            println!("[X] {e}");
                            wait_enter();
                            None
                        }
                    }
                }
            }
        }
        Some(d) => {
            println!("自动检测到 {}，但它不是有效的游戏目录：", d.display());
            if let Err(e) = validate_game(&d) {
                println!("  {e}");
            }
            blank();
            ask_path()
        }
        None => {
            println!("没能自动检测到游戏目录（未找到 Steam 安装信息）。");
            blank();
            ask_path()
        }
    }
}

fn ask_path() -> Option<PathBuf> {
    println!("请把游戏文件夹拖进本窗口再按回车，或直接输入路径。");
    blank();
    println!("  游戏根目录 = AdvHD.exe 所在的那一层，例如");
    println!("  D:\\SteamLibrary\\steamapps\\common\\A Sky Full of Stars");
    println!("  （Steam 库里右键游戏 → 管理 → 浏览本地文件 可直接打开）");
    println!("  直接回车 = 退出");
    blank();
    let v = prompt("路径> ")?;
    if v.trim().is_empty() {
        return None;
    }
    let p = normalize_path(&v);
    match validate_game(&p) {
        Ok(()) => Some(p),
        Err(e) => {
            blank();
            println!("[X] {e}");
            wait_enter();
            None
        }
    }
}

/// 第 2 页需要的计划信息。
struct Plan<'a> {
    arc_path: PathBuf,
    bak_path: PathBuf,
    repl: Vec<(&'a str, Vec<u8>)>,
    /// (成员名, 状态说明, 原始大小)
    rows: Vec<(String, String, usize)>,
    /// 用户是否选择先备份
    do_backup: bool,
}

/// 第 2 页：归档情况 + 备份/执行确认。
fn page_plan(game: &Path, force: bool) -> Result<Option<Plan<'static>>, String> {
    clear_screen();
    println!("{BAR}");
    println!("  检查归档");
    println!("{BAR}");
    blank();
    println!("游戏目录: {}", game.display());
    println!("归档    : {}", ARC_REL.join("\\"));
    blank();

    let arc_path = ARC_REL.iter().fold(game.to_path_buf(), |a, p| a.join(p));
    if !arc_path.is_file() {
        return Err(format!("这个目录里没有 {}。", ARC_REL.join("\\")));
    }
    if file_locked(&arc_path) {
        return Err("该归档正被占用，请先完全退出游戏（含启动页）再试。".to_string());
    }

    let arc = Arc::read(&arc_path).map_err(|e| format!("读取归档失败: {e}"))?;
    let bak_path = backup_path(&arc_path);

    let mut repl: Vec<(&'static str, Vec<u8>)> = Vec::new();
    let mut rows: Vec<(String, String, usize)> = Vec::new();
    let mut unknown: Vec<&str> = Vec::new();

    for (ti, t) in TARGETS.iter().enumerate() {
        if arc.index_of(t.member).is_none() {
            if ti == 0 {
                return Err(format!("归档里没有 {}，可能不是本作该版本", t.member));
            }
            rows.push((t.member.to_string(), "归档里没有，跳过".to_string(), 0));
            continue;
        }
        let cur = arc
            .member(&arc_path, t.member)
            .map_err(|e| format!("读取 {} 失败: {e}", t.member))?;
        let h = sha256::hex_digest(&cur);

        if h == t.known_fixed {
            rows.push((t.member.to_string(), "已修复".to_string(), cur.len()));
            continue;
        }
        let new = if h == t.known_bad || force {
            reverse_groups(&cur).map_err(|e| format!("反转 {} 失败: {e}", t.member))?
        } else {
            unknown.push(t.member);
            rows.push((t.member.to_string(), "未知版本（拒绝）".to_string(), cur.len()));
            continue;
        };
        let nh = sha256::hex_digest(&new);
        if nh == h {
            rows.push((t.member.to_string(), "无需改动".to_string(), cur.len()));
            continue;
        }
        let tag = if h == t.known_bad {
            format!("待修复  {} -> {}…", &h[..8], &nh[..8])
        } else {
            format!("未知版本，按 --force 反转  {}…", &nh[..8])
        };
        rows.push((t.member.to_string(), tag, cur.len()));
        repl.push((t.member, new));
    }

    println!("手势图标（{} 个成员）：", TARGETS.len());
    for (name, state, size) in &rows {
        println!("  {:<24} {:>9} B  {}", name, size, state);
    }
    blank();

    if !unknown.is_empty() {
        println!("[X] 以下成员不是已知版本，已停止：{}", unknown.join(", "));
        println!("    可能游戏更新过，或已被别的补丁改过。");
        println!("    如确认要按「反转图标顺序」处理，请加 --force 重跑。");
        blank();
        return Err("未知版本".to_string());
    }
    if repl.is_empty() {
        println!("所有成员都已是最新状态，无需修改。");
        blank();
        return Ok(None);
    }

    println!("改动范围：只动上面 {} 个成员，其余 {} 个成员与成员表原样保留。",
             repl.len(), arc.names.len() - repl.len());
    blank();
    Ok(Some(Plan { arc_path, bak_path, repl, rows, do_backup: false }))
}

/// 第 3 页：执行结果。
fn page_result(plan: &Plan, dry: bool) -> Result<(), String> {
    clear_screen();
    println!("{BAR}");
    println!("  执行结果");
    println!("{BAR}");
    blank();

    if dry {
        println!("[dry-run] 只做了检查，未写入任何文件。");
        blank();
        for (name, state, _) in &plan.rows {
            println!("  {:<24} {}", name, state);
        }
        return Ok(());
    }

    let mut step = 0;
    if plan.do_backup {
        fs::copy(&plan.arc_path, &plan.bak_path).map_err(|e| format!("备份失败: {e}"))?;
        step += 1;
        println!("[{step}/3] 已备份 → {}",
                 plan.bak_path.file_name().unwrap_or_default().to_string_lossy());
    } else {
        println!("[--] 按选择跳过备份");
    }

    let refs: Vec<(&str, Vec<u8>)> =
        plan.repl.iter().map(|(n, b)| (*n, b.clone())).collect();
    let arc = Arc::read(&plan.arc_path).map_err(|e| format!("读取归档失败: {e}"))?;
    arc.replace(&plan.arc_path, &refs).map_err(|e| format!("写入失败: {e}"))?;
    step += 1;
    println!("[{step}/3] 已写入 {} 个成员", refs.len());

    let check = Arc::read(&plan.arc_path).map_err(|e| format!("回读失败: {e}"))?;
    for (name, blob) in &plan.repl {
        let got = check
            .member(&plan.arc_path, name)
            .map_err(|e| format!("回读 {name} 失败: {e}"))?;
        if &got != blob {
            return Err(format!(
                "回读不一致。请用备份还原：\n    {}",
                plan.bak_path.display()
            ));
        }
    }
    step += 1;
    println!("[{step}/3] 回读校验通过");
    blank();

    for (name, _, _) in &plan.rows {
        let mark = match (check.member(&plan.arc_path, name), TARGETS.iter().find(|t| t.member == name)) {
            (Ok(now), Some(t)) if sha256::hex_digest(&now) == t.known_fixed => "OK",
            (Ok(_), Some(_)) => "已修改",
            _ => "—",
        };
        println!("  {:<24} {}", name, mark);
    }
    blank();
    println!("[OK] 修复完成。");
    blank();
    println!("下一步：启动游戏 → 设置 → 手势，确认盘面图标与动作一致。");
    blank();
    if plan.do_backup {
        println!("想回原版：Steam → 属性 → 已安装文件 → 验证游戏文件完整性，");
        println!("          或把备份改名覆盖回 {}：", ARC_REL.join("\\"));
        println!("          {}", plan.bak_path.display());
    } else {
        println!("想回原版：Steam → 属性 → 已安装文件 → 验证游戏文件完整性。");
        println!("          （本次未备份，没有本地还原副本）");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 主流程
// ---------------------------------------------------------------------------
fn main() {
    let mut args = std::env::args().skip(1);
    let (mut game_arg, mut dry, mut force, mut assume_yes) = (None, false, false, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dry-run" => dry = true,
            "--force" => force = true,
            "--yes" | "-y" => assume_yes = true,
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--game" => game_arg = args.next(),
            other => {
                if !other.starts_with('-') && game_arg.is_none() {
                    game_arg = Some(other.to_string());
                } else {
                    eprintln!("[X] 未知参数: {other}\n");
                    print_help();
                    pause_exit();
                    std::process::exit(1);
                }
            }
        }
    }

    // 第 1 页：定位目录
    let game = match game_arg {
        Some(g) => {
            let p = normalize_path(&g);
            if let Err(e) = validate_game(&p) {
                clear_screen();
                println!("[X] 指定的目录不可用：{e}");
                pause_exit();
                std::process::exit(1);
            }
            p
        }
        None => match page_locate() {
            Some(p) => p,
            None => {
                clear_screen();
                println!("已取消，未做任何修改。");
                pause_exit();
                std::process::exit(0);
            }
        },
    };

    // 第 2 页：检查 + 两级确认（备份默认 N，执行默认 Y）
    let mut plan = match page_plan(&game, force) {
        Ok(Some(p)) => p,
        Ok(None) => {
            // 无需修改：直接收尾
            let _ = dry;
            pause_exit();
            std::process::exit(0);
        }
        Err(e) => {
            if e != "未知版本" {
                blank();
                println!("[X] {e}");
            }
            pause_exit();
            std::process::exit(1);
        }
    };

    if !assume_yes {
        blank();
        // 备份：默认 N
        let q = format!(
            "是否先备份归档？备份到 {} （是Y/否N，默认N）: ",
            plan.bak_path.file_name().unwrap_or_default().to_string_lossy()
        );
        let a = prompt(&q).unwrap_or_default();
        plan.do_backup = a.trim().eq_ignore_ascii_case("y");

        // 执行：默认 Y
        let a = prompt("确认执行修改？（是Y/否N，默认Y）: ").unwrap_or_default();
        let t = a.trim();
        if t.eq_ignore_ascii_case("n") {
            clear_screen();
            println!("已取消，未做任何修改。");
            pause_exit();
            std::process::exit(0);
        }
    } else {
        plan.do_backup = true;
    }

    // 第 3 页：执行结果
    let code = match page_result(&plan, dry) {
        Ok(()) => 0,
        Err(e) => {
            blank();
            println!("[X] {e}");
            1
        }
    };
    pause_exit();
    std::process::exit(code);
}
