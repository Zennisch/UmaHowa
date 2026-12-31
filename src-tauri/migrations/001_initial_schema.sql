-- 1. Lineup epochs (non-unique lineup_hash to preserve A -> B -> A stint history)
CREATE TABLE lineup_epochs (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    lineup_hash     TEXT    NOT NULL,
    lineup_json     TEXT    NOT NULL,
    first_match_at  INTEGER NOT NULL,
    last_match_at   INTEGER NOT NULL,
    matches_count   INTEGER NOT NULL DEFAULT 0
);

-- 2. Trained Uma build snapshots (1 row per immutable trained_chara_id)
CREATE TABLE trained_uma_snapshots (
    trained_chara_id     INTEGER PRIMARY KEY,
    card_id              INTEGER NOT NULL,
    chara_id             INTEGER NOT NULL,
    speed                INTEGER NOT NULL,
    stamina              INTEGER NOT NULL,
    power                INTEGER NOT NULL,
    guts                 INTEGER NOT NULL,
    wiz                  INTEGER NOT NULL,
    rank_score           INTEGER NOT NULL DEFAULT 0,
    rarity               INTEGER NOT NULL DEFAULT 3,
    talent_level         INTEGER NOT NULL DEFAULT 1,
    scenario_id          INTEGER NOT NULL DEFAULT 0,
    created_in_game_at   TEXT,
    aptitudes_json       TEXT    NOT NULL,
    equipped_skills_json TEXT    NOT NULL,
    support_cards_json   TEXT    NOT NULL,
    factors_json         TEXT    NOT NULL,
    first_seen_at        INTEGER NOT NULL,
    last_seen_at         INTEGER NOT NULL
);

-- 3. Team Trials matches (1 TT-*.json = 1 match)
CREATE TABLE matches (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    match_fingerprint    TEXT    NOT NULL UNIQUE,
    source_filename      TEXT    NOT NULL,
    captured_at          INTEGER NOT NULL,
    lineup_epoch_id      INTEGER NOT NULL REFERENCES lineup_epochs(id),
    raw_total_score      INTEGER NOT NULL,
    base_total_score     INTEGER NOT NULL,
    adj_total_score      INTEGER NOT NULL,
    used_parfait         INTEGER NOT NULL CHECK (used_parfait IN (0, 1)),
    support_card_bonus   INTEGER NOT NULL DEFAULT 0
);

-- 4. 5 rounds per match (Sprint, Mile, Medium, Long, Dirt)
CREATE TABLE match_rounds (
    id                   INTEGER PRIMARY KEY AUTOINCREMENT,
    match_id             INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
    round_num            INTEGER NOT NULL CHECK (round_num BETWEEN 1 AND 5),
    distance_type        INTEGER NOT NULL CHECK (distance_type BETWEEN 1 AND 5),
    race_instance_id     INTEGER NOT NULL,
    course_length_m      INTEGER NOT NULL DEFAULT 0,
    season               INTEGER NOT NULL,
    weather              INTEGER NOT NULL,
    ground_condition     INTEGER NOT NULL,
    self_evaluate        INTEGER NOT NULL,
    opponent_evaluate    INTEGER NOT NULL,
    win_type             INTEGER NOT NULL,
    consecutive_wins     INTEGER NOT NULL,
    raw_round_score      INTEGER NOT NULL,
    base_team_bonus      INTEGER NOT NULL DEFAULT 0,
    adj_round_score      INTEGER NOT NULL,
    style_comp_tag       TEXT    NOT NULL,
    UNIQUE (match_id, round_num)
);

