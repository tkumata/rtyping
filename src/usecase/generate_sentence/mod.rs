mod local;
mod normalize;
mod providers;

use std::io;

use crate::domain::config::{GameSettings, ProviderConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationSource {
    Local,
    Google,
    Groq,
}

impl GenerationSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Local => "Local",
            Self::Google => "Google AI Studio",
            Self::Groq => "Groq",
        }
    }
}

pub fn generate(
    text_scale: usize,
    source: GenerationSource,
    provider_config: Option<ProviderConfig>,
) -> Result<String, io::Error> {
    let target_chars = target_character_count(text_scale)?;
    let sentence = match source {
        GenerationSource::Local => local::generate_local_sentence(target_chars),
        GenerationSource::Google => {
            providers::generate_google_sentence(target_chars, provider_config)?
        }
        GenerationSource::Groq => providers::generate_groq_sentence(target_chars, provider_config)?,
    };

    Ok(normalize::normalize_sentence(&sentence, target_chars))
}

fn target_character_count(text_scale: usize) -> io::Result<usize> {
    if text_scale > GameSettings::MAX_TEXT_SCALE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "TextScale exceeds the supported range",
        ));
    }
    Ok(text_scale.max(4) * 5)
}

#[cfg(test)]
mod tests {
    #![expect(clippy::expect_used)]
    use super::*;
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;

    #[test]
    fn google_request_error_does_not_display_the_api_key() {
        let config = ProviderConfig {
            api_url: "ftp://127.0.0.1/interactions".into(),
            api_key: "dummy-private-token".into(),
            model: "test".into(),
        };
        let result = generate(4, GenerationSource::Google, Some(config));
        assert!(
            matches!(result, Err(err) if err.to_string().contains("Google request failed") && !err.to_string().contains("dummy-private-token"))
        );
    }

    #[test]
    fn test_generate_sentence_success() {
        let sentence =
            generate(10, GenerationSource::Local, None).expect("local generation should succeed");
        assert!(
            !sentence.is_empty(),
            "Generated sentence should not be empty"
        );
        assert!(sentence.chars().count() <= target_character_count(10).unwrap_or_default());
    }

    #[test]
    fn target_length_scales_with_level() {
        assert_eq!(target_character_count(20).ok(), Some(100));
        assert_eq!(target_character_count(10).ok(), Some(50));
        assert!(target_character_count(usize::MAX).is_err());
    }

    #[test]
    fn google_interactions_sends_prompt_and_uses_final_text() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let address = listener.local_addr().expect("read mock server address");
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept request");
            let (request_line, headers, body) = read_google_request(&mut stream);

