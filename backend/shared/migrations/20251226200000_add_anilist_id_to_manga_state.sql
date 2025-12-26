-- Add anilist_id column to manga_state table to cache AniList media IDs
ALTER TABLE manga_state ADD COLUMN anilist_id INTEGER NULL;
