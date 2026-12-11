use anyhow::{Context, Result, bail};
use c2pa::{Builder, Reader, SigningAlg, validation_results::ValidationState};
use clap::{Parser, Subcommand, ValueEnum};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use provenance_core::{Assessment, Declaration, assess, sha256};
use rand_core::TryRngCore;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use zip::{ZipWriter, write::SimpleFileOptions};

#[derive(Parser)]
#[command(
    name = "provenance-studio",
    about = "Local-first media provenance tools"
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, ValueEnum)]
enum DigitalSourceType {
    DigitalCapture,
    TrainedAlgorithmicMedia,
    CompositeWithTrainedAlgorithmicMedia,
}

#[derive(Subcommand)]
enum Command {
    Hash {
        file: PathBuf,
    },
    Assess {
        declaration: PathBuf,
        #[arg(long)]
        date: Option<String>,
    },
    Inspect {
        file: PathBuf,
    },
    Sign {
        input: PathBuf,
        output: PathBuf,
        #[arg(long)]
        certificate: PathBuf,
        #[arg(long)]
        private_key: PathBuf,
        #[arg(long, default_value = "es256")]
        algorithm: String,
        #[arg(long, default_value = "Asset")]
        title: String,
        #[arg(long, value_enum)]
        source_type: DigitalSourceType,
    },
    Verify {
        file: PathBuf,
    },
    KeysGenerate {
        #[arg(long)]
        private_key: PathBuf,
        #[arg(long)]
        public_key: PathBuf,
    },
    AuditVerify {
        receipt: PathBuf,
        signature: PathBuf,
        public_key: PathBuf,
    },
    AuditSign {
        receipt: PathBuf,
        #[arg(long)]
        private_key: PathBuf,
        #[arg(long)]
        signature: PathBuf,
    },
    AuditAppend {
        ledger: PathBuf,
        #[arg(long)]
        event_type: String,
        #[arg(long)]
        asset_id: String,
        #[arg(long)]
        operation_id: String,
        #[arg(long, default_value = "local-operator")]
        actor_id: String,
        #[arg(long, default_value = "unknown")]
        policy_version: String,
        #[arg(long, default_value = "completed")]
        status: String,
        #[arg(long)]
        input_sha256: Option<String>,
        #[arg(long)]
        output_sha256: Option<String>,
    },
    AuditVerifyLedger {
        ledger: PathBuf,
    },
    Publish {
        signed_media: PathBuf,
        assessment: PathBuf,
        output: PathBuf,
        #[arg(long, value_enum)]
        channel: Channel,
        #[arg(long)]
        disclosure: String,
        #[arg(long)]
        audit_private_key: PathBuf,
    },
}

#[derive(Clone, ValueEnum)]
enum Channel {
    Web,
    Youtube,
    Tiktok,
}

