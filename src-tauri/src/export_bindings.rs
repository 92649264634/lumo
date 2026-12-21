use specta_typescript::{BigIntExportBehavior, Typescript};

/// 生成前端 DTO 类型：在 src-tauri 下执行
/// `cargo test export_bindings -- --ignored`
#[test]
#[ignore]
fn export_bindings() {
    let types = specta::TypeCollection::default()
        .register::<crate::quicklink::model::Quicklink>()
        .register::<crate::quicklink::model::QuicklinkInput>()
        .register::<crate::quicklink::model::QuicklinkKind>()
        .register::<crate::clipboard::model::ClipboardKind>()
        .register::<crate::clipboard::model::ClipboardItem>()
        .register::<crate::clipboard::model::ClipboardPasteResult>()
        .register::<crate::clipboard::model::ClipboardChangedEvent>()
        .register::<crate::clipboard::model::PermissionStatus>()
        .register::<crate::search::SearchOutcome>()
        .register::<crate::search::SearchMode>()
        .register::<crate::search::SearchSection>()
        .register::<crate::search::SearchResultItem>();

    Typescript::default()
        .bigint(BigIntExportBehavior::Number)
        .export_to(std::path::PathBuf::from("../src/lib/bindings.ts"), &types)
        .expect("failed to export TypeScript bindings");
}
