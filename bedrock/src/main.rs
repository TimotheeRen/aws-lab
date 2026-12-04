use aws_config::{BehaviorVersion, load_defaults};
use aws_sdk_bedrockruntime::Client;
use aws_smithy_types::Blob;
use serde_json::{from_slice, json, to_vec};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_defaults(BehaviorVersion::latest()).await;

    let body = json!({
        "messages": [{
            "role": "user",
            "content": [
                {
                    "text": "Hello"
                },
            ]
        }],
        "inferenceConfig": {
            "maxTokens": 1024
        }
    });

    let client = Client::new(&config)
        .invoke_model()
        .body(Blob::new(to_vec(&body)?))
        .model_id("amazon.nova-lite-v1:0")
        .send()
        .await?;

    let output: serde_json::Value = from_slice(client.body().as_ref())?;
    let text = output
        .get("output")
        .and_then(|v| v.get("message"))
        .and_then(|v| v.get("content"))
        .and_then(|v| v.get(0))
        .and_then(|v| v.get("text"))
        .unwrap();

    println!("{:?}", text);
    Ok(())
}
