//! Local, optional inventory icon themes. The original skin remains the
//! fallback; no inventory assets, thumbnail UUIDs or network data are changed.
use super::icons::Icons;
use egui::{Color32, Context, TextureHandle};
use std::{
    collections::HashMap,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const STANDARD: &str = "standard";
const NAMES: &[&str] = &[
    "Inv_Object_Multi",
    "Inv_Skin",
    "Inv_Hair",
    "Inv_Eye",
    "Inv_Shirt",
    "Inv_Shoe",
    "Inv_Socks",
    "Inv_Jacket",
    "Inv_Gloves",
    "Inv_Alpha",
    "Inv_Tattoo",
    "Inv_Physics",
    "Inv_Universal",
    "Inv_Script_Luau",
    "Inv_Snapshot",
    "Inv_SettingsSky",
    "Inv_SettingsWater",
    "Inv_SettingsDay",
    "Inv_LinkItem",
    "Inv_LinkFolder",
    "Inv_Invalid",
    "Inv_Texture",
    "Inv_Sound",
    "Inv_CallingCard",
    "Inv_Landmark",
    "Inv_Clothing",
    "Inv_Object",
    "Inv_Notecard",
    "Inv_Script",
    "Inv_BodyShape",
    "Inv_Animation",
    "Inv_Gesture",
    "Inv_Mesh",
    "Inv_Settings",
    "Inv_Material",
    "Inv_Pants",
    "Inv_Skirt",
    "Inv_Underpants",
    "Inv_Undershirt",
    "Inv_TexturesClosed",
    "Inv_TexturesOpen",
    "Inv_SoundClosed",
    "Inv_SoundOpen",
    "Inv_CallingCardClosed",
    "Inv_CallingCardOpen",
    "Inv_LandmarksClosed",
    "Inv_LandmarksOpen",
    "Inv_ClothingClosed",
    "Inv_ClothingOpen",
    "Inv_ObjectsClosed",
    "Inv_ObjectsOpen",
    "Inv_NotecardsClosed",
    "Inv_NotecardsOpen",
    "Inv_ScriptsClosed",
    "Inv_ScriptsOpen",
    "Inv_BodyPartsClosed",
    "Inv_BodyPartsOpen",
    "Inv_SnapshotsClosed",
    "Inv_SnapshotsOpen",
    "Inv_LostClosed",
    "Inv_LostOpen",
    "Inv_AnimationsClosed",
    "Inv_AnimationsOpen",
    "Inv_GesturesClosed",
    "Inv_GesturesOpen",
    "Inv_FavoritesClosed",
    "Inv_FavoritesOpen",
    "Inv_CurrentOutfitClosed",
    "Inv_CurrentOutfitOpen",
    "Inv_LookFolderClosed",
    "Inv_LookFolderOpen",
    "Inv_MeshesClosed",
    "Inv_MeshesOpen",
    "Inv_InboxClosed",
    "Inv_InboxOpen",
    "Inv_MarketplaceClosed",
    "Inv_MarketplaceOpen",
    "Inv_SettingsClosed",
    "Inv_SettingsOpen",
    "Inv_MaterialsClosed",
    "Inv_MaterialsOpen",
    "Inv_FolderClosed",
    "Inv_FolderOpen",
    "Inv_TrashClosed",
    "Inv_SuitcaseClosed",
    "Inv_SuitcaseOpen",
    "Inv_SysClosed",
    "Inv_StockFolderClosed",
    "Inv_StockFolderOpen",
    "Inv_VersionFolderClosed",
    "Inv_VersionFolderOpen",
    "Inv_TexturesClosed_Link",
    "Inv_SoundClosed_Link",
    "Inv_CallingCardClosed_Link",
    "Inv_LandmarksClosed_Link",
    "Inv_ClothingClosed_Link",
    "Inv_ObjectsClosed_Link",
    "Inv_NotecardsClosed_Link",
    "Inv_ScriptsClosed_Link",
    "Inv_BodyPartsClosed_Link",
    "Inv_SnapshotsClosed_Link",
    "Inv_LostClosed_Link",
    "Inv_AnimationsClosed_Link",
    "Inv_GesturesClosed_Link",
    "Inv_FavoritesClosed_Link",
    "Inv_CurrentOutfitClosed_Link",
    "Inv_LookFolderClosed_Link",
    "Inv_MeshesClosed_Link",
    "Inv_InboxClosed_Link",
    "Inv_MarketplaceClosed_Link",
    "Inv_SettingsClosed_Link",
    "Inv_MaterialsClosed_Link",
    "Inv_FolderClosed_Link",
    "Inv_FolderOpen_Link",
    "Inv_Object_Link",
    "Inv_Object_Multi_Link",
    "Inv_Texture_Link",
    "Inv_Notecard_Link",
    "Inv_Landmark_Link",
    "Inv_Clothing_Link",
    "Inv_BodyShape_Link",
    "Inv_Skin_Link",
    "Inv_Hair_Link",
    "Inv_Eye_Link",
    "Inv_Shirt_Link",
    "Inv_Pants_Link",
    "Inv_Shoe_Link",
    "Inv_Socks_Link",
    "Inv_Jacket_Link",
    "Inv_Gloves_Link",
    "Inv_Undershirt_Link",
    "Inv_Underpants_Link",
    "Inv_Skirt_Link",
    "Inv_Alpha_Link",
    "Inv_Tattoo_Link",
    "Inv_Physics_Link",
    "Inv_Universal_Link",
    "Inv_Script_Link",
    "Inv_Script_Luau_Link",
    "Inv_Sound_Link",
    "Inv_Animation_Link",
    "Inv_Gesture_Link",
    "Inv_Snapshot_Link",
    "Inv_Mesh_Link",
    "Inv_Material_Link",
    "Inv_Settings_Link",
    "Inv_SettingsSky_Link",
    "Inv_SettingsWater_Link",
    "Inv_SettingsDay_Link",
    "Inv_CallingCard_Link",
    "Inv_TrashClosed_Link",
    "Inv_SysClosed_Link",
    "Inv_Invalid_Link",
];
const MAX_FILE: u64 = 512 * 1024;
#[derive(Clone, Debug, serde::Deserialize)]
struct Manifest {
    schema: u32,
    name: String,
    #[serde(default)]
    order: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    pub id: String,
    pub name: String,
    order: i32,
    root: PathBuf,
}
pub fn directory() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|p| p.join("inventory-themes")))
        .unwrap_or_else(|| crate::settings::default_config_root().join("inventory-themes"))
}
/// The separate, optional local authoring tool is installed in one reserved
/// directory beside the viewer. Never resolve an executable from a theme
/// manifest, config directory, current working directory, PATH or the shell.
const BUILDER_DIRECTORY: &str = "IconPackBuilder";
const BUILDER_EXE: &str = "AuroraIconPackBuilder.exe";

