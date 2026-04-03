use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use tracing::debug;

#[allow(dead_code)]
pub struct MqttMessage {
    pub topic: String,
    pub payload: String,
}

pub struct MqttClient {
    client: AsyncClient,
    eventloop: rumqttc::EventLoop,
}

impl MqttClient {
    pub async fn connect(robot_id: &str, broker_url: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let url = url::Url::parse(broker_url).unwrap_or_else(|_| {
            url::Url::parse("mqtt://localhost:1883").unwrap()
        });

        let host = url.host_str().unwrap_or("localhost");
        let port = url.port().unwrap_or(1883);

        let mut opts = MqttOptions::new(robot_id, host, port);
        opts.set_keep_alive(std::time::Duration::from_secs(30));
        opts.set_clean_session(true);

        let (client, eventloop) = AsyncClient::new(opts, 64);

        Ok(Self { client, eventloop })
    }

    pub async fn subscribe(&self, topic: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.client.subscribe(topic, QoS::AtLeastOnce).await?;
        Ok(())
    }

    pub async fn publish(&self, topic: &str, payload: &str) -> Result<(), Box<dyn std::error::Error>> {
        self.client
            .publish(topic, QoS::AtLeastOnce, false, payload.as_bytes())
            .await?;
        Ok(())
    }

    pub async fn poll(&mut self) -> Result<Option<MqttMessage>, Box<dyn std::error::Error>> {
        let event = self.eventloop.poll().await?;
        match event {
            Event::Incoming(Packet::Publish(p)) => {
                let payload = String::from_utf8_lossy(&p.payload).to_string();
                debug!(topic = %p.topic, "Received message");
                Ok(Some(MqttMessage {
                    topic: p.topic.to_string(),
                    payload,
                }))
            }
            _ => Ok(None),
        }
    }
}
