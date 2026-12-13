use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut kid: Option<String> = None;
    let mut years: u64 = 10;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--kid" => {
                i += 1;
                if i < args.len() {
                    kid = Some(args[i].clone());
                }
            }
            "--years" => {
                i += 1;
                if i < args.len() {
                    match args[i].parse::<u64>() {
                        Ok(n) if n > 0 => years = n,
                        _ => {
                            eprintln!("--years must be a positive integer");
                            exit(2);
                        }
                    }
                }
            }
            other => {
                eprintln!("unknown argument: {other}");
                exit(2);
            }
        }
        i += 1;
    }

    let Some(kid) = kid else {
        eprintln!("usage: keygen --kid <intermediate-kid> [--years <n>]");
        exit(2);
    };

    let validity_secs = years.saturating_mul(31_536_000);
    match keygate::keygen::generate(&kid, validity_secs) {
        Ok(keys) => {
            println!("ROOT_PRIVATE_KEY={}", keys.root_private_key);
            println!("KEYGATE_ROOT_PUBLIC_KEY={}", keys.root_public_key);
            println!(
                "KEYGATE_INTERMEDIATE_SIGNING_KEY={}",
                keys.intermediate_signing_key
            );
            println!("KEYGATE_INTERMEDIATE_CERT={}", keys.intermediate_cert);
            println!("KEYGATE_INTERMEDIATE_KID={}", keys.intermediate_kid);
        }
        Err(err) => {
            eprintln!("keygen failed: {err:?}");
            exit(1);
        }
    }
}
