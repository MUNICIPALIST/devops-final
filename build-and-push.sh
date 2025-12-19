#!/bin/bash

# Build and Push TITO App Images to Docker Registry
# Usage: ./build-and-push.sh [tag]
# Default tag: latest

TAG=${1:-latest}
USERNAME=municipalist

echo "🏗️  Building and pushing TITO App images..."
echo "Username: $USERNAME"
echo "Tag: $TAG"
echo ""

# Login to Docker Hub (optional, will prompt if needed)
echo "🔐 Make sure you're logged in to Docker Hub:"
echo "docker login -u $USERNAME"
echo ""

# Build and push backend for multiple platforms
echo "📦 Building backend image (linux/amd64)..."
docker buildx build --platform linux/amd64 -f backend/Dockerfile -t $USERNAME/tito-backend:$TAG --push .
echo ""

# Build and push frontend for multiple platforms
echo "📦 Building frontend image (linux/amd64)..."
docker buildx build --platform linux/amd64 -f frontend/Dockerfile -t $USERNAME/tito-frontend:$TAG --push .
echo ""

# Build and push full app (optional)
echo "📦 Building full application image..."
docker build -f Dockerfile -t $USERNAME/tito-app:$TAG .
echo "🚀 Pushing full application image..."
docker push $USERNAME/tito-app:$TAG
echo ""

echo "✅ All images built and pushed successfully!"
echo ""
echo "📋 Images available:"
echo "  - $USERNAME/tito-backend:$TAG"
echo "  - $USERNAME/tito-frontend:$TAG"
echo "  - $USERNAME/tito-app:$TAG"
echo ""
echo "🚀 To deploy on server:"
echo "  docker-compose -f docker-compose.prod.yml up -d"
