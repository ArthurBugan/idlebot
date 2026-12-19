use serde::{Deserialize, Serialize};
use crate::grid::TileCoord;

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageSequence {
    pub client_sequence: u64,
    pub server_sequence: u64,
}

impl MessageSequence {
    pub fn next_client(&self) -> Self {
        Self {
            client_sequence: self.client_sequence + 1,
            server_sequence: self.server_sequence,
        }
    }

    pub fn check_order(received: u64, expected: u64) -> bool {
        received == expected || received == expected + 1
    }
}

impl Default for MessageSequence {
    fn default() -> Self {
        Self {
            client_sequence: 0,
            server_sequence: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum InputMessage {
    MoveInput {
        sequence: u64,
        target_hex: TileCoord,
    },
    PlantAction {
        sequence: u64,
        hex_id: u64,
        plant_type: u8,
    },
    HarvestAction {
        sequence: u64,
        hex_id: u64,
    },
    CleanAction {
        sequence: u64,
        hex_id: u64,
    },
    TeleportAction {
        sequence: u64,
        target_hex: TileCoord,
    },
    ListTemplateAction {
        sequence: u64,
        title: String,
        description: String,
        github_url: String,
        price_usdt: f64,
    },
    BuyListingAction {
        sequence: u64,
        listing_id: u64,
    },
    EquipVehicleAction {
        sequence: u64,
        vehicle_type: u8,
    },
    EquipCosmeticAction {
        sequence: u64,
        category: u8,
        index: usize,
    },
    VoiceJoinAction {
        sequence: u64,
        hex_id: u64,
    },
    VoiceLeaveAction {
        sequence: u64,
    },
    Heartbeat {
        sequence: u64,
    },
}

impl InputMessage {
    pub fn sequence(&self) -> u64 {
        match self {
            InputMessage::MoveInput { sequence, .. } => *sequence,
            InputMessage::PlantAction { sequence, .. } => *sequence,
            InputMessage::HarvestAction { sequence, .. } => *sequence,
            InputMessage::CleanAction { sequence, .. } => *sequence,
            InputMessage::TeleportAction { sequence, .. } => *sequence,
            InputMessage::ListTemplateAction { sequence, .. } => *sequence,
            InputMessage::BuyListingAction { sequence, .. } => *sequence,
            InputMessage::EquipVehicleAction { sequence, .. } => *sequence,
            InputMessage::EquipCosmeticAction { sequence, .. } => *sequence,
            InputMessage::VoiceJoinAction { sequence, .. } => *sequence,
            InputMessage::VoiceLeaveAction { sequence, .. } => *sequence,
            InputMessage::Heartbeat { sequence, .. } => *sequence,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionResult {
    MoveConfirmed {
        sequence: u64,
        new_hex: TileCoord,
    },
    PlantResult {
        sequence: u64,
        success: bool,
        message: String,
        gold_change: i64,
        xp_change: i64,
    },
    HarvestResult {
        sequence: u64,
        success: bool,
        message: String,
        gold_change: i64,
        xp_change: i64,
    },
    CleanResult {
        sequence: u64,
        success: bool,
        message: String,
        gold_change: i64,
        xp_change: i64,
    },
    TeleportResult {
        sequence: u64,
        success: bool,
        message: String,
        cost: u64,
    },
    MarketResult {
        sequence: u64,
        success: bool,
        message: String,
        listing_id: Option<u64>,
    },
    VehicleResult {
        sequence: u64,
        success: bool,
        message: String,
    },
    CosmeticResult {
        sequence: u64,
        success: bool,
        message: String,
    },
    HeartbeatAck {
        sequence: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerEvent {
    PlayerJoined {
        player_address: String,
        hex_id: u64,
        position_x: f32,
        position_y: f32,
    },
    PlayerLeft {
        player_address: String,
    },
    PlayerPositionUpdate {
        player_address: String,
        hex_id: u64,
        position_x: f32,
        position_y: f32,
    },
    LevelUp {
        player_address: String,
        new_level: u32,
    },
    VoiceChannelCreated {
        hex_id: u64,
        player_count: u32,
    },
    VoiceChannelDestroyed {
        hex_id: u64,
    },
    VoiceParticipantJoined {
        hex_id: u64,
        player_address: String,
    },
    VoiceParticipantLeft {
        hex_id: u64,
        player_address: String,
    },
    ListingPublished {
        listing_id: u64,
        seller: String,
        title: String,
        price_usdt: f64,
    },
    ListingSold {
        listing_id: u64,
        buyer: String,
    },
    ListingExpired {
        listing_id: u64,
    },
    EcoPointsEarned {
        player_address: String,
        amount: u64,
    },
    HexEcoRatingUpdated {
        hex_id: u64,
        new_rating: u32,
    },
    IdleGainsClaimed {
        player_address: String,
        xp: u64,
        gold: u64,
    },
}

pub fn serialize_message(msg: &InputMessage) -> Result<Vec<u8>, String> {
    serde_json::to_vec(msg).map_err(|e| e.to_string())
}

pub fn deserialize_message(bytes: &[u8]) -> Result<InputMessage, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

pub fn serialize_action_result(result: &ActionResult) -> Result<Vec<u8>, String> {
    serde_json::to_vec(result).map_err(|e| e.to_string())
}

pub fn deserialize_action_result(bytes: &[u8]) -> Result<ActionResult, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

pub fn serialize_server_event(event: &ServerEvent) -> Result<Vec<u8>, String> {
    serde_json::to_vec(event).map_err(|e| e.to_string())
}

pub fn deserialize_server_event(bytes: &[u8]) -> Result<ServerEvent, String> {
    serde_json::from_slice(bytes).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_sequence_next() {
        let seq = MessageSequence { client_sequence: 5, server_sequence: 10 };
        let next = seq.next_client();
        assert_eq!(next.client_sequence, 6);
        assert_eq!(next.server_sequence, 10);
    }

    #[test]
    fn test_message_sequence_check_order() {
        assert!(MessageSequence::check_order(5, 5));
        assert!(MessageSequence::check_order(6, 5));
        assert!(!MessageSequence::check_order(7, 5));
        assert!(!MessageSequence::check_order(4, 5));
    }

    #[test]
    fn test_input_message_sequence() {
        let msg = InputMessage::Heartbeat { sequence: 42 };
        assert_eq!(msg.sequence(), 42);
    }

    #[test]
    fn test_serialize_deserialize_input_message() {
        let msg = InputMessage::Heartbeat { sequence: 1 };
        let bytes = serialize_message(&msg).unwrap();
        let decoded = deserialize_message(&bytes).unwrap();
        match decoded {
            InputMessage::Heartbeat { sequence } => assert_eq!(sequence, 1),
            _ => panic!("Expected Heartbeat"),
        }
    }

    #[test]
    fn test_serialize_deserialize_action_result() {
        let result = ActionResult::HeartbeatAck { sequence: 1 };
        let bytes = serialize_action_result(&result).unwrap();
        let decoded = deserialize_action_result(&bytes).unwrap();
        match decoded {
            ActionResult::HeartbeatAck { sequence } => assert_eq!(sequence, 1),
            _ => panic!("Expected HeartbeatAck"),
        }
    }

    #[test]
    fn test_serialize_deserialize_server_event() {
        let event = ServerEvent::EcoPointsEarned {
            player_address: "0x1".into(),
            amount: 10,
        };
        let bytes = serialize_server_event(&event).unwrap();
        let decoded = deserialize_server_event(&bytes).unwrap();
        match decoded {
            ServerEvent::EcoPointsEarned { amount, .. } => assert_eq!(amount, 10),
            _ => panic!("Expected EcoPointsEarned"),
        }
    }

    #[test]
    fn test_protocol_version() {
        assert_eq!(PROTOCOL_VERSION, 1);
    }
}
