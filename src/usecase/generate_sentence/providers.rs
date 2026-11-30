use rand::RngExt;
use rand::prelude::IndexedRandom;
use rand::rng;
use reqwest::StatusCode;
use reqwest::blocking::{Client, ClientBuilder};
use reqwest::redirect::Policy;
use serde_json::{Value, json};
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::domain::config::ProviderConfig;

static PROMPT_SEQUENCE: AtomicU64 = AtomicU64::new(1);

const PROMPT_CONTEXTS: &[&str] = &[
    "morning routine",
    "small city errand",
    "quiet office task",
    "weekend cooking",
    "train station moment",
    "library visit",
    "neighborhood walk",
    "workshop cleanup",
    "planning a short trip",
    "fixing a simple mistake",
    "organizing a desk",
    "talking with a coworker",
];

pub(super) fn generate_google_sentence(
    target_chars: usize,
    provider_config: Option<ProviderConfig>,
) -> Result<String, io::Error> {
    let config = provider_config.ok_or_else(|| io::Error::other("Google config is missing"))?;
    validate_provider_config("Google AI Studio", &config)?;

    let body = json!({
        "model": config.model.trim(),
        "input": build_prompt(target_chars),
        "generation_config": {
            "max_output_tokens": 65_536,
            "thinking_level": "medium"
        }
    });

    // Keep the API key header from being forwarded to a redirect target.
    let response = build_http_client(Client::builder().redirect(Policy::none()))?
        .post(config.api_url.trim())
        .header("x-goog-api-key", config.api_key.trim())
        .json(&body)
        .send()
        .map_err(|err| io::Error::other(format!("Google request failed: {}", err.without_url())))?;

    let status = response.status();
    let response_text = response.text().map_err(|err| {
        io::Error::other(format!(
            "Failed to read Google response body: {}",
            err.without_url()
        ))
    })?;
    let payload = parse_json_response("Google AI Studio", status, &response_text)?;
    let sentence: String = payload
        .get("steps")
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps
                .iter()
                .rfind(|step| step.get("type").and_then(Value::as_str) == Some("model_output"))
        })
        .and_then(|step| step.get("content"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("text"))
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect();
    if sentence.trim().is_empty() {
        return Err(io::Error::other(
            "Failed to parse Google AI Studio response",
        ));
    }
    Ok(sentence)
}

pub(super) fn generate_groq_sentence(
    target_chars: usize,
    provider_config: Option<ProviderConfig>,
) -> Result<String, io::Error> {
    let config = provider_config.ok_or_else(|| io::Error::other("Groq config is missing"))?;
    validate_provider_config("Groq", &config)?;

    let prompt = build_prompt(target_chars);
    let body = json!({
        "model": config.model.trim(),
        "messages": [
            {
                "role": "user",
                "content": prompt
            }
        ]
    });

    let response = build_http_client(Client::builder())?
        .post(config.api_url.trim())
        .bearer_auth(config.api_key.trim())
        .json(&body)
        .send()
        .map_err(|err| io::Error::other(format!("Groq request failed: {}", err.without_url())))?;

    let status = response.status();
    let response_text = response.text().map_err(|err| {
        io::Error::other(format!(
            "Failed to read Groq response body: {}",
            err.without_url()
        ))
    })?;
    let payload = parse_json_response("Groq", status, &response_text)?;
    payload
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| io::Error::other("Failed to parse Groq response"))
}

fn validate_provider_config(provider_name: &str, config: &ProviderConfig) -> Result<(), io::Error> {
    if config.is_ready() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{provider_name} config is incomplete"
        )))
    }
}

fn build_http_client(builder: ClientBuilder) -> Result<Client, io::Error> {
    builder
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| io::Error::other(format!("Failed to build HTTP client: {err}")))
}

fn parse_json_response(
    provider_name: &str,
    status: StatusCode,
    response_text: &str,
) -> Result<Value, io::Error> {
    if !status.is_success() {
        return Err(io::Error::other(format!(
            "{provider_name} returned HTTP {}",
            status.as_u16()
        )));
    }

    serde_json::from_str(response_text)
        .map_err(|err| io::Error::other(format!("{provider_name} returned invalid JSON: {err}")))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PromptVariation {
    seed: String,
    context: &'static str,
}

impl PromptVariation {
    fn random() -> Self {
        let sequence = PROMPT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let mut rng = rng();
        let random = rng.random::<u64>();
        let context = match PROMPT_CONTEXTS.choose(&mut rng) {
            Some(context) => *context,
            None => "everyday task",
        };

        Self {
            seed: format!("{sequence:x}-{random:x}"),
            context,
        }
    }

    #[cfg(test)]
    pub(super) fn for_test(seed: impl Into<String>, context: &'static str) -> Self {
        Self {
            seed: seed.into(),
            context,
        }
    }
}

pub(super) fn build_prompt(target_chars: usize) -> String {
    build_prompt_with_variation(target_chars, &PromptVariation::random())
}

pub(super) fn build_prompt_with_variation(
    target_chars: usize,
    variation: &PromptVariation,
) -> String {
    format!(
        "Generate one plain English typing text with about {target_chars} characters. Make it long enough that the app can trim it to the target length. Variation seed: {}. Situation focus: {}. Use a fresh topic, opening, wording, and sentence order for this seed. Do not print the seed or the focus label. Use ASCII letters, spaces, and simple punctuation only. Do not add markdown, numbering, labels, or quotes.",
        variation.seed, variation.context
    )
}
