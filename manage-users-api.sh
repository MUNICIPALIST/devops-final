#!/bin/bash

# User and card management script using REST API
# Usage: ./manage-users-api.sh [command] [args...]

API_BASE="http://127.0.0.1:8090/api"
FRONTEND_PORT=${FRONTEND_PORT:-3000}
BACKEND_PORT=${BACKEND_PORT:-8090}

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Function to check if services are running
check_services() {
    if ! curl -s "$API_BASE/health" > /dev/null 2>&1; then
        echo -e "${RED}❌ Backend API is not responding. Check if services are running:${NC}"
        echo "docker-compose -f docker-compose.prod.yml ps"
        exit 1
    fi
}

# Function to create user via API
create_user_api() {
    local username=$1
    local password=$2

    local response=$(curl -s -X POST "$API_BASE/auth/register" \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"$username\",\"password\":\"$password\"}")

    if echo "$response" | grep -q "token"; then
        echo -e "${GREEN}✅ User '$username' created successfully!${NC}"
        # Extract user ID from response
        echo "$response" | grep -o '"id":"[^"]*"' | cut -d'"' -f4
    else
        echo -e "${RED}❌ Failed to create user: $response${NC}"
        return 1
    fi
}

# Function to login and get token
login_user() {
    local username=$1
    local password=$2

    local response=$(curl -s -X POST "$API_BASE/auth/login" \
        -H "Content-Type: application/json" \
        -d "{\"username\":\"$username\",\"password\":\"$password\"}")

    if echo "$response" | grep -q "token"; then
        echo "$response" | grep -o '"token":"[^"]*"' | cut -d'"' -f4
    else
        echo -e "${RED}❌ Login failed${NC}"
        return 1
    fi
}

# Function to import cards via API (this would require authentication and file upload)
import_cards_api() {
    echo -e "${YELLOW}⚠️  Card import via API is not implemented yet.${NC}"
    echo -e "${YELLOW}💡 Use the backend binary method or implement API endpoint.${NC}"
    return 1
}

# Function to list users via database
list_users_db() {
    echo -e "${YELLOW}👥 Listing all users...${NC}"

    docker exec tito-postgres-prod psql -U tito -d tito_db \
        -c "SELECT id, username, created_at FROM users ORDER BY created_at DESC;"

    if [ $? -ne 0 ]; then
        echo -e "${RED}❌ Failed to connect to database${NC}"
        exit 1
    fi
}

# Function to list decks via database
list_decks_db() {
    local user_id=$1

    if [ -z "$user_id" ]; then
        echo -e "${YELLOW}📚 Listing all decks...${NC}"
        docker exec tito-postgres-prod psql -U tito -d tito_db \
            -c "SELECT u.username, d.name as deck_name, COUNT(c.id) as cards_count FROM users u LEFT JOIN decks d ON u.id = d.user_id LEFT JOIN cards c ON d.id = c.deck_id GROUP BY u.username, d.name, d.id ORDER BY u.username, d.name;"
    else
        echo -e "${YELLOW}📚 Listing decks for user $user_id...${NC}"
        docker exec tito-postgres-prod psql -U tito -d tito_db \
            -c "SELECT d.name as deck_name, COUNT(c.id) as cards_count FROM decks d LEFT JOIN cards c ON d.id = c.deck_id WHERE d.user_id = '$user_id' GROUP BY d.name, d.id ORDER BY d.name;"
    fi

    if [ $? -ne 0 ]; then
        echo -e "${RED}❌ Failed to connect to database${NC}"
        exit 1
    fi
}

COMMAND=$1
shift

case $COMMAND in
    "create-user")
        USERNAME=$1
        PASSWORD=$2

        if [ -z "$USERNAME" ] || [ -z "$PASSWORD" ]; then
            echo -e "${RED}❌ Usage: ./manage-users-api.sh create-user <username> <password>${NC}"
            exit 1
        fi

        echo -e "${YELLOW}👤 Creating user '$USERNAME' via API...${NC}"
        check_services

        user_id=$(create_user_api "$USERNAME" "$PASSWORD")
        if [ $? -eq 0 ] && [ -n "$user_id" ]; then
            echo -e "${GREEN}📝 User ID: $user_id${NC}"
            echo -e "${GREEN}🌐 You can now login at http://127.0.0.1:$FRONTEND_PORT${NC}"
        fi
        ;;

    "import-cards")
        USER_ID=$1
        TXT_FILE=$2

        if [ -z "$USER_ID" ] || [ -z "$TXT_FILE" ]; then
            echo -e "${RED}❌ Usage: ./manage-users-api.sh import-cards <user_id> <txt_file>${NC}"
            exit 1
        fi

        echo -e "${YELLOW}📚 Importing cards for user $USER_ID from $TXT_FILE...${NC}"
        import_cards_api "$USER_ID" "$TXT_FILE"
        ;;

    "list-users")
        list_users_db
        ;;

    "list-decks")
        USER_ID=$1
        list_decks_db "$USER_ID"
        ;;

    "test-api")
        echo -e "${YELLOW}🧪 Testing API endpoints...${NC}"
        check_services

        echo "Health check:"
        curl -s "$API_BASE/health" | head -5

        echo -e "\nAuth endpoints:"
        echo "POST $API_BASE/auth/register - Create user"
        echo "POST $API_BASE/auth/login - Login user"

        echo -e "\n${GREEN}✅ API is working!${NC}"
        ;;

    *)
        echo -e "${YELLOW}🛠️  TITO App Management Script (API Version)${NC}"
        echo ""
        echo "Usage: ./manage-users-api.sh <command> [args...]"
        echo ""
        echo "Commands:"
        echo "  create-user <username> <password>    - Create new user via API"
        echo "  import-cards <user_id> <txt_file>     - Import cards (not implemented)"
        echo "  list-users                            - List all users"
        echo "  list-decks [user_id]                  - List decks"
        echo "  test-api                              - Test API endpoints"
        echo ""
        echo "Examples:"
        echo "  ./manage-users-api.sh create-user admin mypassword123"
        echo "  ./manage-users-api.sh list-users"
        echo "  ./manage-users-api.sh test-api"
        echo ""
        echo "Services should be running:"
        echo "  Backend API: http://127.0.0.1:$BACKEND_PORT"
        echo "  Frontend: http://127.0.0.1:$FRONTEND_PORT"
        ;;
esac
