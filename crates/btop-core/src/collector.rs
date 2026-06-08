use crate::types::SystemSnapshot;
use crate::error::CollectorError;

pub trait SystemCollector: Send + Sync {
    fn collect(&self) -> Result<SystemSnapshot, CollectorError>;
    fn name(&self) -> &str;
    fn has_battery(&self) -> bool { false }
    fn has_gpu(&self) -> bool { false }
}
