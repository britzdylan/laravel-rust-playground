use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Welcome aboard")]
pub struct Welcome {
    pub first_name: String,
    pub dashboard_url: String,
}

#[derive(Mailable)]
#[mail(subject = "Your password was changed")]
pub struct PasswordChanged {
    pub first_name: String,
}
