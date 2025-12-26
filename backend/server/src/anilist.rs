use axum::extract::State as StateExtractor;
use axum::{routing::post, Json, Router};
use log::{info, warn};
use serde::{Deserialize, Serialize};
use shared::settings::Settings;

use crate::state::State;
use crate::AppError;

#[derive(Deserialize)]
struct SyncLastReadRequest {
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
        settings,
        settings_path,
        ..
    }): StateExtractor<State>,
    Json(request): Json<SyncLastReadRequest>,
) -> Result<Json<SyncLastReadResponse>, AppError> {
    let SyncLastReadRequest {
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

    match shared::usecases::sync_last_read_to_anilist(&token, &title, chapter_number).await {
        Ok(result) => {
            info!(
                "Synced AniList progress for {} (media {}): {}",
                title, result.media_id, result.progress
            );

            Ok(Json(SyncLastReadResponse {
                synced: true,
                message: Some(format!(
                    "Progress set to {} for media {}",
                    result.progress, result.media_id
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
