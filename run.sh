#!/bin/bash

# Quick start script for TITO App development
# Usage: ./run.sh [command]
# Commands: start, stop, restart, logs, clean

COMMAND=${1:-start}

case $COMMAND in
    "start")
        echo "🚀 Starting TITO App..."
        docker-compose up --build -d
        echo ""
        echo "✅ App started!"
        echo "📱 Frontend: http://localhost:3000"
        echo "🔧 Backend API: http://localhost:8080"
        echo "🗄️  Database: localhost:5433"
        echo ""
        echo "📋 Useful commands:"
        echo "  ./run.sh logs      - Show logs"
        echo "  ./run.sh stop      - Stop app"
        echo "  ./run.sh restart   - Restart app"
        echo "  ./run.sh clean     - Remove containers and volumes"
        ;;

    "stop")
        echo "🛑 Stopping TITO App..."
        docker-compose down
        echo "✅ App stopped!"
        ;;

    "restart")
        echo "🔄 Restarting TITO App..."
        docker-compose restart
        echo "✅ App restarted!"
        ;;

    "logs")
        echo "📜 Showing logs (Ctrl+C to exit)..."
        docker-compose logs -f
        ;;

    "clean")
        echo "🧹 Cleaning up containers and volumes..."
        docker-compose down -v --remove-orphans
        docker system prune -f
        echo "✅ Cleanup complete!"
        ;;

    *)
        echo "❓ Usage: ./run.sh [command]"
        echo "Commands:"
        echo "  start   - Start the app (default)"
        echo "  stop    - Stop the app"
        echo "  restart - Restart the app"
        echo "  logs    - Show logs"
        echo "  clean   - Remove containers and volumes"
        ;;
esac
