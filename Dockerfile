# Optimized Dockerfile for Guardy builds
# Multi-stage build to minimize context and final image size

FROM rust:1.88-slim AS builder

# Set non-interactive frontend
ENV DEBIAN_FRONTEND=noninteractive

# Install basic dependencies required for the build process and for proto                                                                                                                           
RUN apt-get update && apt-get install -y \                                                                                                                                                          
    build-essential \                                                                                                                                                                               
    ca-certificates \                                                                                                                                                                               
    curl \                                                                                                                                                                                          
    git \                                                                                                                                                                                           
    make \                                                                                                                                                                                          
    unzip \                                                                                                                                                                                         
    jq \                                                                                                                                                                                            
    && rm -rf /var/lib/apt/lists/*                                                                                                                                                                  
# Set the working directory inside the container                                                                                                                                                    
WORKDIR /builder                                                                                                                                                                                       
# Copy the files required by the 'make init' command                                                                                                                                                
# This step is crucial. If 'make init' depends on other files, they must be added here.                                                                                                             
COPY Makefile ./                                                                                                                                                                                    
COPY .prototools ./                                                                                                                                                                                 
# Run the initialization command to install proto and all the tools.                                                                                                                                
# This is the core step that bakes your environment into the image.                                                                                                                                 
RUN make init                                                                                                                                                                                       
# The rest of the source code will be checked out by the GitLab Runner in the CI job.                                                                                                               
# This image just provides the environment.           
