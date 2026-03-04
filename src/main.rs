mod handlers;
mod models;

use actix_web::guard;
use actix_web::{web, App, HttpServer};
use tera::Tera;

use handlers::{files, index, lang, notfound, page};
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let tera = Tera::new("assets/**/*").unwrap();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(tera.clone()))
            .route("/", web::get().to(index))
            .route("/static/{file}", web::get().to(files))
            .route(
                "/{lang}",
                web::get()
                    .guard(guard::fn_guard(|ctx| !ctx.head().uri.path().contains('.')))
                    .to(lang),
            )
            .route(
                "/{lang}/{page}",
                web::get()
                    .guard(guard::fn_guard(|ctx| !ctx.head().uri.path().contains('.')))
                    .to(page),
            )
            .default_service(web::route().to(notfound))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
