// gateway/shard_manager.rs

use futures::future::join_all;

use crate::client::Client;
use crate::gateway::gateway::Manager;

use super::gateway::PresenceUpdate;

pub struct ShardManager {
    pub total_shards: usize,
    pub token: String,
    pub client: Client,
}

impl ShardManager {
    pub fn new(token: String, total_shards: usize, client: Client) -> Self {
        Self {
            total_shards,
            token,
            client,
        }
    }

    pub async fn start(&self, intents: Option<i32>, presense: Option<PresenceUpdate>) {
        let mut shard_tasks = Vec::new();

        for shard_id in 0..self.total_shards {
            let token = self.token.clone();
            let intents: i32 = match intents {
                Some(int) => int,
                None => {
                    log::warn!("No intents provided using default");
                    1
                }
            };
            let presence = presense.clone(); // Initialize with your desired presence if any
            let client = self.client.clone();

            // Spawn each shard as a separate task
            let shard_task = async move {
                let mut shard_manager =
                    Manager::new(token, intents, shard_id, self.total_shards).await;
                shard_manager.set_client(client);
                shard_manager.run(presence).await;
            };

            shard_tasks.push(shard_task);
        }

        // Await all shard tasks
        join_all(shard_tasks).await;
    }
}
