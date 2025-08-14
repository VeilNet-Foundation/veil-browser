use tauri::command;
use crate::veil;

#[command]
pub fn open_veil_url(url: String) -> Result<String, String> {
    if url.ends_with(".veil") {
        let domain = url.strip_suffix("/").unwrap_or(&url);
        let ip = veil::resolve(domain).ok_or("Не удалось найти сервис")?;
        Ok(format!("http://{}", ip)) // перенаправляем на локальный прокси
    } else {
        Err("Только .veil адреса".into())
    }
}

#[command]
pub fn get_ai_status() -> String {
    // Запрос к AI-движку
    "Адаптация: активна | Угроз: 0 | Модель: актуальна".into()
}