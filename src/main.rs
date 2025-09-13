use bevy::prelude::*;
use serde::Deserialize;

#[cfg(feature = "editor-bridge")]
mod editor_bridge {
    use bevy::prelude::*;
    pub struct BridgePlugin;
    impl Plugin for BridgePlugin {
        fn build(&self, _app: &mut App) {
            info!("editor-bridge active");
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup);

    #[cfg(feature = "editor-bridge")]
    app.add_plugins(editor_bridge::BridgePlugin);

    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let path = "design/initial.scene.ron";
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            error!("design file missing or unreadable: {path} — {e}");
            return;
        }
    };

    let scene: SceneDoc = match ron::from_str(&text) {
        Ok(s) => s,
        Err(e) => {
            error!("RON parse error in {path}: {e}");

            // Show a small context window around the error span
            let start_line = e.span.start.line.saturating_sub(2);
            let end_line = e.span.end.line + 2;

            for (i, line) in text.lines().enumerate() {
                let ln = i + 1; // 1-based for display
                if ln >= start_line && ln <= end_line {
                    eprintln!("{:>4} | {}", ln, line);
                }
            }
            return;
        }
    };

    for ent in scene.entities {
        // Aggregate components first
        let mut transform = Transform::default();
        let mut want_look_at: Option<Vec3> = None;

        let mut want_mesh3d: Option<Mesh3d> = None;
        let mut want_mat3d: Option<MeshMaterial3d<StandardMaterial>> = None;
        let mut want_light: Option<PointLight> = None;
        let mut want_camera3d = false;

        for c in ent.components {
            match c.type_id.as_str() {
                "Transform" => {
                    if let Some((x, y, z)) = c.data.translation {
                        transform.translation = Vec3::new(x, y, z);
                    }
                    if let Some(deg) = c.data.rot_x_deg {
                        transform.rotate_x(deg.to_radians());
                    }
                    if let Some((x, y, z)) = c.data.look_at {
                        want_look_at = Some(Vec3::new(x, y, z));
                    }
                }
                "Mesh3d" => match c.data.shape.as_deref() {
                    Some("Circle") => {
                        let r = c.data.radius.unwrap_or(1.0);
                        want_mesh3d = Some(Mesh3d(meshes.add(Circle::new(r))));
                    }
                    Some("Cuboid") => {
                        let x = c.data.x.unwrap_or(1.0);
                        let y = c.data.y.unwrap_or(1.0);
                        let z = c.data.z.unwrap_or(1.0);
                        want_mesh3d = Some(Mesh3d(meshes.add(Cuboid::new(x, y, z))));
                    }
                    other => warn!("unknown Mesh3d shape: {other:?}"),
                },
                "Material3d" => {
                    let c = c.data.color.unwrap_or((1.0, 1.0, 1.0, 1.0));
                    want_mat3d = Some(MeshMaterial3d(
                        materials.add(Color::linear_rgba(c.0, c.1, c.2, c.3)),
                    ));
                }
                "PointLight" => {
                    let mut pl = PointLight::default();
                    if let Some(se) = c.data.shadows_enabled {
                        pl.shadows_enabled = se;
                    }
                    want_light = Some(pl);
                }
                "Camera3d" => {
                    want_camera3d = true;
                }
                other => warn!("unsupported component type: {other}"),
            }
        }

        if let Some(target) = want_look_at {
            transform.look_at(target, Vec3::Y);
        }

        // Spawn and insert components
        let id = commands.spawn_empty().id();
        let mut ec = commands.entity(id);

        ec.insert(transform);

        if let Some(m) = want_mesh3d {
            ec.insert(m);
        }
        if let Some(m) = want_mat3d {
            ec.insert(m);
        }
        if let Some(l) = want_light {
            ec.insert(l);
        }
        if want_camera3d {
            ec.insert(Camera3d::default());
        }
    }
}

/* ---------- scene schema (matches your RON) ---------- */

#[derive(Debug, Deserialize)]
struct SceneDoc {
    entities: Vec<EntityDoc>,
}

#[derive(Debug, Deserialize)]
struct EntityDoc {
    id: String,
    components: Vec<ComponentDoc>,
}

#[derive(Debug, Deserialize)]
struct ComponentDoc {
    type_id: String,
    #[serde(default)]
    data: CompData,
}

#[derive(Debug, Deserialize, Default, Clone)]
struct CompData {
    // Transform
    #[serde(default)]
    translation: Option<(f32, f32, f32)>,
    #[serde(default)]
    look_at: Option<(f32, f32, f32)>,
    #[serde(default)]
    rot_x_deg: Option<f32>,

    // Mesh3d
    #[serde(default)]
    shape: Option<String>,
    #[serde(default)]
    radius: Option<f32>, // Circle
    #[serde(default)]
    x: Option<f32>, // Cuboid.x
    #[serde(default)]
    y: Option<f32>, // Cuboid.y
    #[serde(default)]
    z: Option<f32>, // Cuboid.z

    // Material3d
    #[serde(default)]
    color: Option<(f32, f32, f32, f32)>,

    // PointLight
    #[serde(default)]
    shadows_enabled: Option<bool>,
}