fn regular_builder_component(path: &Path, is_dir: bool) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return false;
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Reject Windows junctions and other reparse points, not just symlinks.
        if meta.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    !meta.file_type().is_symlink() && if is_dir { meta.is_dir() } else { meta.is_file() }
}

fn builder_command_for(viewer_dir: &Path, language: &str) -> Option<std::process::Command> {
    if !viewer_dir.is_absolute() {
        return None;
    }
    let themes_dir = viewer_dir.join("inventory-themes");
    let tool_dir = themes_dir.join(BUILDER_DIRECTORY);
    let executable = tool_dir.join(BUILDER_EXE);
    if !regular_builder_component(&themes_dir, true)
        || !regular_builder_component(&tool_dir, true)
        || !regular_builder_component(&executable, false)
    {
        return None;
    }
    let mut command = std::process::Command::new(executable);
    command
        .arg("--viewer-dir")
        .arg(viewer_dir)
        .arg("--language")
        .arg(language)
        .current_dir(tool_dir);
    Some(command)
}

pub fn builder_command() -> Option<std::process::Command> {
    if !cfg!(windows) {
        return None;
    }
    let viewer = std::env::current_exe().ok()?;
    // Preferences can change the active language before settings are saved.
    // Send it explicitly so the Builder never needs a stale settings file.
    builder_command_for(viewer.parent()?, aurora_i18n::language())
}

