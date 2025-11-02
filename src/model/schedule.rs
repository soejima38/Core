use autosurgeon::{Hydrate, Reconcile};
use std::fmt::Error;

pub(super) enum ScheduleError 
{
    /// スケジュールID不一致エラー(予期したID, 実際のID)
    IdMismatch(String, String), 
}

#[derive(Debug, Clone, Reconcile, Hydrate, PartialEq)]
pub enum AbsenceReason {
    /// 外出中
    OutOfOffice,
    /// 会議中
    Meeting,
    /// 在宅
    RemoteWork,
    /// 休暇
    Vacation,
}

/// 一件分の予定情報
#[derive(Debug, Clone, Reconcile, Hydrate)]
pub struct Schedule {
    /// 予定スケジュールのID
    pub schedule_id: String,
    /// ピアの持つID
    pub peer_id: String,

    /// 予定の理由
    pub reason: AbsenceReason,

    // 開始日 (例: 2025-11-01)
    pub start_date: String,
    // 開始時刻 (例: 09:30:00)
    pub start_time: String,

    // 終了日
    pub end_date: String,
    // 終了時刻
    pub end_time: String,
    // 備考
    pub remark: String,
}

impl Schedule {
    pub fn new(
        schedule_id: impl Into<String>,
        peer_id: impl Into<String>,
        reason: AbsenceReason,
        start_date: impl Into<String>,
        start_time: impl Into<String>,
        end_date: impl Into<String>,
        end_time: impl Into<String>,
        remark: impl Into<String>,
    ) -> Self {
        Self {
            schedule_id: schedule_id.into(),
            peer_id: peer_id.into(),
            reason,
            start_date: start_date.into(),
            start_time: start_time.into(),
            end_date: end_date.into(),
            end_time: end_time.into(),
            remark: remark.into(),
        }
    }

    pub fn validate(&self) -> Result<(), Error> {
        todo!("まだ作ってないよ");
    }
    
    /// スケジュール情報を別のスケジュール情報で更新する
    /// - @returns: 更新成功ならOk(()), スケジュールIDが不一致ならErr(ScheduleError::IdMismatch)
    pub(super) fn update_from(&mut self, clone: &Schedule) -> Result<(), ScheduleError> {
        if self.schedule_id != clone.schedule_id {
            return Err(ScheduleError::IdMismatch(
                self.schedule_id.clone(),
                clone.schedule_id.clone(),
            ));
        }
            self.peer_id = clone.peer_id.clone();
            self.reason = clone.reason.clone();
            self.start_date = clone.start_date.clone();
            self.start_time = clone.start_time.clone();
            self.end_date = clone.end_date.clone();
            self.end_time = clone.end_time.clone();
            self.remark = clone.remark.clone();
            Ok(())
    }
}
