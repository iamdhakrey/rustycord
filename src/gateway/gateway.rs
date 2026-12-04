use std::{
    process::exit,
    time::{Duration, Instant},
};

const GATEWAY_VERSION: i8 = 10;
const GATEWAY_BASE_URL: &str = "wss://gateway.discord.gg/";
/// The WebSocket connection to the Discord Gateway.
/// This will be used to interact with the Discord Gateway.
use crate::{
    client::Client,
    gateway::response::{DiscordOpCode, DiscordReceiveEvent, ReceiveEvent},
};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::from_str;
use tokio::net::TcpStream;

use tokio_tungstenite::{connect_async, tungstenite::Message, MaybeTlsStream, WebSocketStream};

#[derive(Debug, Deserialize, Serialize)]
pub enum WebSocketReceiveData {}

/// Identifies the client to the gateway.
/// <https://discord.com/developers/docs/topics/gateway-events#identify-identify-connection-properties>
#[derive(Debug, Serialize)]
pub struct IdentifyProperties {
    /// Your operating system.
    os: String,

    /// Your library name.
    browser: String,

    /// Your library name.
    device: String,
}

/// <https://discord.com/developers/docs/topics/gateway-events#activity-object-activity-types>
#[derive(Debug, Serialize, Clone)]
pub enum ActivityType {
    Game = 0,
    Streaming = 1,
    Listening = 2,
    Watching = 3,
    Custom = 4,
    Competing = 5,
}

/// The activity object that the user is doing.
/// <https://discord.com/developers/docs/topics/gateway-events#activity-object-activity-structure>
///
/// Note Bot users are only able to set name, state, type, and url.
#[derive(Debug, Serialize, Clone)]
pub struct Activity {
    /// The activity's name.
    pub name: String,

    /// Activity type.
    // #[serde(rename = "type")]
    pub r#type: u8,
    // Stream url, is validated when type is 1.
    pub url: Option<String>,

    // User's current party status
    pub state: Option<String>,
}

/// Sent by the client to indicate a presence or status update.
/// <https://discord.com/developers/docs/topics/gateway-events#update-presence>
#[derive(Debug, Serialize, Clone)]
pub struct PresenceUpdate {
    /// Unix time (in milliseconds) of when the client went idle, or null if the client is not idle.
    pub since: u128,

    /// Array of activity objects.
    pub activities: Vec<Activity>,

    /// The user's new status.
    pub status: String,

    /// Whether or not the client is afk.
    pub afk: bool,
}

/// The activity object that the user is doing.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum WebSocketMessageData {
    /// the heartbeat interval that the client should heartbeat to.
    /// <https://discord.com/developers/docs/topics/gateway-events#heartbeat/>
    Heartbeat(Option<i64>),

    /// Used to trigger the initial handshake with the gateway.
    /// <https://discord.com/developers/docs/topics/gateway-events#identify-identify-structure>
    Identify {
        /// authentication token
        token: String,
        /// Gateway Intents you wish to receive.
        intents: i32,

        /// The properties for the client.
        properties: IdentifyProperties,

        /// Whether this connection supports compression of packets.
        compress: bool,

        /// Value between 50 and 250, total number of members
        /// where the gateway will stop sending offline members
        /// in the guild member list.
        large_threshold: i32,

        /// Used for Guild Sharding.
        /// A list of two integers, [shard_id, num_shards].
        shard: Option<Vec<i32>>,

        /// Presence structure for initial presence information.
        presence: Option<PresenceUpdate>,
    },

    /// Sent by the client to resume a previously established gateway session.
    Resume {
        token: String,
        session_id: String,
        seq: i64,
    },

    /// Sent by the client to indicate a presence or status update.
    /// <https://discord.com/developers/docs/topics/gateway-events#update-presence>
    PresenceUpdate(PresenceUpdate),
}
//  "properties": {"$os": "linux", "$browser": "rustycord", "$device": "rustycord"};

#[derive(Debug, Serialize)]
pub struct WebSocketMessage {
    op: u8,
    d: WebSocketMessageData,
}