fn user_directory() -> PathBuf {
    crate::settings::default_config_root().join("inventory-themes")
}
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id != STANDARD
        && !id.eq_ignore_ascii_case(BUILDER_DIRECTORY)
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}
fn real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}
fn read_bounded(path: &Path, max: u64) -> Option<Vec<u8>> {
    let m = std::fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.file_type().is_symlink() || m.len() > max {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(max + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= max).then_some(bytes)
}
fn discover(roots: &[PathBuf]) -> Vec<Theme> {
    let mut packs = Vec::new();
    for root in roots {
        if !real_dir(root) {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        for entry in entries.flatten().take(128) {
            let path = entry.path();
            let Some(id) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if !valid_id(id) || !real_dir(&path) || packs.iter().any(|t: &Theme| t.id == id) {
                continue;
            }
            let Some(bytes) = read_bounded(&path.join("theme.json"), 16 * 1024) else {
                continue;
            };
            let Ok(manifest) = serde_json::from_slice::<Manifest>(&bytes) else {
                continue;
            };
            let name = manifest.name.trim();
            if manifest.schema != 1 || name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
                continue;
            }
            packs.push(Theme {
                id: id.to_owned(),
                name: name.to_owned(),
                order: manifest.order,
                root: path,
            });
        }
    }
    packs.sort_by(|a, b| {
        a.order
            .cmp(&b.order)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    packs
}
type Cache = Arc<Mutex<HashMap<(String, String, u32, bool), Option<TextureHandle>>>>;
fn cache(ctx: &Context) -> Cache {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(egui::Id::unique("inventory-icon-cache")).clone())
}
pub fn refresh(ctx: &Context) {
    let packs = discover(&[directory(), user_directory()]);
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("inventory-icon-packs"), Arc::new(packs)));
    if let Ok(mut map) = cache(ctx).lock() {
        map.clear();
    }
    ctx.request_repaint();
}
pub fn themes(ctx: &Context) -> Arc<Vec<Theme>> {
    let id = egui::Id::unique("inventory-icon-packs");
    if let Some(packs) = ctx.data(|d| d.get_temp::<Arc<Vec<Theme>>>(id)) {
        return packs;
    }
    let packs = Arc::new(discover(&[directory(), user_directory()]));
    ctx.data_mut(|d| d.insert_temp(id, packs.clone()));
    packs
}
pub fn set_current(ctx: &Context, value: &str) {
    let id = egui::Id::unique("inventory-icon-theme");
    let changed = ctx.data_mut(|d| {
        let current = d.get_temp_mut_or_default::<String>(id);
        if current == value {
            false
        } else {
            value.clone_into(current);
            true
        }
    });
    if changed {
        // Only the active theme needs raster textures, even with many installed packs.
        if let Ok(mut map) = cache(ctx).lock() {
            map.clear();
        }
        ctx.request_repaint();
    }
}
/// The choice is local; packs without alternatives retain their original icon.
pub fn set_universal_ear(ctx: &Context, value: bool) {
    let id = egui::Id::unique("inventory-universal-ear");
    let changed = ctx.data_mut(|d| {
        let current = d.get_temp_mut_or_default::<bool>(id);
        let changed = *current != value;
        *current = value;
        changed
    });
    if changed {
        ctx.request_repaint();
    }
}

fn universal_ear(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("inventory-universal-ear")))
        .unwrap_or(false)
}

