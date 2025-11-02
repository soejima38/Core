use crate::store::PresenceStore;
use std::collections::HashMap;
use automerge::sync::{State, SyncDoc};
use automerge::{AutoCommit, sync};
use autosurgeon::{Hydrate, ReconcileError, reconcile};
use std::fs;
use std::path::PathBuf;

use crate::model::{Peer, PresenceData};
use crate::store::PresenceStoreError;

#[derive(Debug)]
pub enum AutomergeDocError {
    PeerNotFound(String),
}

/// Automergeドキュメントを操作する構造体
pub struct AutomergeDoc {
    path: PathBuf,
    doc: AutoCommit,
    presence_store: PresenceStore,
    sync_states: HashMap<String, super::PeerSyncState>,
}

impl AutomergeDoc {
    /// 新しいAutomergeDocを作成する
    pub fn load_or_default(path: PathBuf) -> Self {
        // docの初期化
        // ファイルが存在する場合は読み込み、存在しない場合は新規作成
        let bytes: Result<Vec<u8>, std::io::Error> = fs::read(&path);
        let doc: AutoCommit = if let Ok(bytes) = bytes {
            AutoCommit::load(&bytes).unwrap_or_else(|_| AutoCommit::new())
        } else {
            AutoCommit::new()
        };

        // presence_storeの初期化
        let presence_store: PresenceStore = if let Ok(store) = PresenceStore::from_doc(&doc) {
            store
        } else {
            PresenceStore::new(PresenceData::new())
        };

        let sync_states = std::collections::HashMap::new();

        Self {
            path,
            doc,
            presence_store,
            sync_states,
        }
    }

    /// ドキュメントを保存する
    /// - @return Result<(), std::io::Error>
    pub fn save(&mut self) -> Result<(), std::io::Error> {
        let bytes: Vec<u8> = self.doc.save();
        fs::write(&self.path, bytes)?;
        Ok(())
    }

    /// peer情報を登録する
    pub fn upsert_peer_name(&mut self, peer_id: impl Into<String>, name: impl Into<String>) -> Result<(), ReconcileError> {
        self.presence_store.upsert_peer(peer_id.into(), name.into());
        reconcile(&mut self.doc, &self.presence_store.data())
    }

    /// peer情報を取得する
    fn get_peer(&mut self, peer_id: impl Into<String>) -> Result<&Peer, AutomergeDocError> {
        let peer_id = peer_id.into();
        self.presence_store.get_peer(peer_id.clone()).map_err(|_| AutomergeDocError::PeerNotFound(peer_id))
    }

    /// Automergeの同期メッセージを取得する
    fn get_sync_message(
        &mut self,
        peer_id: impl Into<String>,
    ) -> Result<sync::Message, AutomergeDocError> {
        let peer_id = peer_id.into(); // ← ここで所有権を確定
        let state = self
            .sync_states
            .get_mut(&peer_id)
            .ok_or_else(|| AutomergeDocError::PeerNotFound(peer_id.clone()))?;

        self.doc
            .sync()
            .generate_sync_message(state.get_state_mut())
            .ok_or_else(|| AutomergeDocError::PeerNotFound(peer_id))
    }

    /// Automergeの同期メッセージを適用する
    /// - @param message: 同期メッセージ
    /// - @return Result<(), AutomergeDocError>
    fn apply_sync_message(&mut self, message: &[u8]) -> Result<(), AutomergeDocError> {
        // Automergeの同期メッセージを適用するロジックを実装
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::AutomergeDoc;

    /// AutomergeDocのロードと保存のテスト
    #[test]
    fn test_load_and_save() {
        let path = std::env::temp_dir().join("test_automerge_doc.am");
        let mut automerge_doc = AutomergeDoc::load_or_default(path.clone());

        automerge_doc.upsert_peer_name("peer1", "Alice");
        automerge_doc.save().expect("Failed to save AutomergeDoc");

        let mut loaded_doc = AutomergeDoc::load_or_default(path.clone());
        let peer = loaded_doc.get_peer("peer1").unwrap();
        assert_eq!(peer.name, "Alice");

        // テスト後にファイルを削除
        std::fs::remove_file(path).expect("Failed to remove test file");
    }
}
