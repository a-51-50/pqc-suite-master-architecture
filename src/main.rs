use anyhow::{Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Parser)]
#[command(
    name = "pqc-suite-doctor",
    version,
    about = "Conformance checker for the three independent PQC projects"
)]
struct Cli {
    /// Directory containing the three project folders. Defaults to the parent
    /// of this master-architecture folder.
    #[arg(long, default_value = "..")]
    root: PathBuf,

    /// Explicit signer project directory (overrides discovery).
    #[arg(long)]
    signer: Option<PathBuf>,

    /// Explicit proxy project directory (overrides discovery).
    #[arg(long)]
    proxy: Option<PathBuf>,

    /// Run cargo test in both code projects.
    #[arg(long)]
    run_tests: bool,

    /// Include the slow SLH-DSA feature test when --run-tests is used.
    #[arg(long)]
    slow: bool,

    /// Emit JSON instead of a human-readable table.
    #[arg(long)]
    json: bool,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    package: Package,
}

#[derive(Debug, Deserialize)]
struct Package {
    name: String,
    version: String,
}

#[derive(Debug, Clone, Serialize)]
struct Check {
    name: String,
    status: &'static str,
    detail: String,
}

#[derive(Debug, Serialize)]
struct Report {
    all_pass: bool,
    signer: Option<PathBuf>,
    proxy: Option<PathBuf>,
    checks: Vec<Check>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let report = inspect(&cli)?;
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for check in &report.checks {
            println!("[{}] {}: {}", check.status, check.name, check.detail);
        }
        println!(
            "\n{} ({} checks)",
            if report.all_pass { "PASS" } else { "FAIL" },
            report.checks.len()
        );
    }
    if report.all_pass {
        Ok(())
    } else {
        std::process::exit(1);
    }
}

fn inspect(cli: &Cli) -> Result<Report> {
    let root = fs::canonicalize(&cli.root)
        .with_context(|| format!("could not resolve root {}", cli.root.display()))?;
    let master = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut manifests = BTreeMap::new();
    find_manifests(&root, 0, &mut manifests)?;

    let signer = cli
        .signer
        .clone()
        .map(normalize_project_dir)
        .transpose()?
        .or_else(|| manifests.get("pqc-dkg-signer").cloned());
    let proxy = cli
        .proxy
        .clone()
        .map(normalize_project_dir)
        .transpose()?
        .or_else(|| manifests.get("pqc-tls-proxy-connector").cloned());

    let mut checks = Vec::new();

    check_master_docs(&master, &mut checks);
    match &signer {
        Some(dir) => check_signer(dir, &mut checks),
        None => checks.push(fail(
            "signer.project",
            "pqc-dkg-signer was not found under the suite root",
        )),
    }
    match &proxy {
        Some(dir) => check_proxy(dir, &mut checks),
        None => checks.push(fail(
            "proxy.project",
            "pqc-tls-proxy-connector was not found under the suite root",
        )),
    }

    if let (Some(signer), Some(proxy)) = (&signer, &proxy) {
        check_separation(signer, proxy, &mut checks);
        if cli.run_tests {
            check_tests(signer, "signer", cli.slow, &mut checks);
            check_tests(proxy, "proxy", false, &mut checks);
        }
    }

    let all_pass = checks.iter().all(|check| check.status != "FAIL");
    Ok(Report {
        all_pass,
        signer,
        proxy,
        checks,
    })
}