pub fn refresh_if_stale(ctx: &Context) {
    let now = std::time::Instant::now();
    let id = egui::Id::unique("inventory-icon-last-scan");
    let stale = ctx
        .data(|d| d.get_temp::<std::time::Instant>(id))
        .is_none_or(|last| now.duration_since(last).as_secs() >= 2);
    if stale {
        ctx.data_mut(|d| d.insert_temp(id, now));
        let discovered = discover(&[directory(), user_directory()]);
        if *themes(ctx) != discovered {
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique("inventory-icon-packs"), Arc::new(discovered)));
            if let Ok(mut map) = cache(ctx).lock() {
                map.clear();
            }
        }
    }
}
fn current(ctx: &Context) -> String {
    ctx.data(|d| d.get_temp::<String>(egui::Id::unique("inventory-icon-theme")))
        .unwrap_or_default()
}
pub fn group(name: &str) -> usize {
    if name.ends_with("_Link") {
        2
    } else if NAMES[39..91].contains(&name) || super::inventory::category::is_folder_icon(name) {
        1
    } else {
        0
    }
}
pub fn names() -> [Vec<String>; 3] {
    let mut groups: [Vec<String>; 3] = std::array::from_fn(|_| Vec::new());
    for name in NAMES {
        if super::icons::embedded(name) {
            groups[group(name)].push((*name).to_owned());
        }
    }
    for name in super::icons::names() {
        if name.starts_with("Inv_") && super::icons::embedded(&name) && !NAMES.contains(&name.as_str()) {
            groups[group(&name)].push(name);
        }
    }
    groups
}
fn path(pack: &Theme, name: &str) -> Option<PathBuf> {
    if !name.starts_with("Inv_") || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') || !super::icons::embedded(name) {
        return None;
    }
    let folder = pack.root.join(["Items", "Folders", "Links"][group(name)]);
    if !real_dir(&pack.root) || !real_dir(&folder) {
        return None;
    }
    Some(folder.join(format!("{name}.svg")))
}
fn universal_name(name: &str) -> bool {
    matches!(name, "Inv_Universal" | "Inv_Universal_Link")
}

fn ear_path(pack: &Theme, name: &str) -> Option<PathBuf> {
    if !universal_name(name) {
        return None;
    }
    let alternates = pack.root.join("Alternates");
    let folder = alternates.join("UniversalEar");
    if !real_dir(&pack.root) || !real_dir(&alternates) || !real_dir(&folder) {
        return None;
    }
    Some(folder.join(format!("{name}.svg")))
}

pub fn has_universal_ear(ctx: &Context, id: &str) -> bool {
    if id == STANDARD {
        return true;
    }
    if !valid_id(id) {
        return false;
    }
    themes(ctx).iter().find(|pack| pack.id == id).is_some_and(|pack| {
        ["Inv_Universal", "Inv_Universal_Link"].iter().all(|name| {
            ear_path(pack, name).is_some_and(|p| {
                std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file() && !m.file_type().is_symlink() && m.len() <= MAX_FILE)
            })
        })
    })
}

/// Standard's alternate is a native tintable mask. Its original layers and
/// link glyphs stay embedded and unchanged when the option is off.
fn standard_ear(name: &str, px: u32) -> Option<egui::ColorImage> {
    let (svg, shortcut): (&[u8], bool) = match name {
        "Inv_Universal" => (include_bytes!("../../../../assets/tabler-icons/outline/ear.svg"), false),
        "Inv_Universal_Link" => (include_bytes!("../../../../assets/icons/aurora/links/ear-link.svg"), true),
        _ => return None,
    };
    super::icons::rasterize_mask(svg, px, shortcut)
}

