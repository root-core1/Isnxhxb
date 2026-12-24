use photon::error::PhotonError;

#[test]

fn test_error_message() {
    let error = PhotonError::new("Unexpected character", 2, 5);

    assert_eq!(
        error.to_string(),
        "Error at line: 2, column 5: Unexpected character"
    );
}
