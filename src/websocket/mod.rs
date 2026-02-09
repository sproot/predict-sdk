//! WebSocket module for Predict.fun real-time data
//!
//! This module provides WebSocket connectivity for receiving real-time
//! orderbook updates and other market data from Predict.fun.
//!
//! # Example
//!
//! ```ignore
//! use predict_sdk::websocket::{PredictWebSocket, WsMessage};
//!
//! let ws = PredictWebSocket::new("wss://ws.predict.fun/ws".to_string());
//! let mut stream = ws.connect().await?;
//!
//! // Subscribe to a market's orderbook
//! ws.subscribe_orderbook(5614).await?;
//!
//! // Process incoming messages
//! while let Some(msg) = stream.next().await {
//!     match msg? {
//!         WsMessage::PushMessage(push) if push.is_orderbook() => {
//!             let orderbook = parse_orderbook_update(&push)?;
//!             println!("Orderbook update: {:?}", orderbook);
//!         }
//!         _ => {}
//!     }
//! }
//! ```

mod client;
mod types;

pub use client::{
    parse_asset_price_update, parse_orderbook_update, parse_wallet_event, PredictWebSocket,
    PredictWsStream,
};
pub use types::{
    AssetPriceData, OrderbookData, PriceLevel, PushMessage, RawWsMessage, RequestResponse, WsError,
    WsMessage, WsRequest,
};