fn raster(bytes: &[u8], px: u32) -> Option<egui::ColorImage> {
    let resolver = resvg::usvg::ImageHrefResolver {
        resolve_string: Box::new(|_, _| None),
        resolve_data: Box::new(|mime, bytes, _| {
            if mime != "image/png" || bytes.len() < 24 || bytes.len() > MAX_FILE as usize || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
                return None;
            }
            let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
            let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
            (w > 0 && h > 0 && w <= 512 && h <= 512).then_some(resvg::usvg::ImageKind::PNG(bytes))
        }),
    };
    let opt = resvg::usvg::Options {
        image_href_resolver: resolver,
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_data(bytes, &opt).ok()?;
    let size = tree.size();
    let mut bitmap = resvg::tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / size.width().max(size.height()).max(1.0);
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut bitmap.as_mut());
    let image = egui::ColorImage::from_rgba_premultiplied([px as usize; 2], bitmap.data());
    image.pixels.iter().any(|p| p.a() > 0).then_some(image)
}
pub fn preview(ctx: &Context, id: &str, name: &str, size: f32) -> Option<TextureHandle> {
    preview_variant(ctx, id, name, size, universal_ear(ctx))
}

pub fn preview_variant(ctx: &Context, id: &str, name: &str, size: f32, ear: bool) -> Option<TextureHandle> {
    let ear = ear && universal_name(name);
    if !(valid_id(id) || id == STANDARD && ear) || !name.starts_with("Inv_") {
        return None;
    }
    let px = if size * ctx.pixels_per_point() > 96.0 { 192 } else { 64 };
    let key = (id.to_owned(), name.to_owned(), px, ear);
    let cache = cache(ctx);
    if let Some(value) = cache.lock().ok()?.get(&key).cloned() {
        return value;
    }
    let image = if id == STANDARD {
        standard_ear(name, px)
    } else {
        themes(ctx).iter().find(|t| t.id == id).and_then(|pack| {
            let load = |p: PathBuf| read_bounded(&p, MAX_FILE).and_then(|b| raster(&b, px));
            let alternate = if ear && has_universal_ear(ctx, id) {
                ear_path(pack, name).and_then(load)
            } else {
                None
            };
            alternate.or_else(|| path(pack, name).and_then(load))
        })
    };
    let value = image.map(|ci| ctx.load_texture(format!("inventory-theme/{id}/{name}/{px}/{ear}"), ci, egui::TextureOptions::LINEAR));
    if let Ok(mut map) = cache.lock() {
        map.insert(key, value.clone());
    }
    value
}
/// An inventory override without touching the global icon table. Standard's
/// native mask is also safe in high contrast.
pub fn current_preview(ctx: &Context, name: &str, size: f32) -> Option<TextureHandle> {
    let id = current(ctx);
    if crate::high_contrast::current() && id != STANDARD {
        return None;
    }
    preview(ctx, &id, name, size)
}

/// External artwork retains its own colours; Standard shares the exact
/// native item tint (including the caller's existing opacity).
pub fn preview_tint(id: &str, native_tint: Color32, opacity: f32) -> Color32 {
    if id == STANDARD {
        native_tint
    } else {
        crate::ui::widgets::PICTURE_TINT.gamma_multiply(opacity)
    }
}

