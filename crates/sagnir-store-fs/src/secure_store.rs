#[cfg(not(unix))]
mod portable;
#[cfg(unix)]
mod unix;

#[cfg(not(unix))]
pub(super) use portable::SecureStore;
#[cfg(unix)]
pub(super) use unix::SecureStore;

#[cfg(test)]
impl SecureStore {
    pub(crate) fn open(path: &std::path::Path) -> std::io::Result<Self> {
        Self::open_for(path, crate::InitMode::Standard)
    }
}
