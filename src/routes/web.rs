use laravel::prelude::*;
use crate::http::handlers::{homeventory, auth};

pub fn routes(route: &mut Router) {
    route.get("/", homeventory::index);
    route.get("/homeventory", homeventory::index);

    // Autentikasi
    route.get("/register", auth::show_register);
    route.post("/register", auth::register);
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);

    // Halaman Dashboard (hanya bisa diakses jika sudah login)
    route.get("/dashboard", auth::dashboard);
    route.post("/logout", auth::logout);
}