use aws_config::{BehaviorVersion, load_defaults};
use aws_sdk_bedrockruntime::{
    Client,
    types::{ContentBlock, ConversationRole, Message},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_defaults(BehaviorVersion::latest()).await;
    let message = Message::builder()
        .role(ConversationRole::User)
        .content(ContentBlock::Text("What is my last question ?".to_string()))
        .build()
        .expect("Can't create the message");

    let client = Client::new(&config)
        .converse()
        .messages(message)
        .system(aws_sdk_bedrockruntime::types::SystemContentBlock::Text(
            "Don't be verbose".to_string(),
        ))
        .model_id("qwen.qwen3-32b-v1:0")
        .send()
        .await?;

    let output = client.output.expect("Can't extract response");

    let message = output.as_message().expect("Can't extract response");

    println!("{:?}", message.content()[0]);
    Ok(())
}
