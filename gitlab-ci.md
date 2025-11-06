# GitLab CI/CD Setup Guide

This document provides instructions for setting up and maintaining the GitLab CI/CD pipeline for the
Guardy project. The pipeline is designed to be used with a self-hosted GitLab Runner and a custom
Docker image for performance and reliability.

## 1. CI/CD Secrets

Before running the pipeline, you must configure the following secrets in your GitLab project's
settings under **Settings > CI/CD > Variables**. Click **Expand**, then **Add variable**. Ensure
they are **Protected** and **Masked**.

- **`GIT_CRYPT_KEY`**: The base64-encoded key to decrypt files managed by `git-crypt`. See
  `.github/CI.md` for instructions on how to generate this value.
- **`CODECOV_TOKEN`**: The upload token for sending coverage reports to Codecov.

## 2. Self-Hosted Runner Setup

This pipeline is designed to run on a self-hosted GitLab Runner.

1. **Install GitLab Runner:** Follow the official GitLab documentation to install the runner on a
   machine you control (e.g., a Linux VM).
2. **Register the Runner:** During the registration process, you will be asked for tags. You
   **must** assign the tag `rust-builder` to the runner. The jobs in `.gitlab-ci.yml` are configured
   to only run on runners with this tag.
3. **Executor:** It is highly recommended to use the **Docker executor** for your runner for clean,
   isolated builds.

## 3. Custom Build Environment (Docker)

To ensure fast and reliable builds, we use a custom Docker image that contains all the necessary
tools and dependencies pre-installed. The definition for this image is in the `Dockerfile` in the
project root.

### Building and Pushing the Image

Whenever you update your toolchain (e.g., change versions in `.prototools`), you must rebuild and
push the image to your project's container registry. **Step 1: Find your Registry Path** In your
GitLab project, navigate to **Deploy > Container Registry**. Your registry path will be displayed
there. It will look something like `registry.gitlab.com/your-username/guardy`. **Step 2: Get
Authentication Credentials** For security, you **must** use a **Personal Access Token (PAT)** to log
in, not your regular GitLab password.

1. In GitLab, click your avatar (top-right) and go to **Edit profile**.
2. In the left sidebar, click **Access Tokens**.
3. Give the token a **Name** (e.g., `docker_registry_token`).
4. Under **Select scopes**, check `read_registry` and `write_registry`.
5. Click **Create personal access token**.
6. **Important**: GitLab shows the token only once. Copy it immediately. **Step 3: Run Docker
   Commands** Run the following commands on your local machine (with Docker installed). Replace
   `<your-registry-path>` with the path from Step 1.

```bash
# 1. Log in to your GitLab container registry
#    - For Username, use your GitLab username.
#    - For Password, use the Personal Access Token you just created.
docker login registry.gitlab.com
# 2. Build the Docker image. The '.' at the end is important!
docker build -t <your-registry-path>:latest .
# 3. Push the image to your GitLab registry
docker push <your-registry-path>:latest
```

### Using the Image in the CI Pipeline

The `.gitlab-ci.yml` file must be configured to use this image. All jobs should reference the image
path from the registry. **Example `.gitlab-ci.yml` snippet:**

```yaml
.job_template: &job_template # Use the custom image for all jobs
  image: <your-registry-path>:latest
  tags:
    - rust-builder
  # ... rest of the job definition
```
