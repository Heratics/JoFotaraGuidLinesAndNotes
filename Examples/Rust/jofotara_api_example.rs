//! JoFotara HTTP submission example.
//!
//! This file demonstrates the transport boundary only. It does not contain
//! credentials, merchant data, BarakaPOS database logic, or a production retry
//! queue. Pair it with your own XML builder and current ISTD documentation.
//!
//! Dependencies to add to Cargo.toml:
//!   base64 = "0.22"
//!   reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
//!   serde = { version = "1", features = ["derive"] }
//!   serde_json = "1"
//!   tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use reqwest::StatusCode;
use serde::Deserialize;

const DEFAULT_JOFOTARA_URL: &str = "https://backend.jofotara.gov.jo/core/invoices/";

#[derive(Debug, Clone)]
pub struct Credentials {
    pub client_id: String,
    pub secret_key: String,
}

impl Credentials {
    /// Load credentials from environment variables instead of hardcoding them.
    pub fn from_environment() -> Result<Self, String> {
        let client_id = std::env::var("JOFOTARA_CLIENT_ID")
            .map_err(|_| "Missing JOFOTARA_CLIENT_ID environment variable")?;
        let secret_key = std::env::var("JOFOTARA_SECRET_KEY")
            .map_err(|_| "Missing JOFOTARA_SECRET_KEY environment variable")?;

        if client_id.trim().is_empty() || secret_key.trim().is_empty() {
            return Err("JoFotara credentials cannot be empty".into());
        }

        Ok(Self { client_id, secret_key })
    }
}

#[derive(Debug, Deserialize, Default)]
pub struct ResultDetail {
    #[serde(default, alias = "EINV_CODE", alias = "CODE", alias = "code")]
    pub code: String,
    #[serde(default, alias = "EINV_MESSAGE", alias = "MESSAGE", alias = "message", alias = "msg")]
    pub message: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct Results {
    #[serde(default, alias = "status")]
    pub status: String,
    #[serde(default, alias = "ERRORS", alias = "errors")]
    pub errors: Vec<ResultDetail>,
    #[serde(default, alias = "WARNINGS", alias = "warnings")]
    pub warnings: Vec<ResultDetail>,
}

#[derive(Debug, Deserialize, Default)]
pub struct JoFotaraResponse {
    #[serde(default, alias = "EINV_STATUS", alias = "status")]
    pub einv_status: Option<String>,
    #[serde(default, alias = "EINV_QR", alias = "qr")]
    pub einv_qr: Option<String>,
    #[serde(default, alias = "EINV_INV_UUID", alias = "uuid", alias = "invoiceId")]
    pub einv_inv_uuid: Option<String>,
    #[serde(default, alias = "EINV_NUM", alias = "num", alias = "invoiceNum")]
    pub einv_num: Option<String>,
    #[serde(default, alias = "EINV_RESULTS", alias = "results")]
    pub einv_results: Option<Results>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug)]
pub enum SubmissionOutcome {
    Accepted {
        government_uuid: Option<String>,
        invoice_number: Option<String>,
        qr_data: Option<String>,
        warnings: Vec<String>,
        raw_body: String,
    },
    Rejected {
        message: String,
        raw_body: String,
    },
    AuthenticationError {
        message: String,
        raw_body: String,
    },
    RetryableServerError {
        http_status: u16,
        raw_body: String,
    },
    Unknown {
        message: String,
        raw_body: String,
    },
}

/// Send the UTF-8 XML as Base64 inside the JoFotara JSON `invoice` property.
pub async fn submit_xml(
    xml: &str,
    credentials: &Credentials,
    api_url: Option<&str>,
) -> Result<SubmissionOutcome, String> {
    let url = api_url.unwrap_or(DEFAULT_JOFOTARA_URL);

    if xml.trim().is_empty() {
        return Err("Cannot submit empty XML".into());
    }

    // Encode the exact UTF-8 XML bytes. Do not Base64-encode JSON or encode twice.
    let encoded_xml = BASE64.encode(xml.as_bytes());

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Could not create HTTP client: {e}"))?;

    let response = client
        .post(url)
        .header("Client-Id", &credentials.client_id)
        .header("Secret-Key", &credentials.secret_key)
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .json(&serde_json::json!({ "invoice": encoded_xml }))
        .send()
        .await
        .map_err(|e| format!("JoFotara network request failed: {e}"))?;

    let status = response.status();
    let raw_body = response
        .text()
        .await
        .map_err(|e| format!("Could not read JoFotara response body: {e}"))?;

    Ok(classify_response(status, &raw_body))
}

