#![feature(coverage_attribute)]

use std::{env, io};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use bevy::log::{BoxedLayer, Level, LogPlugin};
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{Backends, RenderCreation, WgpuFeatures, WgpuSettings};
use bevy::window::{PresentMode, WindowMode, WindowResolution};
use bevy_inspector_egui::bevy_egui::EguiPlugin;
use bevy_inspector_egui::quick::WorldInspectorPlugin;
use chrono::{NaiveDateTime, Utc};
use dotenvy::dotenv;
use game_core::system::config::GlobalConfig;
use game_core::system::debug::{BuildInfo, WorldInspectorState};
use game_core::system::states::AppState;
use tracing_subscriber::fmt::writer::BoxMakeWriter;
use tracing_subscriber::Layer;
use crate::manager::ManagerPlugin;

fn build_start_banner_from_naive(naive: NaiveDateTime) -> String {
    let ts = naive.format("%H:%M:%S");
    format!("===================================== [ {} ] =============================\n", ts)
}

fn write_start_banner(file: &mut File) -> io::Result<()> {
    let banner = build_start_banner_from_naive(Utc::now().naive_local());
    file.write_all(banner.as_bytes())?;
    file.flush()
}

/// Application entry point for debug builds.
/// Initializes logging, loads configuration, creates the Bevy app, and runs the core client.
///
/// This function is only included in debug builds.
#[cfg(debug_assertions)]
#[coverage(off)]
fn main() {
    let config = GlobalConfig::new();
    let mut app = App::new();
    init_bevy_app(&mut app, &config);
}

/// Application entry point for release builds.
/// Initializes configuration, creates the Bevy app, and runs the core client.
///
/// This function is only included in release builds.
#[cfg(not(debug_assertions))]
#[coverage(off)]
fn main() {
    let config = GlobalConfig::new();
    let mut app = App::new();
    init_bevy_app(&mut app, &config);
}

/// Initializes core Bevy app plugins and logging settings.
///
/// # Parameters
/// - `app`: A mutable reference to the [`App`] instance.
/// - `config`: [`GlobalConfig`] containing window configuration.
#[coverage(off)]
fn init_bevy_app(app: &mut App, config: &GlobalConfig) {
    let build = BuildInfo {
        app_name: "Game Version",
        app_version: env!("CARGO_PKG_VERSION"),
        bevy_version: "0.16.1",
    };

    app
        .insert_resource(config.clone())
        .insert_resource(build)
        .add_plugins(DefaultPlugins.set(
            WindowPlugin {
                primary_window: Some(Window {
                    title: String::from("Victim of Time"),
                    mode: if config.graphics_config.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed }, //BorderlessFullscreen(MonitorSelection::Primary)
                    resolution: WindowResolution::new(
                        config.graphics_config.get_window_width(),
                        config.graphics_config.get_window_height()),
                    present_mode: PresentMode::AutoVsync,
                    ..default()
                }),
                ..default()
            }
        ).set(
            RenderPlugin {
                render_creation: RenderCreation::Automatic(create_gpu_settings(&config.graphics_config.video_backend)),
                ..default()
            }
        ).set(ImagePlugin::default_nearest()
        ).set(LogPlugin {
            level: Level::DEBUG,
            filter: load_log_env_filter(),
            custom_layer: log_file_appender,
            ..default()
        }))
        .insert_resource(ClearColor(Color::Srgba(Srgba::rgb_u8(20, 25,27))))
        .init_state::<AppState>()
        .insert_resource(WorldInspectorState(false))
        .add_plugins(EguiPlugin::default())
        .add_plugins(WorldInspectorPlugin::default().run_if(check_world_inspector_state))
        .add_plugins(ManagerPlugin)
        .add_systems(Update, init_app_finish.run_if(in_state(AppState::AppInit).and(resource_exists::<GlobalConfig>)))
        .run();
}

