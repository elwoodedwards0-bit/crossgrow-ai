# GitHub Actions Secrets 配置指南
# 在 GitHub 仓库 Settings -> Secrets and variables -> Actions 中添加以下 secrets

# ========================================
# Docker Hub 配置（用于推送镜像）
# ========================================
DOCKER_USERNAME=your-dockerhub-username
DOCKER_PASSWORD=your-dockerhub-access-token

# ========================================
# 生产服务器 SSH 配置（用于自动部署）
# ========================================
PRODUCTION_HOST=your-server-ip-or-domain
PRODUCTION_USER=your-server-username
PRODUCTION_SSH_KEY=|
  -----BEGIN OPENSSH PRIVATE KEY-----
  (你的 SSH 私钥内容)
  -----END OPENSSH PRIVATE KEY-----

# ========================================
# 通知配置（可选）
# ========================================
DISCORD_WEBHOOK=https://discord.com/api/webhooks/...

# ========================================
# 其他 API Keys（可选）
# ========================================
CLAID_API_KEY=your-claid-api-key
CREATIFY_API_KEY=your-creatify-api-key
