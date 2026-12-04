//! 引擎档案(EngineProfile)与已知引擎预设。
//!
//! 对应 `docs/acp-engine-groups.md` §5.1 / §6:统一抽象为
//! 「引擎进程 + 启动档案」,不按发行形态(CLI / 应用 / 包)分叉。
//! `args` 一律以独立 argv 传递,绝不拼 shell 命令行(§6.2)。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// 引擎启动档案。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EngineProfile {
    /// 稳定 id:预设引擎用预设 id(如 `dsh`),自定义引擎用 `custom-<nanos>`。
    pub id: String,
    /// 展示名(左侧 CLI 选择器里显示)。
    pub display_name: String,
    /// 可执行文件:绝对路径,或 PATH 上可解析的程序名。
    pub program: String,
    /// 启动参数(argv 数组,不经过 shell)。
    pub args: Vec<String>,
    /// 附加环境变量。不得包含密钥(§6.2);密钥走引擎自身配置。
    pub env: BTreeMap<String, String>,
    /// 默认工作区根(可被会话级 cwd 覆盖)。
    pub workspace_root: Option<String>,
    /// 是否启用。
    pub enabled: bool,
    /// 来自内置预设(不可删除,可覆盖 program/args/env)。
    pub builtin: bool,
    /// `.cmd` / `.bat` 垫片在 Windows 上需要 cmd /c 包装(见 [`resolve_launch`])。
    pub launch_mode: LaunchMode,
    /// 握手超时秒数。留空按启动方式取默认(本地 CLI 30s,`npx` 180s);
    /// 慢网络或首次冷启动想放宽时写这里。
    pub startup_timeout_secs: Option<u64>,
    /// 备注(预设来源、参数是否已核对等)。
    pub notes: Option<String>,
}

impl EngineProfile {
    pub fn new(id: impl Into<String>, display_name: impl Into<String>, program: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            program: program.into(),
            args: Vec::new(),
            env: BTreeMap::new(),
            workspace_root: None,
            enabled: true,
            builtin: false,
            launch_mode: LaunchMode::Auto,
            startup_timeout_secs: None,
            notes: None,
        }
    }

    pub fn with_args(mut self, args: &[&str]) -> Self {
        self.args = args.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn with_env(mut self, key: &str, value: &str) -> Self {
        self.env.insert(key.to_string(), value.to_string());
        self
    }

    pub fn as_builtin(mut self) -> Self {
        self.builtin = true;
        self
    }
}

/// 启动方式。
///
/// Windows 的 `.cmd` / `.bat` 垫片会被 Rust 标准库拒绝直接 spawn
/// (BatBadBut 加固),也属于 ACP 规范点名的「会重新解析参数的启动目标」。
/// 这类程序必须经 `cmd /c` 启动,并在 UI 上提示参数重解析风险(§6.2)。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchMode {
    /// 按档案自动判断(默认)。
    #[default]
    Auto,
    /// 直接 spawn(argv 数组)。
    Direct,
    /// `cmd /c <program> <args...>` 包装(Windows 垫片)。
    CmdShim,
}

/// `npx` 免全局安装启动时写入档案的 program 名。
pub const NPX_PROGRAM: &str = "npx";

/// 已知引擎预设。
///
/// 一个 ACP 引擎由「厂商 CLI + ACP 入口」两段组成:厂商 CLI 负责模型与工具,
/// ACP 入口(claude-code-acp / codex-acp 这类适配器,或 opencode 自带的口子)
/// 负责协议。两者可以分别安装,所以下面把入口候选与厂商候选分开记:
/// 「装了 codex 却没装 codex-acp」要能跟「这台机器什么都没有」区分开。
pub struct EnginePreset {
    pub profile: EngineProfile,
    /// ACP 入口在 PATH 上按顺序尝试的程序名。
    pub program_candidates: &'static [&'static str],
    /// 该引擎依赖的厂商 CLI 名(仅用于解释「缺的是哪一半」)。
    pub vendor_candidates: &'static [&'static str],
    /// ACP 入口的安装命令(只做展示,不代执行)。
    pub install_hint: Option<&'static str>,
    /// npm 包名:有它就能 `npx -y <包> <args...>` 免全局安装跑起来。
    pub npx_package: Option<&'static str>,
    /// 启动参数是否已核实(文档核对或本机实跑)。
    pub verified: bool,
}