/// Interpret the official response fields; HTTP success alone is not acceptance.
pub fn classify_response(status: StatusCode, body: &str) -> SubmissionOutcome {
    if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
        return SubmissionOutcome::AuthenticationError {
            message: format!("Authentication failed (HTTP {}). Check configured credentials.", status),
            raw_body: body.to_string(),
        };
    }

    if status.is_server_error() {
        return SubmissionOutcome::RetryableServerError {
            http_status: status.as_u16(),
            raw_body: body.to_string(),
        };
    }

    let parsed: JoFotaraResponse = match serde_json::from_str(body) {
        Ok(value) => value,
        Err(error) => {
            return SubmissionOutcome::Unknown {
                message: format!("Could not parse JoFotara JSON response: {error}"),
                raw_body: body.to_string(),
            };
        }
    };

    let status_text = parsed.einv_status.as_deref().unwrap_or("").trim().to_ascii_uppercase();
    let results = parsed.einv_results.unwrap_or_default();
    let has_errors = !results.errors.is_empty() || results.status.eq_ignore_ascii_case("ERROR");

    let warnings = results.warnings
        .iter()
        .map(|item| format_message(item))
        .collect::<Vec<_>>();

    if (status_text == "SUBMITTED" || status_text == "ALREADY_SUBMITTED") && !has_errors {
        return SubmissionOutcome::Accepted {
            government_uuid: parsed.einv_inv_uuid,
            invoice_number: parsed.einv_num,
            qr_data: parsed.einv_qr,
            warnings,
            raw_body: body.to_string(),
        };
    }

    if status_text == "NOT_SUBMITTED" || has_errors {
        let errors = results.errors
            .iter()
            .map(format_message)
            .collect::<Vec<_>>()
            .join("; ");
        let message = if errors.is_empty() {
            parsed.message.unwrap_or_else(|| "JoFotara rejected the document".into())
        } else {
            errors
        };
        return SubmissionOutcome::Rejected {
            message,
            raw_body: body.to_string(),
        };
    }

    SubmissionOutcome::Unknown {
        message: format!(
            "JoFotara returned an unrecognized or incomplete status: '{}'",
            status_text
        ),
        raw_body: body.to_string(),
    }
}

fn format_message(item: &ResultDetail) -> String {
    if item.code.trim().is_empty() {
        item.message.clone()
    } else {
        format!("[{}] {}", item.code, item.message)
    }
}

#[tokio::main]
async fn main() -> Result<(), String> {
    // Set JOFOTARA_CLIENT_ID and JOFOTARA_SECRET_KEY in your environment.
    // Never commit credentials or print them to logs.
    let credentials = Credentials::from_environment()?;

    // Replace this with the XML returned by your own UBL builder.
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?><Invoice><!-- YOUR_XML_HERE --></Invoice>"#;

    match submit_xml(xml, &credentials, None).await? {
        SubmissionOutcome::Accepted { government_uuid, invoice_number, qr_data, warnings, .. } => {
            println!("Accepted. Government UUID: {:?}", government_uuid);
            println!("Government invoice number: {:?}", invoice_number);
            // Persist and display the QR value exactly as returned by ISTD.
            println!("QR returned: {}", qr_data.is_some());
            if !warnings.is_empty() {
                eprintln!("Warnings: {}", warnings.join("; "));
            }
        }
        SubmissionOutcome::Rejected { message, .. } => {
            eprintln!("Rejected: {message}");
        }
        SubmissionOutcome::AuthenticationError { message, .. } => {
            eprintln!("Authentication error: {message}");
        }
        SubmissionOutcome::RetryableServerError { http_status, .. } => {
            eprintln!("ISTD server error HTTP {http_status}. Apply bounded retry/backoff.");
        }
        SubmissionOutcome::Unknown { message, .. } => {
            eprintln!("Unknown response; do not mark the invoice accepted: {message}");
        }
    }

    Ok(())
}
