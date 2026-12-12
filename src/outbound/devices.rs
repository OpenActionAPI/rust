use super::{OutboundEventManager, PayloadEvent};

use crate::OpenActionResult as Result;

use serde::Serialize;

fn is_zero(value: &u8) -> bool {
	*value == 0
}

#[non_exhaustive]
#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
pub struct DeviceRegistration {
	pub id: String,
	pub name: String,
	pub rows: u8,
	pub columns: u8,
	pub encoders: u8,
	#[serde(skip_serializing_if = "is_zero")]
	pub touchpoints: u8,
	#[serde(skip_serializing_if = "is_zero")]
	pub infobars: u8,
	pub r#type: u8,
}

impl DeviceRegistration {
	pub fn new(id: String, name: String, rows: u8, columns: u8, encoders: u8, r#type: u8) -> Self {
		Self {
			id,
			name,
			rows,
			columns,
			encoders,
			touchpoints: 0,
			infobars: 0,
			r#type,
		}
	}

	pub fn with_touchpoints(mut self, touchpoints: u8) -> Self {
		self.touchpoints = touchpoints;
		self
	}

	pub fn with_infobars(mut self, infobars: u8) -> Self {
		self.infobars = infobars;
		self
	}
}

#[derive(Serialize)]
pub struct PressPayload {
	pub device: String,
	pub position: u8,
}

#[derive(Serialize)]
pub struct TicksPayload {
	pub device: String,
	pub position: u8,
	pub ticks: i16,
}

#[derive(Serialize)]
pub struct TouchscreenPressPayload {
	pub device: String,
	pub position: u8,
	pub x: u16,
	pub y: u16,
	pub hold: bool,
}

impl OutboundEventManager {
	pub async fn register_device(
		&mut self,
		id: String,
		name: String,
		rows: u8,
		columns: u8,
		encoders: u8,
		r#type: u8,
	) -> Result<()> {
		self.register_device_with(DeviceRegistration::new(id, name, rows, columns, encoders, r#type))
			.await
	}

	pub async fn register_device_with(&mut self, device: DeviceRegistration) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "registerDevice",
			payload: device,
		})
		.await
	}

	pub async fn deregister_device(&mut self, id: String) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "deregisterDevice",
			payload: id,
		})
		.await
	}

	pub async fn rerender_images(&mut self, id: String) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "rerenderImages",
			payload: id,
		})
		.await
	}

	pub async fn key_down(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "keyDown",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn key_up(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "keyUp",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn encoder_change(&mut self, device: String, position: u8, ticks: i16) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderChange",
			payload: TicksPayload {
				device,
				position,
				ticks,
			},
		})
		.await
	}

	pub async fn encoder_down(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderDown",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn encoder_up(&mut self, device: String, position: u8) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "encoderUp",
			payload: PressPayload { device, position },
		})
		.await
	}

	pub async fn touchscreen_press(&mut self, device: String, position: u8, x: u16, y: u16, hold: bool) -> Result<()> {
		self.send_event(PayloadEvent {
			event: "touchscreenPress",
			payload: TouchscreenPressPayload {
				device,
				position,
				x,
				y,
				hold,
			},
		})
		.await
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn serialises_touchpoints_and_infobars_only_when_non_zero() {
		let basic =
			serde_json::to_value(DeviceRegistration::new("dev-1".into(), "Basic Deck".into(), 3, 5, 0, 0)).unwrap();
		assert!(basic.get("touchpoints").is_none());
		assert!(basic.get("infobars").is_none());

		let extended = serde_json::to_value(
			DeviceRegistration::new("dev-2".into(), "Extended Deck".into(), 2, 4, 0, 9)
				.with_touchpoints(2)
				.with_infobars(1),
		)
		.unwrap();
		assert_eq!(extended["touchpoints"], 2);
		assert_eq!(extended["infobars"], 1);
	}
}
