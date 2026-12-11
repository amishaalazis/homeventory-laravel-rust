use laravel::prelude::*;
use laravel::view::View;
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::model::create;
use laravel::validation::{Valid, Validate};
use serde::Deserialize;
use crate::models::User;

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct RegisterForm {
    #[validate(required)]
    pub name: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
}

#[derive(Deserialize, Validate)]
#[validate(anyone)]
pub struct LoginForm {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

// 1. Halaman Register
pub async fn show_register() -> View {
    view("auth.register", data! {})
}

// 2. Proses Register ke tabel users (MySQL)
pub async fn register(Valid(input): Valid<RegisterForm>) -> laravel::Result<Redirect> {
    create!(User {
        name: input.name,
        email: input.email,
        password: input.password,
    })
    .await?;

    Ok(Redirect::to("/login"))
}

// 3. Halaman Login
pub async fn show_login() -> View {
    view("auth.login", data! {})
}

// 4. Proses Login & buat Session
pub async fn login(auth: Auth<User>, Valid(input): Valid<LoginForm>) -> laravel::Result<Redirect> {
    auth.attempt(&input.email, &input.password).await?;

    Ok(Redirect::to("/dashboard"))
}

// 5. Halaman Dashboard (wajib login)
pub async fn dashboard(Authenticated(user): Authenticated<User>) -> View {
    view("dashboard", data! {
        user_name => user.name,
        user_email => user.email,
    })
}

// 6. Proses Logout
pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}