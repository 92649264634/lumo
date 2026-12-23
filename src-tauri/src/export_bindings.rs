use specta_typescript::{BigIntExportBehavior, Typescript};

/// 生成前端 DTO 类型：在 src-tauri 下执行
/// `cargo test export_bindings -- --ignored`
#[test]
#[ignore]
fn export_bindings() {
    let types = specta::TypeCollection::default()
        .register::<crate::applications::ApplicationEntry>()
        .register::<crate::quicklink::model::Quicklink>()
        .register::<crate::quicklink::model::QuicklinkInput>()
        .register::<crate::quicklink::model::QuicklinkKind>()
        .register::<crate::quicklink::favicon::FaviconEntry>()
        .register::<crate::clipboard::model::ClipboardKind>()
        .register::<crate::clipboard::model::ClipboardItem>()
        .register::<crate::clipboard::model::ClipboardPasteResult>()
        .register::<crate::clipboard::model::ClipboardChangedEvent>()
        .register::<crate::clipboard::model::PermissionStatus>()
        .register::<crate::search::SearchOutcome>()
        .register::<crate::search::SearchMode>()
        .register::<crate::search::SearchSection>()
        .register::<crate::search::SearchResultItem>()
        .register::<crate::theme::model::ThemeBase>()
        .register::<crate::theme::model::ThemeMaterial>()
        .register::<crate::theme::model::ThemeMode>()
        .register::<crate::theme::model::ThemeTokens>()
        .register::<crate::theme::model::ThemeDefinition>()
        .register::<crate::theme::model::ResolvedTheme>()
        .register::<crate::theme::model::ThemeState>()
        .register::<crate::theme::model::ThemePreferencesInput>()
        .register::<crate::theme::model::ThemeCustomInput>()
        .register::<crate::quicklink::service::QuicklinkImportReport>()
        .register::<crate::theme::service::ThemeImportResult>()
        .register::<crate::commands::system::OnboardingState>()
        .register::<crate::commands::system::AppInfo>()
        .register::<crate::update::model::UpdateAsset>()
        .register::<crate::update::model::UpdateRelease>()
        .register::<crate::update::model::UpdateState>()
        .register::<crate::update::model::UpdateReleaseNotes>()
        .register::<crate::sync::folder::service::FolderSyncConfig>()
        .register::<crate::sync::folder::service::FolderSyncConfigInput>()
        .register::<crate::sync::folder::service::FolderSyncValidateReport>()
        .register::<crate::sync::folder::service::FolderSyncAppliedRecord>()
        .register::<crate::sync::folder::service::FolderSyncReport>()
        .register::<crate::settings::schema::AppSettings>()
        .register::<crate::settings::schema::GeneralSettings>()
        .register::<crate::settings::schema::AppearanceSettings>()
        .register::<crate::settings::schema::ClipboardSettings>()
        .register::<crate::settings::schema::ApplicationsSettings>()
        .register::<crate::settings::schema::UpdateSettings>()
        .register::<crate::clipboard::model::ClipboardStats>()
        .register::<crate::clipboard::model::CacheCleanupReport>();

    Typescript::default()
        .bigint(BigIntExportBehavior::Number)
        .export_to(std::path::PathBuf::from("../src/lib/bindings.ts"), &types)
        .expect("failed to export TypeScript bindings");
}
