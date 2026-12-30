use crate::{
    BillingServiceClient, Error, HumanSessionClient, InternalServiceClient, Operation, Params,
    Payload, PublicCallbackClient,
};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreateProjectNullField {
    Description,
}
impl CreateProjectNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::Description => "description",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CreateCompanyBillingTopupNullField {
    ConsentVersion,
}
impl CreateCompanyBillingTopupNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::ConsentVersion => "consent_version",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpdateCompanyAutoRechargeNullField {
    Amount,
    Threshold,
    ConsentVersion,
}
impl UpdateCompanyAutoRechargeNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::Amount => "amount",
            Self::Threshold => "threshold",
            Self::ConsentVersion => "consent_version",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpdateProjectNullField {
    Description,
}
impl UpdateProjectNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::Description => "description",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReserveBillingNullField {
    ChatId,
    ClaimToken,
    ClaimFence,
}
impl ReserveBillingNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::ChatId => "chat_id",
            Self::ClaimToken => "claim_token",
            Self::ClaimFence => "claim_fence",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SettleBillingNullField {
    ChatId,
    ClaimToken,
    ClaimFence,
    ObservationId,
}
impl SettleBillingNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::ChatId => "chat_id",
            Self::ClaimToken => "claim_token",
            Self::ClaimFence => "claim_fence",
            Self::ObservationId => "observation_id",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseBillingNullField {
    ChatId,
    ClaimToken,
    ClaimFence,
}
impl ReleaseBillingNullField {
    fn wire_name(self) -> &'static str {
        match self {
            Self::ChatId => "chat_id",
            Self::ClaimToken => "claim_token",
            Self::ClaimFence => "claim_fence",
        }
    }
}
impl HumanSessionClient {
    pub async fn create_workspace(
        &self,
        params: Params,
        body: crate::models::WorkspaceCreateRequest,
    ) -> Result<crate::models::Workspace, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateWorkspace, params, Payload::json(body)?)
            .await
    }
    pub async fn list_workspaces(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::Workspace>, Error> {
        self.inner
            .json(Operation::ListWorkspaces, params, Payload::None)
            .await
    }
    pub async fn get_workspace(&self, params: Params) -> Result<crate::models::Workspace, Error> {
        self.inner
            .json(Operation::GetWorkspace, params, Payload::None)
            .await
    }
    pub async fn update_workspace(
        &self,
        params: Params,
        body: crate::models::WorkspaceUpdateRequest,
    ) -> Result<crate::models::Workspace, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateWorkspace, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_workspace(
        &self,
        params: Params,
    ) -> Result<crate::models::CleanupResult, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::DeleteWorkspace, params, Payload::None)
            .await
    }
    pub async fn create_project_tool(
        &self,
        params: Params,
        body: crate::models::ProjectToolCreateRequest,
    ) -> Result<crate::models::ProjectTool, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateProjectTool, params, Payload::json(body)?)
            .await
    }
    pub async fn list_project_tools(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ProjectTool>, Error> {
        self.inner
            .json(Operation::ListProjectTools, params, Payload::None)
            .await
    }
    pub async fn get_project_tool(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectTool, Error> {
        self.inner
            .json(Operation::GetProjectTool, params, Payload::None)
            .await
    }
    pub async fn update_project_tool(
        &self,
        params: Params,
        body: crate::models::ProjectToolUpdateRequest,
    ) -> Result<crate::models::ProjectTool, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateProjectTool, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_project_tool(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteProjectTool, params, Payload::None)
            .await
    }
    pub async fn create_chat(
        &self,
        params: Params,
        body: crate::models::ChatCreateRequest,
    ) -> Result<crate::models::Chat, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateChat, params, Payload::json(body)?)
            .await
    }
    pub async fn list_chats(&self, params: Params) -> Result<Vec<crate::models::Chat>, Error> {
        self.inner
            .json(Operation::ListChats, params, Payload::None)
            .await
    }
    pub async fn get_chat(&self, params: Params) -> Result<crate::models::Chat, Error> {
        self.inner
            .json(Operation::GetChat, params, Payload::None)
            .await
    }
    pub async fn update_chat(
        &self,
        params: Params,
        body: crate::models::ChatUpdateRequest,
    ) -> Result<crate::models::Chat, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateChat, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_chat(&self, params: Params) -> Result<crate::models::CleanupResult, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::DeleteChat, params, Payload::None)
            .await
    }
    pub async fn list_completions(
        &self,
        params: Params,
    ) -> Result<crate::models::CompletionCollection, Error> {
        self.inner
            .json(Operation::ListCompletions, params, Payload::None)
            .await
    }
    pub async fn get_completion(&self, params: Params) -> Result<crate::models::Completion, Error> {
        self.inner
            .json(Operation::GetCompletion, params, Payload::None)
            .await
    }
    pub async fn list_chat_crons(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ChatCron>, Error> {
        self.inner
            .json(Operation::ListChatCrons, params, Payload::None)
            .await
    }
    pub async fn get_chat_cron(&self, params: Params) -> Result<crate::models::ChatCron, Error> {
        self.inner
            .json(Operation::GetChatCron, params, Payload::None)
            .await
    }
    pub async fn update_chat_cron(
        &self,
        params: Params,
        body: crate::models::ChatCronUpdateRequest,
    ) -> Result<crate::models::ChatCron, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateChatCron, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_chat_cron(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteChatCron, params, Payload::None)
            .await
    }
    pub async fn index_workspace_files(
        &self,
        params: Params,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        self.inner
            .json(Operation::IndexWorkspaceFiles, params, Payload::None)
            .await
    }
    pub async fn create_workspace_file(
        &self,
        params: Params,
        body: crate::models::WorkspaceFileRequest,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateWorkspaceFile, params, Payload::json(body)?)
            .await
    }
    pub async fn update_workspace_file(
        &self,
        params: Params,
        body: crate::models::WorkspaceFileRequest,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateWorkspaceFile, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_workspace_file(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteWorkspaceFile, params, Payload::None)
            .await
    }
    pub async fn download_workspace_file(
        &self,
        params: Params,
    ) -> Result<reqwest::Response, Error> {
        self.inner
            .download(Operation::DownloadWorkspaceFile, params, Payload::None)
            .await
    }
    pub async fn convert_workspace_file_to_pdf(
        &self,
        params: Params,
        body: crate::models::ConvertToPdfRequest,
    ) -> Result<reqwest::Response, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .download(
                Operation::ConvertWorkspaceFileToPdf,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn create_agent(
        &self,
        params: Params,
        body: crate::models::AgentCreateRequest,
    ) -> Result<crate::models::Agent, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateAgent, params, Payload::json(body)?)
            .await
    }
    pub async fn list_agents(&self, params: Params) -> Result<Vec<crate::models::Agent>, Error> {
        self.inner
            .json(Operation::ListAgents, params, Payload::None)
            .await
    }
    pub async fn get_agent(&self, params: Params) -> Result<crate::models::Agent, Error> {
        self.inner
            .json(Operation::GetAgent, params, Payload::None)
            .await
    }
    pub async fn update_agent(
        &self,
        params: Params,
        body: crate::models::AgentUpdateRequest,
    ) -> Result<crate::models::Agent, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateAgent, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_agent(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteAgent, params, Payload::None)
            .await
    }
    pub async fn create_team(
        &self,
        params: Params,
        body: crate::models::TeamCreateRequest,
    ) -> Result<crate::models::Team, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateTeam, params, Payload::json(body)?)
            .await
    }
    pub async fn list_teams(&self, params: Params) -> Result<Vec<crate::models::Team>, Error> {
        self.inner
            .json(Operation::ListTeams, params, Payload::None)
            .await
    }
    pub async fn get_team(&self, params: Params) -> Result<crate::models::Team, Error> {
        self.inner
            .json(Operation::GetTeam, params, Payload::None)
            .await
    }
    pub async fn update_team(
        &self,
        params: Params,
        body: crate::models::TeamUpdateRequest,
    ) -> Result<crate::models::Team, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateTeam, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_team(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteTeam, params, Payload::None)
            .await
    }
    pub async fn list_models(&self, params: Params) -> Result<crate::models::ModelList, Error> {
        self.inner
            .json(Operation::ListModels, params, Payload::None)
            .await
    }
    pub async fn create_api_key(
        &self,
        params: Params,
        body: crate::models::ApiKeyCreate,
    ) -> Result<serde_json::Value, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateApiKey, params, Payload::json(body)?)
            .await
    }
    pub async fn list_api_keys(&self, params: Params) -> Result<Vec<crate::models::ApiKey>, Error> {
        self.inner
            .json(Operation::ListApiKeys, params, Payload::None)
            .await
    }
    pub async fn delete_api_key(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteApiKey, params, Payload::None)
            .await
    }
    pub async fn create_image_generation(
        &self,
        _params: Params,
        _body: crate::models::ImageGenerationRequest,
    ) -> Result<crate::models::ImageGenerationAcceptedRecord, Error> {
        Err(Error::Unsupported("createImageGeneration"))
    }
    pub async fn get_image_generation(
        &self,
        params: Params,
    ) -> Result<crate::models::ImageGenerationStatusRecord, Error> {
        self.inner
            .json(Operation::GetImageGeneration, params, Payload::None)
            .await
    }
    pub async fn upload_image(
        &self,
        _params: Params,
        _form: reqwest::multipart::Form,
    ) -> Result<crate::models::ImageUploadRecord, Error> {
        Err(Error::Unsupported("uploadImage"))
    }
    pub async fn list_image_models(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ModelCatalogEntry>, Error> {
        self.inner
            .json(Operation::ListImageModels, params, Payload::None)
            .await
    }
    pub async fn list_project_skills(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ProjectSkill>, Error> {
        self.inner
            .json(Operation::ListProjectSkills, params, Payload::None)
            .await
    }
    pub async fn create_project_skill(
        &self,
        params: Params,
        body: crate::models::ProjectSkillCreateRequest,
    ) -> Result<crate::models::ProjectSkill, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateProjectSkill, params, Payload::json(body)?)
            .await
    }
    pub async fn get_project_skill(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectSkill, Error> {
        self.inner
            .json(Operation::GetProjectSkill, params, Payload::None)
            .await
    }
    pub async fn update_project_skill(
        &self,
        params: Params,
        body: crate::models::ProjectSkillUpdateRequest,
    ) -> Result<crate::models::ProjectSkill, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateProjectSkill, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_project_skill(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteProjectSkill, params, Payload::None)
            .await
    }
    pub async fn get_project_usage(
        &self,
        params: Params,
    ) -> Result<crate::models::UsageReportCollection, Error> {
        self.inner
            .json(Operation::GetProjectUsage, params, Payload::None)
            .await
    }
    pub async fn get_project_logs(&self, params: Params) -> Result<serde_json::Value, Error> {
        self.inner
            .json(Operation::GetProjectLogs, params, Payload::None)
            .await
    }
    pub async fn list_image_generations(
        &self,
        params: Params,
    ) -> Result<crate::models::ImageGenerationSummaryListResource, Error> {
        self.inner
            .json(Operation::ListImageGenerations, params, Payload::None)
            .await
    }
    pub async fn get_image_generation_history(
        &self,
        params: Params,
    ) -> Result<crate::models::ImageGenerationSummaryResource, Error> {
        self.inner
            .json(Operation::GetImageGenerationHistory, params, Payload::None)
            .await
    }
    pub async fn register_user(
        &self,
        params: Params,
        body: crate::models::RegisterRequest,
    ) -> Result<crate::models::AuthUserResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::RegisterUser, params, Payload::json(body)?)
            .await
    }
    pub async fn register_from_invitation(
        &self,
        params: Params,
        body: crate::models::RegisterFromInvitationRequest,
    ) -> Result<crate::models::AuthUserResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::RegisterFromInvitation,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn login(
        &self,
        params: Params,
        body: crate::models::LoginRequest,
    ) -> Result<crate::models::AuthUserResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::Login, params, Payload::json(body)?)
            .await
    }
    pub async fn forgot_password(
        &self,
        params: Params,
        body: crate::models::ForgotPasswordRequest,
    ) -> Result<crate::models::MessageResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::ForgotPassword, params, Payload::json(body)?)
            .await
    }
    pub async fn reset_password(
        &self,
        params: Params,
        body: crate::models::ResetPasswordRequest,
    ) -> Result<crate::models::MessageResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::ResetPassword, params, Payload::json(body)?)
            .await
    }
    pub async fn logout(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::Logout, params, Payload::None)
            .await
    }
    pub async fn get_authenticated_user(
        &self,
        params: Params,
    ) -> Result<crate::models::AuthUserResource, Error> {
        self.inner
            .json(Operation::GetAuthenticatedUser, params, Payload::None)
            .await
    }
    pub async fn send_email_verification(
        &self,
        params: Params,
    ) -> Result<crate::models::MessageResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::SendEmailVerification, params, Payload::None)
            .await
    }
    pub async fn verify_email(
        &self,
        params: Params,
    ) -> Result<crate::models::EmailVerificationResource, Error> {
        self.inner
            .json(Operation::VerifyEmail, params, Payload::None)
            .await
    }
    pub async fn resolve_invitation(
        &self,
        params: Params,
        body: crate::models::ResolveInvitationRequest,
    ) -> Result<crate::models::InvitationResolutionResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::ResolveInvitation, params, Payload::json(body)?)
            .await
    }
    pub async fn accept_invitation(
        &self,
        params: Params,
        body: crate::models::AcceptInvitationRequest,
    ) -> Result<crate::models::AuthUserResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::AcceptInvitation, params, Payload::json(body)?)
            .await
    }
    pub async fn list_companies(
        &self,
        params: Params,
    ) -> Result<crate::models::CompanyCollection, Error> {
        self.inner
            .json(Operation::ListCompanies, params, Payload::None)
            .await
    }
    pub async fn create_company(
        &self,
        params: Params,
        body: crate::models::CompanyCreateRequest,
    ) -> Result<crate::models::CompanyResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateCompany, params, Payload::json(body)?)
            .await
    }
    pub async fn get_company(
        &self,
        params: Params,
    ) -> Result<crate::models::CompanyResource, Error> {
        self.inner
            .json(Operation::GetCompany, params, Payload::None)
            .await
    }
    pub async fn update_company(
        &self,
        params: Params,
        body: crate::models::CompanyUpdateRequest,
    ) -> Result<crate::models::CompanyResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateCompany, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_company(
        &self,
        params: Params,
    ) -> Result<crate::models::CleanupResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::DeleteCompany, params, Payload::None)
            .await
    }
    pub async fn get_company_usage(
        &self,
        params: Params,
    ) -> Result<crate::models::UsageReportCollection, Error> {
        self.inner
            .json(Operation::GetCompanyUsage, params, Payload::None)
            .await
    }
    pub async fn list_company_members(
        &self,
        params: Params,
    ) -> Result<crate::models::CompanyMemberCollection, Error> {
        self.inner
            .json(Operation::ListCompanyMembers, params, Payload::None)
            .await
    }
    pub async fn update_company_member(
        &self,
        params: Params,
        body: crate::models::CompanyMemberRoleUpdateRequest,
    ) -> Result<crate::models::CompanyMemberResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateCompanyMember, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_company_member(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteCompanyMember, params, Payload::None)
            .await
    }
    pub async fn list_company_invitations(
        &self,
        params: Params,
    ) -> Result<crate::models::CompanyInvitationCollection, Error> {
        self.inner
            .json(Operation::ListCompanyInvitations, params, Payload::None)
            .await
    }
    pub async fn invite_company_member(
        &self,
        params: Params,
        body: crate::models::CompanyInvitationCreateRequest,
    ) -> Result<crate::models::CompanyInvitationResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::InviteCompanyMember, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_company_invitation(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::DeleteCompanyInvitation, params, Payload::None)
            .await
    }
    pub async fn resend_company_invitation(
        &self,
        params: Params,
    ) -> Result<crate::models::CompanyInvitationResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::ResendCompanyInvitation, params, Payload::None)
            .await
    }
    pub async fn list_company_projects(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectCollection, Error> {
        self.inner
            .json(Operation::ListCompanyProjects, params, Payload::None)
            .await
    }
    pub async fn create_project(
        &self,
        params: Params,
        body: crate::models::ProjectCreateRequest,
    ) -> Result<crate::models::ProjectResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::CreateProject, params, Payload::json(body)?)
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn create_project_with_nulls(
        &self,
        params: Params,
        body: crate::models::ProjectCreateRequest,
        nulls: &[CreateProjectNullField],
    ) -> Result<crate::models::ProjectResource, Error> {
        let _guard = self.lifecycle.lock().await;
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::CreateProject, params, payload)
            .await
    }
    pub async fn get_company_billing_wallet(
        &self,
        params: Params,
    ) -> Result<crate::models::BillingWalletResource, Error> {
        self.inner
            .json(Operation::GetCompanyBillingWallet, params, Payload::None)
            .await
    }
    pub async fn list_company_billing_transactions(
        &self,
        params: Params,
    ) -> Result<crate::models::BillingTransactionCollection, Error> {
        self.inner
            .json(
                Operation::ListCompanyBillingTransactions,
                params,
                Payload::None,
            )
            .await
    }
    pub async fn quote_company_billing_topup(
        &self,
        params: Params,
        body: crate::models::BillingTopupQuoteRequest,
    ) -> Result<crate::models::BillingTopupQuoteResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::QuoteCompanyBillingTopup,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn create_company_billing_topup(
        &self,
        params: Params,
        body: crate::models::BillingTopupRequest,
    ) -> Result<crate::models::BillingTopupCheckoutResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::CreateCompanyBillingTopup,
                params,
                Payload::json(body)?,
            )
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn create_company_billing_topup_with_nulls(
        &self,
        params: Params,
        body: crate::models::BillingTopupRequest,
        nulls: &[CreateCompanyBillingTopupNullField],
    ) -> Result<crate::models::BillingTopupCheckoutResource, Error> {
        let _guard = self.lifecycle.lock().await;
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::CreateCompanyBillingTopup, params, payload)
            .await
    }
    pub async fn setup_company_billing_payment_method(
        &self,
        params: Params,
        body: crate::models::BillingPaymentMethodSetupRequest,
    ) -> Result<crate::models::BillingPaymentMethodSetupResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::SetupCompanyBillingPaymentMethod,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn update_company_auto_recharge(
        &self,
        params: Params,
        body: crate::models::BillingAutoRechargeUpdateRequest,
    ) -> Result<crate::models::BillingAutoRechargeResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::UpdateCompanyAutoRecharge,
                params,
                Payload::json(body)?,
            )
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn update_company_auto_recharge_with_nulls(
        &self,
        params: Params,
        body: crate::models::BillingAutoRechargeUpdateRequest,
        nulls: &[UpdateCompanyAutoRechargeNullField],
    ) -> Result<crate::models::BillingAutoRechargeResource, Error> {
        let _guard = self.lifecycle.lock().await;
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::UpdateCompanyAutoRecharge, params, payload)
            .await
    }
    pub async fn get_project_spend_limit(
        &self,
        params: Params,
    ) -> Result<crate::models::BillingSpendLimitResource, Error> {
        self.inner
            .json(Operation::GetProjectSpendLimit, params, Payload::None)
            .await
    }
    pub async fn update_project_spend_limit(
        &self,
        params: Params,
        body: crate::models::BillingSpendLimitUpdateRequest,
    ) -> Result<crate::models::BillingSpendLimitResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::UpdateProjectSpendLimit,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn get_api_key_spend_limit(
        &self,
        params: Params,
    ) -> Result<crate::models::BillingSpendLimitResource, Error> {
        self.inner
            .json(Operation::GetApiKeySpendLimit, params, Payload::None)
            .await
    }
    pub async fn update_api_key_spend_limit(
        &self,
        params: Params,
        body: crate::models::BillingSpendLimitUpdateRequest,
    ) -> Result<crate::models::BillingSpendLimitResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::UpdateApiKeySpendLimit,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn get_project(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectResource, Error> {
        self.inner
            .json(Operation::GetProject, params, Payload::None)
            .await
    }
    pub async fn update_project(
        &self,
        params: Params,
        body: crate::models::ProjectUpdateRequest,
    ) -> Result<crate::models::ProjectResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::UpdateProject, params, Payload::json(body)?)
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn update_project_with_nulls(
        &self,
        params: Params,
        body: crate::models::ProjectUpdateRequest,
        nulls: &[UpdateProjectNullField],
    ) -> Result<crate::models::ProjectResource, Error> {
        let _guard = self.lifecycle.lock().await;
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::UpdateProject, params, payload)
            .await
    }
    pub async fn delete_project(
        &self,
        params: Params,
    ) -> Result<crate::models::CleanupResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::DeleteProject, params, Payload::None)
            .await
    }
    pub async fn list_project_members(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectMemberCollection, Error> {
        self.inner
            .json(Operation::ListProjectMembers, params, Payload::None)
            .await
    }
    pub async fn assign_project_member(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectMemberResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(Operation::AssignProjectMember, params, Payload::None)
            .await
    }
    pub async fn unassign_project_member(&self, params: Params) -> Result<(), Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .empty(Operation::UnassignProjectMember, params, Payload::None)
            .await
    }
    pub async fn list_users(
        &self,
        params: Params,
    ) -> Result<crate::models::AuthUserCollection, Error> {
        self.inner
            .json(Operation::ListUsers, params, Payload::None)
            .await
    }
    pub async fn get_user(&self, params: Params) -> Result<crate::models::AuthUserResource, Error> {
        self.inner
            .json(Operation::GetUser, params, Payload::None)
            .await
    }
    pub async fn update_user_platform_role(
        &self,
        params: Params,
        body: crate::models::PlatformRoleUpdateRequest,
    ) -> Result<crate::models::AuthUserResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner
            .json(
                Operation::UpdateUserPlatformRole,
                params,
                Payload::json(body)?,
            )
            .await
    }
}
impl PublicCallbackClient {
    pub async fn health_check(&self, params: Params) -> Result<serde_json::Value, Error> {
        self.inner
            .json(Operation::HealthCheck, params, Payload::None)
            .await
    }
    pub async fn get_jwks(&self, params: Params) -> Result<crate::models::JwksDocument, Error> {
        self.inner
            .json(Operation::GetJwks, params, Payload::None)
            .await
    }
    pub async fn test_generate_image(
        &self,
        params: Params,
        form: reqwest::multipart::Form,
    ) -> Result<serde_json::Value, Error> {
        self.inner
            .json(
                Operation::TestGenerateImage,
                params,
                Payload::Multipart(form),
            )
            .await
    }
    pub async fn download_artifact(&self, params: Params) -> Result<reqwest::Response, Error> {
        self.inner
            .download(Operation::DownloadArtifact, params, Payload::None)
            .await
    }
    pub async fn handle_provider_webhook(
        &self,
        params: Params,
        raw_body: Vec<u8>,
    ) -> Result<crate::models::WebhookOk, Error> {
        self.inner
            .json(
                Operation::HandleProviderWebhook,
                params,
                Payload::Raw(raw_body, "application/json"),
            )
            .await
    }
    pub async fn get_wiki_webhook_jwks(
        &self,
        params: Params,
    ) -> Result<crate::models::JwksDocument, Error> {
        self.inner
            .json(Operation::GetWikiWebhookJwks, params, Payload::None)
            .await
    }
    pub async fn acknowledge_image_generation_notification(
        &self,
        params: Params,
    ) -> Result<(), Error> {
        self.inner
            .empty(
                Operation::AcknowledgeImageGenerationNotification,
                params,
                Payload::None,
            )
            .await
    }
    pub async fn receive_stripe_billing_webhook(
        &self,
        params: Params,
        raw_body: Vec<u8>,
    ) -> Result<crate::models::BillingWebhookOk, Error> {
        self.inner
            .json(
                Operation::ReceiveStripeBillingWebhook,
                params,
                Payload::Raw(raw_body, "application/json"),
            )
            .await
    }
    pub async fn receive_eleven_labs_callback(
        &self,
        params: Params,
        raw_body: Vec<u8>,
    ) -> Result<serde_json::Value, Error> {
        self.inner
            .json(
                Operation::ReceiveElevenLabsCallback,
                params,
                Payload::Raw(raw_body, "application/octet-stream"),
            )
            .await
    }
}
impl InternalServiceClient {
    pub async fn internal_wiki_dispatch(
        &self,
        params: Params,
        body: crate::models::InternalWikiDispatchRequest,
    ) -> Result<crate::models::InternalDispatchResponse, Error> {
        self.inner
            .json(
                Operation::InternalWikiDispatch,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn internal_chat_attachment_resolve(
        &self,
        params: Params,
        body: crate::models::InternalAttachmentResolveRequest,
    ) -> Result<crate::models::InternalAttachmentResolveResource, Error> {
        self.inner
            .json(
                Operation::InternalChatAttachmentResolve,
                params,
                Payload::json(body)?,
            )
            .await
    }
}
impl BillingServiceClient {
    pub async fn check_admission_billing(
        &self,
        params: Params,
        body: crate::models::InternalBillingAdmissionRequest,
    ) -> Result<crate::models::InternalBillingAdmissionResource, Error> {
        self.inner
            .json(
                Operation::CheckAdmissionBilling,
                params,
                Payload::json(body)?,
            )
            .await
    }
    pub async fn reserve_billing(
        &self,
        params: Params,
        body: crate::models::InternalBillingReserveRequest,
    ) -> Result<crate::models::InternalBillingReservationResource, Error> {
        self.inner
            .json(Operation::ReserveBilling, params, Payload::json(body)?)
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn reserve_billing_with_nulls(
        &self,
        params: Params,
        body: crate::models::InternalBillingReserveRequest,
        nulls: &[ReserveBillingNullField],
    ) -> Result<crate::models::InternalBillingReservationResource, Error> {
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::ReserveBilling, params, payload)
            .await
    }
    pub async fn settle_billing(
        &self,
        params: Params,
        body: crate::models::InternalBillingSettleRequest,
    ) -> Result<crate::models::InternalBillingSettleResource, Error> {
        self.inner
            .json(Operation::SettleBilling, params, Payload::json(body)?)
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn settle_billing_with_nulls(
        &self,
        params: Params,
        body: crate::models::InternalBillingSettleRequest,
        nulls: &[SettleBillingNullField],
    ) -> Result<crate::models::InternalBillingSettleResource, Error> {
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::SettleBilling, params, payload)
            .await
    }
    pub async fn release_billing(
        &self,
        params: Params,
        body: crate::models::InternalBillingReleaseRequest,
    ) -> Result<crate::models::InternalBillingReleaseResource, Error> {
        self.inner
            .json(Operation::ReleaseBilling, params, Payload::json(body)?)
            .await
    }
    /// Explicit nulls for optional nullable fields; ordinary None means omission.
    pub async fn release_billing_with_nulls(
        &self,
        params: Params,
        body: crate::models::InternalBillingReleaseRequest,
        nulls: &[ReleaseBillingNullField],
    ) -> Result<crate::models::InternalBillingReleaseResource, Error> {
        let payload = crate::scoped::explicit_null_payload(
            body,
            nulls.iter().map(|field| field.wire_name()),
        )?;
        self.inner
            .json(Operation::ReleaseBilling, params, payload)
            .await
    }
}
