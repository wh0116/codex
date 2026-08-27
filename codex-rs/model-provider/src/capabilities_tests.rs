use super::*;
use crate::create_model_provider;
use codex_model_provider_info::ModelProviderCapabilities;
use pretty_assertions::assert_eq;

#[test]
fn capability_overrides_preserve_unspecified_provider_defaults() {
    for info in [
        ModelProviderInfo::default(),
        ModelProviderInfo::create_openai_provider(/*base_url*/ None),
        ModelProviderInfo {
            name: "Azure".to_string(),
            ..Default::default()
        },
    ] {
        let defaults = create_model_provider(info.clone(), /*auth_manager*/ None).capabilities();
        let provider = create_model_provider(
            ModelProviderInfo {
                capabilities: Some(ModelProviderCapabilities {
                    external_web_access: Some(false),
                    ..Default::default()
                }),
                ..info
            },
            /*auth_manager*/ None,
        );
        assert_eq!(
            provider.capabilities(),
            ProviderCapabilities {
                external_web_access: false,
                ..defaults
            },
        );
    }
}

#[test]
fn third_party_provider_only_claims_minimal_capabilities() {
    // 第三方 OpenAI 兼容端点（如火山方舟）不支持 OpenAI 专有能力（reasoning summary、
    // hosted web_search、image_generation、remote compaction、Freeform（custom）工具等），
    // 误宣告会导致模型请求被 400 拒绝
    // （unknown tool type: namespace / custom / json: unknown field）。
    let provider = create_model_provider(
        ModelProviderInfo {
            name: "mock".to_string(),
            base_url: Some("https://ark.cn-beijing.volces.com/api/v3".to_string()),
            ..Default::default()
        },
        /*auth_manager*/ None,
    );

    assert_eq!(
        provider.capabilities(),
        ProviderCapabilities {
            reasoning_summaries: false,
            custom_tools: false,
            image_generation: false,
            web_search: false,
            external_web_access: false,
            remote_compaction: RemoteCompactionSupport::Unsupported,
        },
    );
}

#[test]
fn first_party_providers_keep_full_capabilities() {
    // OpenAI 官方与 Azure Responses 同构端点为一方端点，保留全部专有能力。
    for info in [
        ModelProviderInfo::create_openai_provider(/*base_url*/ None),
        ModelProviderInfo {
            name: "Azure".to_string(),
            ..Default::default()
        },
    ] {
        assert_eq!(
            create_model_provider(info, /*auth_manager*/ None).capabilities(),
            ProviderCapabilities {
                remote_compaction: RemoteCompactionSupport::V2,
                ..ProviderCapabilities::default()
            },
        );
    }
}
