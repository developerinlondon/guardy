```rust
#!/usr/bin/env -S cargo +nightly -Zscript
```toml
[package]
name = "generate-config"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"
```
use serde::{Deserialize, Serialize};
use serde_yaml::Value as YamlValue;
use std::env;
use std::fs::File;
use std::io::Write;

// Macro to simplify YAML map creation
macro_rules! yaml_map {
    ($($key:expr => $value:expr),* $(,)?) => {
        serde_yaml::Mapping::from_iter(vec![$(
            (serde_yaml::Value::String($key.into()), serde_yaml::to_value($value).unwrap())
        ),*])
    };
}

#[derive(Serialize)]
struct Config {
    version: f32,
    jobs: serde_yaml::Mapping,
    workflows: Workflow,
}

#[derive(Serialize)]
struct Workflow {
    version: i32,
    build: WorkflowJobs,
}

#[derive(Serialize)]
struct WorkflowJobs {
    jobs: Vec<YamlValue>,
}

fn main() -> std::io::Result<()> {
    // Read CRATES JSON from command-line arg
    let args: Vec<String> = env::args().collect();
    let Some(crates_json) = args.get(1) else {
        eprintln!("Expected CRATES JSON as argument");
        std::process::exit(1);
    };
    let crates: Vec<String> = serde_json::from_str(crates_json).unwrap_or_else(|e| {
        eprintln!("Failed to parse CRATES JSON: {}", e);
        std::process::exit(1);
    });

    // Generate jobs for each crate
    let mut jobs = serde_yaml::Mapping::new();
    let mut workflow_jobs = vec![];

    if crates.is_empty() {
        println!("No affected crates, generating empty config");
    } else {
        for crate_name in &crates {
            // Build job
            let build_job = serde_yaml::to_value(vec![
                yaml_map! {
                    "docker" => vec![yaml_map! { "image" => "cimg/rust:1.88" }]
                },
                yaml_map! { "checkout" => () },
                yaml_map! {
                    "restore_cache" => yaml_map! {
                        "keys" => vec![
                            format!("moon-tools-v1-build-{}-{{{{ .Branch }}}}-{{{{ checksum \".prototools\" }}}}", crate_name),
                            format!("moon-tools-v1-build-{}-{{{{ .Branch }}}}", crate_name),
                        ]
                    }
                },
                yaml_map! {
                    "restore_cache" => yaml_map! {
                        "keys" => vec![
                            format!("cargo-target-{}-{{{{ .Branch }}}}-{{{{ checksum \"crates/{}/Cargo.lock\" }}}}-{{{{ checksum \"crates/{}/Cargo.toml\" }}}}", crate_name, crate_name, crate_name),
                            format!("cargo-target-{}-{{{{ .Branch }}}}", crate_name),
                        ]
                    }
                },
                yaml_map! {
                    "run" => yaml_map! {
                        "name" => format!("Setup Moon for {}", crate_name),
                        "command" => format!(
                            "sudo apt-get update\n\
                             sudo apt-get install -y jq curl git-crypt\n\
                             curl -fsSL https://moonrepo.dev/install/proto.sh | bash -s -- --version 0.51.4\n\
                             echo 'export PATH=\"$HOME/.proto/bin:$PATH\"' >> $BASH_ENV\n\
                             source $BASH_ENV\n\
                             proto install moon 1.39.3\n\
                             proto use rust\n\
                             rustup component add rustc cargo\n\
                             rustup target add x86_64-unknown-linux-gnu\n\
                             if [ -n \"${{GIT_CRYPT_KEY}}\" ]; then\n\
                               echo \"${{GIT_CRYPT_KEY}}\" | base64 -d > git-crypt-key\n\
                               git-crypt unlock git-crypt-key\n\
                               rm git-crypt-key\n\
                             fi"
                        ),
                        "environment" => yaml_map! {
                            "GIT_CRYPT_KEY" => "${{ secrets.GIT_CRYPT_KEY }}"
                        }
                    }
                },
                yaml_map! {
                    "run" => yaml_map! {
                        "name" => format!("Build {}", crate_name),
                        "command" => format!("moon run {}:build-release", crate_name)
                    }
                },
                yaml_map! {
                    "save_cache" => yaml_map! {
                        "key" => format!("cargo-target-{}-{{{{ .Branch }}}}-{{{{ checksum \"crates/{}/Cargo.lock\" }}}}-{{{{ checksum \"crates/{}/Cargo.toml\" }}}}", crate_name, crate_name, crate_name),
                        "paths" => vec![
                            format!("crates/{}/target/", crate_name),
                            "~/.cargo",
                            ".moon/cache",
                        ]
                    }
                },
                yaml_map! {
                    "persist_to_workspace" => yaml_map! {
                        "root" => "~/project",
                        "paths" => vec![format!("crates/{}/target/", crate_name)]
                    }
                },
            ]).unwrap();
            jobs.insert(
                serde_yaml::Value::String(format!("build-{}", crate_name)),
                build_job,
            );

            // Test job
            let test_job = serde_yaml::to_value(vec![
                yaml_map! {
                    "docker" => vec![yaml_map! { "image" => "cimg/rust:1.88" }]
                },
                yaml_map! { "checkout" => () },
                yaml_map! {
                    "restore_cache" => yaml_map! {
                        "keys" => vec![
                            format!("moon-tools-v1-test-{}-{{{{ .Branch }}}}-{{{{ checksum \".prototools\" }}}}", crate_name),
                            format!("moon-tools-v1-test-{}-{{{{ .Branch }}}}", crate_name),
                        ]
                    }
                },
                yaml_map! {
                    "restore_cache" => yaml_map! {
                        "keys" => vec![
                            format!("cargo-target-{}-{{{{ .Branch }}}}-{{{{ checksum \"crates/{}/Cargo.lock\" }}}}-{{{{ checksum \"crates/{}/Cargo.toml\" }}}}", crate_name, crate_name, crate_name),
                            format!("cargo-target-{}-{{{{ .Branch }}}}", crate_name),
                        ]
                    }
                },
                yaml_map! {
                    "run" => yaml_map! {
                        "name" => format!("Setup Moon for {}", crate_name),
                        "command" => format!(
                            "sudo apt-get update\n\
                             sudo apt-get install -y jq curl git-crypt\n\
                             curl -fsSL https://moonrepo.dev/install/proto.sh | bash -s -- --version 0.51.4\n\
                             echo 'export PATH=\"$HOME/.proto/bin:$PATH\"' >> $BASH_ENV\n\
                             source $BASH_ENV\n\
                             proto install moon 1.39.3\n\
                             proto use rust\n\
                             rustup component add rustc cargo\n\
                             rustup target add x86_64-unknown-linux-gnu\n\
                             if [ -n \"${{GIT_CRYPT_KEY}}\" ]; then\n\
                               echo \"${{GIT_CRYPT_KEY}}\" | base64 -d > git-crypt-key\n\
                               git-crypt unlock git-crypt-key\n\
                               rm git-crypt-key\n\
                             fi"
                        ),
                        "environment" => yaml_map! {
                            "GIT_CRYPT_KEY" => "${{ secrets.GIT_CRYPT_KEY }}"
                        }
                    }
                },
                yaml_map! {
                    "attach_workspace" => yaml_map! {
                        "at" => "~/project"
                    }
                },
                yaml_map! {
                    "run" => yaml_map! {
                        "name" => format!("Test {}", crate_name),
                        "command" => format!("moon run {}:test", crate_name)
                    }
                },
            ]).unwrap();
            jobs.insert(
                serde_yaml::Value::String(format!("test-{}", crate_name)),
                test_job,
            );

            // Workflow entries
            workflow_jobs.push(yaml_map! {
                format!("build-{}", crate_name) => ()
            });
            workflow_jobs.push(yaml_map! {
                format!("test-{}", crate_name) => yaml_map! {
                    "requires" => vec![format!("build-{}", crate_name)]
                }
            });
        }
    }

    // Construct config
    let config = Config {
        version: 2.1,
        jobs,
        workflows: Workflow {
            version: 2,
            build: WorkflowJobs { jobs: workflow_jobs },
        },
    };

    // Write to /tmp/generated-config.yml
    let mut file = File::create("/tmp/generated-config.yml")?;
    let yaml_string = serde_yaml::to_string(&config).unwrap_or_else(|e| {
        eprintln!("Failed to serialize YAML: {}", e);
        std::process::exit(1);
    });
    // Ensure no backticks or code fences are included
    write!(file, "{}", yaml_string)?;
    Ok(())
}
```