#![allow(dead_code)]

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Request {
    Ping,
    Time,
    Echo(String),
    Quit,
}

pub(super) enum Response {
    Pong,
    Time(String),
    Echo(String),
    Bye,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ProtocolError {
    InvalidRequest,
    UnknownCommand,
}

impl TryFrom<&str> for Request {
    type Error = ProtocolError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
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

#[cfg(test)]
mod protocl_test {
    use super::*;

    #[test]
    fn parses_valid_no_arg_commands() {
        assert_eq!(Request::try_from("PING"), Ok(Request::Ping));
        assert_eq!(Request::try_from("TIME"), Ok(Request::Time));
        assert_eq!(Request::try_from("QUIT"), Ok(Request::Quit));
    }

    #[test]
    fn strips_line_terminators_and_leading_whitespace() {
        assert_eq!(Request::try_from("PING\n"), Ok(Request::Ping));
        assert_eq!(Request::try_from("PING\r\n"), Ok(Request::Ping));
        assert_eq!(Request::try_from("   TIME\r\n"), Ok(Request::Time));
        assert_eq!(Request::try_from("\tQUIT\n"), Ok(Request::Quit));
    }

    #[test]
    fn parses_echo_with_arguments() {
        assert_eq!(
            Request::try_from("ECHO hello world\r\n"),
            Ok(Request::Echo("hello world".to_string()))
        );
        // Preserves trailing spaces in the ECHO payload
        assert_eq!(
            Request::try_from("ECHO hello   \n"),
            Ok(Request::Echo("hello   ".to_string()))
        );
        // Empty ECHO payload
        assert_eq!(
            Request::try_from("ECHO\r\n"),
            Ok(Request::Echo(String::new()))
        );
    }

    #[test]
    fn rejects_unexpected_arguments() {
        assert_eq!(
            Request::try_from("PING extra"),
            Err(ProtocolError::InvalidRequest)
        );
        assert_eq!(
            Request::try_from("TIME now\r\n"),
            Err(ProtocolError::InvalidRequest)
        );
        assert_eq!(
            Request::try_from("QUIT please"),
            Err(ProtocolError::InvalidRequest)
        );
        // Trailing space counts as an empty argument after split_once(' ')
        assert_eq!(
            Request::try_from("PING "),
            Err(ProtocolError::InvalidRequest)
        );
    }

    #[test]
    fn rejects_unknown_or_empty_commands() {
        assert_eq!(
            Request::try_from("UNKNOWN"),
            Err(ProtocolError::UnknownCommand)
        );
        assert_eq!(
            Request::try_from("ping"), // Case-sensitive check
            Err(ProtocolError::UnknownCommand)
        );
        assert_eq!(Request::try_from(""), Err(ProtocolError::InvalidRequest));
        assert_eq!(
            Request::try_from("   \r\n"),
            Err(ProtocolError::InvalidRequest)
        );
    }
}
