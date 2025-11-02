use std::fs;
use std::path::PathBuf;
use automerge::sync::State;
use serde::{Serialize, Deserialize};
use serde_json;
use std::collections::HashMap;

use super::{PeerSyncState, PersistedPeerSyncState};

#[derive(Serialize, Deserialize)]
pub struct PersistedSyncStates {
    pub peers: Vec<PersistedPeerSyncState>,
}

pub struct PeerSyncStateStore {
    path: PathBuf,
    // ... 既存のフィールド
    sync_states: std::collections::HashMap<String, PeerSyncState>,
}

impl PeerSyncStateStore {
    
    /// ピア同期状態をロードまたはデフォルトで作成する
    pub fn load_or_default(path: PathBuf) -> Self {
        match fs::read(&path) {
            Ok(bin ) => {
                // ファイルの読み込みに成功した場合、デシリアライズを試みる
                let persisted_states: PersistedSyncStates = serde_json::from_slice(&bin).unwrap_or(PersistedSyncStates { peers: Vec::new() });
                
                // persisted_statesからsync_statesを復元
                let mut sync_states: HashMap<String, PeerSyncState> = HashMap::new();
                for persisted_state in persisted_states.peers {
                    let peer_id = persisted_state.peer_id.clone();
                    let sync_state = PeerSyncState::decode(persisted_state);
                    sync_states.insert(peer_id, sync_state);
                }
                Self {
                    path,
                    sync_states,
                }
            }
            Err(_) => {
                Self {
                    path,
                    sync_states: std::collections::HashMap::new(),
                }
            }
        }
    }

    /// ピア同期状態を保存する
    pub fn save(&mut self) -> Result<(), std::io::Error> {
        // ピア同期状態を保存するロジックを実装
        let mut v: Vec<PersistedPeerSyncState> = Vec::new();
        
        // sync_statesをシリアライズ
        for (_, sync_state) in &self.sync_states {
            let persisted_state: PersistedPeerSyncState = sync_state.encode();
            v.push(persisted_state);
        }
        let persisted_states = PersistedSyncStates { peers: v };

        let bin = serde_json::to_vec(&persisted_states).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, format!("Serialization error: {}", e))
        })?;
        fs::write(&self.path, bin)?;

        Ok(())
    }


    pub fn get_sync_state(&self, peer_id: &str) -> Option<&PeerSyncState> {
        self.sync_states.get(peer_id)
    }

    pub fn set_sync_state(&mut self, peer_id: String, state: PeerSyncState) {
        self.sync_states.insert(peer_id, state);
    }

    
}