use better_auth_core::{
    AuthAccount, AuthInvitation, AuthMember, AuthOrganization, AuthPasskey, AuthSession,
    AuthTwoFactor, AuthUser, AuthVerification, MemoryAccount, MemoryInvitation, MemoryMember,
    MemoryOrganization, MemorySession, MemoryUser, MemoryVerification, PluginConfig,
};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Clone, Debug, Serialize, AuthUser, MemoryUser)]
pub struct DemoUser {
    id: String,
    email: Option<String>,
    name: Option<String>,
    email_verified: bool,
    image: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    username: Option<String>,
    display_username: Option<String>,
    two_factor_enabled: bool,
    role: Option<String>,
    banned: bool,
    ban_reason: Option<String>,
    ban_expires: Option<DateTime<Utc>>,
    metadata: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, AuthSession, MemorySession)]
pub struct DemoSession {
    id: String,
    expires_at: DateTime<Utc>,
    token: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    ip_address: Option<String>,
    user_agent: Option<String>,
    user_id: String,
    impersonated_by: Option<String>,
    active_organization_id: Option<String>,
    active: bool,
}

#[derive(Clone, Debug, Serialize, AuthAccount, MemoryAccount)]
pub struct DemoAccount {
    id: String,
    account_id: String,
    provider_id: String,
    user_id: String,
    access_token: Option<String>,
    refresh_token: Option<String>,
    id_token: Option<String>,
    access_token_expires_at: Option<DateTime<Utc>>,
    refresh_token_expires_at: Option<DateTime<Utc>>,
    scope: Option<String>,
    password: Option<String>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthOrganization, MemoryOrganization)]
pub struct DemoOrganization {
    id: String,
    name: String,
    slug: String,
    logo: Option<String>,
    metadata: Option<serde_json::Value>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthMember, MemoryMember)]
#[auth(table = "team_members")]
pub struct DemoMember {
    id: String,
    organization_id: String,
    user_id: String,
    #[auth(field = "role", column = "account_role")]
    access_level: String,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthInvitation, MemoryInvitation)]
pub struct DemoInvitation {
    id: String,
    organization_id: String,
    email: String,
    role: String,
    status: better_auth_core::types::InvitationStatus,
    inviter_id: String,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthVerification, MemoryVerification)]
pub struct DemoVerification {
    id: String,
    identifier: String,
    value: String,
    expires_at: DateTime<Utc>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthTwoFactor)]
pub struct DemoTwoFactor {
    id: String,
    secret: String,
    backup_codes: Option<String>,
    user_id: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, AuthPasskey)]
pub struct DemoPasskey {
    id: String,
    name: String,
    public_key: String,
    user_id: String,
    credential_id: String,
    counter: u64,
    device_type: String,
    backed_up: bool,
    transports: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(PluginConfig)]
#[plugin(name = "Greeter")]
pub struct GreetingConfig {
    #[config(default = String::new())]
    pub greeting: String,
}

pub struct Greeter {
    pub config: GreetingConfig,
}

pub fn greeter() -> Greeter {
    Greeter::new().greeting("hello")
}
