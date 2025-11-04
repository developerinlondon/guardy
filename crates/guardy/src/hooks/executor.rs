use std::{process::Command, sync::Arc};

use anyhow::{Context, Result, anyhow};

use super::{
    cache::{HookFileCache, get_cached_git_repo},
    file_discovery::FileDiscoveryMethod,
    filters::{FilterParams, apply_file_filters},
};
use crate::{
    cli::output,
    config::hooks::{HookCommand, HookDefinition, HookScript},
    git::GitRepo,
    hooks::conditions,
    scan::Scanner,
};

#[derive(Default)]
pub struct HookExecutor;

impl HookExecutor {
    pub fn new() -> Self {
        Self
    }

    pub async fn execute(&self, hook_name: &str, args: &[String]) -> Result<()> {
        let total_start = std::time::Instant::now();
        tracing::trace!("🚀 Hook execution starting: {}", hook_name);

        use crate::config::CONFIG;

        // Access hooks config directly from CONFIG
        let config_start = std::time::Instant::now();
        let hooks_config = &CONFIG.hooks;
        tracing::trace!("⚡ Config access time: {:?}", config_start.elapsed());

        // TRACE: Check if config is being loaded
        tracing::trace!(
            "Hooks config loaded: skip_all={}, parallel={}",
            hooks_config.skip_all,
            hooks_config.parallel
        );
        tracing::trace!(
            "Pre-commit commands: {}",
            hooks_config.pre_commit.commands.len()
        );

        // Check global skip
        if hooks_config.skip_all {
            output::info!("All hooks are skipped (skip_all=true)");
            return Ok(());
        }

        // Get the specific hook config based on hook name
        let hook = match hook_name {
            "pre-commit" => &hooks_config.pre_commit,
            "commit-msg" => &hooks_config.commit_msg,
            "post-checkout" => &hooks_config.post_checkout,
            "pre-push" => &hooks_config.pre_push,
            "post-commit" => &hooks_config.post_commit,
            "post-merge" => &hooks_config.post_merge,
            _ => return Err(anyhow!("Hook '{}' not found in configuration", hook_name)),
        };

        if hook.skip {
            output::info!(&format!("Hook '{hook_name}' is skipped"));
            return Ok(());
        }

        output::info!(&format!("Executing {hook_name} hook..."));

        // TRACE: Print hook configuration
        tracing::trace!(
            "Hook configuration: commands={}, scripts={}",
            hook.commands.len(),
            hook.scripts.len()
        );
        for (name, cmd) in &hook.commands {
            tracing::trace!("Command '{}': run='{}'", name, cmd.run);
        }

        // OPTIMIZATION: Use cached git repo and create lazy file cache
        let file_cache_start = std::time::Instant::now();
        let repo = get_cached_git_repo()?;
        let file_cache = Arc::new(HookFileCache::new(repo, hook_name));

        // Start parallel git precomputation (like lefthook) - now starts even earlier!
        file_cache.precompute();

        tracing::trace!(
            "⚡ File cache initialization time: {:?}",
            file_cache_start.elapsed()
        );

        // Collect all commands and scripts with their priorities
        let collect_start = std::time::Instant::now();
        let mut executables = self.collect_executables(hook, hook_name, args, &file_cache)?;
        tracing::trace!(
            "⚡ Executable collection time: {:?}",
            collect_start.elapsed()
        );

        // TRACE: Print collected executables
        tracing::trace!("Collected {} executables", executables.len());
        for exec in &executables {
            tracing::trace!(
                "Executable: name='{}', type={:?}, priority={}",
                exec.name,
                exec.exec_type,
                exec.priority
            );
        }

        // Sort by priority (lower numbers run first)
        let sort_start = std::time::Instant::now();
        executables.sort_by_key(|e| e.priority);
        tracing::trace!("⚡ Sort time: {:?}", sort_start.elapsed());

        // Group by priority for parallel execution within priority groups
        let group_start = std::time::Instant::now();
        let mut priority_groups: Vec<Vec<Executable>> = Vec::new();
        let mut current_priority = None;

        for exec in executables {
            if current_priority != Some(exec.priority) {
                priority_groups.push(Vec::new());
                current_priority = Some(exec.priority);
            }
            if let Some(group) = priority_groups.last_mut() {
                group.push(exec);
            }
        }
        tracing::trace!("⚡ Grouping time: {:?}", group_start.elapsed());

        // Execute each priority group
        let execution_start = std::time::Instant::now();
        for (group_idx, group) in priority_groups.iter().enumerate() {
            if group.is_empty() {
                continue;
            }

            let group_exec_start = std::time::Instant::now();
            // Use hook-level or global parallel setting
            let parallel = hook.parallel || hooks_config.parallel;

            let max_concurrent = if parallel && group.len() > 1 {
                std::cmp::min(group.len(), system_profile::SYSTEM.recommended_cpu_workers)
            } else {
                1 // Sequential execution = parallel with concurrency 1
            };

            tracing::trace!(
                "🔀 Executing group {} with max {} concurrent ({} commands)",
                group_idx,
                max_concurrent,
                group.len()
            );
            self.execute_group(
                group.clone(),
                hook_name,
                &file_cache,
                max_concurrent,
                group_idx,
            )
            .await?;
            tracing::trace!(
                "⚡ Group {} execution time: {:?}",
                group_idx,
                group_exec_start.elapsed()
            );
        }
        tracing::trace!("⚡ Total execution time: {:?}", execution_start.elapsed());

        output::success!("Hook execution completed!");
        tracing::trace!("🏁 Total hook time: {:?}", total_start.elapsed());
        Ok(())
    }

