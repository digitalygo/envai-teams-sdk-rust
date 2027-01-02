#![allow(non_camel_case_types, non_snake_case)]
use serde::{Deserialize, Serialize};

fn deserialize_nonnull_optional<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)?
        .map(Some)
        .ok_or_else(|| serde::de::Error::custom("explicit null is not permitted"))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeDeliveryRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_model: Option<bool>,
    pub workspace_id: String,
    pub event_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_turn_id: Option<String>,
    pub task_id: String,
    pub output: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NativeDeliveryReceipt {
    pub event_id: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub duplicate: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TeamDelegationRequest {
    pub workspace_id: String,
    pub event_id: String,
    pub origin_turn_id: String,
    pub target_chat_id: String,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_origin: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_model: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamDelegationReceipt {
    pub task_id: String,
    pub target_chat_id: String,
    pub turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DetachedTaskSnapshot {
    pub task_id: String,
    pub origin_turn_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_task_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_chat_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivery_error: Option<String>,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndependentJobRequest {
    pub workspace_id: String,
    pub request_id: String,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_model: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndependentJobReceipt {
    pub task_id: String,
    pub turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceClassificationRequest {
    pub request_id: String,
    pub context: serde_json::Value,
    pub question: String,
    pub choices: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChoiceClassificationResult {
    pub choice: String,
    pub model: String,
    pub request_id: String,
    pub invocation_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhaseClassificationRequest {
    pub request_id: String,
    pub phase_id: String,
    pub final_output: String,
    pub task_context: serde_json::Value,
    pub attempt: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhaseClassificationResult {
    pub model: String,
    pub request_id: String,
    pub invocation_id: String,
    pub decision: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionTerminalSnapshotUsage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ram_gb_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::models::UsageCost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionTerminalSnapshot {
    pub event_id: String,
    pub occurred_at: String,
    pub event_type: serde_json::Value,
    pub data: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub v: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted_protocol_version: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionTerminalSnapshotChatUsage {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_usd: Option<f64>,
    pub duration_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ram_gb_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::models::UsageCost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingState {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrencyAmount {
    pub currency: String,
    pub amount: String,
}

pub type UsageCost = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConversionState {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recoverable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexingState {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WikiSource {
    pub file_id: String,
    pub workspace_id: String,
    pub original_name: String,
    pub mime_type: String,
    pub byte_size: i64,
    pub lifecycle: String,
    pub source_revision: i64,
    pub conversion: Box<crate::models::ConversionState>,
    pub indexing: Box<crate::models::IndexingState>,
    pub canonical_raw_path: serde_json::Value,
    pub billing: Box<crate::models::BillingState>,
    pub usage_cost: Box<crate::models::UsageCost>,
    pub status_url: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchSizes {
    pub inbox: i64,
    pub outbox: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileOutcome {
    pub file_id: String,
    pub status: String,
    pub error_code: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhaseResult {
    pub status: String,
    pub selected: i64,
    pub succeeded: i64,
    pub withdrawn: i64,
    pub failed: i64,
    pub files: Vec<crate::models::FileOutcome>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WikiOperation {
    pub operation_id: String,
    pub workspace_id: String,
    pub kind: String,
    pub status: String,
    pub phase: serde_json::Value,
    pub phases: serde_json::Value,
    pub started_at: serde_json::Value,
    pub finished_at: serde_json::Value,
    pub batch_sizes: Box<crate::models::BatchSizes>,
    pub billing: Box<crate::models::BillingState>,
    pub usage_cost: Box<crate::models::UsageCost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reported_problems: Option<Vec<crate::models::ReportedProblem>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReportedProblem {
    pub file_id: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Category {
    pub category_id: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Categories {
    pub categories: Vec<crate::models::Category>,
    pub catalog_revision: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub entry_id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub target_id: String,
    pub canonical_path: String,
    pub description: String,
    pub inserted_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IndexRange {
    pub from: i64,
    pub to: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CategoryIndex {
    pub entries: Vec<crate::models::CatalogEntry>,
    pub total_count: i64,
    pub returned_count: i64,
    pub requested_range: serde_json::Value,
    pub actual_range: serde_json::Value,
    pub catalog_revision: i64,
    pub is_complete: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WikiFileProcessedEvent {
    pub schema_version: serde_json::Value,
    pub event_id: String,
    pub event_type: serde_json::Value,
    pub operation_id: String,
    pub workspace_id: String,
    pub occurred_at: String,
    pub file_id: String,
    pub source_revision: i64,
    pub canonical_raw_path: String,
    pub availability: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WikiFileDeletedEvent {
    pub schema_version: serde_json::Value,
    pub event_id: String,
    pub event_type: serde_json::Value,
    pub operation_id: String,
    pub workspace_id: String,
    pub occurred_at: String,
    pub file_id: String,
    pub source_revision: i64,
    pub previous_canonical_raw_path: Option<String>,
    pub lifecycle: serde_json::Value,
}

pub type WikiOperationEvent = serde_json::Value;

pub type WikiWebhookEvent = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: String,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub email_verified_at: Option<String>,
    pub is_super_admin: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthUserResource {
    pub data: Box<crate::models::AuthUser>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmailVerificationResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AuthUserCollection {
    pub data: Vec<crate::models::AuthUser>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CsrfResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub company_name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegisterFromInvitationRequest {
    pub token: String,
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResetPasswordRequest {
    pub token: String,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResolveInvitationRequest {
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InvitationResolution {
    pub email: String,
    pub account_exists: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InvitationResolutionResource {
    pub data: Box<crate::models::InvitationResolution>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AcceptInvitationRequest {
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlatformRoleUpdateRequest {
    pub is_super_admin: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub created_by_user_id: Option<String>,
    pub role: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyResource {
    pub data: Box<crate::models::Company>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyCollection {
    pub data: Vec<crate::models::Company>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyCreateRequest {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyUpdateRequest {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyMember {
    pub id: String,
    pub company_id: String,
    pub user_id: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub role: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyMemberResource {
    pub data: Box<crate::models::CompanyMember>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyMemberCollection {
    pub data: Vec<crate::models::CompanyMember>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyMemberRoleUpdateRequest {
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyInvitation {
    pub id: String,
    pub company_id: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub expires_at: Option<String>,
    pub accepted_user_id: Option<String>,
    pub accepted_at: Option<String>,
    pub invited_by_user_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyInvitationResource {
    pub data: Box<crate::models::CompanyInvitation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyInvitationCollection {
    pub data: Vec<crate::models::CompanyInvitation>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompanyInvitationCreateRequest {
    pub email: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub company_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectResource {
    pub data: Box<crate::models::Project>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectCollection {
    pub data: Vec<crate::models::Project>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectUpdateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingWallet {
    pub company_id: String,
    pub currency: String,
    pub balance: Option<String>,
    pub reserved: Option<String>,
    pub available: Option<String>,
    pub revision: i64,
    pub enabled: bool,
    pub payments_configured: bool,
    pub payment_method_configured: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub financial_state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub financial_review_reason: Option<String>,
    pub auto_recharge: Box<crate::models::BillingAutoRecharge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capability: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingWalletResource {
    pub data: Box<crate::models::BillingWallet>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTransaction {
    pub id: String,
    pub kind: String,
    pub amount: String,
    pub currency: String,
    pub status: String,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credit_amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_paid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_amount: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTransactionCollection {
    pub data: Vec<crate::models::BillingTransaction>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BillingTopupQuoteRequest {
    pub credit_amount: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTopupQuote {
    pub credit_amount: String,
    pub amount_before_tax: String,
    pub currency: String,
    pub quote_version: String,
    pub tax_status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTopupQuoteResource {
    pub data: Box<crate::models::BillingTopupQuote>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BillingTopupRequest {
    pub credit_amount: String,
    pub quote_version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTopupCheckout {
    pub topup_id: String,
    pub checkout_url: String,
    pub credit_amount: String,
    pub amount_before_tax: String,
    pub currency: String,
    pub quote_version: String,
    pub tax_status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingTopupCheckoutResource {
    pub data: Box<crate::models::BillingTopupCheckout>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BillingPaymentMethodSetupRequest {
    pub consent_version: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingPaymentMethodSetup {
    pub setup_id: String,
    pub checkout_url: String,
    pub consent_version: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingPaymentMethodSetupResource {
    pub data: Box<crate::models::BillingPaymentMethodSetup>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BillingAutoRechargeUpdateRequest {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consent_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingAutoRecharge {
    pub enabled: bool,
    pub amount: String,
    pub threshold: String,
    pub state: String,
    pub consent_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingAutoRechargeResource {
    pub data: Box<crate::models::BillingAutoRecharge>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingSpendLimitReset {
    pub unit: String,
    pub every: i64,
    pub anchor_at: String,
    pub timezone: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingSpendPeriod {
    pub starts_at: String,
    pub ends_at: Option<String>,
    pub spent: String,
    pub reserved: String,
    pub remaining: Option<String>,
    pub reset_version: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingSpendLimit {
    pub scope: String,
    pub scope_id: String,
    pub project_id: String,
    pub api_key_id: Option<String>,
    pub amount: Option<String>,
    pub reset: serde_json::Value,
    pub period: serde_json::Value,
    pub can_manage: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingSpendLimitResource {
    pub data: Box<crate::models::BillingSpendLimit>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BillingSpendLimitUpdateRequest {
    pub amount: Option<String>,
    pub reset: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingWebhookOk {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingError {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectMember {
    pub id: String,
    pub company_id: String,
    pub project_id: String,
    pub user_id: String,
    pub name: Option<String>,
    pub email: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectMemberResource {
    pub data: Box<crate::models::ProjectMember>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectMemberCollection {
    pub data: Vec<crate::models::ProjectMember>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CleanupIntentState {
    pub id: String,
    pub kind: String,
    pub status: String,
    pub attempts: i64,
    pub deadline_at: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub last_error_code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CleanupResult {
    pub resource_type: String,
    pub resource_id: String,
    pub cleanup: Vec<crate::models::CleanupIntentState>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CleanupResource {
    pub data: Box<crate::models::CleanupResult>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageMoney {
    pub currency: String,
    pub amount: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageKeyBreakdown {
    pub api_key_id: String,
    pub totals: Vec<crate::models::UsageMoney>,
    pub invocation_count: i64,
    pub unknown_invocations: i64,
    pub not_submitted_invocations: i64,
    pub completion_count: i64,
    pub unknown_currency_observations: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageProjectBreakdown {
    pub project_id: String,
    pub totals: Vec<crate::models::UsageMoney>,
    pub invocation_count: i64,
    pub unknown_invocations: i64,
    pub not_submitted_invocations: i64,
    pub completion_count: i64,
    pub media: Box<crate::models::UsageMediaTotals>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageMediaTotals {
    pub totals: Vec<crate::models::UsageMoney>,
    pub priced_observations: i64,
    pub unknown_observations: i64,
    pub unknown_currency_observations: i64,
    pub by_api_key: Vec<crate::models::UsageKeyBreakdown>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageReportDay {
    pub date: String,
    pub totals: Vec<crate::models::UsageMoney>,
    pub invocation_count: i64,
    pub unknown_invocations: i64,
    pub not_submitted_invocations: i64,
    pub completion_count: i64,
    pub by_api_key: Vec<crate::models::UsageKeyBreakdown>,
    pub media: Box<crate::models::UsageMediaTotals>,
    pub by_project: Option<Vec<crate::models::UsageProjectBreakdown>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsageReportCollection {
    pub data: Vec<crate::models::UsageReportDay>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectLogEntry {
    pub id: String,
    pub project_id: String,
    pub api_key_id: Option<String>,
    pub actor_api_key_id: Option<String>,
    pub chat_id: String,
    pub workspace_id: String,
    pub seq: i64,
    pub turn_id: Option<String>,
    #[serde(rename = "type")]
    pub type_: String,
    pub ts: String,
    pub agent: serde_json::Value,
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectEventTypeFilters {
    pub types: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectEventTypeFiltersResource {
    pub data: Box<crate::models::ProjectEventTypeFilters>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectLogCollection {
    pub data: Vec<crate::models::ProjectLogEntry>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalWikiDispatchRequest {
    pub project_id: String,
    pub api_key_id: String,
    pub workspace_id: String,
    pub actor: serde_json::Value,
    pub action: String,
    pub arguments: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalDispatchResponse {
    pub data: serde_json::Value,
}

pub type InternalAttachmentResolveRequest = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalAttachmentOcrPollRequest {
    pub input_id: String,
    pub attachment_id: String,
    pub revision: i64,
    pub sha256: String,
    pub bytes: i64,
    pub purpose: String,
    pub turn_id: String,
    pub claim_token: String,
    pub fence: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalAttachmentResolveResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalAttachmentResolveLegacyData {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prepared_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_tasks: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_model: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<Vec<crate::models::InternalAttachmentManifest>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
}

pub type InternalAttachmentOcrPollData = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalAttachmentResolveError {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalAttachmentManifest {
    pub attachment_id: String,
    pub original_name: String,
    pub revision: i64,
    pub sha256: String,
    pub bytes: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub conversion: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingToolLimits {
    pub max_powered_ms: i64,
    pub cleanup_grace_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingLlmRates {
    pub prompt: String,
    pub completion: String,
    pub request: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingReservation {
    pub reservation_id: String,
    pub max_amount: String,
    pub currency: String,
    pub max_tokens: i64,
    pub max_price: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_limits: Option<Box<crate::models::InternalBillingToolLimits>>,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingReservationResource {
    pub data: Box<crate::models::InternalBillingReservation>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalBillingAdmissionRequest {
    pub project_id: String,
    pub api_key_id: String,
    pub workspace_id: String,
    pub chat_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalBillingReserveRequest {
    pub invocation_id: String,
    pub owner_token: String,
    pub project_id: String,
    pub api_key_id: String,
    pub workspace_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<String>,
    pub origin_type: String,
    pub origin_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_fence: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalBillingSettleRequest {
    pub invocation_id: String,
    pub owner_token: String,
    pub project_id: String,
    pub api_key_id: String,
    pub workspace_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<String>,
    pub origin_type: String,
    pub origin_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_fence: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InternalBillingReleaseRequest {
    pub invocation_id: String,
    pub owner_token: String,
    pub project_id: String,
    pub api_key_id: String,
    pub workspace_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<String>,
    pub origin_type: String,
    pub origin_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_fence: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingAdmissionResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingSettleResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingReleaseResource {
    pub data: serde_json::Value,
}

pub type InternalBillingNotice = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingCompanyNotice {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub reason: String,
    pub scope: String,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingScopedNotice {
    pub id: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub reason: String,
    pub scope: String,
    pub currency: String,
    pub amount: String,
    pub remaining: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InternalBillingError {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Error {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronConflictError {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttachmentManifest {
    pub attachment_id: String,
    pub original_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    pub revision: i64,
    pub sha256: String,
    pub bytes: i64,
    pub conversion: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AttachmentConversion {
    pub status: String,
    pub error_code: Option<String>,
    pub recoverable: bool,
    pub next_retry_at: Option<String>,
    pub retryable: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatAttachment {
    pub attachment_id: String,
    pub workspace_id: String,
    pub chat_id: String,
    pub original_name: String,
    pub mime_type: String,
    pub byte_size: i64,
    pub lifecycle: String,
    pub revision: i64,
    pub conversion: Box<crate::models::AttachmentConversion>,
    pub derived: serde_json::Value,
    pub expires_at: String,
    pub attached_at: Option<String>,
    pub usage_cost: Box<crate::models::UsageCost>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatAttachmentResource {
    pub data: Box<crate::models::ChatAttachment>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatAttachmentCollection {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatAttachmentUploadRequest {
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMessageRequest {
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strict_model: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary: Option<serde_json::Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub protected_context: Option<Box<crate::models::ProtectedContextInput>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub tool_pii_fields:
        Option<std::collections::BTreeMap<String, crate::models::ToolPIISelection>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub resume_after_seq: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMessageAccepted {
    pub status: String,
    pub turn_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_turn_context_digest: Option<String>,
}

pub type DictionaryRecoveryResponse = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatDictionaryResponse {
    pub chat_id: String,
    pub dictionary: Box<crate::models::PIIDictionary>,
    pub dictionary_revision: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnDictionaryResponse {
    pub chat_id: String,
    pub turn_id: String,
    pub dictionary_delta: Box<crate::models::PIIDictionary>,
    pub dictionary_revision: i64,
}

pub type PIIDictionary = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnAccepted {
    pub turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ToolOutputRequest {
    pub call_id: String,
    pub output: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub pii_fields: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_error: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub approval_id: String,
    pub approve: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SteerRequest {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_agent_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForkChatRequest {
    pub destination_chat_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatForked {
    pub source_chat_id: String,
    pub destination_chat_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OrchestratorContextItem {
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<serde_json::Value>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RestoreChatRequest {
    pub orchestrator_context: Vec<crate::models::OrchestratorContextItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RestoreChatAccepted {
    pub status: String,
    pub turn_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Capabilities {
    pub protocol_version: i64,
    pub families: Vec<String>,
    pub event_types: Vec<String>,
    pub tool_kinds: Vec<String>,
    pub features: Vec<String>,
    pub contract_version: i64,
    pub supported_contract_versions: Vec<i64>,
    pub legacy_v2_mode: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub name: String,
    pub metadata: Box<crate::models::WorkspaceMetadata>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceResource {
    pub data: Box<crate::models::Workspace>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceCollection {
    pub data: Vec<crate::models::Workspace>,
}

pub type WorkspaceMetadata = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::WorkspaceMetadata>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Box<crate::models::WorkspaceMetadata>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectTool {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub description: Option<String>,
    pub parameters: serde_json::Value,
    pub pii: Box<crate::models::ToolPIIPolicy>,
    pub timeout_seconds: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectToolResource {
    pub data: Box<crate::models::ProjectTool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectToolCollection {
    pub data: Vec<crate::models::ProjectTool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectToolCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub parameters: serde_json::Value,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub pii: Option<Box<crate::models::ToolPIIPolicy>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectToolUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<serde_json::Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub pii: Option<Box<crate::models::ToolPIIPolicy>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSkill {
    pub id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSkillResource {
    pub data: Box<crate::models::ProjectSkill>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSkillCollection {
    pub data: Vec<crate::models::ProjectSkill>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSkillCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectSkillUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chat {
    pub id: String,
    pub workspace_id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub team_id: String,
    pub title: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatResource {
    pub data: Box<crate::models::Chat>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCollection {
    pub data: Vec<crate::models::Chat>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCreateRequest {
    pub team_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCron {
    pub id: String,
    pub workspace_id: String,
    pub origin_chat_id: String,
    pub team_id: String,
    pub target_mode: String,
    pub prompt: String,
    pub interval_minutes: Option<i64>,
    pub daily_at: Option<String>,
    pub timezone: Option<String>,
    pub start_at: Option<String>,
    pub repeat_count: Option<i64>,
    pub until: Option<String>,
    pub status: String,
    pub scheduled_count: i64,
    pub delivery_count: i64,
    pub next_due_at: Option<String>,
    pub max_until: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronResource {
    pub data: Box<crate::models::ChatCron>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronCollection {
    pub data: Vec<crate::models::ChatCron>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_minutes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<String>,
}

pub type ChatCronToolArguments = serde_json::Value;

pub type ChatCronToolCreateArguments = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronToolListArguments {
    pub action: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronToolCancelArguments {
    pub action: serde_json::Value,
    pub cron_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Completion {
    pub id: String,
    pub workspace_id: String,
    pub chat_id: String,
    pub team_id: String,
    pub project_id: String,
    pub api_key_id: String,
    pub user_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_orchestrator: Option<String>,
    pub models_subagents: Vec<String>,
    pub started_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
    pub usage: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::models::UsageCost>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_snapshot: Option<serde_json::Value>,
    pub cost_usd: Option<f64>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionResource {
    pub data: Box<crate::models::Completion>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionCollection {
    pub data: Vec<crate::models::Completion>,
    pub links: serde_json::Value,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Agent {
    pub id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub system_prompt: String,
    pub model: Option<String>,
    pub mode: String,
    pub tools_enabled: Vec<crate::models::AgentTool>,
    pub external_tools_enabled: Vec<crate::models::AgentTool>,
    pub permissions: serde_json::Value,
    pub can_write_knowledge: bool,
    pub can_write_skills: bool,
    pub config: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentResource {
    pub data: Box<crate::models::Agent>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentCollection {
    pub data: Vec<crate::models::Agent>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub system_prompt: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub mode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools_enabled: Option<Vec<crate::models::AgentTool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_tools_enabled: Option<Vec<crate::models::AgentTool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_write_knowledge: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_write_skills: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools_enabled: Option<Vec<crate::models::AgentTool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_tools_enabled: Option<Vec<crate::models::AgentTool>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_write_knowledge: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub can_write_skills: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentTool {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub orchestrator_id: String,
    pub members: Vec<crate::models::TeamMember>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamResource {
    pub data: Box<crate::models::Team>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamCollection {
    pub data: Vec<crate::models::Team>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamCreateRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub orchestrator_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<crate::models::TeamMemberCreateRequest>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestrator_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<crate::models::TeamMemberCreateRequest>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamMember {
    pub agent_definition_id: String,
    pub name: String,
    pub position: i64,
    pub role: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamMemberCreateRequest {
    pub agent_definition_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiKey {
    pub id: String,
    pub project_id: String,
    pub created_by_user_id: Option<String>,
    pub name: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<String>,
    pub revoked_at: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiKeyCreated {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiKeyCollection {
    pub data: Vec<crate::models::ApiKey>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApiKeyCreate {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spend_limit: Option<Box<crate::models::BillingSpendLimitUpdateRequest>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JwksDocument {
    pub keys: Vec<crate::models::Jwk>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Jwk {
    pub kty: String,
    pub crv: String,
    pub x: String,
    pub kid: String,
    #[serde(rename = "use")]
    pub use_: String,
    pub alg: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelList {
    pub object: String,
    pub data: Vec<crate::models::ModelListEntry>,
    pub defaults: Box<crate::models::ModelDefaults>,
}

pub type ModelListEntry = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LlmModelEntry {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub owned_by: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub deprecated: bool,
    pub selectable: bool,
    pub sunset_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hugging_face_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_length: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_completion_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pricing: Option<Box<crate::models::OpenRouterPricing>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub architecture: Option<Box<crate::models::OpenRouterArchitecture>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supported_parameters: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_parameters: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knowledge_cutoff: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream_expiration_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias_target: Option<Box<crate::models::OpenRouterAliasTarget>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_moderated: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<String>,
}

pub type OpenRouterPricing = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenRouterArchitecture {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modality: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_modalities: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_modalities: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokenizer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instruct_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenRouterAliasTarget {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TeamModelEntry {
    pub id: String,
    pub object: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub owned_by: String,
    pub team_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
    pub deprecated: bool,
    pub sunset_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelDefaults {
    #[serde(deserialize_with = "Option::deserialize")]
    pub orchestrator: Option<String>,
    #[serde(deserialize_with = "Option::deserialize")]
    pub subagent: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestImageGenerateRequest {
    pub files: Vec<String>,
    pub prompt: String,
    pub model_code: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestImageFileMetadata {
    pub original_name: String,
    pub mime_type: String,
    pub size: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TestImageGenerateResource {
    pub data: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputImage {
    #[serde(rename = "type")]
    pub type_: String,
    pub payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageDimensions {
    pub width: i64,
    pub height: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageGenerationRequest {
    pub model: String,
    pub prompt: String,
    pub webhook_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_images: Option<Vec<crate::models::InputImage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_image: Option<Box<crate::models::InputImage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask_image: Option<Box<crate::models::InputImage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub objects_image: Option<Box<crate::models::InputImage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Box<crate::models::ImageDimensions>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_settings: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub providers: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationAcceptedRecord {
    pub id: String,
    pub status: Box<crate::models::ImageGenerationLifecycleStatus>,
    pub provider: String,
    pub initial_provider: String,
    pub routed: bool,
    pub model: String,
    pub webhook_url: String,
    pub status_url: String,
    pub created_at: String,
    pub expires_at: String,
}

pub type ImageGenerationLifecycleStatus = String;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationAcceptedResource {
    pub data: Box<crate::models::ImageGenerationAcceptedRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationStatusRecord {
    pub id: String,
    pub status: Box<crate::models::ImageGenerationLifecycleStatus>,
    pub provider: String,
    pub initial_provider: String,
    pub routed: bool,
    pub model: String,
    pub created_at: String,
    pub submitted_at: Option<String>,
    pub completed_at: Option<String>,
    pub expires_at: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<serde_json::Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Box<crate::models::ImagePrice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Box<crate::models::ImageUsage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_usd: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationStatusResource {
    pub data: Box<crate::models::ImageGenerationStatusRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationSummaryCost {
    pub amount: String,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationSummaryRecord {
    pub id: String,
    pub project_id: String,
    pub model: String,
    pub provider: Option<String>,
    pub status: Box<crate::models::ImageGenerationLifecycleStatus>,
    pub created_at: String,
    pub submitted_at: Option<String>,
    pub completed_at: Option<String>,
    pub expires_at: String,
    pub queue_ms: Option<i64>,
    pub run_ms: Option<i64>,
    pub total_ms: Option<i64>,
    pub cost: Box<crate::models::ImageGenerationSummaryCost>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationSummaryListResource {
    pub data: Vec<crate::models::ImageGenerationSummaryRecord>,
    pub meta: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerationSummaryResource {
    pub data: Box<crate::models::ImageGenerationSummaryRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImagePrice {
    pub amount: String,
    pub currency: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageUsage {
    pub schema_version: i64,
    pub attempts_total: i64,
    pub attempts_priced: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageUploadRecord {
    pub id: String,
    pub mime_type: String,
    pub size: i64,
    pub original_filename: String,
    pub expires_at: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageUploadResource {
    pub data: Box<crate::models::ImageUploadRecord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageUploadRequest {
    pub file: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogEntry {
    pub model: String,
    pub providers: Vec<String>,
    pub price_classes: Vec<crate::models::ModelPriceClass>,
    pub model_settings: Vec<crate::models::ModelSetting>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelPriceClass {
    pub key: String,
    pub label: String,
    pub providers_count: i64,
    pub average_price: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelSetting {
    pub key: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub providers: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<serde_json::Value>,
    #[serde(rename = "enum", default, skip_serializing_if = "Option::is_none")]
    pub enum_: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defaults_by_provider: Option<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelCatalogResource {
    pub data: Vec<crate::models::ModelCatalogEntry>,
}

pub type ProviderWebhookPayload = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WebhookOk {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFile {
    pub path: String,
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub size: i64,
    pub modified_at: Option<String>,
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entries: Option<Vec<crate::models::WorkspaceFileEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki_sources: Option<Vec<crate::models::WorkspaceFileWikiSource>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki: Option<Box<crate::models::WorkspaceFileWikiEntry>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileEntry {
    pub path: String,
    pub name: String,
    #[serde(rename = "type")]
    pub type_: String,
    pub size: i64,
    pub modified_at: Option<String>,
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wiki: Option<Box<crate::models::WorkspaceFileWikiEntry>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileWikiSource {
    pub id: String,
    pub file_id: String,
    pub kind: String,
    pub name: String,
    pub original_name: String,
    pub path: Option<String>,
    pub canonical_raw_path: Option<String>,
    pub mime_type: String,
    pub byte_size: i64,
    pub lifecycle: String,
    pub status: String,
    pub source_revision: i64,
    pub revision: i64,
    pub conversion: Box<crate::models::ConversionState>,
    pub indexing: Box<crate::models::IndexingState>,
    pub error_code: Option<String>,
    pub recoverable: bool,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileWikiEntry {
    pub kind: String,
    pub id: String,
    pub revision: i64,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileResource {
    pub data: Box<crate::models::WorkspaceFile>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceFileRequest {
    pub path: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConvertToPdfRequest {
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThrottleError {
    pub error: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CapabilitiesLegacy {
    pub protocol_version: i64,
    pub families: Vec<String>,
    pub event_types: Vec<String>,
    pub tool_kinds: Vec<String>,
    pub features: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityDurationBucket {
    pub lower_ms: f64,
    pub upper_ms: Option<f64>,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityDurationDistribution {
    pub candidate_count: i64,
    pub sample_count: i64,
    pub missing_count: i64,
    pub invalid_count: i64,
    pub zero_count: i64,
    pub min_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub buckets: Vec<crate::models::ActivityDurationBucket>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityDailyCounts {
    pub date: String,
    pub event_count: i64,
    pub tool_start_count: i64,
    pub file_read_start_count: i64,
    pub turn_failure_count: i64,
    pub agent_failure_count: i64,
    pub tool_failure_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityEventTypeGroups {
    pub items: Vec<serde_json::Value>,
    pub other_count: i64,
    pub omitted_group_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityToolGroups {
    pub items: Vec<serde_json::Value>,
    pub other_count: i64,
    pub omitted_group_count: i64,
    pub missing_name_count: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectActivityAnalytics {
    pub window: serde_json::Value,
    pub coverage: serde_json::Value,
    pub daily: Vec<crate::models::ActivityDailyCounts>,
    pub event_types: Box<crate::models::ActivityEventTypeGroups>,
    pub tools: Box<crate::models::ActivityToolGroups>,
    pub failures: serde_json::Value,
    pub durations: serde_json::Value,
    pub file_reads: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectActivityAnalyticsResource {
    pub data: Box<crate::models::ProjectActivityAnalytics>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedContextToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedContextMessage {
    pub role: String,
    pub content: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub compact: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub attachment: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub tool_calls: Option<Vec<ProtectedContextToolCall>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub tool_call_id: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedContextInput {
    pub turn_id: String,
    pub source_seq: i64,
    pub messages: Vec<crate::models::ProtectedContextMessage>,
    pub dictionary_revision: i64,
    pub receipt: String,
    pub dictionary: Box<crate::models::PIIDictionary>,
}

impl std::fmt::Debug for ProtectedContextInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProtectedContextInput([redacted])")
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtectedContextResponse {
    pub turn_id: String,
    pub source_seq: i64,
    pub messages: Vec<crate::models::ProtectedContextMessage>,
    pub dictionary_revision: i64,
    pub receipt: String,
    pub dictionary: Box<crate::models::PIIDictionary>,
}

impl std::fmt::Debug for ProtectedContextResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ProtectedContextResponse([redacted])")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToolPIIFieldMode {
    None,
    Optional,
    Required,
}

pub type ToolPIIFieldMap = std::collections::BTreeMap<String, crate::models::ToolPIIFieldMode>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolPIIPolicy {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub input: Option<Box<crate::models::ToolPIIFieldMap>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub output: Option<Box<crate::models::ToolPIIFieldMap>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolPIISelection {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub input: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "deserialize_nonnull_optional"
    )]
    pub output: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientTurnTool {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClientTurnContext {
    pub system_prompt: String,
    pub tools: Vec<crate::models::ClientTurnTool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChatMessageWithModelRequest {
    pub message: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_digest: Option<String>,
    pub client_turn_context: Box<crate::models::ClientTurnContext>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_summary: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
}