pub struct RustycordWebSocketResponse {}

pub struct DiscordWebSocket(WebSocketStream<MaybeTlsStream<TcpStream>>);

/// The WebSocket connection to the Discord Gateway.
/// This is the main struct that will be used to interact with the Discord Gateway.
/// It will be used to send and receive messages from the gateway.
/// It will also be used to handle the connection to the gateway.
/// The connection will be maintained by sending heartbeats to the gateway every 5 seconds.
/// The connection will be authenticated by sending an identify message to the gateway.
/// The connection will be reconnected if the gateway disconnects.
/// The connection will be resumed if the gateway disconnects.
///
/// # Methods
///
/// * `connect` - Connect to the Discord Gateway using the provided client
/// * `recv` - Receive message from the gateway in json format
/// * `send_json` - Send message to the gateway in json format
/// * `send_heartbeat` - Send heartbeat to the gateway every 5 seconds
/// * `send_identify` - Send identify message to the gateway to authenticate the client
/// * `presence_update` - Send presence update to the gateway
///
#[allow(dead_code)]
impl DiscordWebSocket {
    /// All gateway events in Discord are tagged with an opcode that denotes the payload type.
    /// Your connection to our gateway may also sometimes close. When it does, you will
    /// receive a close code that tells you what happened.
    /// Reference: https://discord.com/developers/docs/topics/opcodes-and-status-codes#gateway-gateway-opcodes
    ///
    /// An event was dispatched.
    /// Client Action: Receive only
    const DISPATCH: u8 = 0;

    /// Fired periodically by the client to keep the connection alive.
    /// Client Action: Send/Receive
    const HEARTBEAT: u8 = 1;

    /// Starts a new session during the initial handshake.
    /// Client Action: Send only
    const IDENTIFY: u8 = 2;

    /// Update the client's presence.
    /// Client Action: Send only
    const PRESENCE_UPDATE: u8 = 3;

    /// Used to join/leave or move between voice channels.
    /// Client Action: Send only
    const VOICE_STATE_UPDATE: u8 = 4;

    /// Resume a previous session that was disconnected.
    /// Client Action: Send only
    const RESUME: u8 = 6;

    /// You should attempt to reconnect and resume immediately.
    /// Client Action: Receive only
    const RECONNECT: u8 = 7;

    /// Request information about offline guild members in a large guild.
    /// Client Action: Send only
    const REQUEST_GUILD_MEMBERS: u8 = 8;

    /// The session has been invalidated. You should reconnect and identify/resume accordingly.
    /// Client Action: Receive only
    const INVALID_SESSION: u8 = 9;

    /// Sent immediately after connecting, contains the `heartbeat_interval` to use.
    /// Client Action: Receive only
    const HELLO: u8 = 10;

    /// Sent in response to receiving a heartbeat to acknowledge that it has been received.
    /// Client Action: Receive only
    const HEARTBEAT_ACK: u8 = 11;

    /// Connect to the Discord Gateway using the provided client
    ///
    /// # Arguments
    ///
    /// * `client` - the client to connect to the gateway
    pub(crate) async fn connect_with_url(
        shard_id: usize,
        gateway_url: &str,
    ) -> Result<Self, String> {
        match connect_async(gateway_url).await {
            Ok((ws_stream, _)) => {
                log::info!("🔌 {} -> Connected to The Discord", shard_id);
                Ok(Self(ws_stream))
            }
            Err(err) => Err(format!(
                "Shard {} failed to connect to Discord gateway: {}",
                shard_id, err
            )),
        }
    }

    pub(crate) async fn connect(shard_id: usize) -> Self {
        let gateway_url = format!("{}?v={}&encoding=json", GATEWAY_BASE_URL, GATEWAY_VERSION);
        match Self::connect_with_url(shard_id, &gateway_url).await {
            Ok(socket) => socket,
            Err(error) => {
                log::error!("Shard {} initial gateway failure: {}", shard_id, error);
                exit(2)
            }
        }
    }

