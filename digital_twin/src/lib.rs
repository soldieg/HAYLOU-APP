//! Isolated behavioral model. NOT B45 emulation, NOT BLE, NOT a real pairing system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile { Economy, Normal, Monitoring, FullAccess }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display { Unavailable, Off, On }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button { Crown, Lower, RotateLeft, RotateRight }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error { Offline, NoSession, NoAuthorization, InvalidDuration, InvalidBattery, InvalidProfile, TimeOverflow }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event { Connected, Disconnected, ProfileChanged(Profile), SessionExpired, Button(Button), Battery(u8), DisplayChanged(Display) }
/// Session IDs are virtual counters, not cryptographic credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Twin {
    now: u64, battery: u8, display: Display, profile: Profile,
    previous: Profile, connection: Option<u64>, next_session: u64,
    access_deadline: Option<u64>, events: Vec<Event>,
}
impl Default for Twin {
    fn default() -> Self {
        Self { now: 0, battery: 68, display: Display::Unavailable, profile: Profile::Normal,
            previous: Profile::Normal, connection: None, next_session: 1, access_deadline: None, events: Vec::new() }
    }
}
impl Twin {
    pub fn now(&self) -> u64 { self.now }
    pub fn battery(&self) -> u8 { self.battery }
    pub fn profile(&self) -> Profile { self.profile }
    pub fn display(&self) -> Display { self.display }
    pub fn session(&self) -> Option<u64> { self.connection }
    pub fn events(&self) -> &[Event] { &self.events }
    pub fn drain_events(&mut self) -> Vec<Event> { std::mem::take(&mut self.events) }
    fn exit_access(&mut self) {
        if self.access_deadline.take().is_some() {
            self.profile = self.previous;
            self.events.push(Event::ProfileChanged(self.profile));
        }
    }
    pub fn connect(&mut self) -> Result<u64, Error> {
        if self.battery == 0 { return Err(Error::Offline); }
        if let Some(id) = self.connection { return Ok(id); }
        let id = self.next_session;
        self.next_session = id.checked_add(1).ok_or(Error::TimeOverflow)?;
        self.connection = Some(id); self.events.push(Event::Connected); Ok(id)
    }
    pub fn disconnect(&mut self) {
        self.exit_access();
        if self.connection.take().is_some() { self.events.push(Event::Disconnected); }
    }
    pub fn set_profile(&mut self, profile: Profile) -> Result<(), Error> {
        if profile == Profile::FullAccess { return Err(Error::InvalidProfile); }
        if self.battery == 0 { return Err(Error::Offline); }
        self.exit_access(); self.profile = profile; self.events.push(Event::ProfileChanged(profile)); Ok(())
    }
    /// Explicit simulated authorization is scoped to this live session and a deadline.
    pub fn enter_full_access(&mut self, session: u64, authorized: bool, duration_secs: u64) -> Result<(), Error> {
        if self.connection.is_none() { return Err(Error::NoSession); }
        if self.connection != Some(session) || !authorized { return Err(Error::NoAuthorization); }
        if !(1..=3600).contains(&duration_secs) { return Err(Error::InvalidDuration); }
        let deadline = self.now.checked_add(duration_secs).ok_or(Error::TimeOverflow)?;
        if self.access_deadline.is_none() { self.previous = self.profile; }
        self.access_deadline = Some(deadline); self.profile = Profile::FullAccess;
        self.events.push(Event::ProfileChanged(self.profile)); Ok(())
    }
    pub fn end_full_access(&mut self) { self.exit_access(); }
    pub fn advance(&mut self, seconds: u64) -> Result<(), Error> {
        self.now = self.now.checked_add(seconds).ok_or(Error::TimeOverflow)?;
        if self.access_deadline.is_some_and(|deadline| self.now >= deadline) {
            self.exit_access(); self.events.push(Event::SessionExpired);
        }
        Ok(())
    }
    /// Battery is a manually injected synthetic state, not a calibrated discharge model.
    pub fn inject_battery(&mut self, percent: u8) -> Result<(), Error> {
        if percent > 100 { return Err(Error::InvalidBattery); }
        self.battery = percent; self.events.push(Event::Battery(percent));
        if percent == 0 { self.disconnect(); }
        Ok(())
    }
    pub fn inject_display(&mut self, display: Display) {
        self.display = display; self.events.push(Event::DisplayChanged(display));
    }
    pub fn press(&mut self, button: Button) -> Result<(), Error> {
        if self.battery == 0 { return Err(Error::Offline); }
        self.events.push(Event::Button(button)); Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn headless_connects() { let mut t=Twin::default(); assert_eq!(t.display(),Display::Unavailable); assert!(t.connect().is_ok()); }
    #[test] fn no_session_denied() { assert_eq!(Twin::default().enter_full_access(1,true,60),Err(Error::NoSession)); }
    #[test] fn unauthorized_denied() { let mut t=Twin::default(); let id=t.connect().unwrap(); assert_eq!(t.enter_full_access(id,false,60),Err(Error::NoAuthorization)); assert_eq!(t.profile(),Profile::Normal); }
    #[test] fn expired_access_restores_profile() { let mut t=Twin::default(); t.set_profile(Profile::Economy).unwrap(); let id=t.connect().unwrap(); t.enter_full_access(id,true,60).unwrap(); t.advance(59).unwrap(); assert_eq!(t.profile(),Profile::FullAccess); t.advance(1).unwrap(); assert_eq!(t.profile(),Profile::Economy); assert!(t.events().contains(&Event::SessionExpired)); }
    #[test] fn disconnect_revokes_old_session() { let mut t=Twin::default(); let old=t.connect().unwrap(); t.enter_full_access(old,true,60).unwrap(); t.disconnect(); assert_eq!(t.profile(),Profile::Normal); let new=t.connect().unwrap(); assert_ne!(new,old); assert_eq!(t.enter_full_access(old,true,60),Err(Error::NoAuthorization)); }
    #[test] fn duration_limits() { let mut t=Twin::default(); let id=t.connect().unwrap(); for d in [0,3601] { assert_eq!(t.enter_full_access(id,true,d),Err(Error::InvalidDuration)); } }
    #[test] fn direct_full_access_denied() { assert_eq!(Twin::default().set_profile(Profile::FullAccess),Err(Error::InvalidProfile)); }
    #[test] fn zero_battery_disconnects() { let mut t=Twin::default(); let id=t.connect().unwrap(); t.enter_full_access(id,true,120).unwrap(); t.inject_battery(0).unwrap(); assert_eq!(t.session(),None); assert_eq!(t.profile(),Profile::Normal); assert_eq!(t.connect(),Err(Error::Offline)); assert_eq!(t.press(Button::Crown),Err(Error::Offline)); t.inject_battery(1).unwrap(); assert!(t.connect().is_ok()); }
    #[test] fn invalid_battery_preserves_state() { let mut t=Twin::default(); assert_eq!(t.inject_battery(101),Err(Error::InvalidBattery)); assert_eq!(t.battery(),68); }
    #[test] fn physical_events_are_synthetic_only() { let mut t=Twin::default(); t.press(Button::Crown).unwrap(); t.press(Button::RotateRight).unwrap(); assert_eq!(t.drain_events(),vec![Event::Button(Button::Crown),Event::Button(Button::RotateRight)]); assert!(t.events().is_empty()); }
    #[test] fn deadline_overflow_fails_without_access() { let mut t=Twin::default(); let id=t.connect().unwrap(); t.advance(u64::MAX).unwrap(); assert_eq!(t.enter_full_access(id,true,1),Err(Error::TimeOverflow)); assert_eq!(t.profile(),Profile::Normal); assert_eq!(t.advance(1),Err(Error::TimeOverflow)); }
    #[test] fn cloned_state_is_independent() { let t=Twin::default(); let mut s=t.clone(); s.inject_display(Display::On); s.inject_battery(10).unwrap(); assert_eq!(t.display(),Display::Unavailable); assert_eq!(t.battery(),68); }
    #[test] fn renewal_preserves_original_profile() { let mut t=Twin::default(); t.set_profile(Profile::Monitoring).unwrap(); let id=t.connect().unwrap(); t.enter_full_access(id,true,30).unwrap(); t.advance(10).unwrap(); t.enter_full_access(id,true,30).unwrap(); t.advance(30).unwrap(); assert_eq!(t.profile(),Profile::Monitoring); }
}