/// 内置预设列表(dsh 为首选验证靶子,见 §8)。
pub fn builtin_presets() -> Vec<EnginePreset> {
    vec![
        // 自家引擎,文档已核实:`dsh --profile acp` 是 automation-only ACP stdio profile。
        EnginePreset {
            profile: EngineProfile::new("dsh", "DSH", "dsh")
                .with_args(&["--profile", "acp"])
                .with_env("DSH_HOME", "")
                .as_builtin(),
            program_candidates: &["dsh", "dsh.cmd", "dsh.exe"],
            vendor_candidates: &[],
            install_hint: None,
            npx_package: None,
            verified: true,
        },
        // 后继适配器通过 Claude Agent SDK 暴露会话内实时档位。
        EnginePreset {
            profile: EngineProfile::new("claude-acp", "Claude", "claude-agent-acp")
                .as_builtin(),
            program_candidates: &["claude-agent-acp", "claude-agent-acp.cmd"],
            vendor_candidates: &["claude", "claude.cmd"],
            install_hint: Some("npm i -g @agentclientprotocol/claude-agent-acp"),
            npx_package: Some("@agentclientprotocol/claude-agent-acp@0.114.0"),
            verified: true,
        },
        // 后继 ACP 适配器封装 Codex App Server，并暴露每个模型的档位。
        EnginePreset {
            profile: EngineProfile::new("codex-acp", "Codex", "codex-acp").as_builtin(),
            program_candidates: &["codex-acp", "codex-acp.cmd"],
            vendor_candidates: &["codex", "codex.cmd"],
            install_hint: Some("npm i -g @agentclientprotocol/codex-acp"),
            npx_package: Some("@agentclientprotocol/codex-acp@2.13.0"),
            verified: true,
        },
        // OpenCode:原生 ACP 支持,厂商 CLI 自己就是入口。
        EnginePreset {
            profile: EngineProfile::new("opencode", "OpenCode", "opencode")
                .with_args(&["acp"])
                .as_builtin(),
            program_candidates: &["opencode", "opencode.cmd", "opencode.exe"],
            vendor_candidates: &[],
            install_hint: Some("npm i -g opencode-ai"),
            npx_package: Some("opencode-ai"),
            verified: true,
        },
        // Gemini CLI:入口参数是 `--acp`(`--experimental-acp` 已弃用,本机
        // `gemini --help` 已核实)。
        EnginePreset {
            profile: EngineProfile::new("gemini", "Gemini CLI", "gemini")
                .with_args(&["--acp"])
                .as_builtin(),
            program_candidates: &["gemini", "gemini.cmd", "gemini.exe"],
            vendor_candidates: &[],
            install_hint: Some("npm i -g @google/gemini-cli"),
            npx_package: Some("@google/gemini-cli"),
            verified: true,
        },
    ]
}

/// 按预设 id 取一份预设(智能体目录里的 `Integration::Acp.preset` 就是它)。
///
/// 用来判断「这家本机到底有没有可执行的 ACP 入口」:装了适配器包就算能对话,
/// 不必等厂商 CLI 也在 PATH 上。
pub fn preset_by_id(id: &str) -> Option<EnginePreset> {
    builtin_presets()
        .into_iter()
        .find(|preset| preset.profile.id == id)
}

/// 探测结果:找到的引擎入口(只有真的找得到才会出现在这个列表里)。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedEngine {
    pub preset_id: String,
    pub display_name: String,
    /// ACP 入口的实际路径(解析后的可执行文件)。
    pub program: String,
    pub args: Vec<String>,
    /// 启动参数是否经过核对(未核对的在 UI 标注「待核对」)。
    pub verified: bool,
}

impl EnginePreset {
    /// `npx -y <包>` 启动时的 program(没有 npm 包则为 None)。
    pub fn npx_program(&self) -> Option<String> {
        self.npx_package.map(|_| NPX_PROGRAM.to_string())
    }

    /// `npx -y <包> <引擎自己的 args...>`:免全局安装的那套 argv。
    pub fn npx_args(&self) -> Vec<String> {
        let Some(package) = self.npx_package else {
            return Vec::new();
        };
        let mut args = vec!["-y".to_string(), package.to_string()];
        args.extend(self.profile.args.iter().cloned());
        args
    }

