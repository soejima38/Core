use super::peer::Peer;
use super::schedule::Schedule;
use automerge::error::HydrateError;
use autosurgeon::{hydrate, Hydrate,Reconcile};
use std::collections::HashMap;
use tracing;

pub enum PresenceDataError {
    PeerNotFound(String),
    ScheduleNotFound(String),
    IdMismatch(String, String),
}

#[derive(Debug, Clone, Default, Reconcile, Hydrate)]
pub struct PresenceData {
    /// ピア情報(キー: ピアID, 値: ピア)
    pub peers: HashMap<String, Peer>, // key = peer_id
}

impl PresenceData {
    pub fn new() -> Self {
        Self {
            peers: HashMap::new(),
        }
    }

    /// ピアを追加する
    pub fn add_peer(&mut self, peer: Peer) {
        self.peers.insert(peer.peer_id.clone(), peer);
    }

    /// ピアを取得する
    pub fn get_peer_mut(&mut self, peer_id: &str) -> Option<&mut Peer> {
        self.peers.get_mut(peer_id)
    }

    /// ピアに予定を追加する
    pub fn add_schedule_to_peer(
        &mut self,
        peer_id: impl Into<String>,
        schedule: Schedule,
    ) -> Result<(), PresenceDataError> {
        let peer_id = peer_id.into();
        match self.peers.get_mut(&peer_id) {
            Some(peer) => {
                peer.add_schedule(schedule);
                Ok(())
            }
            None => Err(PresenceDataError::PeerNotFound(peer_id)),
        }
    }

    /// ピアがあれば名前を更新、なければ新規追加する
    pub(crate) fn upsert_peer(&mut self, peer_id: String, new_name: String) {
        match self.peers.get_mut(&peer_id) {
            Some(peer) => {
                // 既存のPeerが存在する場合、名前を更新
                peer.name = new_name;
                tracing::info!("Updated peer: {:?}", peer);
            }
            None => {
                // 新しいPeerを追加
                let new_peer = Peer::new(peer_id.clone(), new_name);
                self.peers.insert(peer_id, new_peer.clone());
                tracing::info!("Added new peer");
            }
        }
    }

    /// ピアの予定を更新する
    pub(crate) fn update_schedule_for_peer(
        &mut self,
        peer_id: impl Into<String>,
        schedule_id: impl Into<String>,
        clone: Schedule,
    ) -> Result<(), PresenceDataError> {
        let peer_id = peer_id.into();
        let schedule_id = schedule_id.into();
        match self.peers.get_mut(&peer_id) {
            // ピアが存在する場合、スケジュールを更新
            Some(peer) => {
                match peer.get_schedule_mut(&schedule_id) {
                    Some(schedule) => {
                        // スケジュールが存在する場合、更新処理を実行
                        tracing::info!(
                            "Updating schedule {} for peer {}: {:?}",
                            schedule_id,
                            peer_id,
                            clone                    
                        );
                        schedule.update_from(&clone).map_err(|_| PresenceDataError::IdMismatch(
                            peer_id.clone(),
                            schedule_id.clone(),
                        ))
                    }
                    // スケジュールが存在しない場合、エラーを返す
                    None => Err(PresenceDataError::ScheduleNotFound(schedule_id))
                }
            }
            // ピアが存在しない場合、エラーを返す
            None => Err(PresenceDataError::PeerNotFound(peer_id)),
        }
    }
    
    pub(crate) fn get_peer(&self, peer_id: impl Into<String>) -> Result<&Peer, PresenceDataError> {
        let peer_id = peer_id.into();
        self.peers.get(&peer_id).ok_or_else(|| PresenceDataError::PeerNotFound(peer_id))
    }
    
    pub(crate) fn from_doc(doc: &automerge::AutoCommit) -> Result<PresenceData, autosurgeon::HydrateError> {
        hydrate(doc)
    }
}

#[cfg(test)]
mod tests {
    use super::PresenceData;
    use crate::model::{AbsenceReason, Peer, Schedule};

    /// PresenceDataにピアを追加し、取得できることを確認するテスト
    #[test]
    fn test_add_and_get_peer() {
        let mut presence_data = PresenceData::new();
        let peer = Peer::new("peer1", "Alice");
        presence_data.add_peer(peer.clone());

        let retrieved = presence_data.peers.get("peer1");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().peer_id, "peer1");
        assert_eq!(retrieved.unwrap().name, "Alice");
    }

    /// PresenceDataにピアの予定を追加できることを確認するテスト
    #[test]
    fn test_add_schedule_to_peer() {
        let mut presence_data = PresenceData::new();
        let peer = Peer::new("peer1", "Alice");
        presence_data.add_peer(peer);

        let schedule = Schedule::new(
            "sched1",
            "peer1",
            AbsenceReason::Meeting,
            "2024-07-01",
            "10:00",
            "2024-07-01",
            "11:00",
            "Project discussion",
        );
        let _ = presence_data.add_schedule_to_peer("peer1", schedule.clone());

        let retrieved_peer = presence_data.peers.get("peer1").unwrap();
        let retrieved_schedule = retrieved_peer.get_schedule("sched1");
        assert!(retrieved_schedule.is_some());

        assert_eq!(retrieved_schedule.unwrap().schedule_id, "sched1");
        assert_eq!(retrieved_schedule.unwrap().peer_id, "peer1");
        assert_eq!(retrieved_schedule.unwrap().reason, AbsenceReason::Meeting);
        assert_eq!(retrieved_schedule.unwrap().start_date, "2024-07-01");
        assert_eq!(retrieved_schedule.unwrap().start_time, "10:00");
        assert_eq!(retrieved_schedule.unwrap().end_date, "2024-07-01");
        assert_eq!(retrieved_schedule.unwrap().end_time, "11:00");
        assert_eq!(retrieved_schedule.unwrap().remark, "Project discussion");
    }
}
