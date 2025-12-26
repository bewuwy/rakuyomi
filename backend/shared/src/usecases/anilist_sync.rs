use anyhow::{anyhow, bail, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{database::Database, model::MangaId};

const ANILIST_GRAPHQL_URL: &str = "https://graphql.anilist.co";
const MEDIA_SEARCH_QUERY: &str = r#"
query ($search: String) {
  Media(search: $search, type: MANGA, sort: SEARCH_MATCH) {
    id
  }
}
"#;

const SAVE_PROGRESS_MUTATION: &str = r#"
mutation ($mediaId: Int!, $progress: Int!) {
  SaveMediaListEntry(mediaId: $mediaId, progress: $progress) {
    id
    progress
  }
}
"#;

#[derive(Debug)]
pub struct AniListSyncResult {
    pub media_id: i64,
    pub progress: i32,
    pub cached: bool,
}

#[derive(Serialize)]
struct GraphQlRequest<'a, V> {
    query: &'a str,
    variables: V,
}

#[derive(Deserialize)]
struct GraphQlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

#[derive(Deserialize)]
struct MediaSearchData {
    #[serde(rename = "Media")]
    media: Option<MediaSearchMedia>,
}

#[derive(Deserialize)]
struct MediaSearchMedia {
    id: i32,
}

#[derive(Deserialize)]
struct SaveProgressData {
    #[serde(rename = "SaveMediaListEntry")]
    entry: Option<MediaListEntry>,
}

#[derive(Deserialize)]
struct MediaListEntry {
    #[allow(dead_code)]
    id: i32,
    progress: Option<i32>,
}

/// Syncs reading progress to AniList with media ID caching.
/// First checks the database for a cached AniList media ID, searches only if not found,
/// then stores the ID for future use.
pub async fn sync_last_read_to_anilist(
    db: &Database,
    manga_id: &MangaId,
    token: &str,
    manga_title: &str,
    chapter_number: f64,
) -> Result<AniListSyncResult> {
    let token = token.trim();
    let title = manga_title.trim();

    if token.is_empty() {
        bail!("AniList token is empty");
    }

    if title.is_empty() {
        bail!("Manga title is empty");
    }

    if chapter_number <= 0.0 {
        bail!("Chapter number must be positive");
    }

    let client = Client::new();

    // Check for cached AniList media ID first
    let (anilist_media_id, cached) = if let Some(cached_id) = db.get_anilist_id(manga_id).await {
        (cached_id, true)
    } else {
        // Search AniList and cache the result
        let searched_id = search_media_id(&client, title).await?;
        let searched_id_i64 = searched_id as i64;
        db.set_anilist_id(manga_id, searched_id_i64).await;
        (searched_id_i64, false)
    };

    let progress = progress_from_chapter(chapter_number);
    // AniList API uses i32 for media IDs
    let saved_entry = save_progress(&client, token, anilist_media_id as i32, progress).await?;

    Ok(AniListSyncResult {
        media_id: anilist_media_id,
        progress: saved_entry.progress.unwrap_or(progress),
        cached,
    })
}

fn progress_from_chapter(chapter_number: f64) -> i32 {
    let rounded = chapter_number.ceil() as i32;

    if rounded <= 0 {
        1
    } else {
        rounded
    }
}

async fn search_media_id(client: &Client, title: &str) -> Result<i32> {
    let request = GraphQlRequest {
        query: MEDIA_SEARCH_QUERY,
        variables: json!({ "search": title }),
    };

    let response: GraphQlResponse<MediaSearchData> = client
        .post(ANILIST_GRAPHQL_URL)
        .json(&request)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    if let Some(errors) = response.errors {
        bail!("AniList search failed: {}", join_errors(errors));
    }

    response
        .data
        .and_then(|data| data.media)
        .map(|media| media.id)
        .ok_or_else(|| anyhow!("AniList media not found for title: {}", title))
}

async fn save_progress(
    client: &Client,
    token: &str,
    media_id: i32,
    progress: i32,
) -> Result<MediaListEntry> {
    let request = GraphQlRequest {
        query: SAVE_PROGRESS_MUTATION,
        variables: json!({ "mediaId": media_id, "progress": progress }),
    };

    let response: GraphQlResponse<SaveProgressData> = client
        .post(ANILIST_GRAPHQL_URL)
        .bearer_auth(token)
        .json(&request)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    if let Some(errors) = response.errors {
        bail!("AniList sync failed: {}", join_errors(errors));
    }

    response
        .data
        .and_then(|data| data.entry)
        .ok_or_else(|| anyhow!("AniList did not return a list entry for media {}", media_id))
}

fn join_errors(errors: Vec<GraphQlError>) -> String {
    errors
        .into_iter()
        .map(|err| err.message)
        .collect::<Vec<_>>()
        .join("; ")
}