    /// ACP 入口是否在本机可执行。
    pub fn resolve_entry(&self) -> Result<PathBuf, crate::AcpError> {
        resolve_program_with(&self.profile.program, self.program_candidates)
    }

    /// 依赖的厂商 CLI 是否在本机(缺失解释用)。
    pub fn resolve_vendor_cli(&self) -> Option<PathBuf> {
        self.vendor_candidates
            .iter()
            .find_map(|name| resolve_program(name).ok())
    }
}

/// 厂商 CLI 放在自己配置文件里的环境变量(只在启动引擎进程前补,不写进档案)。
///
/// Claude 的 ACP 适配器不跑 PATH 上的 `claude`,而是跑 SDK 里自带的 CLI;
/// 那个 CLI 不认 `~/.claude/settings.json` 的 `env` 段(终端里直接跑 `claude`
/// 会认),于是把凭据写在 settings.json 里、走网关的用户在 ACP 里必然撞
/// `Authentication required`。这里把该段里进程环境还没有的键补进子进程环境,
/// 让 ACP 行为和终端里跑 `claude` 一致。
pub fn vendor_env(profile: &EngineProfile) -> Vec<(String, String)> {
    if !is_claude_family(profile) {
        return Vec::new();
    }
    match home_dir() {
        Some(home) => claude_settings_env(&home.join(".claude").join("settings.json")),
        None => Vec::new(),
    }
}

/// 建会话时下发的 `_meta`(`session/new` 的可扩展参数)。
///
/// 思考强度在 `claude-code-acp` 里是**会话级**配置:它建会话时构造 SDK 的
/// `options`,先读进程环境 `MAX_THINKING_TOKENS`,再把 `_meta.claudeCode.options`
/// 展开在后面 —— 后者优先。`session/prompt` 不读 `_meta`(`prompt` 只把消息
/// 交给 SDK 的输入队列),所以换档位只对「下一次建会话」生效:不必重启引擎
/// 进程(那是启动时的快照,改了环境变量得等进程换代),也不用弹遮罩。
///
/// 只转发显式配置的旧版预算。新版适配器通过会话选项管理 effort。
///
/// 实测提醒:档位最终由上游模型决定。对着网关上的推理模型(本次是
/// `deepseek-v4-pro[1m]`)分别用 0 / 16000 / 不传建三个会话问同一个问题,
/// 思考片段是 114 / 41 / 32 段 —— 没有相关性,它自己总会想一想。这个口子
/// 只在真 Claude 模型上才有意义。
pub fn session_meta(profile: &EngineProfile) -> Option<serde_json::Value> {
    if !is_claude_family(profile) {
        return None;
    }
    let tokens = profile
        .env
        .get("MAX_THINKING_TOKENS")
        .and_then(|value| value.trim().parse::<u32>().ok())?;
    Some(serde_json::json!({
        "claudeCode": { "options": { "maxThinkingTokens": tokens } },
    }))
}

/// 新会话该优先落到的模型候选(按优先级)，配合会话里真实的模型清单取第一个存在的。
///
/// 只认 Claude 的配置段，因为只有它把「用哪个模型」写在厂商配置文件里：
/// - `ANTHROPIC_MODEL` 本身是**别名**时可以直接用；
/// - 它是网关上的**原始模型名**时不能当 `--model` 使：CLI 只认别名和真实模型 id，
///   拿原始名建会话会在第一句话时被网关拒(`There's an issue with the selected
///   model`)。此时改选 `ANTHROPIC_DEFAULT_*_MODEL` 覆盖过的别名 —— 那些别名正是
///   网关放行的入口。映射值恰好等于 `ANTHROPIC_MODEL` 的别名排最前，避免选到
///   另一家的模型。
pub fn model_candidates_from_env(env: &[(String, String)]) -> Vec<String> {
    let Some(raw) = env
        .iter()
        .find(|(name, _)| name == "ANTHROPIC_MODEL")
        .map(|(_, value)| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Vec::new();
    };
    if is_model_alias(&raw) {
        return vec![raw];
    }
    let mut exact: Vec<String> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    for alias in ["opus", "sonnet", "haiku"] {
        let key = format!("ANTHROPIC_DEFAULT_{}_MODEL", alias.to_ascii_uppercase());
        let Some((_, mapped)) = env.iter().find(|(name, _)| *name == key) else {
            continue;
        };
        if mapped.trim() == raw {
            exact.push(alias.to_string());
        } else {
            others.push(alias.to_string());
        }
    }
    exact.extend(others);
    exact
}

