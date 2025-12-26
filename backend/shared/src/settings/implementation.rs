use std::{fs::File, path::Path};

use anyhow::{Context, Result};

use super::schema::Settings;

impl Settings {
    pub fn from_file(path: &Path) -> Result<Self> {
        let file = File::open(path).with_context(|| "Couldn't open file")?;
        let mut settings: Settings = serde_json_lenient::from_reader(file)
            .with_context(|| "Couldn't parse file contents")?;

        if settings.concurrent_requests_pages.is_none() {
            settings.concurrent_requests_pages =
                Some(if cfg!(target_arch = "arm") && cfg!(target_os = "linux") {
                    4
                } else {
                    5
                });
        }

        Ok(settings)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        // Re-read the file to preserve fields that are only editable via the JSON file
        // (like anilist_token, source_lists, languages) and merge with current settings
        let mut merged = if path.exists() {
            Self::from_file(path).unwrap_or_else(|_| self.clone())
        } else {
            self.clone()
        };

        // Overwrite with the fields that can be changed via the UI
        merged.chapter_sorting_mode = self.chapter_sorting_mode;
        merged.library_sorting_mode = self.library_sorting_mode;
        merged.storage_size_limit = self.storage_size_limit.clone();
        merged.storage_path = self.storage_path.clone();
        merged.source_settings = self.source_settings.clone();
        merged.concurrent_requests_pages = self.concurrent_requests_pages;
        merged.api_sync = self.api_sync.clone();
        merged.enabled_cron_check_mangas_update = self.enabled_cron_check_mangas_update;
        merged.source_skip_cron = self.source_skip_cron.clone();

        let file = File::create(path)?;
        Ok(serde_json_lenient::to_writer_pretty(file, &merged)?)
    }
}

