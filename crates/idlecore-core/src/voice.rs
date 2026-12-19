use std::time::{SystemTime, UNIX_EPOCH};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct VoiceChannel {
    pub hex_id: u64,
    pub players: Vec<String>,
    pub created_at: u64,
    pub last_activity: u64,
    pub timeout_secs: u64,
}

impl VoiceChannel {
    pub fn new(hex_id: u64) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            hex_id,
            players: Vec::new(),
            created_at: now,
            last_activity: now,
            timeout_secs: 300,
        }
    }

    pub fn add_player(&mut self, wallet: &str, now: u64) -> bool {
        if !self.players.iter().any(|p| p == wallet) {
            self.players.push(wallet.to_string());
            self.last_activity = now;
            true
        } else {
            false
        }
    }

    pub fn remove_player(&mut self, wallet: &str) -> bool {
        let exists = self.players.iter().any(|p| p == wallet);
        self.players.retain(|p| p != wallet);
        exists
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn is_active(&self, now: u64) -> bool {
        now - self.last_activity < self.timeout_secs
    }

    pub fn is_expired(&self, now: u64) -> bool {
        !self.is_active(now) && self.player_count() == 0
    }

    pub fn member_addresses(&self) -> &[String] {
        &self.players
    }
}

#[derive(Debug, Default)]
pub struct VoiceChatManager {
    pub channels: HashMap<u64, VoiceChannel>,
    pub player_positions: HashMap<String, PlayerPosition>,
}

#[derive(Debug, Clone)]
pub struct PlayerPosition {
    pub hex_id: u64,
    pub online: bool,
}

impl VoiceChatManager {
    pub fn init_player(
        &mut self,
        wallet: &str,
        hex_id: u64,
        now: u64,
    ) -> bool {
        let was_online = {
            let existing = self.player_positions.get(wallet);
            existing.map_or(false, |p| p.online)
        };

        let existing = self.player_positions.entry(wallet.to_string()).or_insert_with(|| PlayerPosition { hex_id, online: true });
        existing.hex_id = hex_id;
        existing.online = true;

        if !was_online {
            return self.ensure_channel(wallet, now);
        }

        if self.hex_player_count(hex_id) > 0 {
            if let Some(channel) = self.channels.get_mut(&hex_id) {
                channel.add_player(wallet, now);
            }
        } else {
            self.ensure_channel(wallet, now);
        }
        true
    }

    fn ensure_channel(&mut self, wallet: &str, now: u64) -> bool {
        let player_addr = self.player_positions.get(wallet);
        if let Some(addr) = player_addr {
            if let Some(channel) = self.channels.get_mut(&addr.hex_id) {
                if channel.is_active(now) {
                    channel.add_player(wallet, now);
                    return true;
                }
            }

            let mut channel = VoiceChannel::new(addr.hex_id);
            channel.add_player(wallet, now);
            self.channels.insert(addr.hex_id, channel);
            true
        } else {
            false
        }
    }

    pub fn remove_player(&mut self, wallet: &str, _now: u64) -> bool {
        if let Some(pos) = self.player_positions.get_mut(wallet) {
            if !pos.online {
                return false;
            }
            pos.online = false;
            if let Some(channel) = self.channels.get_mut(&pos.hex_id) {
                channel.remove_player(wallet);
            }
            true
        } else {
            false
        }
    }

    pub fn process_move(
        &mut self,
        wallet: &str,
        from_hex: u64,
        to_hex: u64,
        now: u64,
    ) -> Vec<String> {
        let mut changed = Vec::new();

        if let Some(pos) = self.player_positions.get_mut(wallet) {
            if pos.hex_id == from_hex && pos.online {
                if let Some(old_channel) = self.channels.get_mut(&from_hex) {
                    if old_channel.remove_player(wallet) {
                        changed.push(format!("left_{}_{}", wallet, from_hex));
                    }
                }

                if let Some(ch) = self.channels.get_mut(&from_hex) {
                    if ch.is_expired(now) || ch.player_count() == 0 {
                        self.channels.remove(&from_hex);
                        changed.push(format!("destroyed_{}", from_hex));
                    }
                }
            }
        }

        if let Some(pos) = self.player_positions.get_mut(wallet) {
            pos.hex_id = to_hex;
            if pos.online {
                self.ensure_channel(wallet, now);
                changed.push(format!("joined_{}_{}", wallet, to_hex));
            }
        }

        changed
    }

    pub fn cleanup_expired(&mut self, now: u64) -> Vec<u64> {
        let mut removed = Vec::new();
        for hex_id in self.channels.keys().cloned() {
            let channel = self.channels.get(&hex_id);
            if let Some(ch) = channel {
                if ch.is_expired(now) || ch.player_count() == 0 {
                    removed.push(hex_id);
                }
            }
        }
        for &hex_id in &removed {
            self.channels.remove(&hex_id);
        }
        removed
    }

    pub fn hex_player_count(&self, hex_id: u64) -> usize {
        self.channels.get(&hex_id)
            .map(|c| c.player_count())
            .unwrap_or(0)
    }

