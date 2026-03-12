use crate::model::{AppError, AppResult, Detection};

pub fn analyze_content(content: &str) -> (String, Vec<Detection>) {
    let mut detections = Vec::new();

    let email_count = count_emails(content);
    if email_count > 0 {
        detections.push(Detection {
            kind: "email".to_string(),
            severity: "low".to_string(),
            action: "warn".to_string(),
            count: email_count,
        });
    }

    let phone_count = count_phone_like(content);
    if phone_count > 0 {
        detections.push(Detection {
            kind: "phone".to_string(),
            severity: "low".to_string(),
            action: "warn".to_string(),
            count: phone_count,
        });
    }

    let api_key_count = count_secret_tokens(content);
    if api_key_count > 0 {
        detections.push(Detection {
            kind: "api_token".to_string(),
            severity: "high".to_string(),
            action: "mask".to_string(),
            count: api_key_count,
        });
    }

    let password_count = count_password_like(content);
    if password_count > 0 {
        detections.push(Detection {
            kind: "password_like".to_string(),
            severity: "high".to_string(),
            action: "mask".to_string(),
            count: password_count,
        });
    }

    let sensitivity = overall_sensitivity(&detections);
    (sensitivity, detections)
}

pub fn redact_content(content: &str, policy: &str) -> AppResult<(String, Vec<String>)> {
    let (_, detections) = analyze_content(content);
    let mut transforms = vec!["analyzed".to_string()];

    match policy {
        "warn" => Ok((content.to_string(), transforms)),
        "mask" => {
            let mut output = content.to_string();
            if detections.iter().any(|d| d.kind == "email") {
                output = replace_tokens_preserve_whitespace(
                    &output,
                    looks_like_email,
                    "[REDACTED_EMAIL]",
                );
            }
            if detections.iter().any(|d| d.kind == "phone") {
                output = replace_tokens_preserve_whitespace(
                    &output,
                    looks_like_phone,
                    "[REDACTED_PHONE]",
                );
            }
            if detections.iter().any(|d| d.kind == "api_token") {
                output = replace_tokens_preserve_whitespace(
                    &output,
                    looks_like_secret_token,
                    "[REDACTED_TOKEN]",
                );
            }
            if detections.iter().any(|d| d.kind == "password_like") {
                output = mask_password_lines(&output);
            }
            transforms.push("redacted".to_string());
            Ok((output, transforms))
        }
        "block" => {
            if detections.is_empty() {
                Ok((content.to_string(), transforms))
            } else {
                Err(AppError::new(
                    "policy blocked export because sensitive content was detected",
                    3,
                ))
            }
        }
        other => Err(AppError::new(
            format!("unsupported redact policy: {other}"),
            1,
        )),
    }
}

fn overall_sensitivity(detections: &[Detection]) -> String {
    if detections.iter().any(|d| d.severity == "high") {
        "high".to_string()
    } else if detections.iter().any(|d| d.severity == "low") {
        "low".to_string()
    } else {
        "none".to_string()
    }
}

fn count_emails(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|token| looks_like_email(token))
        .count()
}

fn count_phone_like(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|token| looks_like_phone(token))
        .count()
}

fn count_secret_tokens(content: &str) -> usize {
    content
        .split_whitespace()
        .filter(|token| looks_like_secret_token(token))
        .count()
}

fn count_password_like(content: &str) -> usize {
    content
        .lines()
        .filter(|line| {
            let lower = line.to_lowercase();
            lower.contains("password") || lower.contains("secret=") || lower.contains("token=")
        })
        .count()
}

fn replace_tokens_preserve_whitespace<F>(content: &str, matcher: F, replacement: &str) -> String
where
    F: Fn(&str) -> bool,
{
    let mut output = String::new();
    let mut token = String::new();

    for ch in content.chars() {
        if ch.is_whitespace() {
            if !token.is_empty() {
                if matcher(&token) {
                    output.push_str(replacement);
                } else {
                    output.push_str(&token);
                }
                token.clear();
            }
            output.push(ch);
        } else {
            token.push(ch);
        }
    }

    if !token.is_empty() {
        if matcher(&token) {
            output.push_str(replacement);
        } else {
            output.push_str(&token);
        }
    }

    output
}

fn mask_password_lines(content: &str) -> String {
    content
        .lines()
        .map(|line| {
            let lower = line.to_lowercase();
            if lower.contains("password") || lower.contains("secret=") || lower.contains("token=") {
                if let Some((left, _)) = line.split_once('=') {
                    format!("{}=[REDACTED_SECRET]", left)
                } else if let Some((left, _)) = line.split_once(':') {
                    format!("{}: [REDACTED_SECRET]", left)
                } else {
                    "[REDACTED_SECRET_LINE]".to_string()
                }
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn looks_like_email(token: &str) -> bool {
    let token = token.trim_matches(|c: char| ",;:()[]{}<>\"'".contains(c));
    let mut parts = token.split('@');
    let left = parts.next().unwrap_or_default();
    let right = parts.next().unwrap_or_default();
    !left.is_empty() && right.contains('.') && parts.next().is_none()
}

fn looks_like_phone(token: &str) -> bool {
    let cleaned = token.trim_matches(|c: char| ",;:()[]{}<>\"'".contains(c));
    if cleaned.chars().any(|c| c.is_ascii_alphabetic()) {
        return false;
    }
    if !cleaned
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '(' | ')' | ' '))
    {
        return false;
    }
    let digits = cleaned.chars().filter(|c| c.is_ascii_digit()).count();
    digits >= 8
}

fn looks_like_secret_token(token: &str) -> bool {
    let lower = token.to_lowercase();
    lower.starts_with("sk-")
        || lower.starts_with("bearer")
        || lower.contains("api_key")
        || lower.contains("api-key")
        || lower.contains("secret_key")
        || lower.contains("x-api-key")
}

#[cfg(test)]
mod tests {
    use super::{analyze_content, redact_content};

    #[test]
    fn detects_secret_and_email() {
        let (sensitivity, detections) =
            analyze_content("email me at test@example.com bearer sk-123456");
        assert_eq!(sensitivity, "high");
        assert!(detections.iter().any(|d| d.kind == "email"));
        assert!(detections.iter().any(|d| d.kind == "api_token"));
    }

    #[test]
    fn masks_sensitive_content() {
        let (output, transforms) =
            redact_content("contact test@example.com token=abcd", "mask").unwrap();
        assert!(output.contains("[REDACTED_EMAIL]") || output.contains("[REDACTED_SECRET]"));
        assert!(transforms.iter().any(|t| t == "redacted"));
    }

    #[test]
    fn does_not_treat_sk_token_as_phone() {
        let (_, detections) = analyze_content("Authorization: Bearer sk-demo-123456789");
        assert!(!detections.iter().any(|d| d.kind == "phone"));
    }
}
