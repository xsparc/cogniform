//! Inspect a supported GLB's selected hierarchy without creating a world or GPU.

use std::{fs::File, io::Read};

use cogniform_assets::{AssetStore, AssetStoreConfig, content_hash};

fn main() -> Result<(), &'static str> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if !(1..=2).contains(&args.len()) {
        return Err("usage: scene_blueprint INPUT.glb [SUBTREE_SOURCE_INDEX]");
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
    let nodes = if let Some(raw) = args.get(1) {
        let index = raw
            .to_str()
            .and_then(|text| text.parse().ok())
            .ok_or("invalid node index")?;
        let instances = scene
            .subtree_instances(index)
            .ok_or("node outside selected scene")?;
        println!("subtree={index} instances={}", instances.len());
        instances
    } else {
        scene.nodes().iter().collect()
    };
    for node in nodes {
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
