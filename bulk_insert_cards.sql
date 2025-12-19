-- ============================================================================
-- BULK CARD INSERTION SCRIPT FOR TITO
-- ============================================================================
-- 
-- HOW TO USE:
-- 1. First, find your deck ID:
--    docker exec tito-postgres psql -U tito -d tito_db -c "SELECT id, name FROM decks;"
--
-- 2. Replace 'YOUR_DECK_ID_HERE' with your actual deck UUID
--
-- 3. Add your cards in the INSERT statement below
--
-- 4. Run:
--    docker exec -i tito-postgres psql -U tito -d tito_db < bulk_insert_cards.sql
--
-- ============================================================================

-- Set the deck ID (replace with your actual deck ID)
-- You can find it by running: SELECT id, name FROM decks;

-- Example: Insert cards for Spanish Vocabulary
-- Replace the UUID below with your deck's actual ID

DO $$
DECLARE
    deck_uuid UUID;
BEGIN
    -- Get the first deck (or specify by name)
    SELECT id INTO deck_uuid FROM decks WHERE name LIKE '%Spanish%' LIMIT 1;
    
    -- If no deck found, create one
    IF deck_uuid IS NULL THEN
        INSERT INTO decks (name, description) 
        VALUES ('My Study Deck', 'Cards for exam preparation')
        RETURNING id INTO deck_uuid;
    END IF;
    
    -- Insert your cards here!
    -- Format: (deck_uuid, 'Front (Question)', 'Back (Answer)')
    
    INSERT INTO cards (deck_id, front, back) VALUES
    -- Spanish Vocabulary Examples
    (deck_uuid, 'Hola', 'Hello'),
    (deck_uuid, 'Adiós', 'Goodbye'),
    (deck_uuid, 'Gracias', 'Thank you'),
    (deck_uuid, 'Por favor', 'Please'),
    (deck_uuid, 'Buenos días', 'Good morning'),
    (deck_uuid, 'Buenas noches', 'Good night'),
    (deck_uuid, 'Cómo estás?', 'How are you?'),
    (deck_uuid, 'Me llamo...', 'My name is...'),
    (deck_uuid, 'Mucho gusto', 'Nice to meet you'),
    (deck_uuid, 'Lo siento', 'I''m sorry');
    
    RAISE NOTICE 'Inserted cards into deck: %', deck_uuid;
END $$;

-- Verify the cards were inserted
SELECT 
    d.name as deck_name,
    COUNT(c.id) as total_cards
FROM decks d
LEFT JOIN cards c ON d.id = c.deck_id
GROUP BY d.id, d.name;

-- ============================================================================
-- QUICK INSERT TEMPLATE
-- ============================================================================
-- If you know your deck ID, you can use this simpler format:
-- 
-- INSERT INTO cards (deck_id, front, back) VALUES
-- ('your-deck-uuid-here', 'Question 1', 'Answer 1'),
-- ('your-deck-uuid-here', 'Question 2', 'Answer 2'),
-- ('your-deck-uuid-here', 'Question 3', 'Answer 3');
--
-- ============================================================================

