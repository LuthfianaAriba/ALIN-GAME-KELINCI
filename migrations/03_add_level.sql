-- Menyimpan level permainan terakhir
ALTER TABLE player_saves ADD COLUMN level INTEGER NOT NULL DEFAULT 1;
