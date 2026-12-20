// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::thread;

const PASSWORD: &str = "correct horse";
const SESSION: &str = "uwsm start hyprland-uwsm.desktop";

fn secret_prompt() -> Response {
    Response::AuthMessage {
        auth_message_type: AuthMessageType::Secret,
        auth_message: "Password: ".to_owned(),
    }
}

#[derive(Debug, thiserror::Error)]
enum FakeGreetdFailure {
    #[error("the socket pair cannot be made")]
    Pair(#[from] io::Error),
    #[error("the fake greetd cannot talk")]
    Exchange(#[from] ExchangeError),
    #[error("the fake greetd stopped early")]
    Stopped,
}

type Played = Result<(Result<Verdict, LoginUnfinished>, Vec<Request>), FakeGreetdFailure>;

// Plays greetd: answers each request with the next scripted response and returns the requests.
fn log_in_against(script: Vec<Response>) -> Played {
    let (greeter, mut greetd) = UnixStream::pair()?;
    let played = thread::spawn(move || -> Result<Vec<Request>, ExchangeError> {
        let mut heard = Vec::new();
        for response in script {
            heard.push(Request::read_from(&mut greetd)?);
            response.write_to(&mut greetd)?;
        }
        Ok(heard)
    });
    let login = GreetdLogin::new(PathBuf::new(), "noah".to_owned(), SESSION.to_owned());
    let outcome = login.log_in_through(greeter, PASSWORD);
    let heard = played
        .join()
        .map_err(|_panic| FakeGreetdFailure::Stopped)??;
    Ok((outcome, heard))
}

#[test]
fn an_accepted_password_starts_the_session() -> Result<(), FakeGreetdFailure> {
    let (outcome, heard) =
        log_in_against(vec![secret_prompt(), Response::Success, Response::Success])?;
    assert!(matches!(outcome, Ok(Verdict::Accepted)));
    assert!(matches!(
        heard.as_slice(),
        [
            Request::CreateSession { username },
            Request::PostAuthMessageResponse { response: Some(answer) },
            Request::StartSession { cmd, env },
        ] if username == "noah" && answer == PASSWORD && cmd == &[SESSION] && env.is_empty()
    ));
    Ok(())
}

#[test]
fn a_wrong_password_is_rejected_and_the_login_cancelled() -> Result<(), FakeGreetdFailure> {
    let wrong = Response::Error {
        error_type: ErrorType::AuthError,
        description: "pam_authenticate: AUTH_ERR".to_owned(),
    };
    let (outcome, heard) = log_in_against(vec![secret_prompt(), wrong, Response::Success])?;
    assert!(matches!(outcome, Ok(Verdict::Rejected)));
    assert!(matches!(
        heard.as_slice(),
        [
            Request::CreateSession { .. },
            Request::PostAuthMessageResponse { .. },
            Request::CancelSession,
        ]
    ));
    Ok(())
}

#[test]
fn a_second_question_is_left_unanswered_and_the_login_cancelled() -> Result<(), FakeGreetdFailure> {
    let (outcome, heard) =
        log_in_against(vec![secret_prompt(), secret_prompt(), Response::Success])?;
    assert!(matches!(
        outcome,
        Err(LoginUnfinished::UnansweredQuestion(_))
    ));
    assert!(matches!(heard.last(), Some(Request::CancelSession)));
    Ok(())
}

#[test]
fn a_refused_session_start_cancels_the_login() -> Result<(), FakeGreetdFailure> {
    let refusal = Response::Error {
        error_type: ErrorType::Error,
        description: "session start failed".to_owned(),
    };
    let (outcome, heard) = log_in_against(vec![
        secret_prompt(),
        Response::Success,
        refusal,
        Response::Success,
    ])?;
    assert!(matches!(outcome, Err(LoginUnfinished::Refused(_))));
    assert!(matches!(heard.last(), Some(Request::CancelSession)));
    Ok(())
}
