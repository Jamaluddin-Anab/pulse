use std::str::FromStr;

use chrono::Utc;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Request {
    Ping,
    Time,
    Echo(String),
    Quit,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Response {
    Pong,
    Time(String),
    Echo(String),
    Bye,
    Error(ProtocolError),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ProtocolError {
    InvalidRequest,
    UnknownCommand,
}

impl FromStr for Request {
    type Err = ProtocolError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let line = value.trim_end_matches(['\r', '\n']).trim_start();
        match line.split_once(' ') {
            None => match line {
                "PING" => Ok(Self::Ping),
                "TIME" => Ok(Self::Time),
                "QUIT" => Ok(Self::Quit),
                "ECHO" => Ok(Self::Echo(String::new())),
                "" => Err(ProtocolError::InvalidRequest),
                _ => Err(ProtocolError::UnknownCommand),
            },
            Some((command, arg)) => match command {
                "PING" | "TIME" | "QUIT" => Err(ProtocolError::InvalidRequest),
                "ECHO" => Ok(Self::Echo(arg.to_string())),
                "" => Err(ProtocolError::InvalidRequest),
                _ => Err(ProtocolError::UnknownCommand),
            },
        }
    }
}

impl From<ProtocolError> for Response {
    fn from(value: ProtocolError) -> Self {
        Response::Error(value)
    }
}

impl Response {
    pub(super) fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Pong => b"PONG\n".to_vec(),
            Self::Time(time) => format!("{time}\n").into_bytes(),
            Self::Echo(message) => format!("{message}\n").into_bytes(),
            Self::Bye => b"BYE\n".to_vec(),
            Self::Error(ProtocolError::InvalidRequest) => b"ERR INVALID_REQUEST\n".to_vec(),
            Self::Error(ProtocolError::UnknownCommand) => b"ERR UNKNOWN_COMMAND\n".to_vec(),
        }
    }
}

fn handle_request(request: Request) -> Response {
    match request {
        Request::Ping => Response::Pong,
        Request::Time => Response::Time(Utc::now().format("%Y-%m-%d %H:%M:%S UTC").to_string()),
        Request::Echo(message) => Response::Echo(message),
        Request::Quit => Response::Bye,
    }
}

pub(super) fn process_request(request: &str) -> Response {
    match Request::from_str(request) {
        Ok(req) => handle_request(req),
        Err(err) => err.into(),
    }
}

#[cfg(test)]
mod protocol_response_test {
    use super::*;

    #[test]
    fn test_ping_produce_pong() {
        assert_eq!(handle_request(Request::Ping), Response::Pong);
    }

    #[test]
    fn test_echo_return_same_message() {
        assert_eq!(
            handle_request(Request::Echo("Hello Rust".to_string())),
            Response::Echo("Hello Rust".to_string())
        );
    }

    #[test]
    fn test_time_produce_non_empty_response() {
        let time = handle_request(Request::Time);
        match time {
            Response::Time(timestamp) => assert!(!timestamp.is_empty()),
            _ => panic!("expected time."),
        };
    }

    #[test]
    fn test_quite_produce_bye() {
        assert_eq!(handle_request(Request::Quit), Response::Bye);
    }

    #[test]
    fn test_response_serialization_include_newline() {
        assert_eq!(Response::Pong.to_bytes(), b"PONG\n");
        assert_eq!(Response::Bye.to_bytes(), b"BYE\n");
        assert_eq!(Response::Echo("Rust".to_string()).to_bytes(), b"Rust\n");
        assert_eq!(
            Response::Time("2026-11-29 11:21:42 UTC".to_string()).to_bytes(),
            b"2026-11-29 11:21:42 UTC\n"
        );
    }

    #[test]
    fn test_unknown_command_become_err_unknown_command() {
        let response: Response = ProtocolError::UnknownCommand.into();
        assert_eq!(response.to_bytes(), b"ERR UNKNOWN_COMMAND\n");
    }

    #[test]
    fn test_invalid_request_become_err_invalid_request() {
        let response = Response::from(ProtocolError::InvalidRequest);
        assert_eq!(response.to_bytes(), b"ERR INVALID_REQUEST\n");
    }

    #[test]
    fn test_process_request() {
        assert_eq!(process_request("PING\n"), Response::Pong);
        assert_eq!(
            process_request("ECHO hello\n"),
            Response::Echo("hello".to_string())
        );
        assert_eq!(process_request("QUIT\n"), Response::Bye);
        assert_eq!(
            process_request("UNKNOWN\n"),
            Response::Error(ProtocolError::UnknownCommand)
        );
        assert_eq!(
            process_request("PING now\n"),
            Response::Error(ProtocolError::InvalidRequest)
        );
        assert_eq!(
            process_request(""),
            Response::Error(ProtocolError::InvalidRequest)
        );
        match process_request("TIME\n") {
            Response::Time(time) => assert!(!time.is_empty()),
            response => panic!("Expected Time response, got {response:?}"),
        }
    }
}

#[cfg(test)]
mod protocol_request_test {
    use super::*;

    #[test]
    fn parses_valid_no_arg_commands() {
        assert_eq!(Request::from_str("PING"), Ok(Request::Ping));
        assert_eq!(Request::from_str("TIME"), Ok(Request::Time));
        assert_eq!(Request::from_str("QUIT"), Ok(Request::Quit));
    }

    #[test]
    fn strips_line_terminators_and_leading_whitespace() {
        assert_eq!(Request::from_str("PING\n"), Ok(Request::Ping));
        assert_eq!(Request::from_str("PING\r\n"), Ok(Request::Ping));
        assert_eq!(Request::from_str("   TIME\r\n"), Ok(Request::Time));
        assert_eq!(Request::from_str("\tQUIT\n"), Ok(Request::Quit));
    }

    #[test]
    fn parses_echo_with_arguments() {
        assert_eq!(
            Request::from_str("ECHO hello world\r\n"),
            Ok(Request::Echo("hello world".to_string()))
        );
        // Preserves trailing spaces in the ECHO payload
        assert_eq!(
            Request::from_str("ECHO hello   \n"),
            Ok(Request::Echo("hello   ".to_string()))
        );
        // Empty ECHO payload
        assert_eq!(
            Request::from_str("ECHO\r\n"),
            Ok(Request::Echo(String::new()))
        );
    }

    #[test]
    fn rejects_unexpected_arguments() {
        assert_eq!(
            Request::from_str("PING extra"),
            Err(ProtocolError::InvalidRequest)
        );
        assert_eq!(
            Request::from_str("TIME now\r\n"),
            Err(ProtocolError::InvalidRequest)
        );
        assert_eq!(
            Request::from_str("QUIT please"),
            Err(ProtocolError::InvalidRequest)
        );
        // Trailing space counts as an empty argument after split_once(' ')
        assert_eq!(
            Request::from_str("PING "),
            Err(ProtocolError::InvalidRequest)
        );
    }

    #[test]
    fn rejects_unknown_or_empty_commands() {
        assert_eq!(
            Request::from_str("UNKNOWN"),
            Err(ProtocolError::UnknownCommand)
        );
        assert_eq!(
            Request::from_str("ping"), // Case-sensitive check
            Err(ProtocolError::UnknownCommand)
        );
        assert_eq!(Request::from_str(""), Err(ProtocolError::InvalidRequest));
        assert_eq!(
            Request::from_str("   \r\n"),
            Err(ProtocolError::InvalidRequest)
        );
    }
}
