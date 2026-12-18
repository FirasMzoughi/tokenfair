use std::net::SocketAddr;
use std::sync::Arc;
use tokenfair::{AppState, config::Config, router, usage};

fn usage_text() -> &'static str {
    "tokenfair — a tiny gateway that pools free LLM APIs with a fair daily share per user\n\n\
     USAGE:\n  tokenfair [CONFIG]          start the gateway (default: $TOKENFAIR_CONFIG or tokenfair.toml)\n  \
     tokenfair check [CONFIG]    validate the config and exit\n  \
     tokenfair alert-test [CONFIG]  send a test message to each alert channel\n  \
     tokenfair keygen [server|browser|mobile]  print a new random key\n  tokenfair --version\n"
}

fn random_key(kind: &str) -> String {
    // 24 random bytes from the OS, hex encoded.
    let mut buf = [0u8; 24];
    let ok = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut buf))
        .is_ok();
    if !ok {
        eprintln!("cannot read /dev/urandom");
        std::process::exit(1);
    }
    let prefix = match kind {
        "browser" => "tf_pk_",
        "mobile" => "tf_mk_",
        _ => "tf_sk_",
    };
    let hex: String = buf.iter().map(|b| format!("{b:02x}")).collect();
    format!("{prefix}{hex}")
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let default_path = std::env::var("TOKENFAIR_CONFIG").unwrap_or_else(|_| "tokenfair.toml".into());
    match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            print!("{}", usage_text());
            return;
        }
        Some("-V" | "--version" | "version") => {
            println!("tokenfair {}", tokenfair::VERSION);
            return;
        }
        Some("keygen") => {
            println!("{}", random_key(args.get(1).map(String::as_str).unwrap_or("server")));
            return;
        }
        Some("check") => {
            let path = args.get(1).cloned().unwrap_or(default_path);
            match Config::load(&path) {
                Ok(c) => {
                    let on = c.providers.iter().filter(|p| p.enabled).count();
                    println!("config OK: {} provider(s) enabled, {} key(s), {} route(s)", on, c.keys.len(), c.routes.len());
                    let extras: Vec<&str> = [
                        (c.cache.enabled, "answer cache"),
                        (c.style.system_prompt.is_some(), "style prompt"),
                        (c.moderation.enabled, "content filter"),
                        (c.byok.enabled, "own provider keys"),
                        (c.media.enabled, "speech and images"),
                        (c.alerts.any_on(), "quota alerts"),
                    ]
                    .into_iter()
                    .filter_map(|(on, name)| on.then_some(name))
                    .collect();
                    if !extras.is_empty() {
                        println!("extras on: {}", extras.join(", "));
                    }
                }
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Some("alert-test") => {
            let path = args.get(1).cloned().unwrap_or(default_path);
            let cfg = match Config::load(&path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            };
            let st = AppState::new(cfg);
            let results = tokenfair::alerts::test(&st).await;
            if results.is_empty() {
                eprintln!("no alert channel is set: add alerts.telegram_bot_token and telegram_chat_id, or alerts.webhook_url");
                std::process::exit(1);
            }
            let mut failed = false;
            for (name, r) in results {
                match r {
                    Ok(()) => println!("{name}: sent"),
                    Err(e) => {
                        failed = true;
                        println!("{name}: failed ({e})");
                    }
                }
            }
            if failed {
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }
    let path = args.first().cloned().unwrap_or(default_path);
    let cfg = match Config::load(&path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[tokenfair] {e}");
            std::process::exit(1);
        }
    };
    let listen = cfg.server.listen.clone();
    let state_file = cfg.server.state_file.clone();
    let st = AppState::new(cfg);

    if let Some(p) = &state_file {
        if let Ok(json) = std::fs::read_to_string(p) {
            if st.usage.restore(&json, usage::now()) {
                eprintln!("[tokenfair] restored today's counters from {p}");
            }
        }
        let (st2, p2) = (st.clone(), p.clone());
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(std::time::Duration::from_secs(15));
            loop {
                tick.tick().await;
                if let Err(e) = usage::save(&st2.usage, &p2) {
                    eprintln!("[tokenfair] cannot save {p2}: {e}");
                }
            }
        });
    }

    let listener = match tokio::net::TcpListener::bind(&listen).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("[tokenfair] cannot listen on {listen}: {e}");
            std::process::exit(1);
        }
    };
    let enabled: Vec<&str> = st.cfg.providers.iter().filter(|p| p.enabled).map(|p| p.name.as_str()).collect();
    eprintln!("[tokenfair] v{} listening on http://{listen}  providers: [{}]", tokenfair::VERSION, enabled.join(", "));

    let app = router(st.clone());
    let served = axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown())
        .await;
    if let Some(p) = &state_file {
        let _ = usage::save(&st.usage, p);
    }
    if let Err(e) = served {
        eprintln!("[tokenfair] server error: {e}");
        std::process::exit(1);
    }
    drop::<Arc<AppState>>(st);
}

async fn shutdown() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! { _ = ctrl_c => {}, _ = term => {} }
    eprintln!("[tokenfair] shutting down, saving counters");
}
