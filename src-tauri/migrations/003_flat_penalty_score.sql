-- Migration 003: Capture unscaled flat penalties (e.g. Rushed: -500, -100/s) separately
-- so opponent rating bonus estimation and normalized scores match in-game Score Info.

ALTER TABLE uma_race_entries
    ADD COLUMN flat_penalty_score INTEGER NOT NULL DEFAULT 0;

-- Backfill existing rows using the same-round clean multiplier.
-- Within a single round_id, all 3 player Umas share the exact same Opponent + Support + Win-Streak
-- multiplier (+0.10 for Ace), while flat penalties (Rushed) are unscaled multiples of -100.
WITH round_mult AS (
    SELECT round_id,
           MAX(CAST(raw_score_total AS REAL) / base_score_total
               - CASE WHEN is_ace = 1 THEN 0.10 ELSE 0.0 END) AS m_round
    FROM uma_race_entries
    WHERE base_score_total > 0
    GROUP BY round_id
),
inferred AS (
    SELECT e.id,
           MIN(0,
               CASE
                   WHEN (e.raw_score_total - e.base_score_total * (rm.m_round + CASE WHEN e.is_ace = 1 THEN 0.10 ELSE 0.0 END)) < -250 THEN
                       CAST(ROUND((e.raw_score_total - e.base_score_total * (rm.m_round + CASE WHEN e.is_ace = 1 THEN 0.10 ELSE 0.0 END)) / 100.0) AS INTEGER) * 100
                   ELSE
                       -500 - 100 * MAX(0, CAST((e.rushed_ms - 1000) / 1000 AS INTEGER))
               END
           ) AS pen
    FROM uma_race_entries e
    JOIN round_mult rm ON rm.round_id = e.round_id
    WHERE e.base_score_total > 0 AND e.rushed_ms > 0
)
UPDATE uma_race_entries
SET flat_penalty_score = (SELECT pen FROM inferred WHERE inferred.id = uma_race_entries.id)
WHERE id IN (SELECT id FROM inferred);