    /// receive message from the gateway in json format
    pub async fn recv(&mut self) -> Result<(Option<ReceiveEvent>, bool), String> {
        log::trace!("🔄 Waiting for message from Discord gateway...");
        let message = match self.0.next().await {
            Some(Ok(message)) => message,
            Some(Err(err)) => return Err(format!("Gateway receive error: {}", err)),
            None => return Err("Gateway stream ended".to_string()),
        };
        let message = match message {
            Message::Text(text) => {
                log::trace!(
                    "📥 Received text message from gateway (length: {} chars)",
                    text.len()
                );
                text.to_string()
            }
            Message::Binary(data) => {
                log::debug!(
                    "📥 Received binary message from gateway (length: {} bytes)",
                    data.len()
                );
                String::from_utf8_lossy(&data).to_string()
            }
            Message::Close(close_frame) => {
                let code = close_frame
                    .as_ref()
                    .map(|frame| u16::from(frame.code))
                    .unwrap_or(1005);
                log::warn!("🔒 Received close frame from gateway: {:?}", close_frame);
                return Err(format!("Connection closed by Discord with code {}", code));
            }
            _ => {
                log::debug!("📥 Received non-text message from gateway");
                "".to_string()
            }
        };
        if message.is_empty() {
            return Err("🔴 -> Error receiving message".to_string());
        }

        log::trace!("🔍 Parsing gateway message...");
        let parsed = match from_str::<DiscordReceiveEvent>(message.as_str()) {
            Ok(parsed) => parsed,
            Err(error) => {
                return Err(format!("Failed to parse gateway payload: {}", error));
            }
        };
        let event_name = parsed
            .t
            .unwrap_or(crate::gateway::response::GatewayReceiveEventName::Unknown);
        let op = DiscordOpCode::from(parsed.op);

        log::debug!("📨 Gateway event: {:?} (op: {:?})", event_name, op);

        // change discord event to rustycord event
        let r_event = ReceiveEvent {
            t: event_name,
            s: parsed.s,
            op,
            d: parsed.d,
        };

        Ok((Some(r_event), true))
    }

    /// send message to the gateway in json format
    ///
    /// # Arguments
    ///
    /// * `message` - the message to send to the gateway
    ///
    /// # Example
    ///
    /// ```no_run
    /// use rustycord::gateway::gateway::WebSocketMessageData;
    ///
    /// // Example of creating message data for heartbeat
    /// let heartbeat_data = WebSocketMessageData::Heartbeat(Some(251));
    /// println!("Created heartbeat message data: {:?}", heartbeat_data);
    /// ```
    pub async fn send_json(&mut self, message: WebSocketMessage) -> bool {
        let message = Message::Text(serde_json::to_string(&message).unwrap().into());
        match self.0.send(message).await {
            Ok(_) => true,

            Err(err) => {
                log::error!("Error sending message {}", err);
                false
            }
        }
    }

    /// send heartbeat to the gateway using the last received gateway sequence
    pub async fn send_heartbeat(&mut self, last_sequence: Option<i64>) -> bool {
        log::debug!("💓 Sending heartbeat to Discord gateway");
        let heartbeat = WebSocketMessage {
            op: Self::HEARTBEAT,
            d: WebSocketMessageData::Heartbeat(last_sequence),
        };
        let result = self.send_json(heartbeat).await;
        if result {
            log::trace!("💓 Heartbeat sent successfully");
        } else {
            log::error!("💔 Failed to send heartbeat");
        }
        result
    }