    pub fn is_in_voice_chat(&self, wallet: &str, now: u64) -> bool {
        if let Some(pos) = self.player_positions.get(wallet) {
            if !pos.online {
                return false;
            }
            if let Some(channel) = self.channels.get(&pos.hex_id) {
                channel.is_active(now) && channel.member_addresses().contains(&wallet.to_string())
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn active_channels_sorted(&self, now: u64) -> Vec<&VoiceChannel> {
        let mut active = self
            .channels
            .values()
            .filter(|c| c.is_active(now))
            .collect::<Vec<_>>();
        active.sort_by(|a, b| b.player_count().cmp(&a.player_count()));
        active.into_iter().collect()
    }

    pub fn all_channels_sorted(&self) -> Vec<VoiceChannel> {
        let mut all = self.channels.values().cloned().collect::<Vec<_>>();
        all.sort_by(|a, b| b.player_count().cmp(&a.player_count()));
        all
    }

    pub fn reset(&mut self) {
        self.channels.clear();
        self.player_positions.clear();
    }
}

pub fn simulate_players(n: usize, seed_hex: u64) -> Vec<PlayerPosition> {
    let mut positions = Vec::with_capacity(n);
    for i in 0..n {
        let hex_id = (seed_hex << 32) | ((i as u64 + 1).wrapping_add(seed_hex));
        positions.push(PlayerPosition {
            hex_id,
            online: true,
        });
    }
    positions
}

pub fn build_manager_from_positions(positions: &[PlayerPosition]) -> VoiceChatManager {
    let mut manager = VoiceChatManager::default();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    for pos in positions {
        if pos.online {
            let addr = format!("p_{:08x}", pos.hex_id);
            if let Some(channel) = manager.channels.get_mut(&pos.hex_id) {
                channel.add_player(&addr, now);
            } else {
                let mut ch = VoiceChannel::new(pos.hex_id);
                ch.add_player(&addr, now);
                manager.channels.insert(pos.hex_id, ch);
            }
        }
    }

    for pos in positions {
        if pos.online {
            let addr = format!("player_{}", pos.hex_id % 100);
            manager.player_positions.insert(addr.clone(), pos.clone());
        }
    }

    manager
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voice_channel_lifecycle() {
        let mut mgr = VoiceChatManager::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        mgr.init_player("alice", 10, now);
        assert_eq!(mgr.channels.len(), 1);
        let ch = mgr.channels.get(&10).unwrap();
        assert!(ch.is_active(now));
        assert_eq!(ch.player_count(), 1);

        mgr.init_player("bob", 10, now);
        assert_eq!(mgr.channels.len(), 1);
        let ch = mgr.channels.get(&10).unwrap();
        assert!(ch.is_active(now));
        assert_eq!(ch.player_count(), 2);

        mgr.init_player("charlie", 20, now);
        assert_eq!(mgr.channels.len(), 2);

        let active = mgr.active_channels_sorted(now);
        assert_eq!(active.len(), 2);
        assert_eq!(active[0].player_count(), 2);
        assert_eq!(active[1].player_count(), 1);
    }

    #[test]
    fn voice_channel_expiration() {
        let mut mgr = VoiceChatManager::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        mgr.init_player("alice", 10, now);

        mgr.remove_player("alice", now);

        let expired_now = now + 3600;
        let ch = mgr.channels.get_mut(&10).unwrap();
        assert!(ch.is_expired(expired_now));

        mgr.cleanup_expired(expired_now);
        assert_eq!(mgr.channels.len(), 0);
    }

    #[test]
    fn player_move_updates_channels() {
        let mut mgr = VoiceChatManager::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        mgr.init_player("alice", 10, now);
        assert_eq!(mgr.hex_player_count(10), 1);
        assert_eq!(mgr.is_in_voice_chat("alice", now), true);

        let changed = mgr.process_move("alice", 10, 20, now);
        assert!(changed.iter().any(|c| c.contains("left")), "Expected left message, got: {:?}", changed);
        assert!(changed.iter().any(|c| c.contains("joined")), "Expected joined message, got: {:?}", changed);
        assert_eq!(mgr.hex_player_count(10), 0);
        assert_eq!(mgr.hex_player_count(20), 1);
        assert_eq!(mgr.is_in_voice_chat("alice", now), true);
    }

    #[test]
    fn voice_channel_max_players() {
        let mut mgr = VoiceChatManager::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        for i in 0..8 {
            let addr = format!("player_{}", i);
            mgr.init_player(&addr, 10, now);
        }

        assert_eq!(mgr.hex_player_count(10), 8);

        let added = mgr.ensure_channel("0xtest", now);
        let ch = mgr.channels.get_mut(&10).unwrap();
        assert_eq!(ch.player_count(), 8);
    }

    #[test]
    fn all_channels_sorted_by_player_count() {
        let mut mgr = VoiceChatManager::default();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        for i in 0..3 {
            mgr.init_player(&format!("a_{}", i), 10, now);
        }
        for i in 0..5 {
            mgr.init_player(&format!("b_{}", i), 20, now);
        }

        let sorted = mgr.all_channels_sorted();
        assert_eq!(sorted.len(), 2);
        assert_eq!(sorted[0].hex_id, 20);
        assert_eq!(sorted[1].hex_id, 10);
    }
}
