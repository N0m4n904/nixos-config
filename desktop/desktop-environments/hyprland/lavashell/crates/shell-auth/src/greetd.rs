// SPDX-License-Identifier: GPL-3.0-only
#[cfg(test)]
mod tests;

use crate::Verdict;
use greetd_ipc::codec::{Error as ExchangeError, SyncCodec};
use greetd_ipc::{AuthMessageType, ErrorType, Request, Response};
use std::io;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use zeroize::Zeroize;

#[derive(Debug, thiserror::Error)]
pub enum LoginUnfinished {
    #[error("greetd cannot be reached at {}", socket.display())]
    Unreachable {
        socket: PathBuf,
        #[source]
        cause: io::Error,
    },
    #[error("the exchange with greetd broke off")]
    Exchange(#[from] ExchangeError),
    #[error("greetd refused the login: {0}")]
    Refused(String),
    #[error("greetd asked a question a password does not answer: {0}")]
    UnansweredQuestion(String),
}

// Logs one user in through greetd: the password is checked by greetd's PAM service, and once it
// is accepted greetd runs the session command after the greeter exits.
pub struct GreetdLogin {
    socket: PathBuf,
    user: String,
    session_command: String,
}

impl GreetdLogin {
    // The session command is one shell command line: greetd joins the command it is given with
    // spaces and runs it through the shell of the user.
    #[must_use]
    pub fn new(socket: PathBuf, user: String, session_command: String) -> Self {
        Self {
            socket,
            user,
            session_command,
        }
    }

    pub fn log_in(&self, password: &str) -> Result<Verdict, LoginUnfinished> {
        let stream =
            UnixStream::connect(&self.socket).map_err(|cause| LoginUnfinished::Unreachable {
                socket: self.socket.clone(),
                cause,
            })?;
        self.log_in_through(stream, password)
    }

    fn log_in_through(
        &self,
        stream: impl io::Read + io::Write,
        password: &str,
    ) -> Result<Verdict, LoginUnfinished> {
        let mut greetd = Conversation(stream);
        let outcome = greetd
            .authenticate(&self.user, password)
            .and_then(|verdict| match verdict {
                Verdict::Accepted => greetd.start(&self.session_command).map(|()| verdict),
                Verdict::Rejected => Ok(verdict),
            });
        if !matches!(outcome, Ok(Verdict::Accepted)) {
            greetd.cancel();
        }
        outcome
    }
}

struct Conversation<S>(S);

impl<S: io::Read + io::Write> Conversation<S> {
    fn authenticate(&mut self, user: &str, password: &str) -> Result<Verdict, LoginUnfinished> {
        let mut unanswered = Some(password);
        let mut response = self.ask(&Request::CreateSession {
            username: user.to_owned(),
        })?;
        loop {
            response = match response {
                Response::Success => return Ok(Verdict::Accepted),
                Response::Error {
                    error_type: ErrorType::AuthError,
                    ..
                } => return Ok(Verdict::Rejected),
                Response::Error {
                    error_type: ErrorType::Error,
                    description,
                } => return Err(LoginUnfinished::Refused(description)),
                Response::AuthMessage {
                    auth_message_type: AuthMessageType::Secret,
                    auth_message,
                } => match unanswered.take() {
                    Some(password) => self.answer_secret(password)?,
                    None => return Err(LoginUnfinished::UnansweredQuestion(auth_message)),
                },
                Response::AuthMessage {
                    auth_message_type: AuthMessageType::Visible,
                    auth_message,
                } => return Err(LoginUnfinished::UnansweredQuestion(auth_message)),
                Response::AuthMessage {
                    auth_message_type: AuthMessageType::Info | AuthMessageType::Error,
                    auth_message,
                } => {
                    log::info!("greetd says: {auth_message}");
                    self.ask(&Request::PostAuthMessageResponse { response: None })?
                }
            };
        }
    }

    fn start(&mut self, command: &str) -> Result<(), LoginUnfinished> {
        let start = Request::StartSession {
            cmd: vec![command.to_owned()],
            env: Vec::new(),
        };
        match self.ask(&start)? {
            Response::Success => Ok(()),
            Response::Error { description, .. } => Err(LoginUnfinished::Refused(description)),
            Response::AuthMessage { auth_message, .. } => {
                Err(LoginUnfinished::UnansweredQuestion(auth_message))
            }
        }
    }

    fn cancel(&mut self) {
        match self.ask(&Request::CancelSession) {
            Ok(Response::Success) => {}
            Ok(refusal) => log::warn!("greetd did not cancel the login: {refusal:?}"),
            Err(failure) => log::warn!("the login cannot be cancelled: {failure}"),
        }
    }

    // The codec serializes into a buffer of its own, which is dropped without being wiped; only
    // the copy held here is.
    fn answer_secret(&mut self, password: &str) -> Result<Response, LoginUnfinished> {
        let answer = Request::PostAuthMessageResponse {
            response: Some(password.to_owned()),
        };
        let response = self.ask(&answer);
        if let Request::PostAuthMessageResponse {
            response: Some(mut secret),
        } = answer
        {
            secret.zeroize();
        }
        response
    }

    fn ask(&mut self, request: &Request) -> Result<Response, LoginUnfinished> {
        request.write_to(&mut self.0)?;
        Ok(Response::read_from(&mut self.0)?)
    }
}