    /// send identify message to the gateway to authenticate the client
    ///
    /// # Arguments
    ///
    /// * `token` - the token of the bot
    /// * `compress` - whether the connection supports compression of packets
    /// * `large_threshold` - Value between 50 and 250, total number of members
    ///   where the gateway will stop sending offline members in the guild member list (default 50)
    /// * `shard` - used for Guild Sharding. A list of two integers, [shard_id, num_shards].
    /// * `presence` - presence structure for initial presence information
    pub async fn send_identify(
        &mut self,
        token: String,
        intents: Option<i32>,
        compress: bool,
        large_threshold: Option<i32>,
        shard: Option<Vec<i32>>,
        presence: Option<PresenceUpdate>,
    ) {
        let int: i32 = match intents {
            Some(int) => {
                log::debug!("🎯 Using provided intents: {}", int);
                int
            }
            None => {
                log::warn!("No intents provided using default");
                1
            }
        };
        log::debug!("🎭 Setting up presence and activity...");
        let pre = presence.unwrap_or_else(|| PresenceUpdate {
            since: 0,
            activities: vec![Activity {
                name: "with Rust".to_string(),
                r#type: 0,
                url: Some("https://iamdhakrey.dev".to_string()),
                state: Some("Enjoying Rust".to_string()),
            }],
            status: "online".to_string(),
            afk: false,
        });
        let shr: Vec<i32> = shard.unwrap_or_else(|| vec![0, 1]);
        log::debug!("🗂️ Using shard configuration: {:?}", shr);
        let identify = WebSocketMessage {
            op: DiscordWebSocket::IDENTIFY,
            d: WebSocketMessageData::Identify {
                token: token.to_string(),
                intents: int,
                properties: IdentifyProperties {
                    os: "linux".to_string(),
                    browser: "rustycord".to_string(),
                    device: "rustycord".to_string(),
                },
                compress,
                large_threshold: large_threshold.unwrap_or(50),
                shard: Some(shr),
                presence: Some(pre),
            },
        };
        log::info!("🔑 -> Sending Identification Message");
        self.send_json(identify).await;
    }

    /// send presence update to the gateway
    ///
    /// # Arguments
    ///
    /// * `presence` - presence structure for initial presence information
    async fn presence_update(&mut self, presence: PresenceUpdate) {
        let activities: Vec<Activity> = presence.activities.clone();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let presence = WebSocketMessage {
            op: Self::PRESENCE_UPDATE,
            d: WebSocketMessageData::PresenceUpdate(PresenceUpdate {
                since: now,
                activities,
                status: "online".to_string(),
                afk: false,
            }),
        };

        self.send_json(presence).await;
    }

