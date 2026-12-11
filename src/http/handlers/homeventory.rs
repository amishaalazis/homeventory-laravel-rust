use laravel::prelude::*;
use laravel::view::View;

pub async fn index() -> View {
    view("homeventory", data! {
        app_name => "Homeventory",
        subtitle => "Sistem Pengelola Inventaris & Kebutuhan Rumah Tangga",
        total_items => 0
    })
}