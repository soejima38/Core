use std::string;

use autosurgeon::hydrate;

use crate::model::{Peer, PresenceData, PresenceDataError, Schedule, peer};

#[derive(Debug, PartialEq)]
pub enum PresenceStoreError {
    PeerNotFound(String),
    ScheduleNotFound(String),
    IdMismatch(String, String),
}

/// 所在情報を管理する構造体
/// 情報の追加や更新のためのメソッドを提供する
#[derive(Default)]
pub struct PresenceStore {
    data: PresenceData,
}

impl PresenceStore {
    pub fn new(data: PresenceData) -> Self {
        Self { data }
    }

    pub fn data(&self) -> &PresenceData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut PresenceData {
        &mut self.data
    }

    // ---- 業務ロジックの例 ----
    pub fn add_schedule(
        &mut self,
        peer_id: impl Into<String>,
        schedule: Schedule,
    ) -> Result<(), PresenceStoreError> {
        // 指定peerにscheduleを追加
        self.data
            .add_schedule_to_peer(peer_id.into(), schedule)
            .map_err(|e| match e {
                PresenceDataError::PeerNotFound(id) => PresenceStoreError::PeerNotFound(id),
                PresenceDataError::ScheduleNotFound(id) => PresenceStoreError::ScheduleNotFound(id),
                PresenceDataError::IdMismatch(a, b) => PresenceStoreError::IdMismatch(a, b),
            })
    }

    pub fn upsert_peer(&mut self, peer_id: impl Into<String>, new_name: impl Into<String>) {
        self.data.upsert_peer(peer_id.into(), new_name.into());
    }

    fn update_schedule(
        &mut self,
        peer_id: impl Into<String>,
        schedule_id: impl Into<String>,
        clone: Schedule,
    ) -> Result<(), PresenceStoreError> {
        // スケジュールを更新するロジックを実装
        self.data
            .update_schedule_for_peer(peer_id, schedule_id, clone)
            .map_err(|e| match e {
                PresenceDataError::PeerNotFound(id) => PresenceStoreError::PeerNotFound(id),
                PresenceDataError::ScheduleNotFound(id) => PresenceStoreError::ScheduleNotFound(id),
                PresenceDataError::IdMismatch(a, b) => PresenceStoreError::IdMismatch(a, b),
            })
    }

    pub(crate) fn get_peer(&self, peer_id: impl Into<String>) -> Result<&Peer, PresenceStoreError> {
        let peer_id = peer_id.into();
        self.data
            .get_peer(peer_id.clone())
            .map_err(|_| PresenceStoreError::PeerNotFound(peer_id))
    }

    pub(crate) fn from_doc(
        doc: &automerge::AutoCommit,
    ) -> Result<PresenceStore, autosurgeon::HydrateError> {
        PresenceData::from_doc(doc).map(|data| PresenceStore::new(data))
    }
}

#[cfg(test)]
mod tests {
    use super::{Peer, PresenceStore, PresenceStoreError, Schedule};
    use crate::model::AbsenceReason;

    #[test]
    fn test_upsert_peer_creation() {
        let mut store: PresenceStore = PresenceStore::default();
        store.upsert_peer("peer1", "Alice");

        let peer: Option<&mut Peer> = store.data.get_peer_mut("peer1");
        assert!(peer.is_some());
        assert_eq!(peer.as_ref().unwrap().peer_id, "peer1");
        assert_eq!(peer.as_ref().unwrap().name, "Alice");
    }

    #[test]
    fn test_upsert_peer_update_name() {
        let mut store: PresenceStore = PresenceStore::default();
        store.upsert_peer("peer1", "Alice");
        store.upsert_peer("peer1", "Bob"); // 名前を更新

        let peer: Option<&mut Peer> = store.data.get_peer_mut("peer1");
        assert!(peer.is_some());
        assert_eq!(peer.as_ref().unwrap().peer_id, "peer1");
        assert_eq!(peer.as_ref().unwrap().name, "Bob"); // 名前が更新されていることを確認
    }

