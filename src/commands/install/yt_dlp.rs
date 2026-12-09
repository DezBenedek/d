use crate::i18n::{
    ERR_COMMAND_FAILED, ERR_START_PROGRAM, INSTALL_FAIL, UPDATE_TOOL_DONE, UPDATE_TOOL_FAIL,
    UPDATE_TOOL_SKIP, UPDATE_TOOL_UPDATING, UPDATE_TOOLS_DONE, UPDATE_TOOLS_START, YT_BREW_MISSING,
    YT_INSTALLING, YT_PATH, YT_TOOL_INSTALLED, YT_TOOL_MISSING, YT_TOOL_OK, tr, trf,
};
use std::path::Path;
use std::process::{Command, Stdio};

const YT_DLP: &str = "yt-dlp";
const FFMPEG: &str = "ffmpeg";
const SPOTDL: &str = "spotdl";
const PIPX: &str = "pipx";

struct Pkg {
    name: &'static str,
    version_args: &'static [&'static str],
}

const YT_DLP_FFMPEG: &[Pkg] = &[
    Pkg {
        name: YT_DLP,
        version_args: &["--version"],
    },
    Pkg {
        name: FFMPEG,
        version_args: &["-version"],
    },
];

const PIPX_PKG: &[Pkg] = &[Pkg {
    name: PIPX,
    version_args: &["--version"],
}];

pub fn run() {
    if let Err(error) = ensure_packages(YT_DLP_FFMPEG) {
        eprintln!("{}", trf(&INSTALL_FAIL, &[("error", &error)]));
        std::process::exit(1);
    }
}

pub fn ensure_yt_dlp_and_ffmpeg() -> Result<(), String> {
    ensure_packages(YT_DLP_FFMPEG)
}

pub fn ensure_spotdl() -> Result<(), String> {
    ensure_yt_dlp_and_ffmpeg()?;
    if resolve_tool(SPOTDL, &["--version"]).is_some() {
        println!("{}", trf(&YT_TOOL_OK, &[("tool", SPOTDL)]));
        return Ok(());
    }

    println!("{}", trf(&YT_TOOL_MISSING, &[("tool", SPOTDL)]));
    ensure_packages(PIPX_PKG)?;
    let pipx =
        resolve_tool(PIPX, &["--version"]).ok_or_else(|| trf(&YT_PATH, &[("tool", PIPX)]))?;
    println!("{}", trf(&YT_INSTALLING, &[("tool", SPOTDL)]));
    run_command_inherit(&pipx, &["install", "spotdl"])?;
    if resolve_tool(SPOTDL, &["--version"]).is_none() {
        return Err(trf(&YT_PATH, &[("tool", SPOTDL)]));
    }
    println!("{}", trf(&YT_TOOL_INSTALLED, &[("tool", SPOTDL)]));
    Ok(())
}

pub fn yt_dlp_bin() -> Result<String, String> {
    resolve_tool(YT_DLP, &["--version"]).ok_or_else(|| trf(&YT_PATH, &[("tool", YT_DLP)]))
}

pub fn spotdl_bin() -> Result<String, String> {
    resolve_tool(SPOTDL, &["--version"]).ok_or_else(|| trf(&YT_PATH, &[("tool", SPOTDL)]))
}