/// CLI `--model` 认的别名(带 `[1m]` 之类的后缀也算)。
fn is_model_alias(value: &str) -> bool {
    let base = value.split('[').next().unwrap_or(value).trim();
    matches!(base, "default" | "opusplan" | "opus" | "sonnet" | "haiku")
}

/// 是否是 Claude 系引擎(官方适配器或包装了 `claude` 的自定义档案)。
///
/// 只影响「厂商自己留了痕迹时怎么读」(settings.json 的 env、会话文件里的
/// 用量),不改变 ACP 本身的行为。
pub fn is_claude_family(profile: &EngineProfile) -> bool {
    profile.id == "claude-acp"
        || profile.program.to_ascii_lowercase().contains("claude")
        || profile
            .args
            .iter()
            .any(|arg| arg.to_ascii_lowercase().contains("claude"))
}

pub(crate) fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

/// 读 `settings.json` 的 `env` 段,取成 `(名, 值)` 列表;读不到就是空。
fn claude_settings_env(path: &std::path::Path) -> Vec<(String, String)> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(parsed) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return Vec::new();
    };
    let Some(map) = parsed.get("env").and_then(|env| env.as_object()) else {
        return Vec::new();
    };
    map.iter()
        .filter_map(|(name, value)| {
            value
                .as_str()
                .map(|text| (name.clone(), text.to_string()))
                .filter(|(_, text)| !text.is_empty())
        })
        .collect()
}

/// 在 PATH 与常见 npm/pnpm 全局目录中探测预设引擎(§6.1 探测来源)。
pub fn detect_engines() -> Vec<DetectedEngine> {
    builtin_presets()
        .into_iter()
        .filter_map(|preset| {
            let program = preset.resolve_entry().ok()?;
            Some(DetectedEngine {
                preset_id: preset.profile.id.clone(),
                display_name: preset.profile.display_name.clone(),
                program: program.to_string_lossy().into_owned(),
                args: preset.profile.args.clone(),
                verified: preset.verified,
            })
        })
        .collect()
}

pub(crate) fn probe_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(paths) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&paths));
    }
    // npm / pnpm 全局安装目录。
    if let Some(home) = dirs_home() {
        dirs.push(home.join("AppData").join("Roaming").join("npm"));
        dirs.push(home.join(".local").join("bin"));
        dirs.push(home.join(".npm-global").join("bin"));
        dirs.push(home.join("AppData").join("Local").join("pnpm"));
    }
    dirs
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

fn find_in_dirs(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter()
        .map(|dir| dir.join(name))
        .find(|candidate| launchable(candidate))
}

/// 把一个裸程序名展开成当前平台真正能 spawn 的候选文件名。
///
/// npm 装的 CLI 在 Windows 上会同时留下 `foo`(给 Git Bash 的 POSIX 脚本)、
/// `foo.cmd`、`foo.ps1`。`CreateProcess` 只认 PATHEXT,所以 `.cmd` / `.exe`
/// 必须排在裸名字前面 —— 否则探测会挑中那个跑不起来的 shell 脚本。
fn program_candidates(name: &str) -> Vec<String> {
    if Path::new(name).extension().is_some() {
        return vec![name.to_string()];
    }
    vec![
        format!("{name}.cmd"),
        format!("{name}.exe"),
        format!("{name}.bat"),
        name.to_string(),
    ]
}

/// 该路径在当前平台上是不是可执行的形态(存在 + Windows 上扩展名在 PATHEXT 内)。
#[cfg(windows)]
fn launchable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };
    let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    pathext
        .split(';')
        .map(|item| item.trim().trim_start_matches('.'))
        .filter(|item| !item.is_empty())
        .any(|item| item.eq_ignore_ascii_case(extension))
}

#[cfg(not(windows))]
fn launchable(path: &Path) -> bool {
    path.is_file()
}

