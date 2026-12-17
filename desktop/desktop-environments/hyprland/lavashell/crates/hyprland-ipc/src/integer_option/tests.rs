// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[test]
fn the_rounding_reads_from_the_answer_of_getoption() -> Result<(), RequestError> {
    let answer = r#"{"option": "decoration:rounding", "int": 7, "set": true}"#;
    assert_eq!(IntegerOption::WindowRounding.value_from_json(answer)?, 7);
    Ok(())
}

#[test]
fn an_answer_without_an_integer_is_refused() {
    assert!(matches!(
        IntegerOption::WindowRounding.value_from_json("no such option"),
        Err(RequestError::Option {
            option: "decoration:rounding",
            ..
        })
    ));
}
