// Copyright 2026 Andre Cipriani Bandarra
// SPDX-License-Identifier: Apache-2.0

use std::io;

use super::*;

fn parse_error(
    event: std::result::Result<ServerSentEvent, LinesCodecError>,
) -> anyhow::Result<AntropologiaError> {
    let Some(Err(err)) = AntropologiaClient::parse_sse_event(event) else {
        anyhow::bail!("expected an error item");
    };
    Ok(err)
}

#[test]
fn parse_sse_event_classifies_io_errors_as_retryable() -> anyhow::Result<()> {
    let io_error = io::Error::other("connection reset by peer");

    let err = parse_error(Err(LinesCodecError::Io(io_error)))?;

    let AntropologiaError::StreamTransport(_) = err else {
        anyhow::bail!("expected StreamTransport, got {err:?}");
    };
    assert!(err.is_retryable());
    assert_eq!(err.to_string(), "Stream error: connection reset by peer");
    Ok(())
}

#[test]
fn parse_sse_event_classifies_max_line_length_as_not_retryable() -> anyhow::Result<()> {
    let err = parse_error(Err(LinesCodecError::MaxLineLengthExceeded))?;

    let AntropologiaError::Stream(ref message) = err else {
        anyhow::bail!("expected Stream, got {err:?}");
    };
    assert_eq!(message, "max line length exceeded");
    assert!(!err.is_retryable());
    Ok(())
}

#[test]
fn parse_sse_event_classifies_invalid_utf8_as_not_retryable() -> anyhow::Result<()> {
    let io_error = io::Error::new(ErrorKind::InvalidData, "Unable to decode input as UTF8");

    let err = parse_error(Err(LinesCodecError::Io(io_error)))?;

    let AntropologiaError::Stream(_) = err else {
        anyhow::bail!("expected Stream, got {err:?}");
    };
    assert!(!err.is_retryable());
    Ok(())
}

#[test]
fn parse_sse_event_maps_malformed_json_to_json_error() -> anyhow::Result<()> {
    let event = ServerSentEvent {
        data: Some("{not json".into()),
        ..Default::default()
    };

    let err = parse_error(Ok(event))?;

    let AntropologiaError::Json(_) = err else {
        anyhow::bail!("expected Json, got {err:?}");
    };
    assert!(!err.is_retryable());
    Ok(())
}
