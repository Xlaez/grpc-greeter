use proto::greeter::{greeter_client::GreeterClient, HelloRequest};
use tonic::transport::Channel;

#[tokio::main]
async fn main() ->  Result<(), Box<dyn std::error::Error>>{
    let channel = Channel::from_static("http://[::1]:5001").connect().await?;
    let mut client = GreeterClient::new(channel);

    let request = tonic::Request::new(HelloRequest {
        name: "Hello gRPC Server!".into(),
    });

    let response = client.say_hello(request).await?;

    println!("RESPONSE={:?}", response.into_inner().message);

    Ok(())
}