fn check_master_docs(master: &Path, checks: &mut Vec<Check>) {
    for (name, relative) in [
        ("master.readme", "README.md"),
        ("master.architecture", "ARCHITECTURE.md"),
        ("master.threat-model", "THREAT_MODEL.md"),
        ("master.integration", "INTEGRATION_CONTRACT.md"),
        ("master.test-matrix", "TEST_MATRIX.md"),
        ("master.worklog", "WORKLOG.md"),
        ("master.release-notes", "RELEASE_NOTES.md"),
        ("master.operations", "OPERATIONS.md"),
        ("master.decisions", "DECISIONS/0002-dkg-native-pqc-seal.md"),
        (
            "master.decision-timestamps",
            "DECISIONS/0008-rfc3161-timestamps-and-evidence-packs.md",
        ),
        ("master.license-apache", "LICENSE-APACHE"),
        ("master.license-mit", "LICENSE-MIT"),
        ("master.security", "SECURITY.md"),
    ] {
        if master.join(relative).is_file() {
            checks.push(pass(name, format!("{relative} exists")));
        } else {
            checks.push(fail(name, format!("{relative} is missing")));
        }
    }

    checks.push(file_check(
        &master.join("scripts/verify.ps1"),
        "master.verify-script",
    ));
    checks.push(contains_check(
        &master.join("THREAT_MODEL.md"),
        "master.threat-hndl",
        &["HNDL", "downgrade", "key binding"],
    ));
    checks.push(contains_check(
        &master.join("INTEGRATION_CONTRACT.md"),
        "master.proof-contract",
        &["eip712Digest", "merkleRoot", "companion"],
    ));
    checks.push(contains_check(
        &master.join("README.md"),
        "master.separate-projects",
        &["three", "separate", "not a monorepo"],
    ));
}

