#!/bin/bash

# Deploy management files to server
# Usage: ./deploy-files.sh [server_ip] [user@server]

SERVER=${1:-"your-server-ip"}
USER=${2:-"root"}

echo "🚀 Deploying management files to server: $SERVER"

# Files to copy
FILES=(
    "manage-users.sh"
    "how-to-add-user.md"
    "txt.txt"
)

echo "📁 Copying files..."
for file in "${FILES[@]}"; do
    if [ -f "$file" ]; then
        echo "  Copying $file..."
        scp "$file" "$USER@$SERVER:/root/TITO-FLASHCARD/" 2>/dev/null || {
            echo "  Failed to copy $file via SCP, trying rsync..."
            rsync -avz "$file" "$USER@$SERVER:/root/TITO-FLASHCARD/" 2>/dev/null || {
                echo "  ❌ Failed to copy $file"
                continue
            }
        }
        echo "  ✅ $file copied successfully"
    else
        echo "  ⚠️  $file not found locally"
    fi
done

echo ""
echo "🔧 On server, make scripts executable:"
echo "  chmod +x manage-users.sh"
echo ""
echo "📖 Usage examples:"
echo "  ./manage-users.sh create-user admin password123"
echo "  ./manage-users.sh import-cards <user_id> txt.txt"
echo "  ./manage-users.sh list-users"