fn main() -> Result<()> {
    match Args::parse().command {
        Command::Hash { file } => println!("{}  sha256", sha256(&fs::read(file)?)),
        Command::Assess { declaration, date } => {
            let d: Declaration = serde_json::from_slice(&fs::read(declaration)?)?;
            let date = date
                .map(|s| chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d"))
                .transpose()?
                .unwrap_or_else(|| chrono::Utc::now().date_naive());
            print_assessment(&assess(&d, date))?;
        }
        Command::Inspect { file } => {
            let _format = media_format(&file)?;
            let reader = Reader::default()
                .with_file(&file)
                .context("C2PA inspection failed")?;
            println!("{}", reader.json());
        }
        Command::Sign {
            input,
            output,
            certificate,
            private_key,
            algorithm,
            title,
            source_type,
        } => {
            if input == output {
                bail!("Input and output must be different; originals are preserved.");
            }
            let _format = media_format(&input)?;
            if output.exists() {
                bail!("Output already exists; choose a new path to avoid overwriting files.");
            }
            let alg = match algorithm.to_lowercase().as_str() {
                "es256" => SigningAlg::Es256,
                "es384" => SigningAlg::Es384,
                "ps256" => SigningAlg::Ps256,
                "ed25519" => SigningAlg::Ed25519,
                _ => bail!("Supported signing algorithms: es256, es384, ps256, ed25519"),
            };
            let signer = c2pa::create_signer::from_files(certificate, private_key, alg, None)
                .context("Unable to load signing identity")?;
            let source_type_uri = match source_type {
                DigitalSourceType::DigitalCapture => "digitalCapture",
                DigitalSourceType::TrainedAlgorithmicMedia => "trainedAlgorithmicMedia",
                DigitalSourceType::CompositeWithTrainedAlgorithmicMedia => {
                    "compositeWithTrainedAlgorithmicMedia"
                }
            };
            let definition = serde_json::json!({
                "title": title,
                "claim_generator_info": [{"name":"Provenance Studio","version":env!("CARGO_PKG_VERSION")}],
                "assertions": [{"label":"c2pa.actions","data":{"actions":[{
                    "action":"c2pa.created",
                    "digitalSourceType": format!("http://cv.iptc.org/newscodes/digitalsourcetype/{source_type_uri}")
                }]}}]
            });
            let mut builder = Builder::default().with_definition(definition)?;
            if let Err(err) = builder.sign_file(signer.as_ref(), &input, &output) {
                let _ = fs::remove_file(&output);
                return Err(err).context("C2PA signing failed");
            }
            let reader = Reader::default().with_file(&output).map_err(|err| {
                let _ = fs::remove_file(&output);
                anyhow::Error::new(err)
                    .context("Signed output could not be reopened for verification")
            })?;
            println!("Signed and reopened with C2PA SDK.");
            print_validation(reader.validation_state());
        }
        Command::Verify { file } => {
            let _format = media_format(&file)?;
            let reader = Reader::default()
                .with_file(file)
                .context("C2PA verification failed")?;
            print_validation(reader.validation_state());
            println!("{}", reader.json());
        }
        Command::KeysGenerate {
            private_key,
            public_key,
        } => {
            if private_key.exists() || public_key.exists() {
                bail!("Refusing to overwrite key files");
            }
            let mut secret = [0_u8; 32];
            rand_core::OsRng
                .try_fill_bytes(&mut secret)
                .map_err(|e| anyhow::anyhow!("Operating-system random source failed: {e}"))?;
            let signing = SigningKey::from_bytes(&secret);
            write_private(&private_key, signing.to_bytes().as_slice())?;
            fs::write(public_key, signing.verifying_key().to_bytes())?;
            eprintln!(
                "Created Ed25519 audit keypair. Keep the private key offline; this is separate from the C2PA signing identity."
            );
        }
        Command::AuditVerify {
            receipt,
            signature,
            public_key,
        } => {
            let receipt_bytes = fs::read(&receipt)?;
            let key_bytes: [u8; 32] = fs::read(public_key)?
                .try_into()
                .map_err(|_| anyhow::anyhow!("Expected a 32-byte Ed25519 public key"))?;
            let sig_bytes: [u8; 64] = fs::read(signature)?
                .try_into()
                .map_err(|_| anyhow::anyhow!("Expected a 64-byte Ed25519 signature"))?;
            VerifyingKey::from_bytes(&key_bytes)?
                .verify(&receipt_bytes, &Signature::from_bytes(&sig_bytes))?;
            println!("audit_receipt_signature: VALID");
            println!("receipt_sha256: {}", sha256(&receipt_bytes));
        }
        Command::AuditSign {
            receipt,
            private_key,
            signature,
        } => {
            if signature.exists() {
                bail!("Signature output already exists; refusing to overwrite");
            }
            let key_bytes: [u8; 32] = fs::read(private_key)?
                .try_into()
                .map_err(|_| anyhow::anyhow!("Audit private key must be 32 raw Ed25519 bytes"))?;
            let signing_key = SigningKey::from_bytes(&key_bytes);
            let receipt_bytes = fs::read(receipt)?;
            fs::write(&signature, signing_key.sign(&receipt_bytes).to_bytes())?;
            println!("audit_receipt_signature: CREATED");
            println!("receipt_sha256: {}", sha256(&receipt_bytes));
        }
        Command::AuditAppend {
            ledger,
            event_type,
            asset_id,
            operation_id,
            actor_id,
            policy_version,
            status,
            input_sha256,
            output_sha256,
        } => {
            verify_ledger(&ledger)?;
            let previous_hash = fs::read_to_string(&ledger)
                .ok()
                .and_then(|contents| {
                    contents
                        .lines()
                        .last()
                        .and_then(|line| serde_json::from_str::<AuditEvent>(line).ok())
                        .map(|event| event.hash)
                })
                .unwrap_or_default();
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
            let body = AuditEventBody {
                event_id: format!(
                    "{timestamp}-{}",
                    &sha256(format!("{asset_id}:{operation_id}:{timestamp}").as_bytes())[..12]
                ),
                asset_id,
                operation_id,
                actor_id,
                timestamp,
                event_type,
                input_sha256,
                output_sha256,
                previous_event_hash: previous_hash,
                policy_version,
                software_version: env!("CARGO_PKG_VERSION").into(),
                status,
            };
            let hash = sha256(&serde_json::to_vec(&body)?);
            let event = AuditEvent {
                body,
                hash: hash.clone(),
            };
            let mut file = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&ledger)?;
            serde_json::to_writer(&mut file, &event)?;
            file.write_all(b"\n")?;
            println!("audit_event_appended: {hash}");
        }
        Command::AuditVerifyLedger { ledger } => {
            let count = verify_ledger(&ledger)?;
            println!("audit_ledger: VALID");
            println!("event_count: {count}");
            println!("external_anchor: NOT_CONFIGURED");
        }
        Command::Publish {
            signed_media,
            assessment,
            output,
            channel,
            disclosure,
            audit_private_key,
        } => {
            publish_package(
                &signed_media,
                &assessment,
                &output,
                channel,
                &disclosure,
                &audit_private_key,
            )?;
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct AuditReceipt {
    schema: &'static str,
    event_id: String,
    event_type: &'static str,
    asset_sha256: String,
    assessment_sha256: String,
    channel: String,
    c2pa_validation_state: String,
    signer_trust: &'static str,
    created_unix_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuditEventBody {
    event_id: String,
    asset_id: String,
    operation_id: String,
    actor_id: String,
    timestamp: u64,
    event_type: String,
    input_sha256: Option<String>,
    output_sha256: Option<String>,
    previous_event_hash: String,
    policy_version: String,
    software_version: String,
    status: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuditEvent {
    #[serde(flatten)]
    body: AuditEventBody,
    hash: String,
}

fn verify_ledger(path: &Path) -> Result<usize> {
    if !path.exists() {
        return Ok(0);
    }
    let contents = fs::read_to_string(path).context("Could not read audit ledger")?;
    let mut previous = String::new();
    let mut count = 0;
    for (line_number, line) in contents.lines().enumerate() {
        let event: AuditEvent = serde_json::from_str(line)
            .with_context(|| format!("Invalid ledger event on line {}", line_number + 1))?;
        if event.body.previous_event_hash != previous {
            bail!("Audit chain link mismatch on line {}", line_number + 1);
        }
        let expected = sha256(&serde_json::to_vec(&event.body)?);
        if event.hash != expected {
            bail!("Audit event hash mismatch on line {}", line_number + 1);
        }
        previous = event.hash;
        count += 1;
    }
    Ok(count)
}

fn publish_package(
    media: &Path,
    assessment_path: &Path,
    output: &Path,
    channel: Channel,
    disclosure: &str,
    key_path: &Path,
) -> Result<()> {
    if output.exists() {
        bail!("Output already exists; refusing to overwrite a publication package");
    }
    if disclosure.trim().is_empty() {
        bail!("A non-empty disclosure is required for the selected publication channel");
    }
    let assessment_bytes = fs::read(assessment_path).context("Could not read assessment JSON")?;
    let assessment: serde_json::Value =
        serde_json::from_slice(&assessment_bytes).context("Assessment is not valid JSON")?;
    let verdict = assessment
        .get("verdict")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if !matches!(verdict, "PUBLISH" | "PUBLISH_WITH_LABEL") {
        bail!("Assessment verdict is missing or holds publication; resolve it before packaging");
    }
    let reader = Reader::default()
        .with_file(media)
        .context("Input media has no readable C2PA manifest")?;
    let validation_state = reader.validation_state();
    if validation_state == ValidationState::Invalid {
        bail!("C2PA validation failed; refusing to package invalid signed media");
    }
    let key_bytes: [u8; 32] = fs::read(key_path)?
        .try_into()
        .map_err(|_| anyhow::anyhow!("Audit private key must be 32 raw Ed25519 bytes"))?;
    let signer = SigningKey::from_bytes(&key_bytes);
    let channel_name = match channel {
        Channel::Web => "web",
        Channel::Youtube => "youtube",
        Channel::Tiktok => "tiktok",
    };
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let receipt = AuditReceipt {
        schema: "provenance-studio/audit-receipt/v1",
        event_id: format!("{}-{}", &sha256(&fs::read(media)?)[..16], now),
        event_type: "publication_package_generated",
        asset_sha256: sha256(&fs::read(media)?),
        assessment_sha256: sha256(&assessment_bytes),
        channel: channel_name.into(),
        c2pa_validation_state: format!("{validation_state:?}"),
        signer_trust: if validation_state == ValidationState::Trusted {
            "TRUSTED_BY_CONFIGURED_TRUST_LIST"
        } else {
            "NOT_ESTABLISHED"
        },
        created_unix_seconds: now,
    };
    let receipt_bytes = serde_json::to_vec_pretty(&receipt)?;
    let receipt_sig = signer.sign(&receipt_bytes).to_bytes();
    let media_name = media
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("asset.signed");
    let mut files: Vec<(String, Vec<u8>)> = vec![
        (format!("media/{media_name}"), fs::read(media)?),
        ("credentials/manifest.json".into(), reader.json().into_bytes()),
        ("credentials/verification.json".into(), serde_json::to_vec_pretty(&serde_json::json!({"validation_state":format!("{validation_state:?}"),"signer_trust":receipt.signer_trust,"asset_sha256":receipt.asset_sha256}))?),
        ("reports/article50-assessment.json".into(), assessment_bytes),
        (format!("disclosures/{channel_name}.txt"), disclosure.as_bytes().to_vec()),
        ("audit/receipt.json".into(), receipt_bytes),
        ("audit/receipt.sig".into(), receipt_sig.to_vec()),
        ("audit/public-key.bin".into(), signer.verifying_key().to_bytes().to_vec()),
        ("README.txt".into(), format!("Provenance Studio publication package\nChannel: {channel_name}\nAssessment verdict: {verdict}\nC2PA state: {validation_state:?}\nThe platform's native disclosure control still requires manual completion.\nThe signed receipt covers the packaged media and assessment hashes.\n").into_bytes()),
    ];
    let checksums = files
        .iter()
        .map(|(name, bytes)| format!("{}  {name}\n", sha256(bytes)))
        .collect::<String>();
    files.push(("checksums.sha256".into(), checksums.into_bytes()));
    let target = fs::File::create(output).context("Could not create package archive")?;
    let mut zip = ZipWriter::new(target);
    for (name, bytes) in files {
        zip.start_file(name, SimpleFileOptions::default())?;
        zip.write_all(&bytes)?;
    }
    zip.finish()?;
    println!("Publication package created: {}", output.display());
    println!("c2pa_validation_state: {validation_state:?}");
    println!("signer_trust: {}", receipt.signer_trust);
    println!("native_platform_disclosure: MANUAL_ACTION_REQUIRED");
    Ok(())
}

fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::write(path, bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

fn media_format(path: &Path) -> Result<String> {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => Ok("image/jpeg".into()),
        "png" => Ok("image/png".into()),
        "webp" => Ok("image/webp".into()),
        "mp4" => Ok("video/mp4".into()),
        "mov" => Ok("video/quicktime".into()),
        "wav" => Ok("audio/wav".into()),
        "mp3" => Ok("audio/mpeg".into()),
        "m4a" => Ok("audio/mp4".into()),
        ext => bail!("Unsupported extension: {ext}"),
    }
}
fn print_assessment(a: &Assessment) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(a)?);
    Ok(())
}

fn print_validation(state: ValidationState) {
    println!("c2pa_validation_state: {state:?}");
    match state {
        ValidationState::Trusted => {
            println!("manifest_integrity: VALID");
            println!("signer_trust: TRUSTED_BY_CONFIGURED_TRUST_LIST");
        }
        ValidationState::Valid => {
            println!("manifest_integrity: VALID");
            println!("signer_trust: NOT_ESTABLISHED");
        }
        ValidationState::Invalid => {
            println!("manifest_integrity: INVALID_OR_UNVERIFIABLE");
            println!("signer_trust: NOT_ESTABLISHED");
        }
    }
}

#[cfg(test)]
mod audit_tests {
    use super::*;

    #[test]
    fn audit_receipt_signature_detects_tampering() {
        let signing = SigningKey::from_bytes(&[7_u8; 32]);
        let message = br#"{"asset_sha256":"abc","event_type":"publication_package_generated"}"#;
        let signature = signing.sign(message);
        assert!(signing.verifying_key().verify(message, &signature).is_ok());
        assert!(
            signing
                .verifying_key()
                .verify(b"modified receipt", &signature)
                .is_err()
        );
    }

    #[test]
    fn audit_ledger_detects_changed_event() {
        let path = std::env::temp_dir().join(format!(
            "provenance-ledger-test-{}-{}.jsonl",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let body = AuditEventBody {
            event_id: "event-1".into(),
            asset_id: "asset-1".into(),
            operation_id: "op-1".into(),
            actor_id: "test".into(),
            timestamp: 1,
            event_type: "imported".into(),
            input_sha256: None,
            output_sha256: None,
            previous_event_hash: String::new(),
            policy_version: "test".into(),
            software_version: "test".into(),
            status: "completed".into(),
        };
        let event = AuditEvent {
            hash: sha256(&serde_json::to_vec(&body).unwrap()),
            body,
        };
        fs::write(
            &path,
            format!("{}\n", serde_json::to_string(&event).unwrap()),
        )
        .unwrap();
        assert_eq!(verify_ledger(&path).unwrap(), 1);
        let tampered = fs::read_to_string(&path)
            .unwrap()
            .replace("imported", "modified");
        fs::write(&path, tampered).unwrap();
        assert!(verify_ledger(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
