/// Server startup arguments — shared between `main.rs` (hyperspace-server binary)
/// and `src/bin/hyperspace-miner.rs` (DePIN miner binary).
use clap::{Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Port to listen on (gRPC). `--port` wins over `HS_PORT`.
    #[arg(short, long, default_value = "50051", env = "HS_PORT")]
    pub port: u16,

    /// HTTP Dashboard Port. `--http-port` wins over `HS_HTTP_PORT`.
    #[arg(long, default_value = "50050", env = "HS_HTTP_PORT")]
    pub http_port: u16,

    /// Role: leader or follower
    #[arg(long, default_value = "leader")]
    pub role: String,

    /// Leader address (if follower)
    #[arg(long)]
    pub leader: Option<String>,

    /// Replicate only the collections of this user (if follower)
    #[arg(long)]
    pub user_id: Option<String>,

    /// Unique Node ID for this instance
    #[arg(long)]
    pub node_id: Option<String>,

    /// Serve followers (they receive the data of every tenant)
    #[arg(long, default_value = "false", env = "HS_REPLICATION_ALLOWED")]
    pub replication_allowed: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Manage Hyperspace plugins and .hsp packages
    Plugin {
        #[command(subcommand)]
        action: PluginCommands,
    },
    /// Inspect the data directory (`HS_DATA_DIR`) or undo an upgrade
    Data {
        #[command(subcommand)]
        action: DataCommands,
    },
}

#[derive(Subcommand, Debug, Clone)]
pub enum DataCommands {
    /// Show the storage format and whether a copy from before the upgrade exists
    Status,
    /// List the backups in `HS_BACKUP_DIR`
    Backups,
    /// Replace all data with a backup. Stop the server first. The data that is there now is
    /// kept in a hidden directory
    Restore {
        /// Name of the backup, as `data backups` shows it
        name: String,
    },
    /// Put back the data from before the upgrade, for returning to an earlier version. Stop the
    /// server first. Later changes are kept in a hidden directory
    Rollback,
}

#[derive(Subcommand, Debug, Clone)]
pub enum PluginCommands {
    /// Pack a plugin directory (with plugin.toml and compiled binary) into an .hsp package
    Pack {
        /// Path to directory containing plugin.toml and compiled library
        dir: std::path::PathBuf,
        /// Optional destination .hsp file path
        #[arg(short, long)]
        out: Option<std::path::PathBuf>,
        /// Private key file from `plugin keygen`; servers refuse unsigned packages
        #[arg(long)]
        sign_key: Option<std::path::PathBuf>,
    },
    /// Create an Ed25519 key pair for signing packages
    Keygen {
        /// File for the private key; the public key is printed
        out: std::path::PathBuf,
    },
    /// Install an .hsp package file directly into plugins directory (Air-Gap or Hub)
    Install {
        /// Path to local .hsp file or plugin name from Hub
        target: String,
        /// Target plugins directory (defaults to ./plugins)
        #[arg(short, long, default_value = "./plugins")]
        dir: std::path::PathBuf,
        /// Offline mode: only install from local file, do not contact Hub
        #[arg(long)]
        offline: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::Args;
    use clap::Parser;

    // One test so the env-var cases never race each other.
    #[test]
    fn ports_come_from_flags_env_or_defaults() {
        std::env::remove_var("HS_PORT");
        std::env::remove_var("HS_HTTP_PORT");
        let a = Args::try_parse_from(["hyperspace-server"]).unwrap();
        assert_eq!((a.port, a.http_port), (50051, 50050));

        std::env::set_var("HS_PORT", "61001");
        std::env::set_var("HS_HTTP_PORT", "61000");
        let a = Args::try_parse_from(["hyperspace-server"]).unwrap();
        assert_eq!((a.port, a.http_port), (61001, 61000));

        let a = Args::try_parse_from([
            "hyperspace-server",
            "--port",
            "62001",
            "--http-port",
            "62000",
        ])
        .unwrap();
        assert_eq!((a.port, a.http_port), (62001, 62000), "flags win over env");

        std::env::set_var("HS_PORT", "not-a-port");
        assert!(Args::try_parse_from(["hyperspace-server"]).is_err());

        std::env::remove_var("HS_PORT");
        std::env::remove_var("HS_HTTP_PORT");
    }
}