    #[test]
    fn test_upsert_multiple_peers() {
        let mut store: PresenceStore = PresenceStore::default();
        store.upsert_peer("peer1", "Alice");
        store.upsert_peer("peer2", "Bob");
        {
            let peer1: Option<&mut Peer> = store.data.get_peer_mut("peer1");
            assert!(peer1.is_some());
            assert_eq!(peer1.as_ref().unwrap().name, "Alice");
        }
        {
            let peer2: Option<&mut Peer> = store.data.get_peer_mut("peer2");
            assert!(peer2.is_some());
            assert_eq!(peer2.as_ref().unwrap().name, "Bob");
        }
    }
    #[test]
    fn test_add_schedule_to_existing_peer() {
        let mut store: PresenceStore = PresenceStore::default();
        store.upsert_peer("peer1", "Alice");

        let schedule: Schedule = Schedule::new(
            "sched1",
            "peer1",
            AbsenceReason::Meeting,
            "2024-07-01",
            "10:00",
            "2024-07-01",
            "11:00",
            "Project discussion",
        );

        let result: Result<(), PresenceStoreError> = store.add_schedule("peer1", schedule.clone());
        assert!(result.is_ok());

        let peer: Option<&mut Peer> = store.data.get_peer_mut("peer1");
        assert!(peer.is_some());
        let retrieved_schedule = peer.unwrap().get_schedule("sched1");
        assert!(retrieved_schedule.is_some());
        assert_eq!(retrieved_schedule.unwrap().schedule_id, "sched1");
        assert_eq!(retrieved_schedule.unwrap().peer_id, "peer1");
        assert_eq!(retrieved_schedule.unwrap().reason, AbsenceReason::Meeting);
        assert_eq!(retrieved_schedule.unwrap().start_date, "2024-07-01");
        assert_eq!(retrieved_schedule.unwrap().start_time, "10:00");
        assert_eq!(retrieved_schedule.unwrap().end_date, "2024-07-01");
        assert_eq!(retrieved_schedule.unwrap().end_time, "11:00");
    }

    #[test]
    fn test_add_schedule_to_nonexistent_peer() {
        let mut store: PresenceStore = PresenceStore::default();

        let schedule: Schedule = Schedule::new(
            "sched1",
            "peer1",
            AbsenceReason::Meeting,
            "2024-07-01",
            "10:00",
            "2024-07-01",
            "11:00",
            "Project discussion",
        );

        // 存在しないピアに予定を追加しようとする
        let result: Result<(), PresenceStoreError> = store.add_schedule("peer1", schedule.clone());
        assert!(result.is_err());
        match result {
            Err(PresenceStoreError::PeerNotFound(peer_id)) => {
                assert_eq!(peer_id, "peer1");
            }
            _ => panic!("Expected PeerNotFound error"),
        }

        // ピアが存在しないため、予定は追加されないことを確認
        let peer: Option<&mut Peer> = store.data.get_peer_mut("peer1");
        assert!(peer.is_none());
    }

    /// update_scheduleのテスト
    /// 予定の更新が正しく行われるかを確認する
    /// - ピアが存在しない場合、エラーが返されること
    /// - スケジュールが存在しない場合、エラーが返されること
    /// - スケジュールの更新が成功すること
    /// - 更新後のスケジュールの内容が正しいこと
    #[test]
    fn test_update_schedule() {
        let mut store: PresenceStore = PresenceStore::default();

        let base_schedule: Schedule = Schedule::new(
            "sched1",
            "peer1",
            AbsenceReason::Meeting,
            "2024-07-01",
            "10:00",
            "2024-07-01",
            "11:00",
            "Project discussion",
        );

        let schedule: Schedule = Schedule::new(
            "sched1",
            "peer1",
            AbsenceReason::OutOfOffice,
            "2024-08-01",
            "10:00",
            "2024-08-01",
            "15:00",
            "Annual leave",
        );
        // ピアが存在しないため、予定の更新は失敗することを確認
        let result = store.update_schedule("peer1", "sched1", schedule.clone());
        assert_eq!(
            result.unwrap_err(),
            PresenceStoreError::PeerNotFound("peer1".to_string())
        );

        // ピアを追加
        store.upsert_peer("peer1", "new_name");

        // スケジュールが存在しないため、更新は失敗することを確認
        let result = store.update_schedule("peer1", "sched1", base_schedule.clone());
        assert_eq!(
            result.unwrap_err(),
            PresenceStoreError::ScheduleNotFound("sched1".to_string())
        );

        // スケジュールを追加
        let _ = store.add_schedule("peer1", base_schedule.clone());

        // スケジュールの更新が成功することを確認
        let result = store.update_schedule("peer1", "sched1", schedule.clone());
        assert!(result.is_ok());

        // 更新後のスケジュールの内容が正しいことを確認
        let peer: Option<&mut Peer> = store.data.get_peer_mut("peer1");
        let updated_schedule = peer.unwrap().get_schedule("sched1").unwrap();
        assert_eq!(updated_schedule.schedule_id, "sched1");
        assert_eq!(updated_schedule.peer_id, "peer1");
        assert_eq!(updated_schedule.reason, AbsenceReason::OutOfOffice);
        assert_eq!(updated_schedule.start_date, "2024-08-01");
        assert_eq!(updated_schedule.start_time, "10:00");
        assert_eq!(updated_schedule.end_date, "2024-08-01");
        assert_eq!(updated_schedule.end_time, "15:00");
        assert_eq!(updated_schedule.remark, "Annual leave");
    }
}
