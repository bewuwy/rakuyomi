-- Add auto sync column with default true (1)
ALTER TABLE manga_state ADD COLUMN anilist_auto_sync INTEGER NOT NULL DEFAULT 1;
