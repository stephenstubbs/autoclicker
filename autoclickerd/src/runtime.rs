use common::prelude::{Message, StatusResponse};
use std::sync::{Arc, Mutex};

#[derive(Default, Clone)]
pub struct RuntimeState {
	pub active: bool,
	pub kind: Option<&'static str>,
	pub amount: u64,
	pub done: u64,
	pub interval: u64,
	pub task: u64,
	pub keys_held: u64,
	pub error: Option<String>,
}

impl RuntimeState {
	pub fn status(&self) -> StatusResponse {
		return StatusResponse {
			active: self.active,
			kind: self.kind.map(str::to_string),
			amount: self.amount,
			done: self.done,
			interval: self.interval,
			remaining: if self.amount == 0 {
				None
			} else {
				Some(self.amount.saturating_sub(self.done))
			},
			task: self.task,
			keys_held: self.keys_held,
			error: self.error.clone(),
		};
	}
}

pub type SharedState = Arc<Mutex<RuntimeState>>;

pub struct Envelope {
	pub message: Message,
	pub task: Option<u64>,
}
