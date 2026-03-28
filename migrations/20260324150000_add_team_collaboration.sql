-- 团队协作功能
-- 创建时间：2026-03-24

-- ========================================
-- 1. 团队表
-- ========================================
CREATE TABLE teams (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    description TEXT,
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    max_members INTEGER DEFAULT 10,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- ========================================
-- 2. 团队成员表
-- ========================================
CREATE TABLE team_members (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id UUID NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role TEXT NOT NULL DEFAULT 'member', -- owner, admin, member, viewer
    joined_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(team_id, user_id)
);

-- ========================================
-- 3. 团队邀请表
-- ========================================
CREATE TABLE team_invitations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id UUID NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    email TEXT NOT NULL,
    invited_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role TEXT NOT NULL DEFAULT 'member',
    status TEXT NOT NULL DEFAULT 'pending', -- pending, accepted, declined, expired
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(team_id, email)
);

-- ========================================
-- 4. 资源锁表（协作编辑）
-- ========================================
CREATE TABLE resource_locks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    resource_type TEXT NOT NULL, -- product, template, brand, task
    resource_id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    team_id UUID REFERENCES teams(id) ON DELETE SET NULL,
    locked_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    is_active BOOLEAN DEFAULT TRUE
);

-- ========================================
-- 5. 团队活动日志表
-- ========================================
CREATE TABLE team_activities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id UUID NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    action TEXT NOT NULL, -- created, updated, deleted, joined, left, invited
    resource_type TEXT,
    resource_id UUID,
    metadata JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- ========================================
-- 6. 共享资源权限表
-- ========================================
CREATE TABLE team_resource_permissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id UUID NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    resource_type TEXT NOT NULL, -- product, template, brand, task
    resource_id UUID NOT NULL,
    permission_level TEXT NOT NULL DEFAULT 'read', -- read, write, admin
    granted_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    granted_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(team_id, resource_type, resource_id)
);

-- ========================================
-- 索引优化
-- ========================================
CREATE INDEX idx_team_members_team ON team_members(team_id);
CREATE INDEX idx_team_members_user ON team_members(user_id);
CREATE INDEX idx_team_invitations_team ON team_invitations(team_id);
CREATE INDEX idx_team_invitations_email ON team_invitations(email);
CREATE INDEX idx_resource_locks_resource ON resource_locks(resource_type, resource_id);
CREATE INDEX idx_resource_locks_user ON resource_locks(user_id);
CREATE INDEX idx_resource_locks_active ON resource_locks(is_active) WHERE is_active = TRUE;
CREATE INDEX idx_team_activities_team ON team_activities(team_id);
CREATE INDEX idx_team_activities_user ON team_activities(user_id);
CREATE INDEX idx_team_activities_created ON team_activities(created_at DESC);
CREATE INDEX idx_team_resource_permissions_team ON team_resource_permissions(team_id);
CREATE INDEX idx_team_resource_permissions_resource ON team_resource_permissions(resource_type, resource_id);

-- ========================================
-- 注释
-- ========================================
COMMENT ON TABLE teams IS '团队信息表';
COMMENT ON TABLE team_members IS '团队成员关系表';
COMMENT ON TABLE team_invitations IS '团队邀请表';
COMMENT ON TABLE resource_locks IS '资源编辑锁表（防止并发冲突）';
COMMENT ON TABLE team_activities IS '团队活动日志表';
COMMENT ON TABLE team_resource_permissions IS '团队资源权限表';

COMMENT ON COLUMN team_members.role IS '成员角色：owner(拥有者), admin(管理员), member(普通成员), viewer(观察者)';
COMMENT ON COLUMN team_invitations.status IS '邀请状态：pending(待处理), accepted(已接受), declined(已拒绝), expired(已过期)';
COMMENT ON COLUMN resource_locks.expires_at IS '锁过期时间（自动释放）';
COMMENT ON COLUMN team_activities.action IS '操作类型：created, updated, deleted, joined, left, invited, removed';
COMMENT ON COLUMN team_resource_permissions.permission_level IS '权限级别：read(读取), write(写入), admin(管理)';