pub fn current_preview_tint(ctx: &Context, native_tint: Color32, opacity: f32) -> Color32 {
    preview_tint(&current(ctx), native_tint, opacity)
}
/// Only inventory drawing calls use this. Explicit custom folder colours keep
/// the native tintable artwork. The actual photo texture is never passed here.
#[allow(clippy::too_many_arguments)]
pub fn resolve(
    ctx: &Context,
    icons: &Icons,
    name: &str,
    size: f32,
    tint: Color32,
    native: bool,
    opacity: f32,
) -> Option<(TextureHandle, Color32)> {
    if !native && let Some(texture) = current_preview(ctx, name, size) {
        return Some((texture, current_preview_tint(ctx, tint, opacity)));
    }
    icons.sized(ctx, name, size).map(|t| (t, tint))
}
/// Appearance rows have no borrowed Icons instance. Use the same theme
/// texture as inventory rows and retain their original global fallback.
/// Non-inventory glyphs, including toolbar and action buttons, are unchanged.
pub fn resolve_global(ctx: &Context, name: &str, size: f32, tint: Color32, opacity: f32) -> Option<(TextureHandle, Color32)> {
    if name.starts_with("Inv_")
        && let Some(texture) = current_preview(ctx, name, size)
    {
        return Some((texture, current_preview_tint(ctx, tint, opacity)));
    }
    super::icons::global(name).map(|t| (t, tint))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_current_names_and_groups() {
        let groups = names();
        assert_eq!(groups.iter().map(Vec::len).collect::<Vec<_>>(), [39, 52, 62]);
        assert!(groups.iter().flatten().all(|n| super::super::icons::embedded(n)));
        assert!(!valid_id("../elsewhere"));
        assert!(!valid_id(STANDARD));
        assert!(valid_id("new-style"));
    }
    #[test]
    fn builder_command_uses_only_the_reserved_installed_executable() {
        let root = std::env::temp_dir().join(format!("aurora-icon-builder-test-{}", uuid::Uuid::new_v4()));
        let viewer_dir = root.join("Viewer with spaces");
        let themes_dir = viewer_dir.join("inventory-themes");
        let arbitrary_pack = themes_dir.join("untrusted-theme");
        let builder_dir = themes_dir.join(BUILDER_DIRECTORY);
        let executable = builder_dir.join(BUILDER_EXE);
        std::fs::create_dir_all(&arbitrary_pack).unwrap();
        std::fs::write(arbitrary_pack.join(BUILDER_EXE), b"dummy, never executed").unwrap();
        assert!(builder_command_for(&viewer_dir, "ru").is_none());
        assert!(builder_command_for(Path::new("relative"), "ru").is_none());
        std::fs::create_dir_all(&executable).unwrap();
        assert!(builder_command_for(&viewer_dir, "ru").is_none(), "a directory cannot be launched");
        std::fs::remove_dir(&executable).unwrap();
        std::fs::write(&executable, b"dummy, never executed").unwrap();
        for language in ["ru", "fr", "ja", "en-GB"] {
            let command = builder_command_for(&viewer_dir, language).expect("fixed installed location");
            assert_eq!(command.get_program(), executable.as_os_str());
            assert_eq!(
                command.get_args().collect::<Vec<_>>(),
                [
                    std::ffi::OsStr::new("--viewer-dir"),
                    viewer_dir.as_os_str(),
                    std::ffi::OsStr::new("--language"),
                    std::ffi::OsStr::new(language),
                ]
            );
            assert_eq!(command.get_current_dir(), Some(builder_dir.as_path()));
        }
        // The helper's directory cannot be registered as a theme even if a
        // misplaced manifest happens to be present.
        std::fs::write(builder_dir.join("theme.json"), r#"{"schema":1,"name":"Not a theme"}"#).unwrap();
        assert!(!valid_id("iconpackbuilder"));
        assert!(discover(std::slice::from_ref(&themes_dir)).is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn color_svg_keeps_rgb_and_disallows_external_files() {
        let image = raster(
            br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="24" height="24" fill="#ff0000"/></svg>"##,
            64,
        )
        .unwrap();
        assert_eq!(image.pixels[100], Color32::RED);
        let external=raster(br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><image href="file:///not-an-icon.png" width="24" height="24"/></svg>"#,64);
        assert!(external.is_none());
    }
    #[test]
    fn new_pack_is_discovered_and_missing_icons_fall_back() {
        let root = std::env::temp_dir().join(format!("aurora-inventory-theme-test-{}", uuid::Uuid::new_v4()));
        let pack = root.join("custom-test");
        let items = pack.join("Items");
        std::fs::create_dir_all(&items).unwrap();
        std::fs::write(pack.join("theme.json"), r#"{"schema":1,"name":"Custom test"}"#).unwrap();
        std::fs::write(
            items.join("Inv_Object.svg"),
            br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="24" height="24" fill="#ff0000"/></svg>"##,
        )
        .unwrap();
        let packs = discover(std::slice::from_ref(&root));
        assert_eq!(packs.len(), 1);
        let ctx = Context::default();
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("inventory-icon-packs"), Arc::new(packs)));
        let icons = Icons::load(&ctx, None);
        set_current(&ctx, "custom-test");
        let themed = preview(&ctx, "custom-test", "Inv_Object", 16.0).expect("custom icon");
        let (appearance_icon, appearance_tint) = resolve_global(&ctx, "Inv_Object", 16.0, Color32::GREEN, 1.0).expect("appearance icon");
        assert_eq!(appearance_icon.id(), themed.id());
        assert_eq!(appearance_tint, Color32::WHITE);
        let (plain, plain_tint) = resolve_global(&ctx, "Inv_Shirt", 16.0, Color32::GREEN, 1.0).expect("missing appearance icon fallback");
        assert_eq!(plain.id(), icons.get("Inv_Shirt").unwrap().id());
        assert_eq!(plain_tint, Color32::GREEN);
        let (button, button_tint) = resolve_global(&ctx, "settings-filled", 16.0, Color32::GREEN, 1.0).expect("native control");
        assert_eq!(button.id(), icons.get("settings-filled").unwrap().id());
        assert_eq!(button_tint, Color32::GREEN);
        assert_ne!(themed.id(), icons.get("Inv_Object").unwrap().id());
        let (native, tint) = resolve(&ctx, &icons, "Inv_Object", 16.0, Color32::GREEN, true, 1.0).unwrap();
        assert_eq!(native.id(), icons.get("Inv_Object").unwrap().id());
        assert_eq!(tint, Color32::GREEN);
        assert!(preview(&ctx, "custom-test", "Inv_Shirt", 16.0).is_none());
        let (fallback, tint) = resolve(&ctx, &icons, "Inv_Shirt", 16.0, Color32::GREEN, false, 1.0).unwrap();
        assert_eq!(fallback.id(), icons.get("Inv_Shirt").unwrap().id());
        assert_eq!(tint, Color32::GREEN);
        // Only this test's newly created, randomly named fixture.
        std::fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn universal_ear_is_optional_and_resolves_links_without_changing_other_icons() {
        let root = std::env::temp_dir().join(format!("aurora-universal-ear-test-{}", uuid::Uuid::new_v4()));
        let pack = root.join("custom-test");
        let items = pack.join("Items");
        let links = pack.join("Links");
        let alternate = pack.join("Alternates").join("UniversalEar");
        for folder in [&items, &links, &alternate] {
            std::fs::create_dir_all(folder).unwrap();
        }
        let svg = |color: &str| {
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24"><rect width="24" height="24" fill="{color}"/></svg>"#)
        };
        std::fs::write(pack.join("theme.json"), r#"{"schema":1,"name":"Custom test"}"#).unwrap();
        std::fs::write(items.join("Inv_Universal.svg"), svg("red")).unwrap();
        std::fs::write(links.join("Inv_Universal_Link.svg"), svg("red")).unwrap();
        std::fs::write(items.join("Inv_Object.svg"), svg("green")).unwrap();
        std::fs::write(alternate.join("Inv_Universal.svg"), svg("blue")).unwrap();
        std::fs::write(alternate.join("Inv_Universal_Link.svg"), svg("blue")).unwrap();
        let ctx = Context::default();
        ctx.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("inventory-icon-packs"),
                Arc::new(discover(std::slice::from_ref(&root))),
            )
        });
        let icons = Icons::load(&ctx, None);
        set_current(&ctx, "custom-test");
        assert!(has_universal_ear(&ctx, "custom-test"));
        assert!(has_universal_ear(&ctx, STANDARD));
        let base = preview(&ctx, "custom-test", "Inv_Universal", 16.0).unwrap();
        let base_link = preview(&ctx, "custom-test", "Inv_Universal_Link", 16.0).unwrap();
        let original_object = preview(&ctx, "custom-test", "Inv_Object", 16.0).unwrap();
        set_universal_ear(&ctx, true);
        let (ear, _) = resolve(&ctx, &icons, "Inv_Universal", 16.0, Color32::GREEN, false, 1.0).unwrap();
        let (ear_link, _) = resolve_global(&ctx, "Inv_Universal_Link", 16.0, Color32::GREEN, 1.0).unwrap();
        assert_ne!(ear.id(), base.id());
        assert_ne!(ear_link.id(), base_link.id());
        assert_eq!(preview(&ctx, "custom-test", "Inv_Object", 16.0).unwrap().id(), original_object.id());
        assert!(preview_variant(&ctx, STANDARD, "Inv_Universal", 16.0, false).is_none());
        set_universal_ear(&ctx, false);
        assert_eq!(preview(&ctx, "custom-test", "Inv_Universal", 16.0).unwrap().id(), base.id());
        // Missing alternate link disables the pair, preserving the original.
        std::fs::remove_file(alternate.join("Inv_Universal_Link.svg")).unwrap();
        cache(&ctx).lock().unwrap().clear();
        assert!(!has_universal_ear(&ctx, "custom-test"));
        assert!(preview_variant(&ctx, "custom-test", "Inv_Universal", 16.0, true).is_some());
        std::fs::remove_dir_all(&root).unwrap();
    }
    #[test]
    fn standard_ear_preserves_native_tint_links_and_default() {
        let ctx = Context::default();
        let icons = Icons::load(&ctx, None);
        set_current(&ctx, STANDARD);
        let tint = Color32::from_rgb(93, 120, 211);
        assert!(has_universal_ear(&ctx, STANDARD));
        for name in ["Inv_Universal", "Inv_Universal_Link"] {
            let stock = icons.get(name).unwrap().id();
            set_universal_ear(&ctx, false);
            let (base, base_tint) = resolve(&ctx, &icons, name, 16.0, tint, false, 1.0).unwrap();
            assert_eq!(base.id(), stock);
            assert_eq!(base_tint, tint);
            set_universal_ear(&ctx, true);
            let (ear, ear_tint) = resolve(&ctx, &icons, name, 16.0, tint, false, 1.0).unwrap();
            assert_ne!(ear.id(), stock);
            assert_eq!(ear_tint, tint);
            let (global, global_tint) = resolve_global(&ctx, name, 16.0, tint, 1.0).unwrap();
            assert_eq!(global.id(), ear.id());
            assert_eq!(global_tint, tint);
            let (forced_native, _) = resolve(&ctx, &icons, name, 16.0, tint, true, 1.0).unwrap();
            assert_eq!(forced_native.id(), stock);
            for size in [64, 192] {
                let mask = standard_ear(name, size).unwrap();
                assert!(mask.pixels.iter().any(|p| p.a() > 0));
                assert!(mask.pixels.iter().all(|p| p.r() == p.g() && p.g() == p.b()));
            }
        }
        let item = preview(&ctx, STANDARD, "Inv_Universal", 16.0).unwrap();
        let link = preview(&ctx, STANDARD, "Inv_Universal_Link", 16.0).unwrap();
        assert_ne!(item.id(), link.id());
        assert_ne!(
            standard_ear("Inv_Universal", 64).unwrap().pixels,
            standard_ear("Inv_Universal_Link", 64).unwrap().pixels
        );
        assert!(preview(&ctx, STANDARD, "Inv_Object", 16.0).is_none());
        let (other, other_tint) = resolve(&ctx, &icons, "Inv_Object", 16.0, tint, false, 1.0).unwrap();
        assert_eq!(other.id(), icons.get("Inv_Object").unwrap().id());
        assert_eq!(other_tint, tint);
        set_universal_ear(&ctx, false);
        assert!(preview(&ctx, STANDARD, "Inv_Universal", 16.0).is_none());
    }
    #[test]
    fn standard_and_unknown_themes_use_native() {
        let ctx = Context::default();
        let icons = Icons::load(&ctx, None);
        for id in [STANDARD, "missing-theme"] {
            set_current(&ctx, id);
            let (texture, tint) = resolve(&ctx, &icons, "Inv_Object", 16.0, Color32::GREEN, false, 1.0).unwrap();
            assert_eq!(texture.id(), icons.get("Inv_Object").unwrap().id());
            assert_eq!(tint, Color32::GREEN);
        }
    }
}