-- 5. Player Uma performance entries (15 rows per match)
CREATE TABLE uma_race_entries (
    id                     INTEGER PRIMARY KEY AUTOINCREMENT,
    round_id               INTEGER NOT NULL REFERENCES match_rounds(id) ON DELETE CASCADE,
    match_id               INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
    captured_at            INTEGER NOT NULL,
    used_parfait           INTEGER NOT NULL CHECK (used_parfait IN (0, 1)),
    distance_type          INTEGER NOT NULL CHECK (distance_type BETWEEN 1 AND 5),
    trained_chara_id       INTEGER NOT NULL REFERENCES trained_uma_snapshots(trained_chara_id),
    chara_id               INTEGER NOT NULL,
    running_style          INTEGER NOT NULL CHECK (running_style BETWEEN 1 AND 4),
    same_style_count       INTEGER NOT NULL CHECK (same_style_count BETWEEN 1 AND 3),
    is_ace                 INTEGER NOT NULL CHECK (is_ace IN (0, 1)),
    motivation             INTEGER NOT NULL CHECK (motivation BETWEEN 1 AND 5),
    frame_order            INTEGER NOT NULL,
    finish_order           INTEGER NOT NULL CHECK (finish_order BETWEEN 1 AND 12),
    finish_time_ms         INTEGER NOT NULL,
    mid_race_order         INTEGER,
    late_entry_order       INTEGER,
    finish_hp              INTEGER,
    hit_zero_hp            INTEGER NOT NULL DEFAULT 0 CHECK (hit_zero_hp IN (0, 1)),
    start_delay_ms         INTEGER NOT NULL DEFAULT 0,
    is_late_start          INTEGER NOT NULL DEFAULT 0 CHECK (is_late_start IN (0, 1)),
    rushed_ms              INTEGER NOT NULL DEFAULT 0,
    had_duel               INTEGER NOT NULL DEFAULT 0 CHECK (had_duel IN (0, 1)),
    unique_procced         INTEGER NOT NULL CHECK (unique_procced IN (0, 1)),
    rare_skills_procced    INTEGER NOT NULL DEFAULT 0,
    normal_skills_procced  INTEGER NOT NULL DEFAULT 0,
    raw_score_total        INTEGER NOT NULL,
    base_score_placement   INTEGER NOT NULL,
    base_score_unique      INTEGER NOT NULL,
    base_score_skills      INTEGER NOT NULL,
    base_score_positioning INTEGER NOT NULL,
    base_score_total       INTEGER NOT NULL,
    adj_score_total        INTEGER NOT NULL,
    UNIQUE (round_id, trained_chara_id)
);

-- 6. Activation record for every equipped skill (both procced=0 and procced=1)
CREATE TABLE uma_skill_activations (
    entry_id          INTEGER NOT NULL REFERENCES uma_race_entries(id) ON DELETE CASCADE,
    distance_type     INTEGER NOT NULL,
    running_style     INTEGER NOT NULL,
    same_style_count  INTEGER NOT NULL,
    trained_chara_id  INTEGER NOT NULL,
    chara_id          INTEGER NOT NULL,
    skill_id          INTEGER NOT NULL,
    procced           INTEGER NOT NULL CHECK (procced IN (0, 1)),
    trigger_phase     INTEGER,
    activation_count  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (entry_id, skill_id)
) WITHOUT ROWID;

-- 7. Scanned capture file log
CREATE TABLE ingested_files (
    filename          TEXT    PRIMARY KEY,
    file_size         INTEGER NOT NULL,
    mtime_unix        INTEGER NOT NULL,
    status            TEXT    NOT NULL CHECK (status IN ('ok', 'duplicate', 'invalid')),
    ingested_at       INTEGER NOT NULL
);

-- 8. Phase 4 ready account stamina state (updated from rp_info in TT-*.json)
CREATE TABLE account_stamina_state (
    id                INTEGER PRIMARY KEY CHECK (id = 1),
    current_tp        INTEGER,
    max_tp            INTEGER,
    tp_full_at        INTEGER,
    current_rp        INTEGER,
    max_rp            INTEGER,
    rp_full_at        INTEGER,
    updated_at        INTEGER NOT NULL
);

-- Composite indexes for <2ms queries on 5,000+ matches
CREATE INDEX idx_epochs_hash             ON lineup_epochs(lineup_hash);
CREATE INDEX idx_matches_epoch_time      ON matches(lineup_epoch_id, captured_at DESC);
CREATE INDEX idx_matches_time            ON matches(captured_at DESC);
CREATE INDEX idx_entries_snapshot_time   ON uma_race_entries(trained_chara_id, used_parfait, captured_at DESC);
CREATE INDEX idx_entries_chara_dist      ON uma_race_entries(chara_id, distance_type, trained_chara_id);
CREATE INDEX idx_entries_match           ON uma_race_entries(match_id);
CREATE INDEX idx_skills_snapshot         ON uma_skill_activations(trained_chara_id, distance_type, skill_id, procced);
CREATE INDEX idx_skills_archetype        ON uma_skill_activations(distance_type, running_style, skill_id, same_style_count, procced);
