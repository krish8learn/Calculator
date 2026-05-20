use protos::calculator_server::{Calculator, CalculatorServer};
use protos::{AddRequest, AddResponse};
use tonic::transport::Server;

mod protos {
    tonic::include_proto!("calculator");
}

#[derive(Debug, Default)]
struct CalculatorService;

#[tonic::async_trait]
impl Calculator for CalculatorService {
    async fn add(&self, request: tonic::Request<AddRequest>) -> Result<tonic::Response<AddResponse>, tonic::Status> {
        let req = request.into_inner();
        let result = req.a + req.b;
        Ok(tonic::Response::new(AddResponse { result }))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Starting gRPC server on [::1]:50051");
    let addr = "[::1]:50051".parse()?;
    let calculator_service = CalculatorService::default();
    Server::builder()
        .add_service(CalculatorServer::new(calculator_service))
        .serve(addr)
        .await?;
    Ok(())
}    
