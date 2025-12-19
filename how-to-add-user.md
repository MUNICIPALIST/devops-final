# Управление пользователями и карточками на сервере

## 🚀 Способ 1: Через скрипт manage-users.sh (рекомендуется)

```bash
# Создать пользователя
./manage-users.sh create-user admin mypassword123

# Импортировать карточки
./manage-users.sh import-cards <user_id> cards.txt

# Посмотреть пользователей
./manage-users.sh list-users

# Посмотреть колоды
./manage-users.sh list-decks
```

## 🔧 Способ 2: Ручной способ через Docker

```bash
# Создать пользователя
docker exec -it tito-backend-prod ./create_user admin mypassword123

# Импортировать карточки (сначала скопировать файл)
docker cp cards.txt tito-backend-prod:/tmp/cards.txt
docker exec -it tito-backend-prod ./import_cards <user_id> /tmp/cards.txt
```

## 💾 Способ 3: Прямой SQL (если Docker не работает)

```bash
# Подключиться к базе данных
docker exec -it tito-postgres-prod psql -U tito -d tito_db

# Или напрямую (если контейнер не запущен)
psql -h 127.0.0.1 -p 5432 -U tito -d tito_db

# Создать пользователя (замените пароль на реальный хэш)
INSERT INTO users (id, username, password_hash, created_at, updated_at)
VALUES (gen_random_uuid(), 'admin', '$argon2id$your_real_hash_here', NOW(), NOW());

# Импортировать карточки из SQL файла
\i cards_import.sql
```

## 📊 Проверка данных

```bash
# Посмотреть пользователей
./manage-users.sh list-users

# Или напрямую
docker exec tito-postgres-prod psql -U tito -d tito_db -c "SELECT id, username FROM users;"

# Посмотреть колоды
./manage-users.sh list-decks

# Создать бэкап
./manage-users.sh backup
```

## 🆘 Если ничего не работает:

1. **Проверьте статус контейнеров:**
   ```bash
   docker ps
   docker-compose -f docker-compose.prod.yml ps
   ```

2. **Посмотрите логи:**
   ```bash
   docker-compose -f docker-compose.prod.yml logs -f
   ```

3. **Перезапустите сервисы:**
   ```bash
   docker-compose -f docker-compose.prod.yml restart
   ```

## 📋 Старый способ (только для разработки)

```bash
# Создать нового пользователя
cargo run --bin create_user -- username password

# Импортировать карточки для пользователя
cargo run --bin import_cards -- user_id /path/to/txt.txt
```
