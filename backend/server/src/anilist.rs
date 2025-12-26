use axum::extract::State as StateExtractor;
use axum::{routing::post, Json, Router};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use shared::model::MangaId;
use shared::settings::Settings;

use crate::state::State;
use crate::AppError;

#[derive(Deserialize)]
struct SyncLastReadRequest {
    source_id: Option<String>,
    manga_id: Option<String>,
    manga_title: Option<String>,
    chapter_number: Option<f64>,
}

#[derive(Serialize)]
struct SyncLastReadResponse {
    synced: bool,
    message: Option<String>,
}

pub fn routes() -> Router<State> {
    Router::new().route("/anilist/sync-last-read", post(sync_last_read))
}

async fn sync_last_read(
    StateExtractor(State {
        database,
        settings,
        settings_path,
        ..
    }): StateExtractor<State>,
    Json(request): Json<SyncLastReadRequest>,
) -> Result<Json<SyncLastReadResponse>, AppError> {
    let SyncLastReadRequest {
        source_id,
        manga_id,
        manga_title,
        chapter_number,
    } = request;

    // Re-read anilist_token from disk to pick up manual edits without requiring restart
    let token = Settings::from_file(&settings_path)
        .ok()
        .and_then(|s| s.anilist_token)
        .or_else(|| settings.blocking_lock().anilist_token.clone())
        .and_then(|token| {
            let trimmed = token.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        });

    let Some(token) = token else {
        return Ok(Json(SyncLastReadResponse {
            synced: false,
            message: Some("AniList token not configured".into()),
        }));
    };

    let Some(source_id) = source_id.filter(|s| !s.is_empty()) else {
        return Ok(Json(SyncLastReadResponse {
            synced: false,
            message: Some("Missing source_id for AniList sync".into()),
        }));
    };

    let Some(manga_id_str) = manga_id.filter(|s| !s.is_empty()) else {
        return Ok(Json(SyncLastReadResponse {
            synced: false,
            message: Some("Missing manga_id for AniList sync".into()),
        }));
    };

    let Some(title) = manga_title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .map(String::from)
    else {
        return Ok(Json(SyncLastReadResponse {
            synced: false,
            message: Some("Missing manga title for AniList sync".into()),
        }));
    };

    let Some(chapter_number) = chapter_number else {
        return Ok(Json(SyncLastReadResponse {
            synced: false,
            message: Some("Missing chapter number for AniList sync".into()),
        }));
    };

    let manga_id = MangaId::from_strings(source_id, manga_id_str);
    let db = database.lock().await;

    match shared::usecases::sync_last_read_to_anilist(&db, &manga_id, &token, &title, chapter_number).await {
        Ok(result) => {
            info!(
                "Synced AniList progress for {} (media {}, cached: {}): {}",
                title, result.media_id, result.cached, result.progress
            );

            Ok(Json(SyncLastReadResponse {
                synced: true,
                message: Some(format!(
                    "Progress set to {} for media {}{}",
                    result.progress,
                    result.media_id,
                    if result.cached { " (cached)" } else { "" }
                )),
            }))
        }
        Err(err) => {
            warn!(
                "AniList sync failed for {} (chapter {}): {}",
                title, chapter_number, err
            );

            Ok(Json(SyncLastReadResponse {
                synced: false,
                message: Some(err.to_string()),
            }))
        }
    }
}
