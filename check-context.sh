#!/bin/bash
# Check Docker build context size

echo "Checking Docker build context size..."

# Create a temporary tar to see what Docker would send
tar --exclude-from=.dockerignore -czf /tmp/docker-context.tar.gz .
CONTEXT_SIZE=$(du -h /tmp/docker-context.tar.gz | cut -f1)
echo "Build context size: $CONTEXT_SIZE"

# List largest files that would be included
echo "Largest files in context:"
tar -tzf /tmp/docker-context.tar.gz | xargs -I {} sh -c 'test -f "{}" && du -h "{}"' 2>/dev/null | sort -hr | head -10

rm /tmp/docker-context.tar.gz