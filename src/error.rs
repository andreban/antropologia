// Copyright 2026 Andre Cipriani Bandarra
// SPDX-License-Identifier: Apache-2.0

//! Error types for the Antropologia client.

use std::time::Duration;

use thiserror::Error;

/// Errors returned by the Antropologia client.
#[derive(Debug, Error)]
pub enum AntropologiaError {
    /// Network or HTTP transport error.
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON serialization or deserialization error.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// Error returned by the Anthropic API, either as an HTTP error status or as an `error`
    /// event in a stream.
    #[error("API error (status {status}, {error_type}): {message}")]
    Api {
        /// HTTP status. For an `error` event in a stream, the status of the stream response (200).
        status: reqwest::StatusCode,
        /// Error type, such as `invalid_request_error` or `overloaded_error`.
        error_type: String,
        /// Human-readable error message.
        message: String,
        /// The `request-id` header or `request_id` field, to quote when reporting issues.
        request_id: Option<String>,
        /// The `retry-after` header, in whole seconds, saying how long to wait before
        /// retrying. `None` when the header is missing or not a whole number, and for
        /// `error` events inside a stream.
        retry_after: Option<Duration>,
    },

    /// Stream error that will not go away on retry: an undecodable SSE line (for example a
    /// non-UTF-8 line), a line over a configured maximum length (none is configured today), or
    /// out-of-order stream events reported by [`crate::types::MessageAccumulator`].
    #[error("Stream error: {0}")]
    Stream(String),

    /// The SSE response body failed to read mid-stream, for example a reset connection or a
    /// truncated chunk. Transient: retrying may succeed, but the caller must decide whether
    /// output already received makes a retry unsafe.
    ///
    /// For a reqwest body failure the payload wraps the [`reqwest::Error`], reachable with
    /// [`std::io::Error::get_ref`] and a downcast. Stop reading the stream at the first error.
    #[error("Stream error: {0}")]
    StreamTransport(#[source] std::io::Error),
}

impl AntropologiaError {
    /// Whether retrying the same request may succeed: rate limits (429), server errors (5xx),
    /// overload (529), failures to connect or timeouts, and stream bodies that disconnect
    /// mid-response. Other transport errors, such as an invalid URL or header, fail the same
    /// way every time.
    ///
    /// For a stream, retrying restarts the response from the beginning, so events already
    /// received come again.
    pub fn is_retryable(&self) -> bool {
        match self {
            AntropologiaError::Http(error) => error.is_connect() || error.is_timeout(),
            AntropologiaError::Api {
                status, error_type, ..
            } => {
                status.as_u16() == 429
                    || status.is_server_error()
                    || matches!(
                        error_type.as_str(),
                        "rate_limit_error" | "overloaded_error" | "api_error"
                    )
            }
            AntropologiaError::StreamTransport(_) => true,
            AntropologiaError::Json(_) | AntropologiaError::Stream(_) => false,
        }
    }
}

/// Convenience type alias for [`Result<T, AntropologiaError>`].
pub type Result<T> = std::result::Result<T, AntropologiaError>;
