use super::SidebarNodeMeta;
use crate::app_state::AuraAppState;
use crate::stores::workspace_store::WorkspaceTreeNode;
use gpui_kit::component::tree::TreeItem;
use std::collections::HashMap;

pub(super) fn build_tree_items(
    state: &AuraAppState,
) -> (Vec<TreeItem>, HashMap<String, SidebarNodeMeta>) {
    let mut items = Vec::new();
    let mut meta = HashMap::new();

    if !state.workspace_store.tree.is_empty() {
        for node in &state.workspace_store.tree {
            if let WorkspaceTreeNode::Folder { name, .. } = node {
                if aura_sync::workspace_meta::is_ignored_workspace_dir(name) {
                    continue;
                }
            }
            items.push(node_to_tree_item(node, &mut meta));
        }
    } else {
        for col in &state.collections {
            if aura_sync::workspace_meta::is_ignored_workspace_dir(&col.name) {
                continue;
            }
            let col_key = format!("col:{}", col.id);
            meta.insert(
                col_key.clone(),
                SidebarNodeMeta::Folder {
                    name: col.name.clone(),
                    path: std::path::PathBuf::from(&col.id),
                    is_expanded: true,
                },
            );
            let mut children = Vec::new();
            for req in &col.requests {
                let req_key = format!("colreq:{}:{}", col.id, req.id);
                meta.insert(
                    req_key.clone(),
                    SidebarNodeMeta::Request {
                        name: req.name.clone(),
                        method: req.method,
                        col_id: col.id.clone(),
                        req_id_or_path: req.id.clone(),
                        disk_path: None,
                    },
                );
                children.push(TreeItem::new(req_key, req.name.clone()));
            }
            items.push(
                TreeItem::new(col_key, col.name.clone())
                    .expanded(true)
                    .children(children),
            );
        }
    }

    (items, meta)
}

fn node_to_tree_item(
    node: &WorkspaceTreeNode,
    meta: &mut HashMap<String, SidebarNodeMeta>,
) -> TreeItem {
    match node {
        WorkspaceTreeNode::Folder {
            name,
            path,
            is_expanded,
            children,
        } => {
            let key = format!("folder:{}", path.display());
            meta.insert(
                key.clone(),
                SidebarNodeMeta::Folder {
                    name: name.clone(),
                    path: path.clone(),
                    is_expanded: *is_expanded,
                },
            );
            let child_items = children
                .iter()
                .map(|c| node_to_tree_item(c, meta))
                .collect::<Vec<_>>();
            TreeItem::new(key, name.clone())
                .expanded(*is_expanded)
                .children(child_items)
        }
        WorkspaceTreeNode::Request { name, path, method } => {
            let path_str = path.to_string_lossy().to_string();
            let key = format!("file:{}", path.display());
            meta.insert(
                key.clone(),
                SidebarNodeMeta::Request {
                    name: name.clone(),
                    method: *method,
                    col_id: String::new(),
                    req_id_or_path: path_str,
                    disk_path: Some(path.clone()),
                },
            );
            TreeItem::new(key, name.clone())
        }
    }
}
