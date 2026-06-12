use std::fs;

use zed_extension_api::{
    self as zed, Architecture, Command, DownloadedFileType, GithubReleaseOptions,
    LanguageServerId, Os, Result, Worktree, current_platform, download_file,
    latest_github_release, make_file_executable, set_language_server_installation_status,
    settings::LspSettings,
};

/// GitHub repository that publishes the prebuilt `tablegen-lsp` server binaries.
const SERVER_REPO: &str = "arata-nvm/tablegen-lsp";

/// Binary names we look for on `$PATH` before falling back to a download.
/// The release asset is `tablegen-lsp-*`; the binary built from source is `lsp`.
const PATH_BINARY_NAMES: &[&str] = &["tablegen-lsp", "lsp"];

struct TableGenExtension {
    /// Cached path to the downloaded server binary, so we don't re-resolve the
    /// GitHub release on every `language_server_command` call.
    cached_binary_path: Option<String>,
}

impl TableGenExtension {
    /// Resolves the server binary, preferring (1) an explicit path in the user's
    /// LSP settings, (2) a binary on `$PATH`, and finally (3) a download from the
    /// project's GitHub releases.
    fn language_server_binary_path(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<String> {
        // (1) Explicit override via Zed settings: lsp."tablegen-lsp".binary.path
        if let Ok(lsp_settings) = LspSettings::for_worktree("tablegen-lsp", worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(path) = binary.path {
                    return Ok(path);
                }
            }
        }

        // (2) A binary already available on the user's PATH.
        for name in PATH_BINARY_NAMES {
            if let Some(path) = worktree.which(name) {
                return Ok(path);
            }
        }

        // A previously downloaded binary that still exists on disk.
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(path.clone());
            }
        }

        // (3) Download the matching prebuilt binary from GitHub releases.
        self.download_server_binary(language_server_id)
    }

    fn download_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
    ) -> Result<String> {
        set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = latest_github_release(
            SERVER_REPO,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;

        let (platform, arch) = current_platform();
        let triple = target_triple(platform, arch)?;
        let suffix = if platform == Os::Windows { ".exe" } else { "" };
        let asset_name = format!("tablegen-lsp-{}-{}{}", release.version, triple, suffix);

        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| {
                format!(
                    "no release asset named `{asset_name}` found in {SERVER_REPO} {}",
                    release.version
                )
            })?;

        // Store each version in its own directory; presence means it's installed.
        let version_dir = format!("tablegen-lsp-{}", release.version);
        let binary_path = format!("{version_dir}/tablegen-lsp{suffix}");

        if !fs::metadata(&binary_path).is_ok_and(|stat| stat.is_file()) {
            set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            fs::create_dir_all(&version_dir)
                .map_err(|err| format!("failed to create directory `{version_dir}`: {err}"))?;

            download_file(
                &asset.download_url,
                &binary_path,
                DownloadedFileType::Uncompressed,
            )?;
            make_file_executable(&binary_path)?;

            // Drop older versions to avoid unbounded growth in the work dir.
            if let Ok(entries) = fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if name.starts_with("tablegen-lsp-") && name != version_dir {
                        let _ = fs::remove_dir_all(entry.path());
                    }
                }
            }
        }

        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }
}

/// Maps Zed's platform tuple onto a `tablegen-lsp` release target triple.
fn target_triple(platform: Os, arch: Architecture) -> Result<&'static str> {
    let triple = match (platform, arch) {
        (Os::Linux, Architecture::X8664) => "x86_64-unknown-linux-gnu",
        (Os::Linux, Architecture::Aarch64) => "aarch64-unknown-linux-gnu",
        (Os::Mac, Architecture::Aarch64) => "aarch64-apple-darwin",
        (Os::Windows, Architecture::X8664) => "x86_64-pc-windows-msvc",
        (Os::Windows, Architecture::Aarch64) => "aarch64-pc-windows-msvc",
        // No x86_64 macOS release is published, and 32-bit x86 is unsupported.
        (Os::Mac, Architecture::X8664 | Architecture::X86) | (_, Architecture::X86) => {
            return Err(
                "tablegen-lsp does not publish a prebuilt binary for this platform; \
                 build it from source and set lsp.\"tablegen-lsp\".binary.path"
                    .to_string(),
            );
        }
    };
    Ok(triple)
}

impl zed::Extension for TableGenExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let path = self.language_server_binary_path(language_server_id, worktree)?;

        // Allow extra args / env from settings (e.g. RUST_LOG for server tracing).
        let (mut args, mut env) = (Vec::new(), Vec::new());
        if let Ok(lsp_settings) = LspSettings::for_worktree("tablegen-lsp", worktree) {
            if let Some(binary) = lsp_settings.binary {
                if let Some(arguments) = binary.arguments {
                    args = arguments;
                }
                if let Some(vars) = binary.env {
                    env = vars.into_iter().collect();
                }
            }
        }

        Ok(Command {
            command: path,
            args,
            env,
        })
    }

    fn language_server_initialization_options(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        // Pass through the user's `initialization_options` verbatim. The server
        // understands `includePath` (array) and `defaultSourceRootPath` (string).
        let options = LspSettings::for_worktree("tablegen-lsp", worktree)
            .ok()
            .and_then(|settings| settings.initialization_options);
        Ok(options)
    }
}

zed::register_extension!(TableGenExtension);
