use crate::{Client, Error, EventStream, Operation, Params, Payload};
impl Client {
    pub async fn deliver_workflow_result(
        &self,
        params: Params,
        body: crate::models::NativeDeliveryRequest,
    ) -> Result<crate::models::NativeDeliveryReceipt, Error> {
        self.json(
            Operation::DeliverWorkflowResult,
            params,
            Payload::json(body)?,
        )
        .await
    }
    pub async fn delegate_to_team(
        &self,
        params: Params,
        body: crate::models::TeamDelegationRequest,
    ) -> Result<crate::models::TeamDelegationReceipt, Error> {
        self.json(Operation::DelegateToTeam, params, Payload::json(body)?)
            .await
    }
    pub async fn get_detached_task(
        &self,
        params: Params,
    ) -> Result<crate::models::DetachedTaskSnapshot, Error> {
        self.json(Operation::GetDetachedTask, params, Payload::None)
            .await
    }
    pub async fn cancel_detached_task(
        &self,
        params: Params,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, Error> {
        self.json(Operation::CancelDetachedTask, params, Payload::json(body)?)
            .await
    }
    pub async fn classify_phase(
        &self,
        params: Params,
        body: crate::models::PhaseClassificationRequest,
    ) -> Result<crate::models::PhaseClassificationResult, Error> {
        self.json(Operation::ClassifyPhase, params, Payload::json(body)?)
            .await
    }
    pub async fn classify_choice(
        &self,
        params: Params,
        body: crate::models::ChoiceClassificationRequest,
    ) -> Result<crate::models::ChoiceClassificationResult, Error> {
        self.json(Operation::ClassifyChoice, params, Payload::json(body)?)
            .await
    }
    pub async fn start_independent_job(
        &self,
        params: Params,
        body: crate::models::IndependentJobRequest,
    ) -> Result<crate::models::IndependentJobReceipt, Error> {
        self.json(Operation::StartIndependentJob, params, Payload::json(body)?)
            .await
    }
    pub async fn send_chat_message(
        &self,
        params: Params,
        body: crate::models::ChatMessageRequest,
    ) -> Result<crate::models::ChatMessageAccepted, Error> {
        self.json(Operation::SendChatMessage, params, Payload::json(body)?)
            .await
    }
    pub async fn recover_chat_dictionary(
        &self,
        params: Params,
    ) -> Result<crate::models::DictionaryRecoveryResponse, Error> {
        self.json(Operation::RecoverChatDictionary, params, Payload::None)
            .await
    }
    pub async fn stream_chat_events(&self, params: Params) -> Result<EventStream, Error> {
        self.events(Operation::StreamChatEvents, params).await
    }
    pub async fn cancel_chat_turn(
        &self,
        params: Params,
    ) -> Result<crate::models::TurnAccepted, Error> {
        self.json(Operation::CancelChatTurn, params, Payload::None)
            .await
    }
    pub async fn steer_chat_turn(
        &self,
        params: Params,
        body: crate::models::SteerRequest,
    ) -> Result<crate::models::TurnAccepted, Error> {
        self.json(Operation::SteerChatTurn, params, Payload::json(body)?)
            .await
    }
    pub async fn resolve_chat_tool(
        &self,
        params: Params,
        body: crate::models::ToolOutputRequest,
    ) -> Result<(), Error> {
        self.empty(Operation::ResolveChatTool, params, Payload::json(body)?)
            .await
    }
    pub async fn resolve_chat_approval(
        &self,
        params: Params,
        body: crate::models::ApprovalRequest,
    ) -> Result<(), Error> {
        self.empty(Operation::ResolveChatApproval, params, Payload::json(body)?)
            .await
    }
    pub async fn fork_chat(
        &self,
        params: Params,
        body: crate::models::ForkChatRequest,
    ) -> Result<crate::models::ChatForked, Error> {
        self.json(Operation::ForkChat, params, Payload::json(body)?)
            .await
    }
    pub async fn restore_chat(
        &self,
        params: Params,
        body: crate::models::RestoreChatRequest,
    ) -> Result<crate::models::RestoreChatAccepted, Error> {
        self.json(Operation::RestoreChat, params, Payload::json(body)?)
            .await
    }
    pub async fn get_capabilities(
        &self,
        params: Params,
    ) -> Result<crate::models::Capabilities, Error> {
        self.json(Operation::GetCapabilities, params, Payload::None)
            .await
    }
    pub async fn health_check(&self, params: Params) -> Result<serde_json::Value, Error> {
        self.json(Operation::HealthCheck, params, Payload::None)
            .await
    }
    pub async fn get_jwks(&self, params: Params) -> Result<crate::models::JwksDocument, Error> {
        self.json(Operation::GetJwks, params, Payload::None).await
    }
    pub async fn create_workspace(
        &self,
        params: Params,
        body: crate::models::WorkspaceCreateRequest,
    ) -> Result<crate::models::Workspace, Error> {
        self.json(Operation::CreateWorkspace, params, Payload::json(body)?)
            .await
    }
    pub async fn list_workspaces(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::Workspace>, Error> {
        self.json(Operation::ListWorkspaces, params, Payload::None)
            .await
    }
    pub async fn get_workspace(&self, params: Params) -> Result<crate::models::Workspace, Error> {
        self.json(Operation::GetWorkspace, params, Payload::None)
            .await
    }
    pub async fn update_workspace(
        &self,
        params: Params,
        body: crate::models::WorkspaceUpdateRequest,
    ) -> Result<crate::models::Workspace, Error> {
        self.json(Operation::UpdateWorkspace, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_workspace(
        &self,
        params: Params,
    ) -> Result<crate::models::CleanupResult, Error> {
        self.json(Operation::DeleteWorkspace, params, Payload::None)
            .await
    }
    pub async fn create_project_tool(
        &self,
        params: Params,
        body: crate::models::ProjectToolCreateRequest,
    ) -> Result<crate::models::ProjectTool, Error> {
        self.json(Operation::CreateProjectTool, params, Payload::json(body)?)
            .await
    }
    pub async fn list_project_tools(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ProjectTool>, Error> {
        self.json(Operation::ListProjectTools, params, Payload::None)
            .await
    }
    pub async fn get_project_tool(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectTool, Error> {
        self.json(Operation::GetProjectTool, params, Payload::None)
            .await
    }
    pub async fn update_project_tool(
        &self,
        params: Params,
        body: crate::models::ProjectToolUpdateRequest,
    ) -> Result<crate::models::ProjectTool, Error> {
        self.json(Operation::UpdateProjectTool, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_project_tool(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteProjectTool, params, Payload::None)
            .await
    }
    pub async fn create_chat(
        &self,
        params: Params,
        body: crate::models::ChatCreateRequest,
    ) -> Result<crate::models::Chat, Error> {
        self.json(Operation::CreateChat, params, Payload::json(body)?)
            .await
    }
    pub async fn list_chats(&self, params: Params) -> Result<Vec<crate::models::Chat>, Error> {
        self.json(Operation::ListChats, params, Payload::None).await
    }
    pub async fn get_chat(&self, params: Params) -> Result<crate::models::Chat, Error> {
        self.json(Operation::GetChat, params, Payload::None).await
    }
    pub async fn update_chat(
        &self,
        params: Params,
        body: crate::models::ChatUpdateRequest,
    ) -> Result<crate::models::Chat, Error> {
        self.json(Operation::UpdateChat, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_chat(&self, params: Params) -> Result<crate::models::CleanupResult, Error> {
        self.json(Operation::DeleteChat, params, Payload::None)
            .await
    }
    pub async fn list_completions(
        &self,
        params: Params,
    ) -> Result<crate::models::CompletionCollection, Error> {
        self.json(Operation::ListCompletions, params, Payload::None)
            .await
    }
    pub async fn get_completion(&self, params: Params) -> Result<crate::models::Completion, Error> {
        self.json(Operation::GetCompletion, params, Payload::None)
            .await
    }
    pub async fn list_chat_crons(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ChatCron>, Error> {
        self.json(Operation::ListChatCrons, params, Payload::None)
            .await
    }
    pub async fn get_chat_cron(&self, params: Params) -> Result<crate::models::ChatCron, Error> {
        self.json(Operation::GetChatCron, params, Payload::None)
            .await
    }
    pub async fn update_chat_cron(
        &self,
        params: Params,
        body: crate::models::ChatCronUpdateRequest,
    ) -> Result<crate::models::ChatCron, Error> {
        self.json(Operation::UpdateChatCron, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_chat_cron(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteChatCron, params, Payload::None)
            .await
    }
    pub async fn index_workspace_files(
        &self,
        params: Params,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        self.json(Operation::IndexWorkspaceFiles, params, Payload::None)
            .await
    }
    pub async fn create_workspace_file(
        &self,
        params: Params,
        body: crate::models::WorkspaceFileRequest,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        self.json(Operation::CreateWorkspaceFile, params, Payload::json(body)?)
            .await
    }
    pub async fn update_workspace_file(
        &self,
        params: Params,
        body: crate::models::WorkspaceFileRequest,
    ) -> Result<crate::models::WorkspaceFile, Error> {
        self.json(Operation::UpdateWorkspaceFile, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_workspace_file(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteWorkspaceFile, params, Payload::None)
            .await
    }
    pub async fn download_workspace_file(
        &self,
        params: Params,
    ) -> Result<reqwest::Response, Error> {
        self.download(Operation::DownloadWorkspaceFile, params, Payload::None)
            .await
    }
    pub async fn convert_workspace_file_to_pdf(
        &self,
        params: Params,
        body: crate::models::ConvertToPdfRequest,
    ) -> Result<reqwest::Response, Error> {
        self.download(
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
        self.json(Operation::CreateAgent, params, Payload::json(body)?)
            .await
    }
    pub async fn list_agents(&self, params: Params) -> Result<Vec<crate::models::Agent>, Error> {
        self.json(Operation::ListAgents, params, Payload::None)
            .await
    }
    pub async fn get_agent(&self, params: Params) -> Result<crate::models::Agent, Error> {
        self.json(Operation::GetAgent, params, Payload::None).await
    }
    pub async fn update_agent(
        &self,
        params: Params,
        body: crate::models::AgentUpdateRequest,
    ) -> Result<crate::models::Agent, Error> {
        self.json(Operation::UpdateAgent, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_agent(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteAgent, params, Payload::None)
            .await
    }
    pub async fn create_team(
        &self,
        params: Params,
        body: crate::models::TeamCreateRequest,
    ) -> Result<crate::models::Team, Error> {
        self.json(Operation::CreateTeam, params, Payload::json(body)?)
            .await
    }
    pub async fn list_teams(&self, params: Params) -> Result<Vec<crate::models::Team>, Error> {
        self.json(Operation::ListTeams, params, Payload::None).await
    }
    pub async fn get_team(&self, params: Params) -> Result<crate::models::Team, Error> {
        self.json(Operation::GetTeam, params, Payload::None).await
    }
    pub async fn update_team(
        &self,
        params: Params,
        body: crate::models::TeamUpdateRequest,
    ) -> Result<crate::models::Team, Error> {
        self.json(Operation::UpdateTeam, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_team(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteTeam, params, Payload::None)
            .await
    }
    pub async fn list_models(&self, params: Params) -> Result<crate::models::ModelList, Error> {
        self.json(Operation::ListModels, params, Payload::None)
            .await
    }
    pub async fn create_api_key(
        &self,
        params: Params,
        body: crate::models::ApiKeyCreate,
    ) -> Result<serde_json::Value, Error> {
        self.json(Operation::CreateApiKey, params, Payload::json(body)?)
            .await
    }
    pub async fn list_api_keys(&self, params: Params) -> Result<Vec<crate::models::ApiKey>, Error> {
        self.json(Operation::ListApiKeys, params, Payload::None)
            .await
    }
    pub async fn delete_api_key(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteApiKey, params, Payload::None)
            .await
    }
    pub async fn test_generate_image(
        &self,
        params: Params,
        form: reqwest::multipart::Form,
    ) -> Result<serde_json::Value, Error> {
        self.json(
            Operation::TestGenerateImage,
            params,
            Payload::Multipart(form),
        )
        .await
    }
    pub async fn create_image_generation(
        &self,
        params: Params,
        body: crate::models::ImageGenerationRequest,
    ) -> Result<crate::models::ImageGenerationAcceptedRecord, Error> {
        self.json(
            Operation::CreateImageGeneration,
            params,
            Payload::json(body)?,
        )
        .await
    }
    pub async fn upload_image(
        &self,
        params: Params,
        form: reqwest::multipart::Form,
    ) -> Result<crate::models::ImageUploadRecord, Error> {
        self.json(Operation::UploadImage, params, Payload::Multipart(form))
            .await
    }
    pub async fn list_image_models(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ModelCatalogEntry>, Error> {
        self.json(Operation::ListImageModels, params, Payload::None)
            .await
    }
    pub async fn download_artifact(&self, params: Params) -> Result<reqwest::Response, Error> {
        self.download(Operation::DownloadArtifact, params, Payload::None)
            .await
    }
    pub async fn handle_provider_webhook(
        &self,
        params: Params,
        body: crate::models::ProviderWebhookPayload,
    ) -> Result<crate::models::WebhookOk, Error> {
        self.json(
            Operation::HandleProviderWebhook,
            params,
            Payload::json(body)?,
        )
        .await
    }
    pub async fn upload_chat_attachment(
        &self,
        params: Params,
        form: reqwest::multipart::Form,
    ) -> Result<crate::models::ChatAttachment, Error> {
        self.json(
            Operation::UploadChatAttachment,
            params,
            Payload::Multipart(form),
        )
        .await
    }
    pub async fn list_chat_attachments(&self, params: Params) -> Result<serde_json::Value, Error> {
        self.json(Operation::ListChatAttachments, params, Payload::None)
            .await
    }
    pub async fn get_chat_attachment(
        &self,
        params: Params,
    ) -> Result<crate::models::ChatAttachment, Error> {
        self.json(Operation::GetChatAttachment, params, Payload::None)
            .await
    }
    pub async fn delete_chat_attachment(
        &self,
        params: Params,
    ) -> Result<crate::models::ChatAttachment, Error> {
        self.json(Operation::DeleteChatAttachment, params, Payload::None)
            .await
    }
    pub async fn retry_chat_attachment(
        &self,
        params: Params,
    ) -> Result<crate::models::ChatAttachment, Error> {
        self.json(Operation::RetryChatAttachment, params, Payload::None)
            .await
    }
    pub async fn download_chat_attachment(
        &self,
        params: Params,
    ) -> Result<reqwest::Response, Error> {
        self.download(Operation::DownloadChatAttachment, params, Payload::None)
            .await
    }
    pub async fn upload_wiki_source(
        &self,
        params: Params,
        form: reqwest::multipart::Form,
    ) -> Result<crate::models::WikiSource, Error> {
        self.json(
            Operation::UploadWikiSource,
            params,
            Payload::Multipart(form),
        )
        .await
    }
    pub async fn get_wiki_source(
        &self,
        params: Params,
    ) -> Result<crate::models::WikiSource, Error> {
        self.json(Operation::GetWikiSource, params, Payload::None)
            .await
    }
    pub async fn download_wiki_source(&self, params: Params) -> Result<reqwest::Response, Error> {
        self.download(Operation::DownloadWikiSource, params, Payload::None)
            .await
    }
    pub async fn withdraw_wiki_source(
        &self,
        params: Params,
        body: serde_json::Value,
    ) -> Result<crate::models::WikiSource, Error> {
        self.json(Operation::WithdrawWikiSource, params, Payload::json(body)?)
            .await
    }
    pub async fn create_wiki_inbox_run(
        &self,
        params: Params,
        body: serde_json::Value,
    ) -> Result<crate::models::WikiOperation, Error> {
        self.json(Operation::CreateWikiInboxRun, params, Payload::json(body)?)
            .await
    }
    pub async fn create_wiki_outbox_run(
        &self,
        params: Params,
        body: serde_json::Value,
    ) -> Result<crate::models::WikiOperation, Error> {
        self.json(Operation::CreateWikiOutboxRun, params, Payload::json(body)?)
            .await
    }
    pub async fn create_wiki_sync_run(
        &self,
        params: Params,
        body: serde_json::Value,
    ) -> Result<crate::models::WikiOperation, Error> {
        self.json(Operation::CreateWikiSyncRun, params, Payload::json(body)?)
            .await
    }
    pub async fn get_wiki_operation(
        &self,
        params: Params,
    ) -> Result<crate::models::WikiOperation, Error> {
        self.json(Operation::GetWikiOperation, params, Payload::None)
            .await
    }
    pub async fn list_wiki_categories(
        &self,
        params: Params,
    ) -> Result<crate::models::Categories, Error> {
        self.json(Operation::ListWikiCategories, params, Payload::None)
            .await
    }
    pub async fn get_wiki_category_index(
        &self,
        params: Params,
    ) -> Result<crate::models::CategoryIndex, Error> {
        self.json(Operation::GetWikiCategoryIndex, params, Payload::None)
            .await
    }
    pub async fn get_wiki_webhook_jwks(
        &self,
        params: Params,
    ) -> Result<crate::models::JwksDocument, Error> {
        self.json(Operation::GetWikiWebhookJwks, params, Payload::None)
            .await
    }
    pub async fn stream_chat_events_legacy(&self, params: Params) -> Result<EventStream, Error> {
        self.events(Operation::StreamChatEventsLegacy, params).await
    }
    pub async fn get_capabilities_legacy(
        &self,
        params: Params,
    ) -> Result<crate::models::CapabilitiesLegacy, Error> {
        self.json(Operation::GetCapabilitiesLegacy, params, Payload::None)
            .await
    }
    pub async fn list_project_skills(
        &self,
        params: Params,
    ) -> Result<Vec<crate::models::ProjectSkill>, Error> {
        self.json(Operation::ListProjectSkills, params, Payload::None)
            .await
    }
    pub async fn create_project_skill(
        &self,
        params: Params,
        body: crate::models::ProjectSkillCreateRequest,
    ) -> Result<crate::models::ProjectSkill, Error> {
        self.json(Operation::CreateProjectSkill, params, Payload::json(body)?)
            .await
    }
    pub async fn get_project_skill(
        &self,
        params: Params,
    ) -> Result<crate::models::ProjectSkill, Error> {
        self.json(Operation::GetProjectSkill, params, Payload::None)
            .await
    }
    pub async fn update_project_skill(
        &self,
        params: Params,
        body: crate::models::ProjectSkillUpdateRequest,
    ) -> Result<crate::models::ProjectSkill, Error> {
        self.json(Operation::UpdateProjectSkill, params, Payload::json(body)?)
            .await
    }
    pub async fn delete_project_skill(&self, params: Params) -> Result<(), Error> {
        self.empty(Operation::DeleteProjectSkill, params, Payload::None)
            .await
    }
    pub async fn get_project_usage(
        &self,
        params: Params,
    ) -> Result<crate::models::UsageReportCollection, Error> {
        self.json(Operation::GetProjectUsage, params, Payload::None)
            .await
    }
    pub async fn get_project_logs(&self, params: Params) -> Result<serde_json::Value, Error> {
        self.json(Operation::GetProjectLogs, params, Payload::None)
            .await
    }
    pub async fn recover_protected_context(
        &self,
        params: Params,
    ) -> Result<crate::models::ProtectedContextResponse, Error> {
        self.json(Operation::RecoverProtectedContext, params, Payload::None)
            .await
    }
    pub async fn send_chat_message_with_model(
        &self,
        params: Params,
        body: crate::models::ChatMessageWithModelRequest,
    ) -> Result<crate::models::ChatMessageAccepted, Error> {
        self.json(
            Operation::SendChatMessageWithModel,
            params,
            Payload::json(body)?,
        )
        .await
    }
}