    fn collect_executables(
        &self,
        hook: &HookDefinition,
        hook_name: &str,
        args: &[String],
        file_cache: &Arc<HookFileCache>,
    ) -> Result<Vec<Executable>> {
        let mut executables = Vec::new();

        // Create a single ConditionEvaluator with the cached repo for efficiency
        let evaluator = conditions::ConditionEvaluator::with_repo(file_cache.repo.clone());

        // Collect builtin commands from the builtin field
        for (idx, builtin_name) in hook.builtin.iter().enumerate() {
            executables.push(Executable {
                name: builtin_name.clone(),
                exec_type: ExecutableType::Builtin(builtin_name.clone()),
                priority: -(idx as i32) - 100, // Negative priority so builtins run before other commands
                command: None,
                script: None,
                hook_name: hook_name.to_string(),
                args: args.to_vec(),
                file_cache: file_cache.clone(),
            });
        }

        // Collect commands
        for (name, cmd) in &hook.commands {
            // Check skip/only conditions
            if conditions::should_skip(&cmd.skip, &cmd.only, &evaluator)? {
                output::info!(&format!("Skipping command '{name}' due to conditions"));
                continue;
            }

            // Handle builtin commands
            if cmd.run.starts_with("guardy_builtin:") {
                let builtin = cmd.run.strip_prefix("guardy_builtin:").unwrap();
                executables.push(Executable {
                    name: name.clone(),
                    exec_type: ExecutableType::Builtin(builtin.to_string()),
                    priority: cmd.priority,
                    command: Some(cmd.clone()),
                    script: None,
                    hook_name: hook_name.to_string(),
                    args: args.to_vec(),
                    file_cache: file_cache.clone(),
                });
            } else {
                executables.push(Executable {
                    name: name.clone(),
                    exec_type: ExecutableType::Command,
                    priority: cmd.priority,
                    command: Some(cmd.clone()),
                    script: None,
                    hook_name: hook_name.to_string(),
                    args: args.to_vec(),
                    file_cache: file_cache.clone(),
                });
            }
        }

        // Collect scripts
        for (name, script) in &hook.scripts {
            executables.push(Executable {
                name: name.clone(),
                exec_type: ExecutableType::Script,
                priority: 0, // Scripts don't have explicit priority, use default
                command: None,
                script: Some(script.clone()),
                hook_name: hook_name.to_string(),
                args: args.to_vec(),
                file_cache: file_cache.clone(),
            });
        }

        Ok(executables)
    }

