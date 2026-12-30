async fn invoke(
    case: &Value,
    human: &HumanSessionClient,
    public: &PublicCallbackClient,
    internal: &InternalServiceClient,
    billing: &BillingServiceClient,
) -> Result<(), Error> {
    let params = fixture_params(case);
    match case["id"].as_str().unwrap() {
        "healthCheck" => public.health_check(params).await.map(|_| ()),
        "getJwks" => public.get_jwks(params).await.map(|_| ()),
        "createWorkspace" => human
            .create_workspace(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listWorkspaces" => human.list_workspaces(params).await.map(|_| ()),
        "getWorkspace" => human.get_workspace(params).await.map(|_| ()),
        "updateWorkspace" => human
            .update_workspace(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteWorkspace" => human.delete_workspace(params).await.map(|_| ()),
        "createProjectTool" => human
            .create_project_tool(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listProjectTools" => human.list_project_tools(params).await.map(|_| ()),
        "getProjectTool" => human.get_project_tool(params).await.map(|_| ()),
        "updateProjectTool" => human
            .update_project_tool(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteProjectTool" => human.delete_project_tool(params).await.map(|_| ()),
        "createChat" => human
            .create_chat(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listChats" => human.list_chats(params).await.map(|_| ()),
        "getChat" => human.get_chat(params).await.map(|_| ()),
        "updateChat" => human
            .update_chat(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteChat" => human.delete_chat(params).await.map(|_| ()),
        "listCompletions" => human.list_completions(params).await.map(|_| ()),
        "getCompletion" => human.get_completion(params).await.map(|_| ()),
        "listChatCrons" => human.list_chat_crons(params).await.map(|_| ()),
        "getChatCron" => human.get_chat_cron(params).await.map(|_| ()),
        "updateChatCron" => human
            .update_chat_cron(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteChatCron" => human.delete_chat_cron(params).await.map(|_| ()),
        "indexWorkspaceFiles" => human.index_workspace_files(params).await.map(|_| ()),
        "createWorkspaceFile" => human
            .create_workspace_file(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "updateWorkspaceFile" => human
            .update_workspace_file(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteWorkspaceFile" => human.delete_workspace_file(params).await.map(|_| ()),
        "downloadWorkspaceFile" => human.download_workspace_file(params).await.map(|_| ()),
        "convertWorkspaceFileToPdf" => human
            .convert_workspace_file_to_pdf(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "createAgent" => human
            .create_agent(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listAgents" => human.list_agents(params).await.map(|_| ()),
        "getAgent" => human.get_agent(params).await.map(|_| ()),
        "updateAgent" => human
            .update_agent(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteAgent" => human.delete_agent(params).await.map(|_| ()),
        "createTeam" => human
            .create_team(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listTeams" => human.list_teams(params).await.map(|_| ()),
        "getTeam" => human.get_team(params).await.map(|_| ()),
        "updateTeam" => human
            .update_team(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteTeam" => human.delete_team(params).await.map(|_| ()),
        "listModels" => human.list_models(params).await.map(|_| ()),
        "createApiKey" => human
            .create_api_key(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listApiKeys" => human.list_api_keys(params).await.map(|_| ()),
        "deleteApiKey" => human.delete_api_key(params).await.map(|_| ()),
        "testGenerateImage" => public
            .test_generate_image(
                params,
                envai_teams_sdk::multipart::Form::new()
                    .text("prompt", "fixture")
                    .text("model_code", "fixture"),
            )
            .await
            .map(|_| ()),
        "getImageGeneration" => human.get_image_generation(params).await.map(|_| ()),
        "listImageModels" => human.list_image_models(params).await.map(|_| ()),
        "downloadArtifact" => public.download_artifact(params).await.map(|_| ()),
        "handleProviderWebhook" => public
            .handle_provider_webhook(params, raw_fixture(case))
            .await
            .map(|_| ()),
        "getWikiWebhookJwks" => public.get_wiki_webhook_jwks(params).await.map(|_| ()),
        "listProjectSkills" => human.list_project_skills(params).await.map(|_| ()),
        "createProjectSkill" => human
            .create_project_skill(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "getProjectSkill" => human.get_project_skill(params).await.map(|_| ()),
        "updateProjectSkill" => human
            .update_project_skill(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteProjectSkill" => human.delete_project_skill(params).await.map(|_| ()),
        "getProjectUsage" => human.get_project_usage(params).await.map(|_| ()),
        "getProjectLogs" => human.get_project_logs(params).await.map(|_| ()),
        "acknowledgeImageGenerationNotification" => public
            .acknowledge_image_generation_notification(params)
            .await
            .map(|_| ()),
        "listImageGenerations" => human.list_image_generations(params).await.map(|_| ()),
        "getImageGenerationHistory" => human.get_image_generation_history(params).await.map(|_| ()),
        "getAuthCsrf" => human.get_auth_csrf(params).await.map(|_| ()),
        "registerUser" => human
            .register_user(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "registerFromInvitation" => human
            .register_from_invitation(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "login" => human
            .login(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "forgotPassword" => human
            .forgot_password(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "resetPassword" => human
            .reset_password(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "logout" => human.logout(params).await.map(|_| ()),
        "getAuthenticatedUser" => human.get_authenticated_user(params).await.map(|_| ()),
        "sendEmailVerification" => human.send_email_verification(params).await.map(|_| ()),
        "verifyEmail" => human.verify_email(params).await.map(|_| ()),
        "resolveInvitation" => human
            .resolve_invitation(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "acceptInvitation" => human
            .accept_invitation(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "listCompanies" => human.list_companies(params).await.map(|_| ()),
        "createCompany" => human
            .create_company(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "getCompany" => human.get_company(params).await.map(|_| ()),
        "updateCompany" => human
            .update_company(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteCompany" => human.delete_company(params).await.map(|_| ()),
        "getCompanyUsage" => human.get_company_usage(params).await.map(|_| ()),
        "listCompanyMembers" => human.list_company_members(params).await.map(|_| ()),
        "updateCompanyMember" => human
            .update_company_member(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteCompanyMember" => human.delete_company_member(params).await.map(|_| ()),
        "listCompanyInvitations" => human.list_company_invitations(params).await.map(|_| ()),
        "inviteCompanyMember" => human
            .invite_company_member(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteCompanyInvitation" => human.delete_company_invitation(params).await.map(|_| ()),
        "resendCompanyInvitation" => human.resend_company_invitation(params).await.map(|_| ()),
        "listCompanyProjects" => human.list_company_projects(params).await.map(|_| ()),
        "createProject" => human
            .create_project(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "getCompanyBillingWallet" => human.get_company_billing_wallet(params).await.map(|_| ()),
        "listCompanyBillingTransactions" => human
            .list_company_billing_transactions(params)
            .await
            .map(|_| ()),
        "quoteCompanyBillingTopup" => human
            .quote_company_billing_topup(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "createCompanyBillingTopup" => human
            .create_company_billing_topup(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "setupCompanyBillingPaymentMethod" => human
            .setup_company_billing_payment_method(
                params,
                serde_json::from_value(case["body"].clone())?,
            )
            .await
            .map(|_| ()),
        "updateCompanyAutoRecharge" => human
            .update_company_auto_recharge(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "receiveStripeBillingWebhook" => public
            .receive_stripe_billing_webhook(params, raw_fixture(case))
            .await
            .map(|_| ()),
        "getProjectSpendLimit" => human.get_project_spend_limit(params).await.map(|_| ()),
        "updateProjectSpendLimit" => human
            .update_project_spend_limit(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "getApiKeySpendLimit" => human.get_api_key_spend_limit(params).await.map(|_| ()),
        "updateApiKeySpendLimit" => human
            .update_api_key_spend_limit(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "getProject" => human.get_project(params).await.map(|_| ()),
        "updateProject" => human
            .update_project(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "deleteProject" => human.delete_project(params).await.map(|_| ()),
        "listProjectMembers" => human.list_project_members(params).await.map(|_| ()),
        "assignProjectMember" => human.assign_project_member(params).await.map(|_| ()),
        "unassignProjectMember" => human.unassign_project_member(params).await.map(|_| ()),
        "listUsers" => human.list_users(params).await.map(|_| ()),
        "getUser" => human.get_user(params).await.map(|_| ()),
        "updateUserPlatformRole" => human
            .update_user_platform_role(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "receiveElevenLabsCallback" => public
            .receive_eleven_labs_callback(params, raw_fixture(case))
            .await
            .map(|_| ()),
        "internalWikiDispatch" => internal
            .internal_wiki_dispatch(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "internalChatAttachmentResolve" => internal
            .internal_chat_attachment_resolve(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "checkAdmissionBilling" => billing
            .check_admission_billing(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "reserveBilling" => billing
            .reserve_billing(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "settleBilling" => billing
            .settle_billing(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        "releaseBilling" => billing
            .release_billing(params, serde_json::from_value(case["body"].clone())?)
            .await
            .map(|_| ()),
        _ => panic!("missing scoped fixture"),
    }
}
async fn invoke_nulls(
    case: &Value,
    human: &HumanSessionClient,
    billing: &BillingServiceClient,
) -> Result<(), Error> {
    let params = fixture_params(case);
    match case["id"].as_str().unwrap() {
        "createProject" => human
            .create_project_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[envai_teams_sdk::CreateProjectNullField::Description],
            )
            .await
            .map(|_| ()),
        "createCompanyBillingTopup" => human
            .create_company_billing_topup_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[envai_teams_sdk::CreateCompanyBillingTopupNullField::ConsentVersion],
            )
            .await
            .map(|_| ()),
        "updateCompanyAutoRecharge" => human
            .update_company_auto_recharge_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[
                    envai_teams_sdk::UpdateCompanyAutoRechargeNullField::Amount,
                    envai_teams_sdk::UpdateCompanyAutoRechargeNullField::Threshold,
                    envai_teams_sdk::UpdateCompanyAutoRechargeNullField::ConsentVersion,
                ],
            )
            .await
            .map(|_| ()),
        "updateProject" => human
            .update_project_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[envai_teams_sdk::UpdateProjectNullField::Description],
            )
            .await
            .map(|_| ()),
        "reserveBilling" => billing
            .reserve_billing_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[
                    envai_teams_sdk::ReserveBillingNullField::ChatId,
                    envai_teams_sdk::ReserveBillingNullField::ClaimToken,
                    envai_teams_sdk::ReserveBillingNullField::ClaimFence,
                ],
            )
            .await
            .map(|_| ()),
        "settleBilling" => billing
            .settle_billing_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[
                    envai_teams_sdk::SettleBillingNullField::ChatId,
                    envai_teams_sdk::SettleBillingNullField::ClaimToken,
                    envai_teams_sdk::SettleBillingNullField::ClaimFence,
                    envai_teams_sdk::SettleBillingNullField::ObservationId,
                ],
            )
            .await
            .map(|_| ()),
        "releaseBilling" => billing
            .release_billing_with_nulls(
                params,
                serde_json::from_value(case["body"].clone())?,
                &[
                    envai_teams_sdk::ReleaseBillingNullField::ChatId,
                    envai_teams_sdk::ReleaseBillingNullField::ClaimToken,
                    envai_teams_sdk::ReleaseBillingNullField::ClaimFence,
                ],
            )
            .await
            .map(|_| ()),
        _ => panic!("missing scoped nullable fixture"),
    }
}
