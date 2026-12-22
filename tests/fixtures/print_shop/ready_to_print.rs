use crate::domain::Job;

pub fn ready_to_print(record: &Job) -> bool {
    record.approved && record.copies > 0
}
