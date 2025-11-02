use autosurgeon::{Hydrate, Reconcile};
use std::collections::HashMap;

use super::Schedule;

/// ピア一人分の情報
#[derive(Debug, Clone, Reconcile, Hydrate)]
pub struct Peer {
    /// ピアID
    pub peer_id: String,
    /// 名前
    pub name: String,
    /// 予定情報(キー: 予定ID, 値: 予定)
    pub schedules: HashMap<String, Schedule>, // key = schedule_id
}

impl Peer {
    pub fn new(peer_id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            peer_id: peer_id.into(),
            name: name.into(),
            schedules: HashMap::new(),
        }
    }

    pub fn add_schedule(&mut self, schedule: Schedule) {
        self.schedules
            .insert(schedule.schedule_id.clone(), schedule);
    }

    pub fn get_schedule(&self, schedule_id: &str) -> Option<&Schedule> {
        self.schedules.get(schedule_id)
    }

    pub fn get_schedule_mut(&mut self, schedule_id: &str) -> Option<&mut Schedule> {
        self.schedules.get_mut(schedule_id)
    }
}

#[cfg(test)]
mod tests {
    use super::Peer;
    use crate::model::{AbsenceReason, Schedule};

    /// ピアに予定を追加し、取得できることを確認するテスト
    #[test]
    fn test_peer_add_and_get_schedule() {
        let mut peer = Peer::new("peer1", "Alice");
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
        peer.add_schedule(schedule.clone());

        let retrieved = peer.get_schedule("sched1");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().peer_id, "peer1");
        assert_eq!(retrieved.unwrap().reason, AbsenceReason::Meeting);
        assert_eq!(retrieved.unwrap().start_date, "2024-07-01");
        assert_eq!(retrieved.unwrap().start_time, "10:00");
        assert_eq!(retrieved.unwrap().end_date, "2024-07-01");
        assert_eq!(retrieved.unwrap().end_time, "11:00");
        assert_eq!(retrieved.unwrap().remark, "Project discussion");
    }
}
