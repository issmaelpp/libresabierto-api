use laravel::mail::{Mailable, Message};

#[derive(Debug, Clone)]
pub struct ApiPasswordResetEmail {
    pub name: String,
    pub token: String,
    pub expires_in_minutes: u64,
}

impl Mailable for ApiPasswordResetEmail {
    fn build(&self) -> laravel::Result<Message> {
        let body = format!(
            "Hello {},\n\n\
            Use the following password reset token in POST /api/v1/reset-password:\n\n\
            {}\n\n\
            This token expires in {} minutes and can only be used once.\n\n\
            If you did not request a password reset, you can ignore this email.",
            self.name, self.token, self.expires_in_minutes
        );

        Ok(Message::new().subject("Reset your password").text(body))
    }
}