/// 把档案里的 `program` 解析成真正可以启动的可执行文件。
///
/// 预设里写的是裸名字(`dsh` / `gemini` / `opencode`),而 Windows 的
/// `CreateProcess` 只会补 `.exe`:PATH 上实际躺着的是 `dsh.cmd` /
/// `gemini.cmd`。这里先解析再启动,找不到时直接给出「程序不存在」,而不是
/// 让上层一直等到握手超时,把一个「没装」说成「超时」(附录 A 失败分层)。
pub fn resolve_program(program: &str) -> Result<PathBuf, crate::AcpError> {
    resolve_program_with(program, &[])
}

/// 同 [`resolve_program`],但先按调用方给的候选名去找。
///
/// 同一个引擎在 PATH 上可能有多个程序名(例如 Windows 上的 `codex-acp` 与
/// `codex-acp.cmd`),预设把这些名字列在 `program_candidates` 里。
pub fn resolve_program_with(
    program: &str,
    extra_candidates: &[&str],
) -> Result<PathBuf, crate::AcpError> {
    let trimmed = program.trim();
    if trimmed.is_empty() {
        return Err(crate::AcpError::InvalidProfile {
            profile: String::new(),
            reason: "program 不能为空".into(),
        });
    }
    let explicit = Path::new(trimmed);
    if explicit.is_absolute() || trimmed.contains('/') || trimmed.contains('\\') {
        return launchable(explicit)
            .then(|| explicit.to_path_buf())
            .ok_or_else(|| crate::AcpError::ProgramMissing {
                program: trimmed.to_string(),
            });
    }
    let mut names: Vec<String> = Vec::new();
    for candidate in extra_candidates
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
    {
        let path = Path::new(candidate);
        if path.is_absolute() || candidate.contains('/') || candidate.contains('\\') {
            if launchable(path) {
                return Ok(path.to_path_buf());
            }
            continue;
        }
        for variant in program_candidates(candidate) {
            if !names.contains(&variant) {
                names.push(variant);
            }
        }
    }
    for variant in program_candidates(trimmed) {
        if !names.contains(&variant) {
            names.push(variant);
        }
    }
    let dirs = probe_dirs();
    names
        .iter()
        .find_map(|name| find_in_dirs(name, &dirs))
        .ok_or_else(|| crate::AcpError::ProgramMissing {
            program: trimmed.to_string(),
        })
}

/// 解析最终启动方式:程序 + argv。
///
/// 返回 `(program, args)`。`.cmd` / `.bat` 垫片返回 `CmdShim` 包装。
pub fn resolve_launch(profile: &EngineProfile) -> Result<(String, Vec<String>), crate::AcpError> {
    let resolved = resolve_program(&profile.program)?;
    let shim = match profile.launch_mode {
        LaunchMode::Direct => false,
        LaunchMode::CmdShim => true,
        LaunchMode::Auto => is_cmd_shim(&resolved),
    };
    let program = resolved.to_string_lossy().into_owned();
    if shim {
        // cmd /c 会重新解析参数:这是 Windows 垫片的既知限制,档案备注里应提示。
        let mut args = vec!["/c".to_string(), program];
        args.extend(profile.args.iter().cloned());
        Ok(("cmd".to_string(), args))
    } else {
        Ok((program, profile.args.clone()))
    }
}

/// 免装运行(启动兜底):入口没装在本地,但预设带 npm 包、本机又有 `npx` 时,
/// 这次启动改走 `npx -y <包> <引擎参数>`。
///
/// 只影响这一次启动,档案不动 —— 用户之后真装了全局包,自然回到本地入口。
/// 找不到入口、没有 npm 包、或没有 npx 时返回 `None`(这时连接只能失败)。
pub fn launch_fallback(profile: &EngineProfile) -> Option<EngineProfile> {
    let preset = builtin_presets()
        .into_iter()
        .find(|preset| preset.profile.id == profile.id)?;
    preset.npx_package?;
    if let Ok(path) = resolve_program(&profile.program) {
        // 老版和新版 Codex 适配器都叫 codex-acp。内置档案只复用后继包的入口。
        let check_codex = profile.builtin && profile.id == "codex-acp"
            && profile.program == preset.profile.program;
        if !check_codex || is_current_codex_shim(&path) {
            return None;
        }
    }
    let npx = resolve_program(NPX_PROGRAM).ok()?;
    Some(fallback_profile(profile, &preset, &npx))
}

