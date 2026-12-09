//! OTIUM fork only: the terminal settings pay-server's loop and lab taps use (config/settings_pay_server.yaml).

#[cfg(test)]
mod tests {
    use emvpt::EmvConnection;

    #[test]
    fn pay_server_settings_send_every_tap_online_without_oda() {
        // Arrange
        let expected = (Some(vec!["00".to_string()]), true, false);

        // Act
        let connection = EmvConnection::new("config/settings_pay_server.yaml").unwrap();

        // Assert
        let terminal = &connection.settings.terminal;
        let ttq = &terminal.terminal_transaction_qualifiers;
        let actual = (
            terminal
                .online_approved_authorisation_response_codes
                .clone(),
            ttq.online_cryptogram_required,
            ttq.offline_data_authentication_for_online_authorizations_supported,
        );
        assert_eq!(actual, expected);
    }

    #[test]
    fn pay_server_settings_are_a_usd_terminal_in_the_us() {
        // Arrange
        let expected = (Some("0840"), Some("0840"));

        // Act
        let connection = EmvConnection::new("config/settings_pay_server.yaml").unwrap();

        // Assert
        let default_tags = &connection.settings.default_tags;
        let actual = (
            default_tags.get("9F1A").map(String::as_str),
            default_tags.get("5F2A").map(String::as_str),
        );
        assert_eq!(actual, expected);
    }
}
