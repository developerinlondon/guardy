#!/usr/bin/env python3
"""
Generate dynamic CircleCI configuration based on affected crates.
This enables matrix-like functionality similar to GitHub Actions.
"""

import json
import sys
import yaml

def generate_config(affected_crates_json):
    """Generate CircleCI configuration with dynamic jobs for affected crates."""
    
    # Parse the affected crates
    affected_crates = json.loads(affected_crates_json) if affected_crates_json else []
    
    # Base configuration
    config = {
        'version': 2.1,
        'orbs': {
            'rust': 'circleci/rust@1.6.0'
        },
        'parameters': {
            'base-branch': {
                'type': 'string',
                'default': 'main'
            }
        },
        'executors': {
            'rust-executor': {
                'docker': [{'image': 'cimg/rust:1.88.0'}],
                'environment': {
                    'CARGO_TERM_COLOR': 'always',
                    'MOON_BASE': 'origin/<< pipeline.parameters.base-branch >>'
                }
            }
        },
        'commands': generate_commands(),
        'jobs': generate_base_jobs(),
        'workflows': {
            'version': 2,
            'ci': {
                'jobs': []
            }
        }
    }
    
    # If no crates are affected, create a minimal workflow
    if not affected_crates:
        config['workflows']['ci']['jobs'].append({
            'no-changes': {
                'filters': {
                    'branches': {
                        'ignore': 'main'
                    }
                }
            }
        })
        # Add a no-op job
        config['jobs']['no-changes'] = {
            'docker': [{'image': 'cimg/base:stable'}],
            'steps': [
                {'run': {
                    'name': 'No affected crates',
                    'command': 'echo "No crates were affected by these changes"'
                }}
            ]
        }
    else:
        # Generate jobs for each affected crate
        workflow_jobs = []
        
        for crate in affected_crates:
            # Build job
            build_job = {
                f'build-{crate}': {
                    'name': f'build-{crate}',
                    'crate': crate,
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(build_job)
            
            # Test job (depends on build)
            test_job = {
                f'test-{crate}': {
                    'name': f'test-{crate}',
                    'crate': crate,
                    'requires': [f'build-{crate}'],
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(test_job)
            
            # Quality job
            quality_job = {
                f'quality-{crate}': {
                    'name': f'quality-{crate}',
                    'crate': crate,
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(quality_job)
            
            # Security job
            security_job = {
                f'security-{crate}': {
                    'name': f'security-{crate}',
                    'crate': crate,
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(security_job)
            
            # Compliance job
            compliance_job = {
                f'compliance-{crate}': {
                    'name': f'compliance-{crate}',
                    'crate': crate,
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(compliance_job)
            
            # Coverage job (depends on build)
            coverage_job = {
                f'coverage-{crate}': {
                    'name': f'coverage-{crate}',
                    'crate': crate,
                    'requires': [f'build-{crate}'],
                    'filters': {
                        'branches': {
                            'ignore': 'main'
                        }
                    }
                }
            }
            workflow_jobs.append(coverage_job)
        
        # Add all jobs to workflow
        for job in workflow_jobs:
            job_name = list(job.keys())[0]
            job_config = job[job_name]
            crate = job_config['crate']
            
            # Determine which base job to use
            if 'build' in job_name:
                base_job = 'build'
            elif 'test' in job_name:
                base_job = 'test'
            elif 'quality' in job_name:
                base_job = 'quality'
            elif 'security' in job_name:
                base_job = 'security'
            elif 'compliance' in job_name:
                base_job = 'compliance'
            elif 'coverage' in job_name:
                base_job = 'coverage'
            
            # Create workflow job entry
            workflow_entry = {
                base_job: {
                    'name': job_config['name'],
                    'crate': crate,
                    'filters': job_config['filters']
                }
            }
            
            if 'requires' in job_config:
                workflow_entry[base_job]['requires'] = job_config['requires']
            
            config['workflows']['ci']['jobs'].append(workflow_entry)
    
    return yaml.dump(config, default_flow_style=False, sort_keys=False)

def generate_commands():
    """Generate the common commands section."""
    return {
        'setup-moon': {
            'description': 'Install Moon and Proto with caching',
            'parameters': {
                'moon-version': {
                    'type': 'string',
                    'default': '1.39.3'
                },
                'proto-version': {
                    'type': 'string',
                    'default': '0.51.4'
                },
                'crate-name': {
                    'type': 'string',
                    'default': ''
                }
            },
            'steps': [
                'checkout',
                {
                    'restore_cache': {
                        'keys': [
                            'moon-tools-v1-{{ arch }}-<< parameters.moon-version >>-<< parameters.proto-version >>-{{ checksum ".prototools" }}',
                            'moon-tools-v1-{{ arch }}-<< parameters.moon-version >>-<< parameters.proto-version >>-',
                            'moon-tools-v1-{{ arch }}-'
                        ]
                    }
                },
                {
                    'run': {
                        'name': 'Install Proto',
                        'command': '''if [ ! -f ~/.proto/bin/proto ]; then
  curl -fsSL https://moonrepo.dev/install/proto.sh | bash -s -- --version << parameters.proto-version >>
  echo 'export PATH="$HOME/.proto/bin:$PATH"' >> $BASH_ENV
fi'''
                    }
                },
                {
                    'run': {
                        'name': 'Install Moon',
                        'command': '''export PATH="$HOME/.proto/bin:$PATH"
if [ ! -f ~/.proto/bin/moon ]; then
  proto install moon << parameters.moon-version >>
fi'''
                    }
                },
                {
                    'run': {
                        'name': 'Setup Rust toolchain',
                        'command': '''export PATH="$HOME/.proto/bin:$PATH"
proto install rust
proto use rust
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> $BASH_ENV

# Add essential components
ACTIVE_TOOLCHAIN=$(rustup show active-toolchain | cut -d' ' -f1)
echo "Active toolchain: $ACTIVE_TOOLCHAIN"
rustup target add --toolchain "$ACTIVE_TOOLCHAIN" x86_64-unknown-linux-gnu'''
                    }
                },
                {
                    'restore_cache': {
                        'keys': [
                            'cargo-registry-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/guardy/Cargo.lock" }}-{{ checksum "crates/supercli/Cargo.lock" }}',
                            'cargo-registry-v1-{{ arch }}-{{ checksum ".prototools" }}-',
                            'cargo-registry-v1-{{ arch }}-'
                        ]
                    }
                },
                {
                    'restore_cache': {
                        'keys': [
                            'cargo-tools-v1-{{ arch }}-{{ checksum ".prototools" }}',
                            'cargo-tools-v1-{{ arch }}-'
                        ]
                    }
                },
                {
                    'run': {
                        'name': 'Install Rust tools',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"

# Check if tools are already installed
if ! cargo audit --version &> /dev/null; then
  cargo install cargo-audit
fi
if ! cargo deny --version &> /dev/null; then
  cargo install cargo-deny  
fi
if ! cargo outdated --version &> /dev/null; then
  cargo install cargo-outdated
fi
if ! cargo llvm-cov --version &> /dev/null; then
  cargo install cargo-llvm-cov
fi'''
                    }
                },
                {
                    'when': {
                        'condition': {
                            'not': {
                                'equal': ['', '<< parameters.crate-name >>']
                            }
                        },
                        'steps': [
                            {
                                'restore_cache': {
                                    'keys': [
                                        'cargo-target-<< parameters.crate-name >>-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/<< parameters.crate-name >>/Cargo.lock" }}-{{ checksum "crates/<< parameters.crate-name >>/Cargo.toml" }}',
                                        'cargo-target-<< parameters.crate-name >>-v1-{{ arch }}-{{ checksum ".prototools" }}-'
                                    ]
                                }
                            }
                        ]
                    }
                },
                {
                    'restore_cache': {
                        'keys': [
                            'moon-workspace-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/**/Cargo.lock" }}-{{ checksum "**/Cargo.toml" }}',
                            'moon-workspace-v1-{{ arch }}-{{ checksum ".prototools" }}-'
                        ]
                    }
                },
                {
                    'run': {
                        'name': 'Install git-crypt',
                        'command': '''sudo apt-get update
sudo apt-get install -y git-crypt'''
                    }
                },
                {
                    'run': {
                        'name': 'Unlock git-crypt files',
                        'command': '''if [ -n "$GIT_CRYPT_KEY" ]; then
  echo "$GIT_CRYPT_KEY" | base64 -d > git-crypt-key
  git-crypt unlock git-crypt-key
  rm git-crypt-key
  echo "Git-crypt files unlocked successfully"
else
  echo "No GIT_CRYPT_KEY environment variable, skipping unlock"
fi'''
                    }
                },
                {
                    'run': {
                        'name': 'Verify installations',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon --version
proto --version
cargo --version
cargo audit --version
cargo deny --version
cargo outdated --version
cargo llvm-cov --version
git-crypt --version'''
                    }
                },
                {
                    'save_cache': {
                        'key': 'moon-tools-v1-{{ arch }}-<< parameters.moon-version >>-<< parameters.proto-version >>-{{ checksum ".prototools" }}',
                        'paths': [
                            '~/.proto',
                            '~/.moon'
                        ]
                    }
                },
                {
                    'save_cache': {
                        'key': 'cargo-registry-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/**/Cargo.lock" }}',
                        'paths': [
                            '~/.cargo/registry/index/',
                            '~/.cargo/registry/cache/',
                            '~/.cargo/git/db/'
                        ]
                    }
                },
                {
                    'save_cache': {
                        'key': 'cargo-tools-v1-{{ arch }}-{{ checksum ".prototools" }}',
                        'paths': [
                            '~/.cargo/bin'
                        ]
                    }
                },
                {
                    'save_cache': {
                        'key': 'moon-workspace-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/**/Cargo.lock" }}-{{ checksum "**/Cargo.toml" }}',
                        'paths': [
                            '.moon/cache'
                        ]
                    }
                }
            ]
        }
    }

def generate_base_jobs():
    """Generate the base job definitions that will be used with parameters."""
    return {
        'build': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                {
                    'setup-moon': {
                        'crate-name': '<< parameters.crate >>'
                    }
                },
                {
                    'run': {
                        'name': 'Build << parameters.crate >> (release)',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:build-release'''
                    }
                },
                {
                    'save_cache': {
                        'key': 'cargo-target-<< parameters.crate >>-v1-{{ arch }}-{{ checksum ".prototools" }}-{{ checksum "crates/<< parameters.crate >>/Cargo.lock" }}-{{ checksum "crates/<< parameters.crate >>/Cargo.toml" }}',
                        'paths': [
                            'crates/<< parameters.crate >>/target/'
                        ]
                    }
                }
            ]
        },
        'test': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                {
                    'setup-moon': {
                        'crate-name': '<< parameters.crate >>'
                    }
                },
                {
                    'run': {
                        'name': 'Run tests for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:test'''
                    }
                }
            ]
        },
        'quality': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                'setup-moon',
                {
                    'run': {
                        'name': 'Check formatting for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:format-check'''
                    }
                },
                {
                    'run': {
                        'name': 'Run linting for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:lint'''
                    }
                },
                {
                    'run': {
                        'name': 'Check outdated dependencies for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:outdated'''
                    }
                }
            ]
        },
        'security': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                'setup-moon',
                {
                    'run': {
                        'name': 'Run security audit for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:security-audit'''
                    }
                }
            ]
        },
        'compliance': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                'setup-moon',
                {
                    'run': {
                        'name': 'Run compliance checks for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:deny'''
                    }
                }
            ]
        },
        'coverage': {
            'executor': 'rust-executor',
            'parameters': {
                'crate': {
                    'type': 'string'
                }
            },
            'steps': [
                {
                    'setup-moon': {
                        'crate-name': '<< parameters.crate >>'
                    }
                },
                {
                    'run': {
                        'name': 'Generate coverage report for << parameters.crate >>',
                        'command': '''export PATH="$HOME/.proto/bin:$HOME/.cargo/bin:$PATH"
moon run << parameters.crate >>:coverage'''
                    }
                },
                {
                    'run': {
                        'name': 'Upload coverage to Codecov',
                        'command': '''if [ -n "$CODECOV_TOKEN" ]; then
  curl -Os https://uploader.codecov.io/latest/linux/codecov
  chmod +x codecov
  ./codecov -f ./cobertura.xml -F << parameters.crate >> -t "$CODECOV_TOKEN"
else
  echo "CODECOV_TOKEN not set, skipping upload"
fi'''
                    }
                }
            ]
        }
    }

if __name__ == '__main__':
    if len(sys.argv) < 2:
        print("Usage: generate-config.py '<affected_crates_json>'")
        sys.exit(1)
    
    affected_crates = sys.argv[1]
    config_yaml = generate_config(affected_crates)
    print(config_yaml)