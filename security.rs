/// Capability flags default to deny. This is policy state, not an OS sandbox.
#[derive(Clone,Debug,Default)]
pub struct Permissions {
    pub network_read:bool,pub filesystem_read:bool,pub filesystem_write:bool,
    pub command_execution:bool,pub security_testing:bool,
}
impl Permissions {
    pub fn deny_all()->Self{Self::default()}
    pub fn may_access_network(&self)->bool{self.network_read}
    pub fn may_write_files(&self)->bool{self.filesystem_write}
    pub fn may_execute_commands(&self)->bool{self.command_execution}
}
