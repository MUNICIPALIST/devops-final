#!/bin/bash

# Quick production start for TITO App
# Usage: ./quick-start.sh [command]

COMMAND=${1:-start}

case $COMMAND in
    "start")
        echo "🚀 Starting TITO App in production mode..."
        echo "Frontend will be available at: http://127.0.0.1:3000"
        echo "Backend API will be available at: http://127.0.0.1:8090"
        echo ""

        # Pull latest images
        echo "🐳 Pulling latest images..."
        docker pull municipalist/tito-backend:latest
        docker pull municipalist/tito-frontend:latest
        echo ""

        # Start services
        docker-compose -f docker-compose.prod.yml up -d
        echo ""
        echo "✅ Services started!"

        # Show status
        echo ""
        echo "📊 Status:"
        docker-compose -f docker-compose.prod.yml ps
        ;;

    "stop")
        echo "🛑 Stopping TITO App..."
        docker-compose -f docker-compose.prod.yml down
        echo "✅ Stopped!"
        ;;

    "restart")
        echo "🔄 Restarting TITO App..."
        docker-compose -f docker-compose.prod.yml restart
        echo "✅ Restarted!"
        ;;

    "logs")
        echo "📜 Showing logs (Ctrl+C to exit)..."
        docker-compose -f docker-compose.prod.yml logs -f
        ;;

    "status")
        echo "📊 Service status:"
        docker-compose -f docker-compose.prod.yml ps
        echo ""
        echo "💾 Disk usage:"
        docker system df
        ;;

    "update")
        echo "⬆️  Updating to latest version..."
        docker pull municipalist/tito-backend:latest
        docker pull municipalist/tito-frontend:latest
        docker-compose -f docker-compose.prod.yml up -d
        echo "✅ Updated and restarted!"
        ;;

    "clean")
        echo "🧹 Cleaning up..."
        docker-compose -f docker-compose.prod.yml down -v
        docker system prune -f
        echo "✅ Cleanup complete!"
        ;;

    *)
        echo "❓ Usage: ./quick-start.sh [command]"
        echo ""
        echo "Commands:"
        echo "  start   - Start the application (default)"
        echo "  stop    - Stop the application"
        echo "  restart - Restart the application"
        echo "  logs    - Show application logs"
        echo "  status  - Show service status"
        echo "  update  - Update to latest version"
        echo "  clean   - Remove containers and volumes"
        echo ""
        echo "🌐 After starting:"
        echo "  Frontend: http://127.0.0.1:3000"
        echo "  Backend: http://127.0.0.1:8090"
        echo "  Configure your nginx to proxy these ports"
        ;;
esac