fn check_signer(dir: &Path, checks: &mut Vec<Check>) {
    checks.push(manifest_check(dir, "pqc-dkg-signer", "signer.manifest"));
    checks.push(contains_check(
        &dir.join("Cargo.toml"),
        "signer.dependencies",
        &["fips204", "slh-dsa"],
    ));
    checks.push(contains_check(
        &dir.join("src/lib.rs"),
        "signer.native-seal",
        &[
            "eip712Digest",
            "TrustStore",
            "PqcSealAttestation",
            "EvidenceBundle",
            "CompanionPlan",
            "publish_bundle",
            "publish_async",
            "PqcKeyBinding",
            "PqcKeyRevocation",
            "fetch_key_binding",
            "DkgAuthorAttestation",
            "structured_merkle_root_v10",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/lib.rs"),
        "signer.no-unsafe",
        &["#![deny(unsafe_code)]"],
    ));
    checks.push(file_check(
        &dir.join("tests/security_tests.rs"),
        "signer.security-tests",
    ));
    checks.push(file_check(
        &dir.join("tests/acvp_ml_dsa.rs"),
        "signer.acvp-tests",
    ));
    checks.push(file_check(
        &dir.join("tests/fixtures/acvp_ml_dsa_65.json"),
        "signer.acvp-fixture",
    ));
    checks.push(contains_check(
        &dir.join("fuzz/Cargo.toml"),
        "signer.fuzz-harness",
        &[
            "cargo-fuzz",
            "libfuzzer-sys",
            "proof_json",
            "timestamp_reply",
        ],
    ));
    checks.push(file_check(
        &dir.join("fuzz/fuzz_targets/key_binding.rs"),
        "signer.fuzz-targets",
    ));
    checks.push(contains_check(
        &dir.join("src/http_client.rs"),
        "signer.mtls-proxy-client",
        &[
            "PROXY_CA_ENV",
            "PROXY_IDENTITY_ENV",
            "install_default_provider",
        ],
    ));
    checks.push(file_check(
        &dir.join("tests/mtls_client.rs"),
        "signer.mtls-tests",
    ));
    checks.push(contains_check(
        &dir.join("tests/openssl_tsa.rs"),
        "signer.openssl-tsa-tests",
        &[
            "build_timestamp_request",
            "verify_timestamp_reply",
            "tsa.pem",
        ],
    ));
    checks.push(file_check(
        &dir.join("tests/cross_impl_mldsa.rs"),
        "signer.cross-impl-tests",
    ));
    checks.push(file_check(
        &dir.join("tests/cross_impl_pqclean.rs"),
        "signer.pqclean-tests",
    ));
    checks.push(file_check(
        &dir.join("tests/acvp_slh_dsa.rs"),
        "signer.slh-acvp-tests",
    ));
    checks.push(file_check(
        &dir.join("tests/fixtures/acvp_slh_dsa_128s.json"),
        "signer.slh-acvp-fixture",
    ));
    checks.push(file_check(
        &dir.join("src/bundle.rs"),
        "signer.evidence-bundle",
    ));
    checks.push(file_check(
        &dir.join("src/dkg.rs"),
        "signer.companion-publisher",
    ));
    checks.push(contains_check(
        &dir.join("src/binding.rs"),
        "signer.wallet-key-binding",
        &[
            "EIP712_DOMAIN_NAME",
            "verify_wallet_signature",
            "PqcKeyRevocation",
            "rotation_plan",
            "ethers",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/remote.rs"),
        "signer.dkg-binding-lookup",
        &["fetch_key_binding", "pqcKeyRevocation", "_shared_memory"],
    ));
    checks.push(contains_check(
        &dir.join("src/dkg_verify.rs"),
        "signer.independent-dkg-verifier",
        &[
            "AUTHOR_ATTESTATION_DOMAIN_VERSION",
            "structured_merkle_root_v10",
            "recover_compact_signer",
            "DKG_NO_PRIVATE_DATA_V10",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/onchain.rs"),
        "signer.onchain-verifier",
        &[
            "eth_chainId",
            "getMerkleRoots",
            "ownerOf",
            "eth_getLogs",
            "KnowledgeAssetCreated",
            "DKGKnowledgeAssets",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/report.rs"),
        "signer.evidence-report",
        &["render_evidence_report", "escape", "<details>"],
    ));
    checks.push(contains_check(
        &dir.join("src/pack.rs"),
        "signer.evidence-pack",
        &[
            "write_evidence_pack",
            "verify_evidence_pack",
            "sign_manifest",
            "verify_manifest_signature",
            "safe_pack_name",
            "validate_timestamp",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/timestamp.rs"),
        "signer.rfc3161-timestamp",
        &[
            "build_timestamp_request",
            "verify_timestamp_reply",
            "verify_timestamp_with_openssl",
            "TIMESTAMP_REPLY_CONTENT_TYPE",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/http_client.rs"),
        "signer.public-https-client",
        &["build_public_https_client"],
    ));
    checks.push(contains_check(
        &dir.join("src/keyfile.rs"),
        "signer.key-file-permissions",
        &[
            "restrict_permissions",
            "0o600",
            "rekey",
            "MAX_KEY_FILE_BYTES",
            "save_dpapi",
            "protect_dpapi",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/dpapi.rs"),
        "signer.windows-dpapi",
        &["CryptProtectData", "CryptUnprotectData", "DPAPI_ENTROPY"],
    ));
    checks.push(file_check(&dir.join("README.md"), "signer.readme"));
    checks.push(file_check(&dir.join("CHANGELOG.md"), "signer.changelog"));
    checks.push(file_check(&dir.join("SECURITY.md"), "signer.security"));
    checks.push(file_check(
        &dir.join("LICENSE-APACHE"),
        "signer.license-apache",
    ));
    checks.push(file_check(&dir.join("LICENSE-MIT"), "signer.license-mit"));
    checks.push(file_check(
        &dir.join("examples/seal.json"),
        "signer.seal-example",
    ));
}

fn check_proxy(dir: &Path, checks: &mut Vec<Check>) {
    checks.push(manifest_check(
        dir,
        "pqc-tls-proxy-connector",
        "proxy.manifest",
    ));
    checks.push(contains_check(
        &dir.join("Cargo.toml"),
        "proxy.rustls",
        &["rustls", "aws_lc_rs"],
    ));
    checks.push(contains_check(
        &dir.join("src/upstream.rs"),
        "proxy.strict-kx",
        &[
            "X25519MLKEM768",
            "Resumption::disabled",
            "negotiated_key_exchange_group",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/error.rs"),
        "proxy.fail-closed-code",
        &[
            "PQC_HANDSHAKE_REQUIRED",
            "UPSTREAM_CERT_PIN_MISMATCH",
            "PQC_CERTIFICATE_REQUIRED",
            "UPSTREAM_CERT_INVALID",
            "RATE_LIMITED",
            "CLIENT_RATE_LIMITED",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/upstream.rs"),
        "proxy.spki-pin",
        &["upstream_spki_sha256", "subject_pki"],
    ));
    checks.push(contains_check(
        &dir.join("src/upstream.rs"),
        "proxy.pqc-cert-policy",
        &["require_pqc_cert", "is_ml_dsa_oid"],
    ));
    checks.push(contains_check(
        &dir.join("src/upstream.rs"),
        "proxy.plaintext-dev",
        &["PLAINTEXT_DEV", "allow_plaintext_upstream"],
    ));
    checks.push(contains_check(
        &dir.join("src/proxy.rs"),
        "proxy.http2-upstream",
        &["http2::handshake", "x-pqc-http"],
    ));
    checks.push(contains_check(
        &dir.join("src/proxy.rs"),
        "proxy.audit-metrics",
        &[
            "audit_log",
            "responses_2xx_total",
            "duration_ms_total",
            "sse_streams_total",
            "x-pqc-stream",
            "client_rate_limited_total",
        ],
    ));
    checks.push(contains_check(
        &dir.join("src/mtls.rs"),
        "proxy.mtls-listener",
        &[
            "WebPkiClientVerifier",
            "ClientIdentity",
            "build_server_config",
            "with_crls",
            "ReloadingClientVerifier",
        ],
    ));
    checks.push(file_check(
        &dir.join("tests/mtls_policy.rs"),
        "proxy.mtls-tests",
    ));
    checks.push(contains_check(
        &dir.join("src/lib.rs"),
        "proxy.graceful-shutdown",
        &["with_graceful_shutdown", "SHUTDOWN_DRAIN_TIMEOUT"],
    ));
    checks.push(file_check(
        &dir.join("tests/tls_policy.rs"),
        "proxy.tls-tests",
    ));
    checks.push(file_check(&dir.join("README.md"), "proxy.readme"));
    checks.push(file_check(&dir.join("CHANGELOG.md"), "proxy.changelog"));
    checks.push(file_check(&dir.join("SECURITY.md"), "proxy.security"));
    checks.push(file_check(
        &dir.join("LICENSE-APACHE"),
        "proxy.license-apache",
    ));
    checks.push(file_check(&dir.join("LICENSE-MIT"), "proxy.license-mit"));
    checks.push(file_check(
        &dir.join("config.example.toml"),
        "proxy.config-example",
    ));
}

fn check_separation(signer: &Path, proxy: &Path, checks: &mut Vec<Check>) {
    let signer_manifest = fs::read_to_string(signer.join("Cargo.toml")).unwrap_or_default();
    let proxy_manifest = fs::read_to_string(proxy.join("Cargo.toml")).unwrap_or_default();
    if signer_manifest.contains("pqc-tls-proxy-connector") {
        checks.push(fail(
            "separation.signer-no-proxy",
            "signer depends on the proxy project",
        ));
    } else {
        checks.push(pass(
            "separation.signer-no-proxy",
            "signer does not depend on the proxy",
        ));
    }
    if proxy_manifest.contains("pqc-dkg-signer") {
        checks.push(fail(
            "separation.proxy-no-signer",
            "proxy depends on the signer project",
        ));
    } else {
        checks.push(pass(
            "separation.proxy-no-signer",
            "proxy does not depend on the signer",
        ));
    }
    for (name, manifest) in [("signer", signer_manifest), ("proxy", proxy_manifest)] {
        if manifest.contains("publish = false") {
            checks.push(pass(
                format!("separation.{name}-not-published"),
                "project is marked publish = false",
            ));
        } else {
            checks.push(fail(
                format!("separation.{name}-not-published"),
                "project is missing publish = false",
            ));
        }
    }
}

fn check_tests(dir: &Path, label: &str, slow: bool, checks: &mut Vec<Check>) {
    let mut command = Command::new("cargo");
    command.arg("test").arg("--quiet");
    if slow && label == "signer" {
        command.arg("--features").arg("slh-dsa-128s");
    }
    let output = command
        .current_dir(dir)
        .output()
        .with_context(|| format!("could not run cargo test in {}", dir.display()));
    match output {
        Ok(output) if output.status.success() => checks.push(pass(
            format!("tests.{label}"),
            "cargo test passed".to_string(),
        )),
        Ok(output) => checks.push(fail(
            format!("tests.{label}"),
            format!(
                "cargo test failed: {}",
                String::from_utf8_lossy(&output.stderr)
                    .lines()
                    .last()
                    .unwrap_or("no stderr")
            ),
        )),
        Err(error) => checks.push(fail(format!("tests.{label}"), error.to_string())),
    }
}

fn find_manifests(dir: &Path, depth: usize, found: &mut BTreeMap<String, PathBuf>) -> Result<()> {
    if depth > 3 {
        return Ok(());
    }
    let cargo = dir.join("Cargo.toml");
    if cargo.is_file() {
        if let Ok(text) = fs::read_to_string(&cargo) {
            if let Ok(manifest) = toml::from_str::<Manifest>(&text) {
                found
                    .entry(manifest.package.name)
                    .or_insert_with(|| dir.to_path_buf());
            }
        }
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if matches!(name.as_ref(), "target" | ".git" | "node_modules") {
            continue;
        }
        find_manifests(&path, depth + 1, found)?;
    }
    Ok(())
}

fn normalize_project_dir(path: PathBuf) -> Result<PathBuf> {
    if path.is_file() && path.file_name().is_some_and(|name| name == "Cargo.toml") {
        Ok(path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")))
    } else {
        Ok(path)
    }
}

fn manifest_check(dir: &Path, expected_name: &str, check_name: &str) -> Check {
    let path = dir.join("Cargo.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            return fail(
                check_name,
                format!("could not read {}: {error}", path.display()),
            )
        }
    };
    match toml::from_str::<Manifest>(&text) {
        Ok(manifest) if manifest.package.name == expected_name => pass(
            check_name,
            format!("{} v{}", manifest.package.name, manifest.package.version),
        ),
        Ok(manifest) => fail(
            check_name,
            format!(
                "expected package {expected_name}, found {}",
                manifest.package.name
            ),
        ),
        Err(error) => fail(check_name, format!("invalid Cargo.toml: {error}")),
    }
}

fn file_check(path: &Path, name: &str) -> Check {
    if path.is_file() {
        pass(name, format!("{} exists", path.display()))
    } else {
        fail(name, format!("{} is missing", path.display()))
    }
}

fn contains_check(path: &Path, name: &str, needles: &[&str]) -> Check {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return fail(name, format!("could not read {}: {error}", path.display())),
    };
    let missing: Vec<&str> = needles
        .iter()
        .copied()
        .filter(|needle| !text.contains(needle))
        .collect();
    if missing.is_empty() {
        pass(
            name,
            format!("{} contains required markers", path.display()),
        )
    } else {
        fail(
            name,
            format!(
                "{} is missing markers: {}",
                path.display(),
                missing.join(", ")
            ),
        )
    }
}

fn pass(name: impl Into<String>, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        status: "PASS",
        detail: detail.into(),
    }
}

fn fail(name: impl Into<String>, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        status: "FAIL",
        detail: detail.into(),
    }
}
