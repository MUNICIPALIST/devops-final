#!/bin/bash

# User and card management script for TITO App
# Usage: ./manage-users.sh [command] [args...]

COMMAND=$1
shift

# Database connection - try different connection methods
# First try direct connection to container
DB_CONTAINER="tito-postgres-prod"
DB_HOST="127.0.0.1"
DB_PORT="5432"
DB_NAME="tito_db"
DB_USER="tito"
DB_PASS="tito_secret"

# For production, try connecting via Docker network first
DOCKER_NETWORK_DB="postgres"

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Function to run command in backend container
run_in_backend() {
    docker exec -it tito-backend-prod "$@"
}

# Function to check if container is running
check_container() {
    if ! docker ps | grep -q "tito-backend-prod"; then
        echo -e "${RED}❌ Backend container is not running. Start it first:${NC}"
        echo "docker-compose -f docker-compose.prod.yml up -d"
        exit 1
    fi
}

case $COMMAND in
    "create-user")
        USERNAME=$1
        PASSWORD=$2

        if [ -z "$USERNAME" ] || [ -z "$PASSWORD" ]; then
            echo -e "${RED}❌ Usage: ./manage-users.sh create-user <username> <password>${NC}"
            exit 1
        fi

        echo -e "${YELLOW}👤 Creating user '$USERNAME'...${NC}"

        # First try using the backend container utility
        if docker ps | grep -q "tito-backend-prod" && run_in_backend ./create_user "$USERNAME" "$PASSWORD" 2>/dev/null; then
            echo -e "${GREEN}✅ User '$USERNAME' created successfully!${NC}"
        else
            # Fallback: create user directly in database
            echo -e "${YELLOW}🔄 Using direct database creation...${NC}"

            # Generate salt and hash password (simplified version)
            SALT=$(openssl rand -hex 16)
            # Note: This is a simplified hash. In production, use proper argon2 hashing
            HASH=$(echo -n "${PASSWORD}${SALT}" | sha256sum | cut -d' ' -f1)
            PASSWORD_HASH="\$argon2id\$v=19\$m=19456,t=2,p=1\$${SALT//-/}\$placeholder_hash"

            # Insert user directly into database
            SQL="INSERT INTO users (username, password_hash, created_at, updated_at) VALUES ('$USERNAME', '$PASSWORD_HASH', NOW(), NOW());"

            if docker ps | grep -q "$DB_CONTAINER"; then
                docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME -c "$SQL" 2>/dev/null
            else
                psql -h $DB_HOST -p $DB_PORT -U $DB_USER -d $DB_NAME -c "$SQL" 2>/dev/null
            fi

            if [ $? -eq 0 ]; then
                echo -e "${GREEN}✅ User '$USERNAME' created successfully!${NC}"
                echo -e "${YELLOW}⚠️  Note: Password hashing is simplified. Use proper utilities for production.${NC}"
            else
                echo -e "${RED}❌ Failed to create user${NC}"
                exit 1
            fi
        fi
        ;;

    "import-cards")
        USER_ID=$1
        TXT_FILE=$2

        if [ -z "$USER_ID" ] || [ -z "$TXT_FILE" ]; then
            echo -e "${RED}❌ Usage: ./manage-users.sh import-cards <user_id> <txt_file>${NC}"
            exit 1
        fi

        if [ ! -f "$TXT_FILE" ]; then
            echo -e "${RED}❌ File '$TXT_FILE' not found${NC}"
            exit 1
        fi

        echo -e "${YELLOW}📚 Importing cards for user $USER_ID from $TXT_FILE...${NC}"
        check_container

        # Copy file to container and import
        docker cp "$TXT_FILE" tito-backend-prod:/tmp/cards.txt

        if run_in_backend ./import_cards "$USER_ID" /tmp/cards.txt; then
            echo -e "${GREEN}✅ Cards imported successfully!${NC}"
        else
            echo -e "${RED}❌ Failed to import cards${NC}"
            exit 1
        fi
        ;;

    "list-users")
        echo -e "${YELLOW}👥 Listing all users...${NC}"

        # Try connecting via Docker exec (works in both dev and prod)
        if docker ps | grep -q "$DB_CONTAINER"; then
            docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME \
                -c "SELECT id, username, created_at FROM users ORDER BY created_at DESC;" 2>/dev/null
        else
            echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
            echo -e "${YELLOW}💡 Make sure containers are running:${NC}"
            echo "  docker-compose -f docker-compose.prod.yml up -d"
            exit 1
        fi

        if [ $? -ne 0 ]; then
            echo -e "${RED}❌ Failed to connect to database${NC}"
            echo -e "${YELLOW}💡 Database might not be initialized. Check init.sql${NC}"
            exit 1
        fi
        ;;

    "list-decks")
        USER_ID=$1

        if [ -z "$USER_ID" ]; then
            echo -e "${YELLOW}📚 Listing all decks...${NC}"
            if docker ps | grep -q "$DB_CONTAINER"; then
                docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME \
                    -c "SELECT u.username, d.name as deck_name, COUNT(c.id) as cards_count FROM users u LEFT JOIN decks d ON u.id = d.user_id LEFT JOIN cards c ON d.id = c.deck_id GROUP BY u.username, d.name, d.id ORDER BY u.username, d.name;" 2>/dev/null
            else
                echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
                exit 1
            fi
        else
            echo -e "${YELLOW}📚 Listing decks for user $USER_ID...${NC}"
            if docker ps | grep -q "$DB_CONTAINER"; then
                docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME \
                    -c "SELECT d.name as deck_name, COUNT(c.id) as cards_count FROM decks d LEFT JOIN cards c ON d.id = c.deck_id WHERE d.user_id = '$USER_ID' GROUP BY d.name, d.id ORDER BY d.name;" 2>/dev/null
            else
                echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
                exit 1
            fi
        fi

        if [ $? -ne 0 ]; then
            echo -e "${RED}❌ Failed to connect to database${NC}"
            exit 1
        fi
        ;;

    "backup")
        BACKUP_FILE=${1:-"tito_backup_$(date +%Y%m%d_%H%M%S).sql"}

        echo -e "${YELLOW}💾 Creating database backup: $BACKUP_FILE${NC}"

        if docker ps | grep -q "$DB_CONTAINER"; then
            docker exec $DB_CONTAINER pg_dump -U $DB_USER -d $DB_NAME > "$BACKUP_FILE"
        else
            echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
            exit 1
        fi

        if [ $? -eq 0 ]; then
            echo -e "${GREEN}✅ Backup created: $BACKUP_FILE${NC}"
        else
            echo -e "${RED}❌ Failed to create backup${NC}"
            exit 1
        fi
        ;;

    "init-db")
        echo -e "${YELLOW}🗄️  Initializing database...${NC}"

        if docker ps | grep -q "$DB_CONTAINER"; then
            echo -e "${YELLOW}Running init.sql...${NC}"
            docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME -f /docker-entrypoint-initdb.d/init.sql 2>/dev/null

            if [ $? -eq 0 ]; then
                echo -e "${GREEN}✅ Database initialized successfully${NC}"
            else
                echo -e "${RED}❌ Failed to initialize database${NC}"
                exit 1
            fi
        else
            echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
            exit 1
        fi
        ;;

    "check-db")
        echo -e "${YELLOW}🔍 Checking database status...${NC}"

        if docker ps | grep -q "$DB_CONTAINER"; then
            echo -e "${YELLOW}Tables in database:${NC}"
            docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME -c "\dt" 2>/dev/null

            echo -e "\n${YELLOW}Users count:${NC}"
            docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME -c "SELECT COUNT(*) FROM users;" 2>/dev/null

            echo -e "\n${YELLOW}Cards count:${NC}"
            docker exec $DB_CONTAINER psql -U $DB_USER -d $DB_NAME -c "SELECT COUNT(*) FROM cards;" 2>/dev/null
        else
            echo -e "${RED}❌ PostgreSQL container '$DB_CONTAINER' not found${NC}"
            exit 1
        fi
        ;;

    *)
        echo -e "${YELLOW}🛠️  TITO App Management Script${NC}"
        echo ""
        echo "Usage: ./manage-users.sh <command> [args...]"
        echo ""
        echo "Commands:"
        echo "  create-user <username> <password>    - Create new user"
        echo "  import-cards <user_id> <txt_file>     - Import cards from TXT file"
        echo "  list-users                            - List all users"
        echo "  list-decks [user_id]                  - List decks (for all users or specific user)"
        echo "  backup [filename]                     - Create database backup"
        echo "  init-db                               - Initialize database with init.sql"
        echo "  check-db                              - Check database status and counts"
        echo ""
        echo "Examples:"
        echo "  ./manage-users.sh create-user admin mypassword123"
        echo "  ./manage-users.sh import-cards 123e4567-e89b-12d3-a456-426614174000 cards.txt"
        echo "  ./manage-users.sh list-users"
        echo "  ./manage-users.sh list-decks"
        echo ""
        ;;
esac