    async fn send_resume(&mut self, token: &str, session_id: &str, sequence: i64) -> bool {
        let resume = WebSocketMessage {
            op: Self::RESUME,
            d: WebSocketMessageData::Resume {
                token: token.to_string(),
                session_id: session_id.to_string(),
                seq: sequence,
            },
        };
        self.send_json(resume).await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionControl {
    Continue,
    Reconnect,
    Fatal,
}

pub struct Manager {
    pub ws: DiscordWebSocket,
    last_heartbeat: Option<Instant>,
    last_heartbeat_ack: Option<Instant>,
    heartbeat_interval: Option<u64>,

    pub token: String,
    pub intents: i32,
    shard_id: usize,
    pub total_shards: usize,
    pub client: Option<Client>,
    session_id: Option<String>,
    last_sequence: Option<i64>,
    resume_gateway_base: Option<String>,
}

impl Manager {
    pub async fn new(token: String, intents: i32, shard_id: usize, total_shards: usize) -> Self {
        let ws = DiscordWebSocket::connect(shard_id).await;
        let last_heartbeat = None;
        let last_heartbeat_ack = None;
        Self {
            ws,
            last_heartbeat,
            last_heartbeat_ack,
            heartbeat_interval: None,
            token,
            intents,
            shard_id,
            total_shards,
            client: None,
            session_id: None,
            last_sequence: None,
            resume_gateway_base: None,
        }
    }

    pub fn set_client(&mut self, client: Client) {
        self.client = Some(client);
    }

    /// Send a heartbeat when it is due using the milliseconds interval from the gateway.
    /// Returns `true` when a missed heartbeat acknowledgement makes the session stale.
    pub async fn handle_heartbeat(&mut self) -> bool {
        let Some(interval_ms) = self.heartbeat_interval else {
            return false;
        };
        let interval = Duration::from_millis(interval_ms);
        let now = Instant::now();

        if let Some(sent) = self.last_heartbeat {
            let acknowledged = self
                .last_heartbeat_ack
                .map(|acknowledged| acknowledged >= sent)
                .unwrap_or(false);
            if !acknowledged && sent.elapsed() >= interval {
                log::warn!(
                    "Shard {} did not receive a heartbeat acknowledgement within the gateway interval",
                    self.shard_id
                );
                return true;
            }
        }

        let due = self
            .last_heartbeat
            .map(|instant| instant.elapsed() >= interval)
            .unwrap_or(true);
        if due {
            log::trace!(
                "Shard {} sending heartbeat at sequence {:?}",
                self.shard_id,
                self.last_sequence
            );
            self.ws.send_heartbeat(self.last_sequence).await;
            self.last_heartbeat = Some(now);
        }
        false
    }

    pub async fn handle_event(&mut self) -> ConnectionControl {
        match self.ws.recv().await {
            Ok((Some(event), _)) => {
                log::debug!(
                    "Shard {} received event: {:?} op: {:?}",
                    self.shard_id,
                    event.t,
                    event.op
                );

                if let Some(sequence) = event.s {
                    self.last_sequence = Some(sequence);
                }

                match event.op {
                    DiscordOpCode::HeartbeatAck => {
                        self.last_heartbeat_ack = Some(Instant::now());
                        ConnectionControl::Continue
                    }
                    DiscordOpCode::Reconnect => {
                        log::info!(
                            "🔁 Shard {} received gateway reconnect request",
                            self.shard_id
                        );
                        ConnectionControl::Reconnect
                    }
                    DiscordOpCode::InvalidSession => {
                        let resumable = event
                            .d
                            .as_ref()
                            .and_then(|value| value.as_bool())
                            .unwrap_or(false);
                        log::warn!(
                            "🔁 Shard {} received invalid session (resumable: {})",
                            self.shard_id,
                            resumable
                        );
                        if resumable {
                            ConnectionControl::Reconnect
                        } else {
                            self.clear_session();
                            ConnectionControl::Reconnect
                        }
                    }
                    DiscordOpCode::Hello => {
                        if let Some(interval) = event
                            .d
                            .as_ref()
                            .and_then(|data| data.get("heartbeat_interval"))
                            .and_then(|interval| interval.as_u64())
                        {
                            self.heartbeat_interval = Some(interval);
                        }
                        ConnectionControl::Continue
                    }
                    DiscordOpCode::Dispatch => {
                        if event.t == crate::gateway::response::GatewayReceiveEventName::READY {
                            if let Some(data) = event.d.as_ref() {
                                self.session_id = data
                                    .get("session_id")
                                    .and_then(|value| value.as_str())
                                    .map(ToOwned::to_owned);
                                self.resume_gateway_base = data
                                    .get("resume_gateway_base")
                                    .and_then(|value| value.as_str())
                                    .map(ToOwned::to_owned);
                            }
                        }
                        if event.t == crate::gateway::response::GatewayReceiveEventName::RESUMED {
                            log::info!("✅ Shard {} resumed its gateway session", self.shard_id);
                        }
                        self.dispatch(event.clone()).await;
                        ConnectionControl::Continue
                    }
                    _ => {
                        self.dispatch(event.clone()).await;
                        ConnectionControl::Continue
                    }
                }
            }
            Ok((None, _)) => {
                log::warn!("Shard {} received None event", self.shard_id);
                ConnectionControl::Continue
            }
            Err(err) => {
                log::error!("Shard {} error receiving event: {:?}", self.shard_id, err);
                if ["4004", "4010", "4011", "4012", "4013"]
                    .iter()
                    .any(|code| err.contains(code))
                {
                    self.clear_session();
                }
                ConnectionControl::Reconnect
            }
        }
    }
    fn clear_session(&mut self) {
        self.session_id = None;
        self.last_sequence = None;
        self.resume_gateway_base = None;
    }

    fn can_resume(&self) -> bool {
        self.session_id.is_some() && self.last_sequence.is_some()
    }

    fn reconnect_delay(attempt: u64) -> Duration {
        let capped_attempt = attempt.min(6);
        let base_delay = Duration::from_millis(500 * 2_u64.pow(capped_attempt as u32))
            .min(Duration::from_secs(60));
        let jitter = Duration::from_millis(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.subsec_millis() as u64)
                .unwrap_or_default()
                % 500,
        );
        base_delay + jitter
    }

    fn gateway_connection_url(resume_gateway_base: Option<&str>) -> String {
        match resume_gateway_base {
            Some(gateway_base) => format!(
                "{}/?v={}&encoding=json",
                gateway_base.trim_end_matches('/'),
                GATEWAY_VERSION
            ),
            None => format!("{}?v={}&encoding=json", GATEWAY_BASE_URL, GATEWAY_VERSION),
        }
    }

    async fn reconnect_websocket(&mut self, attempt: u64) {
        let first_delay = Self::reconnect_delay(attempt);
        log::warn!(
            "🔁 Shard {} reconnecting in {:.3}s (attempt {})",
            self.shard_id,
            first_delay.as_secs_f64(),
            attempt
        );
        tokio::time::sleep(first_delay).await;

        let gateway_url = Self::gateway_connection_url(self.resume_gateway_base.as_deref());

        let mut connect_attempt = 0_u64;
        loop {
            match DiscordWebSocket::connect_with_url(self.shard_id, &gateway_url).await {
                Ok(socket) => {
                    self.ws = socket;
                    break;
                }
                Err(error) => {
                    connect_attempt += 1;
                    let retry_delay = Self::reconnect_delay(attempt + connect_attempt);
                    log::warn!(
                        "Shard {} reconnect attempt failed: {}. Retrying in {:.3}s",
                        self.shard_id,
                        error,
                        retry_delay.as_secs_f64()
                    );
                    tokio::time::sleep(retry_delay).await;
                }
            }
        }

        self.last_heartbeat = None;
        self.last_heartbeat_ack = None;
        self.heartbeat_interval = None;
    }

    /// Send an identify or resume payload, depending on stored gateway session state.
    async fn authenticate(&mut self, presence: Option<PresenceUpdate>) {
        if self.can_resume() {
            let (session_id, sequence) = match (self.session_id.clone(), self.last_sequence) {
                (Some(session_id), Some(sequence)) => (session_id, sequence),
                _ => return,
            };
            log::info!(
                "♻️ Shard {} resuming session {} at sequence {}",
                self.shard_id,
                session_id,
                sequence
            );
            self.ws
                .send_resume(&self.token, &session_id, sequence)
                .await;
        } else {
            self.send_identify(
                self.token.clone(),
                self.intents,
                false,
                Some(50),
                Some(vec![self.shard_id as i32, self.total_shards as i32]),
                presence,
            )
            .await;
        }
    }

    /// Run the shard until the task is cancelled, reconnecting and resuming when Discord asks.
    pub async fn run(&mut self, presence: Option<PresenceUpdate>) {
        self.authenticate(presence.clone()).await;
        let mut reconnect_attempt = 0_u64;

        loop {
            if self.handle_heartbeat().await {
                reconnect_attempt += 1;
                self.reconnect_websocket(reconnect_attempt).await;
                self.authenticate(presence.clone()).await;
                continue;
            }
            let control =
                match tokio::time::timeout(Duration::from_secs(5), self.handle_event()).await {
                    Ok(control) => control,
                    Err(_) => ConnectionControl::Continue,
                };

            match control {
                ConnectionControl::Continue => {
                    reconnect_attempt = 0;
                }
                ConnectionControl::Reconnect => {
                    reconnect_attempt += 1;
                    self.reconnect_websocket(reconnect_attempt).await;
                    self.authenticate(presence.clone()).await;
                }
                ConnectionControl::Fatal => {
                    log::error!("🔴 Shard {} received a fatal gateway state", self.shard_id);
                    return;
                }
            }
        }
    }

    /// Dispatch events to handlers
    async fn dispatch(&self, event: ReceiveEvent) {
        if let Some(client) = &self.client {
            if let Err(e) = client.event_dispatcher.dispatch_event(&event, client).await {
                log::error!("Error dispatching event: {:?}", e);
            }
        } else {
            log::warn!("No client available for event dispatching");
        }
    }

    // async fn event_handler(&self, event: ReceiveEvent) {
    //     log::debug!("Shard {} - Event {:?}", self.shard_id, event.t);
    //     if event.t == GatewayReceiveEventName::READY {
    //         self.ready().await;
    //     } else if event.t == GatewayReceiveEventName::MESSAGE_CREATE {
    //         self.message_create(event).await
    //     }
    // }

    // /// Handle READY event
    // async fn ready(&self) {
    //     log::info!("🟢 Shard {} is ready", self.shard_id);
    // }

    // /// Handle Message Create Event
    // async fn message_create(&self, event: ReceiveEvent) {
    //     if let Some(data) = event.d.clone() {
    //         log::debug!("Shard {} - Message Data: {:?}", self.shard_id, data);
    //         let message_result =
    //             serde_json::from_str::<ChannelMessage>(&serde_json::to_string(&data).unwrap());
    //         match message_result {
    //             Ok(message) => {
    //                 log::info!("Shard {} - 📩 Message: {:?}", self.shard_id, message);
    //             }
    //             Err(err) => log::error!("Shard {} - Error parsing message: {}", self.shard_id, err),
    //         }
    //     }
    // }
    /// Send identify message with shard information
    pub async fn send_identify(
        &mut self,
        token: String,
        intents: i32,
        compress: bool,
        large_threshold: Option<i32>,
        shard: Option<Vec<i32>>,
        presence: Option<PresenceUpdate>,
    ) {
        let identify = WebSocketMessage {
            op: DiscordWebSocket::IDENTIFY,
            d: WebSocketMessageData::Identify {
                token: token.to_string(),
                intents,
                properties: IdentifyProperties {
                    os: "linux".to_string(),
                    browser: "rustycord".to_string(),
                    device: "rustycord".to_string(),
                },
                compress,
                large_threshold: large_threshold.unwrap_or(50),
                shard,
                presence,
            },
        };
        log::info!(
            "🔑 Shard {} - Sending Identification Message",
            self.shard_id
        );
        self.ws.send_json(identify).await;
    }
}

#[cfg(test)]
mod tests {
    use super::{Manager, WebSocketMessage, WebSocketMessageData};

