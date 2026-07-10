use super::types::{
    InviteMemberRequest, MemberResponse, TransferOwnershipRequest, UpdateMemberRoleRequest,
};
use crate::api::client::{encode_path_segment, ApiClient};
use crate::api::common::MessageResponse;
use crate::api::error::ApiError;

const PREFIX: &str = "/calendar";

impl ApiClient {
    pub async fn calendar_members(&self, calendar_id: &str) -> Result<Vec<MemberResponse>, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.get(&format!("{PREFIX}/calendars/{id}/members"))
            .await
    }

    pub async fn calendar_invite_member(
        &self,
        calendar_id: &str,
        body: &InviteMemberRequest,
    ) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(&format!("{PREFIX}/calendars/{id}/members"), body)
            .await
    }

    pub async fn calendar_remove_member(
        &self,
        calendar_id: &str,
        member_id: &str,
    ) -> Result<MessageResponse, ApiError> {
        let cal = encode_path_segment(calendar_id);
        let member = encode_path_segment(member_id);
        self.delete(&format!("{PREFIX}/calendars/{cal}/members/{member}"))
            .await
    }

    pub async fn calendar_update_member_role(
        &self,
        calendar_id: &str,
        member_id: &str,
        body: &UpdateMemberRoleRequest,
    ) -> Result<MessageResponse, ApiError> {
        let cal = encode_path_segment(calendar_id);
        let member = encode_path_segment(member_id);
        self.patch(
            &format!("{PREFIX}/calendars/{cal}/members/{member}/role"),
            body,
        )
        .await
    }

    pub async fn calendar_transfer_ownership(
        &self,
        calendar_id: &str,
        body: &TransferOwnershipRequest,
    ) -> Result<MessageResponse, ApiError> {
        let id = encode_path_segment(calendar_id);
        self.post(
            &format!("{PREFIX}/calendars/{id}/transfer-ownership"),
            body,
        )
        .await
    }
}