    /// Execute a single executable with precomputed files for efficiency
    async fn run(exec: &Executable, precomputed_files: &PrecomputedFiles) -> Result<()> {
        let start = std::time::Instant::now();
        tracing::trace!(
            "▶️ Executing: {} ({})",
            exec.name,
            match &exec.exec_type {
                ExecutableType::Builtin(_) => "builtin",
                ExecutableType::Command => "command",
                ExecutableType::Script => "script",
            }
        );

        let result = match &exec.exec_type {
            ExecutableType::Builtin(builtin) => {
                HookExecutor::run_builtin(builtin, &exec.hook_name, &exec.args).await
            }
            ExecutableType::Command => {
                let cmd = exec
                    .command
                    .as_ref()
                    .ok_or_else(|| anyhow!("Missing command"))?;
                HookExecutor::run_command(cmd, &exec.hook_name, &exec.file_cache, precomputed_files)
                    .await
            }
            ExecutableType::Script => {
                let script = exec
                    .script
                    .as_ref()
                    .ok_or_else(|| anyhow!("Missing script"))?;
                HookExecutor::run_script(&exec.name, script, &exec.hook_name, precomputed_files)
                    .await
            }
        };

        tracing::trace!("⚡ Executable '{}' time: {:?}", exec.name, start.elapsed());
        result
    }

    async fn execute_group(
        &self,
        group: Vec<Executable>,
        hook_name: &str,
        file_cache: &Arc<HookFileCache>,
        max_concurrent: usize,
        group_idx: usize,
    ) -> Result<()> {
        use tokio::sync::Mutex;

        // Analyze what file types are actually needed by commands in this group
        let precompute_start = std::time::Instant::now();
        let mut needs_staged_files = false;
        let mut needs_all_files = false;
        let mut needs_push_files = false;

        for exec in &group {
            if let Some(cmd) = &exec.command {
                if cmd.run.contains("{staged_files}") {
                    needs_staged_files = true;
                }
                if cmd.run.contains("{all_files}") {
                    needs_all_files = true;
                }
                if cmd.run.contains("{push_files}") {
                    needs_push_files = true;
                }
            }
        }

        // Pre-compute only the file lists that are actually used
        let mut precomputed_files = PrecomputedFiles::default();

        if needs_staged_files {
            let staged_files: Vec<String> = file_cache
                .get_staged_files()
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            precomputed_files.staged_files = Some(staged_files.into());
            tracing::trace!("Pre-computed staged_files for group {}", group_idx);
        }

        if needs_all_files {
            let all_files: Vec<String> = file_cache
                .get_all_files()
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            precomputed_files.all_files = Some(all_files.into());
            tracing::trace!("Pre-computed all_files for group {}", group_idx);
        }

        if needs_push_files {
            let push_files: Vec<String> = file_cache
                .get_push_files()
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            precomputed_files.push_files = Some(push_files.into());
            tracing::trace!("Pre-computed push_files for group {}", group_idx);
        }

        tracing::trace!(
            "⚡ File precomputation time: {:?}",
            precompute_start.elapsed()
        );

        output::info!(&format!(
            "Running {} {} commands with max {max_concurrent} concurrent",
            group.len(),
            hook_name
        ));

        let errors = Arc::new(Mutex::new(Vec::new()));
        let semaphore = Arc::new(tokio::sync::Semaphore::new(max_concurrent));
        let precomputed_files = Arc::new(precomputed_files);
        let mut handles = Vec::new();

        for exec in group {
            let errors = errors.clone();
            let precomputed_files = precomputed_files.clone();
            let permit = semaphore.clone().acquire_owned().await?;

            let handle = tokio::spawn(async move {
                let result = HookExecutor::run(&exec, &precomputed_files).await;
                drop(permit);
                if let Err(e) = result {
                    let mut errs = errors.lock().await;
                    errs.push(e);
                }
            });

            handles.push(handle);
        }

        // Wait for all tasks to complete
        for handle in handles {
            handle.await?;
        }

        // Check if there were any errors
        let errs = errors.lock().await;
        if !errs.is_empty() {
            let error_msg = errs
                .iter()
                .map(|e| e.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            return Err(anyhow!("Parallel execution failed:\n{}", error_msg));
        }

        Ok(())
    }

    async fn run_script(
        name: &str,
        script: &HookScript,
        hook_name: &str,
        precomputed_files: &PrecomputedFiles,
    ) -> Result<()> {
        output::info!(&format!("Running script: {name}"));

        // Build script path
        let script_path = format!(".guardy/scripts/{hook_name}/{name}");

        if !std::path::Path::new(&script_path).exists() {
            return Err(anyhow!("Script file not found: {}", script_path));
        }

        // Build command based on runner
        let mut command = Command::new(&script.runner);
        command.arg(&script_path);

        // Add environment variables with placeholder substitution
        for (key, value) in &script.env {
            // For scripts, we don't have filtered_files, so use all available files
            let files = precomputed_files
                .staged_files
                .as_ref()
                .or(precomputed_files.all_files.as_ref())
                .map(|f| f.as_ref())
                .unwrap_or(&[]);
            let substituted_value =
                HookExecutor::substitute_placeholders(value, precomputed_files, files, hook_name)?;
            command.env(key, substituted_value);
        }

        let output = command.output()?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            output::error!(&format!("✗ Script '{name}' failed"));
            return Err(anyhow!("Script failed: {}", stderr));
        }

        output::success!(&format!("✓ Script '{name}' completed"));
        Ok(())
    }

