use clap::Parser;
use krypt_db::KryptDb;

#[derive(Parser, Debug)]
#[command(
    name = "krypt-db",
    version = "7.0.0",
    about = "AUTARCH OS — AES-256-GCM Encrypted Storage + Zero-Trace Protocol",
    long_about = None
)]
struct Args {
    /// Argon2id passphrase for key derivation
    #[arg(long, env = "KRYPTDB_PASSWORD", default_value = "dev-passphrase")]
    password: String,

    /// Optional path to persistent SQLite file (omit for RAM-only / Zero-Trace)
    #[arg(long)]
    db: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Parser, Debug)]
enum Commands {
    /// Initialize encrypted storage (verify password + schema)
    Init,
    /// Store a value (encrypted with AES-256-GCM)
    Set {
        #[arg(short, long)]
        key: String,
        #[arg(short, long)]
        value: String,
    },
    /// Retrieve and decrypt a value
    Get {
        #[arg(short, long)]
        key: String,
    },
    /// List all stored keys
    List,
    /// Delete a stored key (secure wipe)
    Delete {
        #[arg(short, long)]
        key: String,
    },
    /// Clear all data (irrevocable)
    Clear,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    if let Err(e) = run(args).await {
        eprintln!("krypt-db error: {e}");
        std::process::exit(1);
    }
}

async fn run(args: Args) -> anyhow::Result<()> {
    let db_path = args.db.as_deref();

    match args.command {
        None => {
            println!("Krypt.DB v7.0.0 — AES-256-GCM Zero-Trace Encrypted Storage");
            println!("  Encryption : AES-256-GCM (NIST FIPS 197)");
            println!("  KDF        : Argon2id (OWASP recommended)");
            println!("  Zero-Trace : RAM-only by default (pass --db for persistence)");
            println!("Use 'krypt-db --help' for available commands");
        }

        Some(Commands::Init) => {
            let db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            println!("Krypt.DB initialised");
            println!(
                "  Mode   : {}",
                if db_path.is_some() {
                    "persistent"
                } else {
                    "RAM-only (Zero-Trace)"
                }
            );
            println!("  Cipher : AES-256-GCM");
            println!("  KDF    : Argon2id");
            println!("  Status : READY");
            db.terminate();
        }

        Some(Commands::Set { key, value }) => {
            let mut db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            db.set(&key, value.as_bytes()).await?;
            println!("Stored (encrypted): '{key}'");
            db.terminate();
        }

        Some(Commands::Get { key }) => {
            let db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            match db.get(&key).await? {
                Some(bytes) => {
                    let val = String::from_utf8_lossy(&bytes);
                    println!("{val}");
                }
                None => println!("(not found)"),
            }
            db.terminate();
        }

        Some(Commands::List) => {
            let db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            let keys = db.list_keys().await?;
            if keys.is_empty() {
                println!("(no keys stored)");
            } else {
                for k in &keys {
                    println!("  {k}");
                }
                println!("{} key(s)", keys.len());
            }
            db.terminate();
        }

        Some(Commands::Delete { key }) => {
            let mut db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            db.delete(&key).await?;
            println!("Deleted: '{key}'");
            db.terminate();
        }

        Some(Commands::Clear) => {
            let mut db = KryptDb::init(args.password.as_bytes(), db_path).await?;
            db.storage.wipe_all().await?;
            println!("All data cleared (irrevocable). Zero-Trace wipe complete.");
            db.terminate();
        }
    }

    Ok(())
}