            let response = json!({
                "status": "completed",
                "steps": [
                    {"type": "thought"},
                    {"type": "model_output", "content": [{"type": "text", "text": "Draft"}]},
                    {"type": "model_output", "content": [
                        {"type": "text", "text": "A quiet "},
                        {"type": "image"},
                        {"type": "text", "text": "day."}
                    ]}
                ]
            });
            let response = response.to_string();
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                response.len()
            )
            .expect("send mock response");

            assert_eq!(
                request_line.trim_end(),
                "POST /v1beta/interactions HTTP/1.1"
            );
            assert!(
                headers
                    .iter()
                    .any(|line| line == "x-goog-api-key: test-key")
            );
            let input = body
                .get("input")
                .and_then(Value::as_str)
                .expect("text prompt");
            assert!(input.contains("20 characters"));
            assert_eq!(
                body,
                json!({
                    "model": "models/gemini-3.8-flash",
                    "input": input,
                    "generation_config": {
                        "max_output_tokens": 65_536,
                        "thinking_level": "medium"
                    }
                })
            );
        });
        let config = ProviderConfig {
            api_url: format!("http://{address}/v1beta/interactions"),
            api_key: "test-key".into(),
            model: "models/gemini-3.8-flash".into(),
        };

        let sentence = generate(4, GenerationSource::Google, Some(config))
            .expect("generate with Interactions API");
        server.join().expect("mock server assertions");
        assert_eq!(sentence, "A quiet day.");
    }

    #[test]
    fn google_interactions_does_not_follow_redirects() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let address = listener.local_addr().expect("read mock server address");
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept request");
            read_google_request(&mut stream);
            drop(listener);
            write!(
                stream,
                "HTTP/1.1 307 Temporary Redirect\r\nLocation: http://{address}/redirected\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .expect("send mock redirect");
        });
        let config = ProviderConfig {
            api_url: format!("http://{address}/v1beta/interactions"),
            api_key: "test-key".into(),
            model: "models/gemini-3.8-flash".into(),
        };

        let error = generate(4, GenerationSource::Google, Some(config))
            .expect_err("Google redirects should return the original HTTP error");
        server.join().expect("mock server response");
        assert_eq!(error.to_string(), "Google AI Studio returned HTTP 307");
    }

    fn read_google_request(stream: &mut TcpStream) -> (String, Vec<String>, Value) {
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("set read timeout");
        let mut reader = BufReader::new(stream);
        let mut request_line = String::new();
        reader
            .read_line(&mut request_line)
            .expect("read request line");
        let headers: Vec<_> = reader
            .by_ref()
            .lines()
            .map(|line| line.expect("read header").to_ascii_lowercase())
            .take_while(|line| !line.is_empty())
            .collect();
        let length = headers
            .iter()
            .find_map(|line| line.strip_prefix("content-length: "))
            .expect("content length header")
            .parse()
            .expect("parse content length");
        let mut body = vec![0; length];
        reader.read_exact(&mut body).expect("read request body");

        let body = serde_json::from_slice(&body).expect("parse request body");
        (request_line, headers, body)
    }

    #[test]
    fn external_prompt_includes_variation_without_token_limit_instruction() {
        let variation = providers::PromptVariation::for_test("seed-123", "library visit");
        let prompt = providers::build_prompt_with_variation(120, &variation);

        assert!(prompt.contains("120"));
        assert!(prompt.contains("seed-123"));
        assert!(prompt.contains("library visit"));
        assert!(prompt.contains("fresh topic"));
        assert!(prompt.contains("ASCII"));
        assert!(!prompt.contains("maxOutputTokens"));
        assert!(!prompt.contains("max_completion_tokens"));
    }

    #[test]
    fn external_prompt_changes_between_requests() {
        let first = providers::build_prompt(120);
        let second = providers::build_prompt(120);

        assert_ne!(first, second);
    }

    #[test]
    fn google_generation_requires_complete_config() {
        let err =
            generate(10, GenerationSource::Google, None).expect_err("config should be required");
        assert!(err.to_string().contains("Google config is missing"));

        let incomplete = ProviderConfig {
            api_url: "https://example.com".into(),
            api_key: String::new(),
            model: "gemini".into(),
        };
        let err = generate(10, GenerationSource::Google, Some(incomplete))
            .expect_err("incomplete config should fail");
        assert!(
            err.to_string()
                .contains("Google AI Studio config is incomplete")
        );
    }

    #[test]
    fn groq_generation_requires_complete_config() {
        let err =
            generate(10, GenerationSource::Groq, None).expect_err("config should be required");
        assert!(err.to_string().contains("Groq config is missing"));

        let incomplete = ProviderConfig {
            api_url: "https://example.com".into(),
            api_key: "secret".into(),
            model: String::new(),
        };
        let err = generate(10, GenerationSource::Groq, Some(incomplete))
            .expect_err("incomplete config should fail");
        assert!(err.to_string().contains("Groq config is incomplete"));
    }

    #[test]
    fn normalize_sentence_filters_non_ascii_and_truncates() {
        let normalized = normalize::normalize_sentence("Hello\n世界  test\t123!", 12);
        assert!(normalized.is_ascii());
        assert!(normalized.chars().count() <= 12);
        assert!(!normalized.contains('世'));
        assert!(normalized.starts_with("Hello"));
    }
}