/// After finish creation of the app `init_bevy_app` this function will
/// set the current [`AppState`] to `AppState::PreLoad`.
#[coverage(off)]
fn init_app_finish(mut next_state: ResMut<NextState<AppState>>) {
    info!("Finish initializing app...");
    next_state.set(AppState::Preload);
}

/// Creates GPU settings for rendering.
///
/// The settings include enabling Vulkan as the rendering backend and enabling
/// the `POLYGON_MODE_LINE` feature for wireframe rendering.
///
/// # Returns
/// A configured [`WgpuSettings`] instance.
///
/// # Example
/// ```rust
/// let gpu_settings = create_gpu_settings();
/// ```
#[coverage(off)]
fn create_gpu_settings(backend_str: &str) -> WgpuSettings {
    let backend = match backend_str {
        "auto" | "AUTO" | "primary" | "PRIMARY" => Some(Backends::PRIMARY),
        "vulkan" | "VULKAN" => Some(Backends::VULKAN),
        "dx12" | "DX12" => Some(Backends::DX12),
        "metal" | "METAL" => Some(Backends::METAL),
        other => {
            eprintln!("Unknown backend '{}', falling back to PRIMARY", other);
            Some(Backends::PRIMARY)
        }
    };

    WgpuSettings {
        features: if cfg!(debug_assertions) { WgpuFeatures::POLYGON_MODE_LINE } else { WgpuFeatures::empty() },
        backends: backend,
        ..default()
    }
}

/// Checks whether the World Inspector UI is currently enabled or not.
///
/// This function simply checks the state of the `WorldInspectorState`
/// and returns a boolean indicating whether the World Inspector UI is visible.
///
/// # Arguments
///
/// * `world_inspector_state`: A reference to the state of the world inspector UI.
///
/// # Returns
///
/// * `true` if the World Inspector UI is visible (enabled).
/// * `false` if the World Inspector UI is not visible (disabled).
#[coverage(off)]
fn check_world_inspector_state(
    world_inspector_state: Res<WorldInspectorState>,
) -> bool {
    world_inspector_state.0
}

#[coverage(off)]
fn log_file_appender(_app: &mut App) -> Option<BoxedLayer> {
    let base_dir = env::var("LOG_DIR").ok().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("logs"));

    if let Err(e) = std::fs::create_dir_all(&base_dir) {
        eprintln!("Failed to create log directory: {}", e);
        return None;
    }

    let timestamp = Utc::now().format("bevy-%d-%m-%Y.log").to_string();
    let log_path = base_dir.join(timestamp);

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .ok()?;

    if let Err(e) = write_start_banner(&mut file) {
        eprintln!("Failed to write log banner: {e}");
    }

    let file_arc = Arc::new(Mutex::new(file));
    let writer = BoxMakeWriter::new(move || {
        let file = file_arc
            .lock()
            .unwrap()
            .try_clone()
            .expect("Failed to clone log file handle");
        Box::new(file) as Box<dyn Write + Send>
    });

    Some(Box::new(
        tracing_subscriber::fmt::layer()
            .with_ansi(false)
            .with_writer(writer)
            .boxed(),
    ))
}

/// Loads the `LOG_ENV_FILTER` environment variable from a `.env` file and returns it as a `String`.
///
/// This function uses the `dotenv` crate to load environment variables from a `.env` file in the project root (if present).
/// If the `LOG_ENV_FILTER` variable is not set, it defaults to `"error"`.
///
/// # Returns
/// A `String` containing the log filter settings to use for logging frameworks (e.g., tracing).
///
/// # Example
/// ```rust
/// let log_filter = load_log_env_filter();
/// // Pass `log_filter` to your logging/tracing setup
/// ```
///
#[coverage(off)]
fn load_log_env_filter() -> String {
    dotenv().ok();
    let env = env::var("LOG_ENV_FILTER").unwrap_or_else(|_| "error".to_string());
    env.to_string()
}


