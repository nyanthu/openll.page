use actix_files::NamedFile;
use actix_web::{web, HttpResponse, Responder, Result};
use std::path::PathBuf;
use tera::{Context, Tera};

use crate::models::{Status, FilePath, PagePath, LangPath};

fn create_context(status: &Status) -> Context {
    let mut ctx = Context::new();
    ctx.insert("status", status);
    ctx
}

pub async fn index(tmpl: web::Data<Tera>) -> impl Responder {
    let status = Status {
        status: "Successful".to_string(),
        lang: "lang".to_string(),
    };

    let ctx = create_context(&status);
    let rendered = tmpl.render("index.html", &ctx).unwrap();
    HttpResponse::Ok().content_type("text/html").body(rendered)
}

pub async fn files(path: web::Path<FilePath>) -> Result<NamedFile> {
    let path = path.into_inner();
    println!("{}", path.file);
    let filepath = PathBuf::from(format!("static/{}", path.file));
    Ok(NamedFile::open(filepath)?)
}

pub async fn page(path: web::Path<PagePath>, tmpl: web::Data<Tera>) -> impl Responder {
    let path = path.into_inner();

    let status = Status {
        status: "Successful".to_string(),
        lang: path.lang.clone(),
    };

    let ctx = create_context(&status);
    let template_path = format!("{}/{}.html", path.lang, path.page);
    println!("{}", template_path);
    
    match tmpl.render(&template_path, &ctx) {
        Ok(rendered) => HttpResponse::Ok().content_type("text/html").body(rendered),
        Err(_) => HttpResponse::NotFound()
            .content_type("text/html")
            .body("Page not found"),
    }
}

pub async fn lang(path: web::Path<LangPath>, tmpl: web::Data<Tera>) -> impl Responder {
    let path = path.into_inner();

    let status = Status {
        status: "Successful".to_string(),
        lang: path.lang.clone(),
    };

    let ctx = create_context(&status);
    let template_path = format!("{}/index.html", path.lang);
    println!("{}", template_path);
    
    match tmpl.render(&template_path, &ctx) {
        Ok(rendered) => HttpResponse::Ok().content_type("text/html").body(rendered),
        Err(_) => HttpResponse::NotFound()
            .content_type("text/html")
            .body("Page not found"),
    }
}

pub async fn notfound(tmpl: web::Data<Tera>) -> impl Responder {
    let status = Status {
        status: "404: NotFound".to_string(),
        lang: "unknown".to_string(),
    };

    let ctx = create_context(&status);
    println!("NotFound");
    
    match tmpl.render("404.html", &ctx) {
        Ok(rendered) => HttpResponse::Ok().content_type("text/html").body(rendered),
        Err(_) => HttpResponse::NotFound()
            .content_type("text/html")
            .body("Page not found"),
    }
}