fn is_current_codex_shim(path: &Path) -> bool {
    const PACKAGE: &str = "@agentclientprotocol/codex-acp";
    if path.canonicalize().is_ok_and(|path| path.to_string_lossy().replace('\\', "/").contains(PACKAGE)) {
        return true;
    }
    is_cmd_shim(path) && std::fs::read_to_string(path)
        .is_ok_and(|shim| shim.replace('\\', "/").contains(PACKAGE))
}

/// 把档案改写成「npx 免装运行」的那一份(纯函数,便于测试)。
fn fallback_profile(profile: &EngineProfile, preset: &EnginePreset, npx: &Path) -> EngineProfile {
    let mut fallback = profile.clone();
    fallback.program = npx.to_string_lossy().into_owned();
    fallback.args = preset.npx_args();
    // npx 在 Windows 上是 `.cmd` 垫片,启动方式沿用档案的判定(Auto 会自动包 `cmd /c`)。
    fallback
}

/// 这次启动会不会走 npx 兜底(UI 用来把「未安装」标成「免装运行」)。
pub fn launch_via_npx(profile: &EngineProfile) -> bool {
    launch_fallback(profile).is_some()
}

fn is_cmd_shim(program: &Path) -> bool {
    #[cfg(windows)]
    {
        matches!(
            program
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .as_deref(),
            Some("cmd") | Some("bat")
        )
    }
    #[cfg(not(windows))]
    {
        let _ = program;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_settings_env_is_forwarded_for_claude_only() {
        // 非 Claude 引擎不碰别人的配置文件。
        assert!(vendor_env(&EngineProfile::new("dsh", "DSH", "dsh")).is_empty());

        let dir = std::env::temp_dir().join(format!("acp-vendor-env-{}", std::process::id()));
        let settings = dir.join(".claude").join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(
            &settings,
            r#"{"env":{"ANTHROPIC_AUTH_TOKEN":"token","ANTHROPIC_BASE_URL":"http://gw","EMPTY":""},"hooks":{}}"#,
        )
        .unwrap();
        let env = claude_settings_env(&settings);
        // 空值当作「没设」丢掉,其余原样转发。
        assert_eq!(env.len(), 2);
        assert!(env.iter().any(|(name, value)| name == "ANTHROPIC_AUTH_TOKEN" && value == "token"));
        assert!(env.iter().any(|(name, value)| name == "ANTHROPIC_BASE_URL" && value == "http://gw"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn presets_have_stable_ids() {
        let presets = builtin_presets();
        let ids: Vec<String> = presets.iter().map(|p| p.profile.id.clone()).collect();
        assert_eq!(ids, vec!["dsh", "claude-acp", "codex-acp", "opencode", "gemini"]);
        // 五条预设的启动参数全部经过核对,没有「待核对」的了。
        let unverified: Vec<&str> = presets
            .iter()
            .filter(|preset| !preset.verified)
            .map(|preset| preset.profile.id.as_str())
            .collect();
        assert!(unverified.is_empty(), "还有待核对的预设:{unverified:?}");
        // 需要单独安装 ACP 适配器的引擎必须同时给出安装命令与 npx 兜底。
        for preset in &presets {
            if !preset.vendor_candidates.is_empty() {
                assert!(preset.install_hint.is_some(), "{} 缺少安装提示", preset.profile.id);
                assert!(preset.npx_package.is_some(), "{} 缺少 npx 兜底", preset.profile.id);
            }
        }
    }

    #[test]
    fn npx_launch_appends_engine_args() {
        let presets = builtin_presets();
        let opencode = presets.iter().find(|p| p.profile.id == "opencode").unwrap();
        assert_eq!(opencode.npx_program().as_deref(), Some(NPX_PROGRAM));
        assert_eq!(opencode.npx_args(), vec!["-y", "opencode-ai", "acp"]);
        let dsh = presets.iter().find(|p| p.profile.id == "dsh").unwrap();
        assert!(dsh.npx_program().is_none());
        assert!(dsh.npx_args().is_empty());
    }

    #[test]
    fn npx_fallback_rewrites_launch_argv() {
        let presets = builtin_presets();
        let claude = presets.iter().find(|p| p.profile.id == "claude-acp").unwrap();
        let npx = Path::new("C:/Program Files/nodejs/npx.cmd");
        let fallback = fallback_profile(&claude.profile, claude, npx);
        assert_eq!(fallback.program, "C:/Program Files/nodejs/npx.cmd");
        assert_eq!(fallback.args, vec!["-y", "@agentclientprotocol/claude-agent-acp@0.114.0"]);
        // 档案本体不动:装好全局包之后自然回到本地入口。
        assert_eq!(claude.profile.program, "claude-agent-acp");
        assert!(claude.profile.args.is_empty());
    }

    #[test]
    fn resolve_program_with_prefers_extra_candidates() {
        let dir = std::env::temp_dir().join(format!("acp-core-profile-extra-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let binary = dir.join("agent-acp-extra.exe");
        std::fs::write(&binary, b"").unwrap();
        let wanted = binary.to_string_lossy().into_owned();
        let resolved =
            resolve_program_with("no-such-acp-cli-77", &[wanted.as_str()]).unwrap();
        assert_eq!(resolved, binary);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resolve_launch_keeps_explicit_program_direct() {
        let dir = std::env::temp_dir().join(format!("acp-core-profile-direct-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // `.exe` 在 Windows 上属于 PATHEXT,在 Unix 上任意可读文件即可。
        let binary = dir.join("some-acp-agent.exe");
        std::fs::write(&binary, b"").unwrap();
        let expected = binary.to_string_lossy().into_owned();
        let profile = EngineProfile::new("t", "T", expected.clone()).with_args(&["--profile", "acp"]);
        let (program, args) = resolve_launch(&profile).unwrap();
        assert_eq!(program, expected);
        assert_eq!(args, vec!["--profile", "acp"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(windows)]
    #[test]
    fn resolve_launch_wraps_cmd_shim() {
        let dir = std::env::temp_dir().join(format!("acp-core-profile-shim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shim = dir.join("claude-code-acp.cmd");
        std::fs::write(&shim, "@echo off\r\n").unwrap();
        let profile = EngineProfile::new("t", "T", shim.to_string_lossy().into_owned());
        let (program, args) = resolve_launch(&profile).unwrap();
        assert_eq!(program, "cmd");
        assert_eq!(args.first().map(String::as_str), Some("/c"));
        assert_eq!(args.get(1).map(String::as_str), Some(shim.to_string_lossy().as_ref()));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resolve_program_reports_missing_binary() {
        let error = resolve_program("definitely-not-an-acp-cli-42").unwrap_err();
        assert!(matches!(error, crate::AcpError::ProgramMissing { .. }));
    }

    #[test]
    fn profile_serializes_with_defaults() {
        let profile = EngineProfile::new("dsh", "DSH", "dsh");
        let json = serde_json::to_string(&profile).unwrap();
        let back: EngineProfile = serde_json::from_str(&json).unwrap();
        assert_eq!(back, profile);
    }

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect()
    }

    #[test]
    fn alias_declaration_is_used_as_is() {
        let env = pairs(&[("ANTHROPIC_MODEL", "opus[1m]")]);
        assert_eq!(model_candidates_from_env(&env), vec!["opus[1m]".to_string()]);
    }

    #[test]
    fn raw_gateway_model_falls_back_to_mapped_alias() {
        // balanced[1m] 是网关上的原始名，CLI 不认；opus 才是放行入口。
        let env = pairs(&[
            ("ANTHROPIC_MODEL", "balanced[1m]"),
            ("ANTHROPIC_DEFAULT_OPUS_MODEL", "deepseek-v4.1-flash[1m]"),
        ]);
        assert_eq!(model_candidates_from_env(&env), vec!["opus".to_string()]);
    }

    #[test]
    fn mapping_matching_the_declared_model_ranks_first() {
        let env = pairs(&[
            ("ANTHROPIC_MODEL", "glm5.3"),
            ("ANTHROPIC_DEFAULT_OPUS_MODEL", "deepseek-v4.1-flash[1m]"),
            ("ANTHROPIC_DEFAULT_SONNET_MODEL", "glm5.3"),
        ]);
        assert_eq!(
            model_candidates_from_env(&env),
            vec!["sonnet".to_string(), "opus".to_string()]
        );
    }

    #[test]
    fn unrelated_env_yields_no_candidates() {
        let env = pairs(&[("DSH_HOME", "/tmp/x")]);
        assert!(model_candidates_from_env(&env).is_empty());
    }
}
