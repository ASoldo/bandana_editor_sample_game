#[cfg(feature = "bandana_export")]
use bandana_meta::collect_schema_ron_pretty;

// Pull in the same annotated items so inventory sees them in THIS binary:
#[path = "../scripts.rs"]
mod scripts;

fn main() {
    #[cfg(feature = "bandana_export")]
    let txt = collect_schema_ron_pretty();

    #[cfg(feature = "bandana_export")]
    let _ = std::fs::create_dir_all("design");

    #[cfg(feature = "bandana_export")]
    std::fs::write("design/.schema.ron", txt).expect("write schema");

    #[cfg(feature = "bandana_export")]
    println!("Exported editor schema -> design/.schema.ron");
}
