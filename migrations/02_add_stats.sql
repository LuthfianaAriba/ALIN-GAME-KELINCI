-- Menambah statistik: berapa kali pemain terdeteksi oleh Trainer
ALTER TABLE player_saves ADD COLUMN spotted_count INTEGER NOT NULL DEFAULT 0;
