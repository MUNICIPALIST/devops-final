# TITO App - Docker Deployment Guide

## 🚀 Быстрый запуск (для разработки)

```bash
# Сделать скрипты исполняемыми
chmod +x run.sh build-and-push.sh

# Запустить приложение локально
./run.sh start

# Или просто
./run.sh

# Остановить
./run.sh stop

# Посмотреть логи
./run.sh logs

# Очистить всё
./run.sh clean
```

## 🐳 Сборка и публикация образов

### Автоматическая сборка и публикация:

```bash
# Собрать и запушить все образы
./build-and-push.sh

# Или с кастомным тегом
./build-and-push.sh v1.0.0
```

### Ручная сборка:

```bash
# Backend
docker build -f backend/Dockerfile -t municipalist/tito-backend:latest .
docker push municipalist/tito-backend:latest

# Frontend
docker build -f frontend/Dockerfile -t municipalist/tito-frontend:latest .
docker push municipalist/tito-frontend:latest
```

## 🌐 Развертывание на сервере

### 🚀 Автоматическое развертывание

Используйте готовый скрипт для автоматического развертывания:

```bash
# На вашем сервере (Ubuntu/Debian)
wget https://raw.githubusercontent.com/municipalist/tito-app/main/deploy-server.sh
chmod +x deploy-server.sh
./deploy-server.sh
```

Скрипт автоматически:
- ✅ Установит Docker и Docker Compose
- ✅ Скачает образы из Docker Hub
- ✅ Настроит nginx прокси
- ✅ Запустит приложение
- ✅ Предоставит статус развертывания

### 🔧 Ручное развертывание

Если предпочитаете настроить вручную:

```bash
# 1. Скачать конфигурацию
wget https://raw.githubusercontent.com/municipalist/tito-app/main/docker-compose.prod.yml
wget https://raw.githubusercontent.com/municipalist/tito-app/main/nginx.tito.example.conf

# 2. Скачать образы
docker pull municipalist/tito-backend:latest
docker pull municipalist/tito-frontend:latest

# 3. Настроить nginx (замените domain на свой)
sudo cp nginx.tito.example.conf /etc/nginx/sites-available/tito
sudo sed -i 's/tito.vencera.tech/your-domain.com/g' /etc/nginx/sites-available/tito
sudo ln -s /etc/nginx/sites-available/tito /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl restart nginx

# 4. Запустить приложение
docker-compose -f docker-compose.prod.yml up -d

# Приложение будет доступно через ваш nginx:
# Frontend: http://your-domain.com (порт 80)
# API: http://your-domain.com/api/ (проксируется на backend:8080)
```

### Вариант 2: Запуск отдельных контейнеров

```bash
# PostgreSQL
docker run -d --name tito-postgres \
  -e POSTGRES_USER=tito \
  -e POSTGRES_PASSWORD=tito_secret \
  -e POSTGRES_DB=tito_db \
  -p 5433:5432 \
  postgres:16-alpine

# Backend
docker run -d --name tito-backend \
  --link tito-postgres:postgres \
  -e DATABASE_URL=postgres://tito:tito_secret@postgres:5432/tito_db \
  -p 8080:8080 \
  municipalist/tito-backend:latest

# Frontend
docker run -d --name tito-frontend \
  --link tito-backend:backend \
  -p 80:80 \
  municipalist/tito-frontend:latest
```

### Вариант 3: Использовать Docker Swarm/Kubernetes

Создайте `docker-stack.yml`:

```yaml
version: '3.8'
services:
  postgres:
    image: postgres:16-alpine
    environment:
      POSTGRES_USER: tito
      POSTGRES_PASSWORD: tito_secret
      POSTGRES_DB: tito_db
    volumes:
      - postgres_data:/var/lib/postgresql/data
    networks:
      - tito-network

  backend:
    image: municipalist/tito-backend:latest
    environment:
      DATABASE_URL: postgres://tito:tito_secret@postgres:5432/tito_db
    depends_on:
      - postgres
    networks:
      - tito-network

  frontend:
    image: municipalist/tito-frontend:latest
    ports:
      - "80:80"
    depends_on:
      - backend
    networks:
      - tito-network

networks:
  tito-network:
    driver: overlay

volumes:
  postgres_data:
```

```bash
# Развернуть в swarm
docker stack deploy -c docker-stack.yml tito-app
```

## 📊 Мониторинг и управление

```bash
# Проверить статус контейнеров
docker-compose -f docker-compose.prod.yml ps

# Посмотреть логи
docker-compose -f docker-compose.prod.yml logs -f

# Перезапустить сервисы
docker-compose -f docker-compose.prod.yml restart

# Остановить и удалить
docker-compose -f docker-compose.prod.yml down
```

## 🔧 Переменные окружения

### Backend:
- `DATABASE_URL`: URL подключения к PostgreSQL
- `RUST_LOG`: уровень логирования

### Database:
- `POSTGRES_USER`: имя пользователя БД
- `POSTGRES_PASSWORD`: пароль пользователя БД
- `POSTGRES_DB`: имя базы данных

## 🌐 Доступ к приложению

- **Frontend**: http://your-server-ip
- **Backend API**: http://your-server-ip:8080 (если не за прокси)
- **Database**: localhost:5433 (только локально)

## 🔒 Безопасность

1. **Измените пароли** в переменных окружения
2. **Используйте HTTPS** в production
3. **Настройте firewall** - откройте только нужные порты (80, 443)
4. **Регулярно обновляйте** образы

## 🆘 Troubleshooting

### Backend не может подключиться к БД:
```bash
# Проверьте статус PostgreSQL
docker-compose -f docker-compose.prod.yml logs postgres

# Проверьте переменные окружения
docker-compose -f docker-compose.prod.yml exec backend env
```

### Frontend не загружается:
```bash
# Проверьте логи nginx
docker-compose -f docker-compose.prod.yml logs frontend

# Проверьте конфигурацию nginx
docker-compose -f docker-compose.prod.yml exec frontend cat /etc/nginx/conf.d/default.conf
```

### Память/диск кончается:
```bash
# Очистить неиспользуемые образы
docker system prune -a

# Посмотреть использование диска
docker system df
```
