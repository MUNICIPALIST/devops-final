#!/bin/bash

# Debug TITO App issues
echo "🔍 Debugging TITO App..."
echo "========================"

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Check container status
echo -e "\n${YELLOW}📊 Container Status:${NC}"
docker ps --filter "name=tito-" --format "table {{.Names}}\t{{.Status}}\t{{.Ports}}"

# Check container logs
echo -e "\n${YELLOW}📝 Backend Logs (last 20 lines):${NC}"
docker logs --tail=20 tito-backend-prod 2>&1 || echo "❌ Backend container not found"

echo -e "\n${YELLOW}📝 Frontend Logs (last 20 lines):${NC}"
docker logs --tail=20 tito-frontend-prod 2>&1 || echo "❌ Frontend container not found"

# Test API endpoints
echo -e "\n${YELLOW}🔗 Testing API endpoints:${NC}"

# Test backend API directly
echo "Testing backend API (direct):"
curl -s -o /dev/null -w "HTTP %{http_code}: %{url_effective}\n" http://127.0.0.1:8090/api/health 2>/dev/null || echo "❌ Cannot connect to backend"

# Test through nginx
echo "Testing API through nginx:"
curl -s -o /dev/null -w "HTTP %{http_code}: %{url_effective}\n" https://tito.vencera.tech/api/health 2>/dev/null || echo "❌ Cannot connect through nginx"

# Test frontend
echo "Testing frontend:"
curl -s -o /dev/null -w "HTTP %{http_code}: %{url_effective}\n" http://127.0.0.1:3000/ 2>/dev/null || echo "❌ Cannot connect to frontend"

# Check database connectivity
echo -e "\n${YELLOW}🗄️  Database Status:${NC}"
docker exec tito-postgres-prod pg_isready -U tito -d tito_db 2>/dev/null && echo "✅ Database is ready" || echo "❌ Database is not accessible"

# Check if tables exist
echo -e "\n${YELLOW}📋 Database Tables:${NC}"
docker exec tito-postgres-prod psql -U tito -d tito_db -c "\dt" 2>/dev/null || echo "❌ Cannot query database"

# Check nginx configuration
echo -e "\n${YELLOW}🔧 Nginx Configuration Test:${NC}"
sudo nginx -t 2>/dev/null && echo "✅ Nginx config is valid" || echo "❌ Nginx config has errors"

# Check nginx status
echo -e "\n${YELLOW}🌐 Nginx Status:${NC}"
sudo systemctl is-active nginx 2>/dev/null && echo "✅ Nginx is running" || echo "❌ Nginx is not running"

echo -e "\n${YELLOW}💡 Troubleshooting Tips:${NC}"
echo "1. If API returns 500: Check backend logs for database connection issues"
echo "2. If frontend shows blank: Check browser console for CORS/JavaScript errors"
echo "3. If nginx errors: Check nginx config and reload: sudo systemctl reload nginx"
echo "4. If database issues: Run './manage-users.sh init-db' to initialize tables"

echo -e "\n${GREEN}🔄 Quick restart:${NC}"
echo "docker-compose -f docker-compose.prod.yml restart"
