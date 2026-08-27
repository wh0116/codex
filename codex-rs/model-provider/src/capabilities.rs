//! Provider capability defaults and resolution of custom provider overrides.

use codex_api::is_azure_responses_provider;
use codex_model_provider_info::ModelProviderInfo;
use codex_model_provider_info::RemoteCompactionSupport;
use codex_protocol::openai_models::ModelInfo;
use codex_protocol::openai_models::ReasoningEffort;

/// Bedrock and Vertex don't support the `disabled` reasoning effort used by Persistent.
pub(crate) fn remove_persistent_effort(model: &mut ModelInfo) {
    model
        .supported_reasoning_levels
        .retain(|level| level.effort != ReasoningEffort::Persistent);
    if model.default_reasoning_level == Some(ReasoningEffort::Persistent) {
        model.default_reasoning_level = None;
    }
}

/// Optional provider-backed features that Codex may expose at runtime.
///
/// These capabilities are a provider-owned upper bound. Model and turn settings
/// can further restrict the functionality exposed to the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderCapabilities {
    /// Whether requests may include the Responses API `reasoning.summary` parameter.
    pub reasoning_summaries: bool,
    /// OpenAI 专有的 Freeform（custom）工具类型支持。
    ///
    /// code mode 的 `exec` 工具与 `apply_patch` 以 `type: "custom"`（Freeform）
    /// 形态下发，这是一方 Responses 端点的专有扩展；第三方 OpenAI 兼容端点
    /// 会以 400 拒绝（unknown tool type: custom）。
    pub custom_tools: bool,
    pub image_generation: bool,
    pub web_search: bool,
    pub external_web_access: bool,
    pub remote_compaction: RemoteCompactionSupport,
}

impl Default for ProviderCapabilities {
    fn default() -> Self {
        Self {
            reasoning_summaries: true,
            custom_tools: true,
            image_generation: true,
            web_search: true,
            external_web_access: true,
            remote_compaction: RemoteCompactionSupport::Unsupported,
        }
    }
}

/// 一方 Responses 端点（OpenAI 官方或 Azure Responses 同构端点）判定。
/// 仅一方端点支持 OpenAI 专有的请求扩展（reasoning summary、Freeform（custom）
/// 工具、encrypted reasoning content 等）；第三方 OpenAI 兼容端点须按最小兼容面请求。
pub fn is_first_party_responses_provider(info: &ModelProviderInfo) -> bool {
    info.is_openai() || is_azure_responses_provider(&info.name, info.base_url.as_deref())
}

impl ProviderCapabilities {
    pub(crate) fn from_config(info: &ModelProviderInfo) -> Self {
        // 一方端点（OpenAI 官方或 Azure Responses 同构端点）才宣告 OpenAI 专有能力；
        // 第三方 OpenAI 兼容端点（如火山方舟）不支持 reasoning summary / hosted web_search
        // / image_generation / Freeform（custom）工具等专有能力，误宣告会导致请求被拒
        // （400 InvalidParameter: unknown tool type: namespace / custom / json: unknown field）。
        let first_party = is_first_party_responses_provider(info);
        let defaults = Self {
            reasoning_summaries: first_party,
            custom_tools: first_party,
            image_generation: first_party,
            web_search: first_party,
            external_web_access: first_party,
            remote_compaction: if first_party {
                RemoteCompactionSupport::V2
            } else {
                RemoteCompactionSupport::Unsupported
            },
        };
        let overrides = info.capabilities.unwrap_or_default();
        Self {
            external_web_access: overrides
                .external_web_access
                .unwrap_or(defaults.external_web_access),
            remote_compaction: overrides
                .remote_compaction
                .unwrap_or(defaults.remote_compaction),
            ..defaults
        }
    }
}

#[cfg(test)]
#[path = "capabilities_tests.rs"]
mod tests;