    async fn run_builtin(builtin: &str, hook_name: &str, args: &[String]) -> Result<()> {
        match builtin {
            "scan_secrets" => {
                if hook_name != "pre-commit" {
                    return Ok(());
                }
                HookExecutor::scan_secrets().await
            }
            "validate_commit_msg" => {
                if hook_name != "commit-msg" || args.is_empty() {
                    return Ok(());
                }
                HookExecutor::validate_commit_msg(&args[0]).await
            }
            unknown => {
                output::warning!(&format!("Unknown builtin command: {unknown}"));
                Ok(())
            }
        }
    }

    async fn scan_secrets() -> Result<()> {
        output::info!("Scanning for secrets...");

        let repo = GitRepo::discover()?;
        let staged_files = repo.get_staged_files()?;

        if staged_files.is_empty() {
            output::info!("No staged files to check");
            return Ok(());
        }

        let scanner = Scanner::new()?;
        let stats = scanner.scan(&staged_files)?;

        if stats.total_matches > 0 {
            output::error!(&format!(
                "❌ Found {} secrets in staged files",
                stats.total_matches
            ));

            // With streaming output, matches are already displayed during scan
            output::info!("See above for detailed match information.");

            println!("\nCommit aborted. Remove secrets before committing.");
            return Err(anyhow!("Secrets detected in staged files"));
        }

        output::success!(&format!(
            "✅ Scanned {} files - no secrets found",
            stats.files_scanned
        ));
        Ok(())
    }

