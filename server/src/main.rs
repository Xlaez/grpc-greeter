use proto::greeter::{HelloReply, HelloRequest, greeter_server::{self, Greeter}};
use tonic::{transport::Server, Request, Response, Status};


#[derive(Debug, Default)]
pub struct  MyGreeter{}

#[tonic::async_trait]
impl Greeter for MyGreeter {
    async fn say_hello(&self, request: Request<HelloRequest>,)-> Result<Response<HelloReply>, Status>{
        println!("Got a request from {:?}", request.remote_addr());

        let reply = HelloReply{
            message: format!("Hello {}!", request.into_inner().name),
        };
        Ok(Response::new(reply))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:5001".parse()?;
    let greeter = MyGreeter::default();

    println!("Greeter server listening on {}", addr);

    Server::builder()
        .add_service(greeter_server::GreeterServer::new(greeter)).serve(addr).await?;

    Ok(())
}