/// Update every tool managed by `d` that is currently installed:
/// `yt-dlp` + `ffmpeg` (+ `pipx` itself) via Homebrew, `spotdl` via pipx.
/// Missing tools are skipped — this never installs anything new.
pub fn update_managed_tools() -> Result<(), String> {
    println!("{}", tr(&UPDATE_TOOLS_START));

    let mut failures: Vec<String> = Vec::new();

    // — Brew-managed tools: yt-dlp, ffmpeg, pipx —
    let brew_candidates: &[(&str, &[&str])] = &[
        (YT_DLP, &["--version"]),
        (FFMPEG, &["-version"]),
        (PIPX, &["--version"]),
    ];
    let installed_via_brew: Vec<&str> = brew_candidates
        .iter()
        .filter(|(name, version_args)| resolve_tool(name, version_args).is_some())
        .filter(|(name, _)| brew_owns(name))
        .map(|(name, _)| *name)
        .collect();

    // yt-dlp installed but NOT via brew (e.g. standalone binary): try `yt-dlp -U`.
    let yt_dlp_installed = resolve_tool(YT_DLP, &["--version"]).is_some();
    let yt_dlp_standalone = yt_dlp_installed && !installed_via_brew.contains(&YT_DLP);

    if !installed_via_brew.is_empty() {
        match resolve_tool("brew", &["--version"]) {
            None => {
                let msg = tr(&YT_BREW_MISSING).to_string();
                for tool in &installed_via_brew {
                    println!(
                        "{}",
                        trf(&UPDATE_TOOL_FAIL, &[("tool", tool), ("error", &msg)])
                    );
                    failures.push(format!("{tool}: {msg}"));
                }
            }
            Some(brew) => {
                // Best-effort `brew update` — a formulae-fetch failure
                // must not block the actual upgrades.
                let _ = Command::new(&brew)
                    .arg("update")
                    .env("PATH", augmented_path())
                    .stdin(Stdio::null())
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit())
                    .status();
                let tools_label = installed_via_brew.join(", ");
                println!("{}", trf(&UPDATE_TOOL_UPDATING, &[("tool", &tools_label)]));
                let mut args = vec!["upgrade"];
                args.extend(installed_via_brew.iter().copied());
                match run_command_inherit(&brew, &args) {
                    Ok(()) => {
                        for tool in &installed_via_brew {
                            println!("{}", trf(&UPDATE_TOOL_DONE, &[("tool", tool)]));
                        }
                    }
                    Err(error) => {
                        println!(
                            "{}",
                            trf(
                                &UPDATE_TOOL_FAIL,
                                &[("tool", &tools_label), ("error", &error)]
                            )
                        );
                        failures.push(format!("{tools_label}: {error}"));
                    }
                }
            }
        }
    }

    if yt_dlp_standalone {
        match resolve_tool(YT_DLP, &["--version"]) {
            Some(bin) => {
                println!("{}", trf(&UPDATE_TOOL_UPDATING, &[("tool", YT_DLP)]));
                match run_command_inherit(&bin, &["-U"]) {
                    Ok(()) => println!("{}", trf(&UPDATE_TOOL_DONE, &[("tool", YT_DLP)])),
                    Err(error) => {
                        println!(
                            "{}",
                            trf(&UPDATE_TOOL_FAIL, &[("tool", YT_DLP), ("error", &error)])
                        );
                        failures.push(format!("{YT_DLP}: {error}"));
                    }
                }
            }
            None => println!("{}", trf(&UPDATE_TOOL_SKIP, &[("tool", YT_DLP)])),
        }
    } else if resolve_tool(YT_DLP, &["--version"]).is_none() {
        println!("{}", trf(&UPDATE_TOOL_SKIP, &[("tool", YT_DLP)]));
    }

    if resolve_tool(FFMPEG, &["-version"]).is_none() {
        println!("{}", trf(&UPDATE_TOOL_SKIP, &[("tool", FFMPEG)]));
    }

    // — spotdl via pipx —
    match resolve_tool(SPOTDL, &["--version"]) {
        None => println!("{}", trf(&UPDATE_TOOL_SKIP, &[("tool", SPOTDL)])),
        Some(_) => match resolve_tool(PIPX, &["--version"]) {
            None => {
                let msg = trf(&YT_PATH, &[("tool", PIPX)]);
                println!(
                    "{}",
                    trf(&UPDATE_TOOL_FAIL, &[("tool", SPOTDL), ("error", &msg)])
                );
                failures.push(format!("{SPOTDL}: {msg}"));
            }
            Some(pipx) => {
                println!("{}", trf(&UPDATE_TOOL_UPDATING, &[("tool", SPOTDL)]));
                match run_command_inherit(&pipx, &["upgrade", SPOTDL]) {
                    Ok(()) => println!("{}", trf(&UPDATE_TOOL_DONE, &[("tool", SPOTDL)])),
                    Err(error) => {
                        println!(
                            "{}",
                            trf(&UPDATE_TOOL_FAIL, &[("tool", SPOTDL), ("error", &error)])
                        );
                        failures.push(format!("{SPOTDL}: {error}"));
                    }
                }
            }
        },
    }

    if failures.is_empty() {
        println!("{}", tr(&UPDATE_TOOLS_DONE));
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

fn brew_owns(tool: &str) -> bool {
    let Some(brew) = resolve_tool("brew", &["--version"]) else {
        return false;
    };
    Command::new(&brew)
        .args(["list", "--formula", tool])
        .env("PATH", augmented_path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn ensure_packages(packages: &[Pkg]) -> Result<(), String> {
    let mut missing = Vec::new();

    for pkg in packages {
        if resolve_tool(pkg.name, pkg.version_args).is_some() {
            println!("{}", trf(&YT_TOOL_OK, &[("tool", pkg.name)]));
        } else {
            println!("{}", trf(&YT_TOOL_MISSING, &[("tool", pkg.name)]));
            missing.push(pkg);
        }
    }

    if missing.is_empty() {
        return Ok(());
    }

    let brew =
        resolve_tool("brew", &["--version"]).ok_or_else(|| tr(&YT_BREW_MISSING).to_string())?;

    let tools = missing
        .iter()
        .map(|pkg| pkg.name)
        .collect::<Vec<_>>()
        .join(", ");
    println!("{}", trf(&YT_INSTALLING, &[("tool", &tools)]));
    let mut args = vec!["install"];
    args.extend(missing.iter().map(|pkg| pkg.name));
    run_command_inherit(&brew, &args)?;

    for pkg in missing {
        if resolve_tool(pkg.name, pkg.version_args).is_none() {
            return Err(trf(&YT_PATH, &[("tool", pkg.name)]));
        }
        println!("{}", trf(&YT_TOOL_INSTALLED, &[("tool", pkg.name)]));
    }

    Ok(())
}

fn extra_bin_dirs() -> Vec<String> {
    let mut dirs = vec![
        "/opt/homebrew/bin".to_string(),
        "/usr/local/bin".to_string(),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(
            Path::new(&home)
                .join(".local/bin")
                .to_string_lossy()
                .into_owned(),
        );
    }
    dirs
}

fn augmented_path() -> String {
    let current = std::env::var("PATH").unwrap_or_default();
    format!("{}:{current}", extra_bin_dirs().join(":"))
}

fn resolve_tool(program: &str, version_args: &[&str]) -> Option<String> {
    if command_succeeds(program, version_args) {
        return Some(program.to_string());
    }

    for dir in extra_bin_dirs() {
        let path = format!("{dir}/{program}");
        if Path::new(&path).is_file() && command_succeeds(&path, version_args) {
            return Some(path);
        }
    }

    None
}

fn run_command_inherit(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .env("PATH", augmented_path())
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|error| {
            trf(
                &ERR_START_PROGRAM,
                &[("program", program), ("error", &error.to_string())],
            )
        })?;

    if status.success() {
        Ok(())
    } else {
        Err(trf(
            &ERR_COMMAND_FAILED,
            &[
                ("program", program),
                ("args", &args.join(" ")),
                ("code", &format!("{:?}", status.code())),
            ],
        ))
    }
}

fn command_succeeds(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .env("PATH", augmented_path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}
