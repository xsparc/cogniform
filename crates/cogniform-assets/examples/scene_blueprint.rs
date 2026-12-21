//! Inspect a supported GLB's selected hierarchy without creating a world or GPU.

use std::{fs::File, io::Read};

use cogniform_assets::{AssetStore, AssetStoreConfig, content_hash};

fn main() -> Result<(), &'static str> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 1 {
        return Err("usage: scene_blueprint INPUT.glb");
    }
    let config = AssetStoreConfig::default();
    let mut source = Vec::new();
    File::open(&args[0])
        .map_err(|_| "could not open input")?
        .take(config.limits.max_source_bytes.get() + 1)
        .read_to_end(&mut source)
        .map_err(|_| "could not read input")?;
    let hash = content_hash(&source);
    let mut store = AssetStore::new(config);
    store
        .enqueue(hash, source)
        .map_err(|_| "source admission failed")?;
    store.process_next().ok_or("no queued asset")?;
    let scene = store
        .scene_blueprint(hash)
        .ok_or("no supported selected scene")?;
    println!(
        "scene={} nodes={} roots={:?} decoded_bytes={}",
        scene.scene_index(),
        scene.nodes().len(),
        scene.roots(),
        scene.decoded_bytes()
    );
    for node in scene.nodes() {
        let lineage: Vec<_> = scene
            .lineage(node.source_index())
            .ok_or("missing selected ancestor")?
            .into_iter()
            .map(cogniform_assets::AssetSceneNode::source_index)
            .collect();
        println!(
            "source_node={} parent={:?} mesh={:?} lineage={lineage:?}",
            node.source_index(),
            node.parent_index(),
            node.mesh_index()
        );
    }
    Ok(())
}
