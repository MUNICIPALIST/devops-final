-- Setup user and import cards script
-- Run with: psql -U tito -d tito_db -f setup-user.sql

-- Create user (replace 'admin' and password hash with your values)
-- Password hash for 'admin123' - you should generate proper hash
INSERT INTO users (id, username, password_hash, created_at, updated_at)
VALUES (
    gen_random_uuid(),
    'admin',
    '$argon2id$v=19$m=19456,t=2,p=1$73616c745f706c616365686f6c646572$placeholder_replace_with_real_hash',
    NOW(),
    NOW()
) ON CONFLICT (username) DO NOTHING;

-- Create deck
INSERT INTO decks (id, user_id, name, description, created_at, updated_at)
SELECT
    gen_random_uuid(),
    u.id,
    'DevOps & Software Engineering Questions',
    'Comprehensive collection of questions about DevOps, software engineering, and development practices',
    NOW(),
    NOW()
FROM users u
WHERE u.username = 'admin'
ON CONFLICT DO NOTHING;

-- Note: Cards import should be done via the import_cards utility
-- or manually insert cards here if needed

-- Example card insert (uncomment and modify as needed):
/*
INSERT INTO cards (id, deck_id, front, back, created_at, updated_at)
SELECT
    gen_random_uuid(),
    d.id,
    'Sample Question?',
    'Sample Answer.',
    NOW(),
    NOW()
FROM decks d
JOIN users u ON d.user_id = u.id
WHERE u.username = 'admin' AND d.name = 'DevOps & Software Engineering Questions'
ON CONFLICT DO NOTHING;
*/

-- Create initial card review records for new cards
INSERT INTO card_reviews (card_id, ease_factor, interval_days, repetitions, next_review_at, created_at, updated_at)
SELECT
    c.id,
    2.5,
    0,
    0,
    NOW(),
    NOW(),
    NOW()
FROM cards c
LEFT JOIN card_reviews cr ON c.id = cr.card_id
WHERE cr.card_id IS NULL
ON CONFLICT (card_id) DO NOTHING;