    async fn validate_commit_msg(commit_file: &str) -> Result<()> {
        output::info!("Validating commit message format...");

        let commit_msg =
            std::fs::read_to_string(commit_file).context("Failed to read commit message file")?;

        // Remove comments and trailing whitespace
        let commit_msg = commit_msg
            .lines()
            .filter(|line| !line.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string();

        if commit_msg.is_empty() {
            return Err(anyhow!("Empty commit message"));
        }

        // Use git-conventional to parse and validate
        match git_conventional::Commit::parse(&commit_msg) {
            Ok(commit) => {
                let scope_str = commit.scope().map(|s| s.as_str()).unwrap_or("no scope");

                output::success!(&format!(
                    "✅ Valid conventional commit: {} ({})",
                    commit.type_(),
                    scope_str
                ));

                // Optional: Add custom validation rules
                if commit.type_() == git_conventional::Type::FEAT && commit.scope().is_none() {
                    output::warning!("Consider adding a scope to feat commits");
                }

                Ok(())
            }
            Err(e) => {
                output::error!(&format!("❌ Invalid conventional commit format: {e}"));
                output::info!("Expected format: <type>(<scope>): <description>");
                output::info!("Examples:");
                output::info!("  feat(auth): add login functionality");
                output::info!("  fix(ui): correct button alignment");
                output::info!("  docs: update README");
                Err(anyhow!(
                    "Commit message does not follow conventional commits format"
                ))
            }
        }
    }

    /// Execute command using precomputed files to avoid redundant operations
    async fn run_command(
        cmd: &HookCommand,
        hook_name: &str,
        _file_cache: &Arc<HookFileCache>,
        precomputed_files: &PrecomputedFiles,
    ) -> Result<()> {
        let cmd_start = std::time::Instant::now();

        let description = if !cmd.description.is_empty() {
            cmd.description.clone()
        } else {
            cmd.run.clone()
        };

        output::info!(&description);

        // Determine file discovery method and use precomputed files when available
        let discovery_method = FileDiscoveryMethod::from_hook_command(cmd, hook_name);

        if discovery_method.should_skip() {
            output::warning!("(skip) no files for inspection");
            return Ok(());
        }

        let files: Option<Arc<[String]>> = if discovery_method.needs_files() {
            // Use precomputed files when available (cheap Arc clone)
            match discovery_method {
                FileDiscoveryMethod::StagedFiles => precomputed_files.staged_files.clone(),
                FileDiscoveryMethod::AllFiles => precomputed_files.all_files.clone(),
                FileDiscoveryMethod::PushFiles => precomputed_files
                    .push_files
                    .clone()
                    .or_else(|| precomputed_files.staged_files.clone()),
                FileDiscoveryMethod::CustomCommand(files_cmd) => {
                    tracing::trace!("Executing custom files command: {}", files_cmd);
                    let custom_files = HookExecutor::get_files_from_command(&files_cmd)?;
                    Some(custom_files.into())
                }
                _ => None,
            }
        } else {
            None
        };

        // Apply command-specific filters to get the {files} placeholder content
        let filtered_files = if let Some(arc_files) = files {
            tracing::trace!("Using {} precomputed files", arc_files.len());

            // Apply filters (still needed per command) - Arc<[String]> derefs to &[String]
            let filter_params = FilterParams {
                glob: &cmd.glob,
                exclude: &cmd.exclude,
                root: cmd.root.as_deref(),
                file_types: &cmd.file_types,
            };

            let filtered = apply_file_filters(&arc_files, filter_params)?;
            tracing::trace!("After filtering: {} files", filtered.len());
            filtered
        } else {
            Vec::new()
        };

        // Build command with file substitution
        let subst_start = std::time::Instant::now();
        let command_str = HookExecutor::substitute_placeholders(
            &cmd.run,
            precomputed_files,
            &filtered_files,
            hook_name,
        )?;
        tracing::trace!(
            "⚡ Placeholder substitution time: {:?}",
            subst_start.elapsed()
        );

        // Execute the command
        tracing::trace!("🔧 Executing command: {}", command_str);
        let exec_start = std::time::Instant::now();
        let mut command = Command::new("sh");
        command.arg("-c").arg(&command_str);

        // Set working directory if root is specified
        if let Some(root_dir) = &cmd.root {
            command.current_dir(root_dir);
            tracing::trace!("Setting working directory to: {}", root_dir);
        }

        // Set environment variables with placeholder substitution
        for (key, value) in &cmd.env {
            let substituted_value = HookExecutor::substitute_placeholders(
                value,
                precomputed_files,
                &filtered_files,
                hook_name,
            )?;
            command.env(key, substituted_value);
        }

        let output = command.output()?;
        tracing::trace!("⚡ Command execution time: {:?}", exec_start.elapsed());

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if !stdout.trim().is_empty() {
                println!("{}", stdout.trim());
            }
            output::success!(&format!("✓ {description}"));
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            output::error!(&format!("✗ {description}"));
            if !stderr.trim().is_empty() {
                eprintln!("{}", stderr.trim());
            }
            return Err(anyhow!("Command failed with exit code: {}", output.status));
        }

        tracing::trace!("⚡ Total command time: {:?}", cmd_start.elapsed());
        Ok(())
    }

