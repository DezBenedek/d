use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "d", version, about = "d CLI — by Dezső Benedek Péter")]
pub struct Cli {
    /// Print the author name
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub authors: bool,

    /// Print the documentation URL
    #[arg(long, action = clap::ArgAction::SetTrue)]
    pub doc: bool,

    /// UI language (en, hu, de, es, it, zh, ru, uk)
    #[arg(long, short = 'L', global = true, value_name = "LANG")]
    pub lang: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Print the machine's local (LAN) IP address
    Ip,
    /// Show what is listening on a TCP port
    Port {
        /// Port number
        port: u16,
    },
    /// Kill the process listening on a TCP port
    Killport {
        /// Port number
        port: u16,
    },
    /// Serve a folder over HTTP for local testing
    Serve {
        /// Folder to serve (default: current directory)
        dir: Option<String>,
        /// Port to listen on (default: 8000)
        #[arg(short, long, value_name = "PORT")]
        port: Option<u16>,
    },
    /// Print system info (OS, CPU, memory, disk, uptime, LAN IP)
    Sys,
    /// Print the CLI version
    Version,
    /// Download and install the latest version (github.com/DezBenedek/d)
    Update {
        /// Also update tools installed by d (yt-dlp, ffmpeg, spotdl). Same as `d update all`.
        #[arg(short, long)]
        all: bool,
        /// Update target: `all` also updates tools installed by d (yt-dlp, ffmpeg, spotdl)
        #[arg(value_name = "TARGET")]
        target: Option<String>,
    },
    /// git add -A + commit + push to the current branch
    Push {
        /// Commit message (multiple words are joined automatically)
        #[arg(trailing_var_arg = true)]
        message: Vec<String>,
    },
    /// Git helpers (fix, setup, update, clean)
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    /// macOS-specific settings (start, dock, flushdns, reset)
    Macos {
        #[command(subcommand)]
        command: MacosCommands,
    },
    /// Generators (hex, base64, uuid, password)
    Gen {
        #[command(subcommand)]
        command: GenCommands,
    },
    /// Download helpers (youtube, music) — For educational purposes only.
    Download {
        #[command(subcommand)]
        command: DownloadCommands,
    },
    /// Install tools (yt-dlp)
    Install {
        #[command(subcommand)]
        command: InstallCommands,
    },
}

#[derive(Subcommand)]
pub enum GitCommands {
    /// Untrack files that are ignored by .gitignore but still tracked
    Fix,
    /// Interactive git + GitHub repo setup (via gh CLI)
    Setup,
    /// Pull the latest changes for the current branch
    Update,
    /// Untrack ignored files, delete merged branches, prune origin
    Clean,
}

#[derive(Subcommand)]
pub enum MacosCommands {
    /// Initial macOS tweaks: battery %, Finder path/status bar, hidden files
    Start,
    /// Auto-hide the Dock
    Dock,
    /// Flush the DNS cache
    Flushdns,
    /// Undo the `d macos start` tweaks
    Reset,
}

#[derive(Subcommand)]
pub enum GenCommands {
    /// Generate random hex (`openssl rand -hex`)
    Hex {
        /// Number of bytes (default: 32)
        #[arg(default_value_t = 32)]
        bytes: u32,
    },
    /// Generate random base64 (`openssl rand -base64`)
    Base64 {
        /// Number of bytes (default: 32)
        #[arg(default_value_t = 32)]
        bytes: u32,
    },
    /// Generate a random UUID v4
    Uuid,
    /// Generate a random password
    Password {
        /// Password length (default: 24)
        #[arg(default_value_t = 24)]
        length: u32,
    },
}

#[derive(Subcommand)]
pub enum DownloadCommands {
    /// Download a YouTube video. For educational purposes only.
    Youtube {
        /// YouTube video URL
        url: Option<String>,
        /// Video quality: 270p, 480p, 720p, 1080p, 1440p
        #[arg(short, long, value_name = "QUALITY")]
        quality: Option<String>,
    },
    /// Download audio from YouTube, YouTube Music, Spotify, or Apple Music. For educational purposes only.
    Music {
        /// YouTube, YouTube Music, Spotify, or Apple Music URL
        url: Option<String>,
        /// Audio quality: 128k, 192k, 256k, 320k
        #[arg(short, long, value_name = "QUALITY")]
        quality: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum InstallCommands {
    /// Install yt-dlp and ffmpeg via Homebrew
    #[command(name = "yt-dlp")]
    YtDlp,
}
