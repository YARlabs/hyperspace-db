#!/bin/bash
set -e

# The version of the server, unless given
CURRENT=$(sed -n 's/^version *= *"\(.*\)"$/\1/p' crates/hyperspace-server/Cargo.toml | head -1)
VERSION="${1:-$CURRENT}"
if [ "$VERSION" != "$CURRENT" ]; then
    echo "❌ The server has version $CURRENT, not $VERSION"
    exit 1
fi
if [ -n "$(git status --porcelain)" ]; then
    echo "❌ Commit your changes first: the release must be the tagged commit"
    exit 1
fi
# CI has to see the commit before anything is published
git fetch --quiet origin main
if [ "$(git rev-parse HEAD)" != "$(git rev-parse origin/main)" ]; then
    echo "❌ HEAD is not origin/main. Run 'git push origin main' and wait for a green CI first"
    exit 1
fi

OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)
ARCHIVE_NAME="hyperspace-db-v$VERSION-$OS-$ARCH.tar.gz"

echo "🚀 Publishing HyperspaceDB v$VERSION..."
echo "ℹ️  Host: $OS-$ARCH"

# 0. Build Dashboard UI (embedded via rust-embed into hyperspace-server)
echo "🎨 Building Dashboard UI (including PDK Plugins Workbench)..."
(cd dashboard && npm ci && npm run lint && npm test && npm run build)

# 1. External PDK Plugins are decoupled and distributed via Hyperspace Hub
# (Installed dynamically via 'hyperspace plugin install <plugin-id>')

# 2. Run Quality Checks (Sync with CI)
echo "🧪 Running Quality Checks..."
cargo fmt --all -- --check || { echo "❌ Formatting errors found! Run 'cargo fmt --all' to fix."; exit 1; }
# Not --all-features: `cuda` downloads binaries that exist only for some hosts. Same list as in CI,
# without io-uring, which is for Linux
cargo clippy --workspace --all-targets \
    --features hyperspace-server/s3-tiering,hyperspace-server/depin,hyperspace-server/nightly-simd,hyperspace-sdk/embedders,hyperspace-sdk/local-onnx,hyperspace-sdk/huggingface \
    -- -D warnings || { echo "❌ Clippy warnings found!"; exit 1; }
cargo test --locked --workspace --release || { echo "❌ Tests failed!"; exit 1; }

# 3. Build Release Binaries
echo "🔨 Building Release Binaries (hyperspace-server, hyperspace-cli)..."
cargo build --locked --release -p hyperspace-server -p hyperspace-cli

# Use target directory for staging (cleaner)
STAGING_DIR="target/release_pkg"
rm -rf "$STAGING_DIR"
mkdir -p "$STAGING_DIR/plugins"

cp target/release/hyperspace-server "$STAGING_DIR/"
cp target/release/hyperspace-cli "$STAGING_DIR/"
if [ -f "plugins/plugins.toml" ]; then
    cp plugins/plugins.toml "$STAGING_DIR/plugins/"
fi
if [ -f "plugins/plugins.toml.example" ]; then
    cp plugins/plugins.toml.example "$STAGING_DIR/plugins/"
fi

# 4. Create Archive
echo "📦 Creating Release Archive: $ARCHIVE_NAME"
tar -czf "$ARCHIVE_NAME" -C "$STAGING_DIR" .
echo "✅ Archive created: $ARCHIVE_NAME (includes hyperspace-server, hyperspace-cli, and ./plugins/)"

# 5. Docker Build & Push (Multi-arch)
echo "🐳 Building & Pushing Docker Image (amd64 & arm64)..."
if ! docker buildx inspect hyperspace-builder >/dev/null 2>&1; then
    docker buildx create --name hyperspace-builder --use
else
    docker buildx use hyperspace-builder
fi

if docker buildx version >/dev/null 2>&1; then
    echo "🐳 Building & Pushing Standard Base Image (amd64 & arm64, with PDK & external plugins)..."
    docker buildx build --platform linux/amd64,linux/arm64 \
        --build-arg VERSION="$VERSION" \
        -f Dockerfile \
        -t glukhota/hyperspace-db:latest \
        -t glukhota/hyperspace-db:$VERSION \
        -t ghcr.io/yarlabs/hyperspace-db:latest \
        -t ghcr.io/yarlabs/hyperspace-db:$VERSION \
        --push .

    echo "⚡ Building & Pushing SaaS Image (AMD64 optimized, s3-tiering, PDK & external plugins)..."
    docker buildx build --platform linux/amd64 \
        --build-arg VERSION="$VERSION" \
        --build-arg HS_PLUGIN_TRUSTED_KEYS="${HS_PLUGIN_TRUSTED_KEYS:-}" \
        -f Dockerfile.saas \
        -t glukhota/hyperspace-db:latest-saas \
        -t glukhota/hyperspace-db:${VERSION}-saas \
        -t ghcr.io/yarlabs/hyperspace-db:latest-saas \
        -t ghcr.io/yarlabs/hyperspace-db:${VERSION}-saas \
        --push .

    echo "🧠 Building & Pushing All-in-One Image with Unified hs-embed ONNX Pipeline (amd64 & arm64)..."
    docker buildx build --platform linux/amd64,linux/arm64 \
        --build-arg VERSION="$VERSION" \
        -f Dockerfile.embed \
        -t glukhota/hyperspace-db:latest-embed \
        -t glukhota/hyperspace-db:${VERSION}-embed \
        -t ghcr.io/yarlabs/hyperspace-db:latest-embed \
        -t ghcr.io/yarlabs/hyperspace-db:${VERSION}-embed \
        --push .
else
    echo "❌ docker buildx not found. Cannot push images."
    exit 1
fi
echo "✅ Docker images pushed."

# 6. Git Release
echo "🐙 Deploying to GitHub..."
git push origin HEAD
# Full names: a branch may be called like the tag. The Go module in sdks/go needs a tag with its path
for tag in "v$VERSION" "sdks/go/v$VERSION"; do
    if git rev-parse --verify --quiet "refs/tags/$tag" >/dev/null; then
        echo "ℹ️  Tag $tag already exists. Skipping tag creation."
    else
        git tag "$tag" HEAD
    fi
    git push origin "refs/tags/$tag"
done
echo "✅ GitHub release deployed."

echo "🎉 Release v$VERSION Complete! All artifacts published."
