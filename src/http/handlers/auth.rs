use laravel::prelude::*;
use laravel::view::View;
use laravel::http::Form;
use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::model::create;
use serde::Deserialize;
use crate::models::user::User;

#[derive(Deserialize)]
pub struct RegisterForm {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
}

// 1. Halaman Register
pub async fn show_register() -> View {
    view("auth/register", data! {})
}

// 2. Proses Register ke tabel users (MySQL)
pub async fn register(Form(input): Form<RegisterForm>) -> laravel::Result<Redirect> {
    User::create(create!(User {
        name: input.name,
        email: input.email,
        password: input.password,
    }))
    .await?;

    Ok(Redirect::to("/login"))
}

// 3. Halaman Login
pub async fn show_login() -> View {
    view("auth/login", data! {})
}

// 4. Proses Login & buat Session
pub async fn login(auth: Auth<User>, Form(input): Form<LoginForm>) -> laravel::Result<Redirect> {
    let password = Password::new(input.password);
    let success = auth.attempt(&input.email, &password).await?;

    if success {
        Ok(Redirect::to("/dashboard"))
    } else {
        Ok(Redirect::to("/login"))
    }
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