    /// Substitute placeholders using precomputed files (optimized for parallel execution)
    fn substitute_placeholders(
        command: &str,
        precomputed_files: &PrecomputedFiles,
        filtered_files: &[String],
        hook_name: &str,
    ) -> Result<String> {
        let mut result = command.to_string();

        // Substitute {files} placeholder - use filtered files (command-specific)
        if result.contains("{files}") {
            let files_str = filtered_files.join(" ");
            result = result.replace("{files}", &files_str);
        }

        // Substitute {staged_files} placeholder - use precomputed (group-wide)
        if result.contains("{staged_files}")
            && let Some(staged_files) = &precomputed_files.staged_files
        {
            let files_str = staged_files.join(" ");
            result = result.replace("{staged_files}", &files_str);
        }

        // Substitute {all_files} placeholder
        if result.contains("{all_files}")
            && let Some(all_files) = &precomputed_files.all_files
        {
            let files_str = all_files.join(" ");
            result = result.replace("{all_files}", &files_str);
        }

        // Substitute {push_files} placeholder
        if result.contains("{push_files}")
            && hook_name == "pre-push"
            && let Some(push_files) = &precomputed_files.push_files
        {
            let files_str = push_files.join(" ");
            result = result.replace("{push_files}", &files_str);
        }

        // Substitute {0}, {1}, etc. for hook arguments
        if (result.contains("{0}") || result.contains("{1}")) && hook_name == "commit-msg" {
            result = result.replace("{0}", "");
            result = result.replace("{1}", "");
        }

        Ok(result)
    }

    /// Execute a custom files command and return the list of files
    fn get_files_from_command(files_cmd: &str) -> Result<Vec<String>> {
        tracing::trace!("Executing files command: {}", files_cmd);

        let output = if cfg!(target_os = "windows") {
            Command::new("cmd")
                .args(["/C", files_cmd])
                .output()
                .with_context(|| format!("Failed to execute files command: {files_cmd}"))?
        } else {
            Command::new("sh")
                .args(["-c", files_cmd])
                .output()
                .with_context(|| format!("Failed to execute files command: {files_cmd}"))?
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!("Files command failed: {}", stderr));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let files: Vec<String> = stdout
            .lines()
            .map(|line| line.trim().to_string())
            .filter(|line| !line.is_empty())
            .collect();

        tracing::trace!("Files command returned {} files", files.len());
        Ok(files)
    }
}

// Optimized file storage for group-level precomputation
// Arc<[String]> is more efficient than Arc<Vec<String>> (no capacity field)
#[derive(Default)]
struct PrecomputedFiles {
    staged_files: Option<Arc<[String]>>,
    all_files: Option<Arc<[String]>>,
    push_files: Option<Arc<[String]>>,
}

// Structures for organizing executables
#[derive(Clone)]
struct Executable {
    name: String,
    exec_type: ExecutableType,
    priority: i32,
    command: Option<HookCommand>,
    script: Option<HookScript>,
    hook_name: String,
    args: Vec<String>,
    file_cache: Arc<HookFileCache>,
}

#[derive(Clone, Debug)]
enum ExecutableType {
    Builtin(String),
    Command,
    Script,
}
