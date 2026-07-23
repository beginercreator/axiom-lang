// src/web.rs

use actix_web::{get, App, HttpResponse, HttpServer, Responder, web};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone)]
pub struct WebAppState {
    pub title: Arc<Mutex<String>>,
    pub texts: Arc<Mutex<Vec<String>>>,
    pub buttons: Arc<Mutex<Vec<(String, String)>>>,
}

// Static App State untuk Live Update tanpa library pihak ketiga
static GLOBAL_WEB_STATE: OnceLock<WebAppState> = OnceLock::new();

fn get_global_state() -> WebAppState {
    GLOBAL_WEB_STATE.get_or_init(|| WebAppState {
        title: Arc::new(Mutex::new("Axiom Web".into())),
        texts: Arc::new(Mutex::new(Vec::new())),
        buttons: Arc::new(Mutex::new(Vec::new())),
    }).clone()
}

#[get("/")]
async fn index(data: web::Data<WebAppState>) -> impl Responder {
    let mut html = String::new();
    let title = data.title.lock().unwrap().clone();
    let texts = data.texts.lock().unwrap().clone();
    let buttons = data.buttons.lock().unwrap().clone();

    html.push_str("<!DOCTYPE html><html><head>");
    html.push_str("<meta charset='UTF-8'>");
    html.push_str("<title>");
    html.push_str(&title);
    html.push_str("</title>");
    html.push_str("<style>");
    html.push_str("body { font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif; background-color: #0f172a; color: #f8fafc; padding: 40px; display: flex; justify-content: center; }");
    html.push_str(".card { background: #1e293b; border-radius: 12px; padding: 28px; max-width: 600px; width: 100%; box-shadow: 0 10px 25px rgba(0,0,0,0.5); border: 1px solid #334155; }");
    html.push_str("h1 { color: #38bdf8; margin-bottom: 8px; font-size: 24px; }");
    html.push_str("p { color: #94a3b8; font-size: 15px; line-height: 1.6; margin-bottom: 10px; }");
    html.push_str(".btn { background: #0284c7; color: white; border: none; padding: 10px 18px; border-radius: 8px; font-weight: bold; cursor: pointer; transition: 0.2s; font-size: 14px; margin-right: 8px; margin-top: 12px; }");
    html.push_str(".btn:hover { background: #0369a1; }");
    html.push_str("</style></head><body>");

    html.push_str("<div class='card'>");
    html.push_str("<h1>");
    html.push_str(&title);
    html.push_str("</h1>");
    html.push_str("<hr style='border-color: #334155; margin: 16px 0;'>");

    for txt in &texts {
        html.push_str("<p>");
        html.push_str(txt);
        html.push_str("</p>");
    }

    html.push_str("<div style='margin-top: 16px;'>");
    for (label, _callback) in &buttons {
        html.push_str("<button class='btn' onclick='alert(\"Callback Axiom dipanggil untuk tombol: ");
        html.push_str(label);
        html.push_str("\")'>");
        html.push_str(label);
        html.push_str("</button>");
    }
    html.push_str("</div>");

    html.push_str("</div></body></html>");

    HttpResponse::Ok().content_type("text/html; charset=utf-8").body(html)
}

pub fn start_web_server(port: u16, title: String, texts: Vec<String>, buttons: Vec<(String, String)>) {
    let state = get_global_state();
    
    // Live update data state di memory saat di-save/reload
    *state.title.lock().unwrap() = title;
    *state.texts.lock().unwrap() = texts;
    *state.buttons.lock().unwrap() = buttons;

    // Cek apakah server di port ini sudah berjalan dari sesi sebelumnya
    if TcpListener::bind(("127.0.0.1", port)).is_err() {
        println!("\n🌐 AXIOM WEB SERVER (LIVE RELOADED PORT {})", port);
        println!("👉 Buka Browser di: http://localhost:{}\n", port);
        return;
    }

    println!("\n🌐 AXIOM WEB SERVER ACTIVE");
    println!("👉 Buka Browser di: http://localhost:{}\n", port);

    let state_data = web::Data::new(state);

    std::thread::spawn(move || {
        let sys = actix_web::rt::System::new();
        sys.block_on(async {
            let _ = HttpServer::new(move || {
                App::new()
                    .app_data(state_data.clone())
                    .service(index)
            })
            .bind(("127.0.0.1", port))
            .unwrap()
            .run()
            .await;
        });
    });
}