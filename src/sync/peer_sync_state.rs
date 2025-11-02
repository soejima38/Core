use automerge::sync::State;
use serde::{Serialize, Deserialize};

use crate::model::Peer;

/// ピアとの同期状態を管理する構造体
pub struct PeerSyncState {
    peer_id: String,
    state: State,
}

impl PeerSyncState {
    pub fn new(peer_id: impl Into<String>,state: State) -> Self {
        Self {
            state,
            peer_id: peer_id.into(),
        }
    }

    pub fn get_state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub fn update_state(&mut self, new_state: State) {
        self.state = new_state;
    }

    pub fn decode(persisted_state: PersistedPeerSyncState) -> Self {
        let state = State::decode(&persisted_state.state_bytes).unwrap();
        PeerSyncState::new(persisted_state.peer_id, state)
    }
    
    pub fn encode(&self) -> PersistedPeerSyncState {
        PersistedPeerSyncState {
            peer_id: self.peer_id.clone(),
            state_bytes: self.state.encode(),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct PersistedPeerSyncState {
    pub peer_id: String,
    state_bytes: Vec<u8>,
}

impl PersistedPeerSyncState {
    pub fn new(peer_id: String, state_bytes: Vec<u8>) -> Self {
        Self { peer_id, state_bytes }
    }
}