    #[test]
    fn resume_payload_preserves_session_and_sequence() {
        let payload = WebSocketMessage {
            op: 6,
            d: WebSocketMessageData::Resume {
                token: "session-auth".to_string(),
                session_id: "session-123".to_string(),
                seq: 456,
            },
        };
        let value = serde_json::to_value(payload).unwrap();
        assert_eq!(value["op"], 6);
        assert_eq!(value["d"]["session_id"], "session-123");
        assert_eq!(value["d"]["seq"], 456);
    }

    #[test]
    fn heartbeat_payload_supports_known_and_null_sequences() {
        let known = serde_json::to_value(WebSocketMessage {
            op: 1,
            d: WebSocketMessageData::Heartbeat(Some(42)),
        })
        .unwrap();
        assert_eq!(known["d"], 42);

        let unknown = serde_json::to_value(WebSocketMessage {
            op: 1,
            d: WebSocketMessageData::Heartbeat(None),
        })
        .unwrap();
        assert!(unknown["d"].is_null());
    }

    #[test]
    fn reconnect_adds_gateway_parameters_to_resume_urls() {
        assert_eq!(
            Manager::gateway_connection_url(Some("wss://gateway-us-east1-b.discord.gg/")),
            "wss://gateway-us-east1-b.discord.gg/?v=10&encoding=json"
        );
        assert_eq!(
            Manager::gateway_connection_url(None),
            "wss://gateway.discord.gg/?v=10&encoding=json"
        );
    }

    #[test]
    fn reconnect_delay_uses_backoff_within_jitter_bounds() {
        let first = Manager::reconnect_delay(0);
        assert!((500..1_000).contains(&first.as_millis()));

        let sixth = Manager::reconnect_delay(6);
        assert!((32_000..32_500).contains(&sixth.as_millis()));
    }
}