// =================================================================================================
//
//                                            Manager
//
// =================================================================================================

mod manager {
    use bevy::light::DirectionalLightShadowMap;
    use bevy::prelude::*;
    use game_core::entities::camera::GameWorldCameraPlugin;
    use game_core::GameCorePlugin;
    use game_core::system::config::GlobalConfig;
    use game_core::system::debug::WorldInspectorState;
    use game_service::GameServicePlugin;
    use game_ui::GameUiPlugin;

    pub struct ManagerPlugin;

    impl Plugin for ManagerPlugin {

        #[coverage(off)]
        fn build(&self, app: &mut App) {

            app.add_plugins((
                GameCorePlugin,
                GameServicePlugin,
                GameUiPlugin
            ));

            app.add_plugins(GameWorldCameraPlugin);

            app.add_systems(Startup, (setup_shadow_map, generate_plane));
            app.add_systems(Update, toggle_world_inspector);
        }
    }

    #[coverage(off)]
    fn setup_shadow_map(mut commands: Commands) {
        commands.insert_resource(DirectionalLightShadowMap { size: 4096 });
    }

    #[coverage(off)]
    fn toggle_world_inspector(
        mut debug_context: ResMut<WorldInspectorState>,
        keyboard: ResMut<ButtonInput<KeyCode>>,
        global_config: Res<GlobalConfig>
    ) {
        let key = global_config.input_config.get_inspector_key();
        if keyboard.just_pressed(key) {
            debug_context.0 = !debug_context.0;
        }
    }

    fn generate_plane(mut commands: Commands,
                      mut meshes: ResMut<Assets<Mesh>>,
                      mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let plane_mesh = meshes.add(Plane3d::default().mesh().size(100.0, 100.0));
        let plane_mat  = materials.add(StandardMaterial {
            base_color: Color::srgb(0.6, 0.6, 0.6),
            ..default()
        });

        commands.spawn((
            Name::new("Test Ground"),
            Mesh3d(plane_mesh),
            MeshMaterial3d(plane_mat),
            Transform::default(),
        ));

        commands.spawn((
            DirectionalLight {
                shadows_enabled: true,
                ..default()
            },
            Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.2, 1.0, 0.0)),
        ));

    }

}

// =================================================================================================
//
//                                            Unit Tests
//
// =================================================================================================

#[cfg(test)]
mod tests {
    use std::env;
    use super::*;
    use serial_test::serial;

    #[test]
    #[serial]
    fn test_load_log_env_filter_from_env() {
        unsafe { env::set_var("LOG_ENV_FILTER", "my_test_value"); }
        let value = load_log_env_filter();
        assert_eq!(value, "my_test_value");
        unsafe { env::remove_var("LOG_ENV_FILTER"); }
    }

    #[test]
    fn test_create_gpu_settings_primary() {
        let settings = create_gpu_settings("primary");
        assert_eq!(settings.backends, Some(Backends::PRIMARY));
        assert_eq!(settings.features, WgpuFeatures::POLYGON_MODE_LINE);

        let settings = create_gpu_settings("AUTO");
        assert_eq!(settings.backends, Some(Backends::PRIMARY));
    }

    #[test]
    fn test_create_gpu_settings_vulkan() {
        let settings = create_gpu_settings("vulkan");
        assert_eq!(settings.backends, Some(Backends::VULKAN));
    }

    #[test]
    fn test_create_gpu_settings_dx12() {
        let settings = create_gpu_settings("DX12");
        assert_eq!(settings.backends, Some(Backends::DX12));
    }

    #[test]
    fn test_create_gpu_settings_metal() {
        let settings = create_gpu_settings("metal");
        assert_eq!(settings.backends, Some(Backends::METAL));
    }

    #[test]
    fn test_create_gpu_settings_invalid() {
        let settings = create_gpu_settings("unknown-backend");
        assert_eq!(settings.backends, Some(Backends::PRIMARY))
    }
}