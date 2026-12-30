//! Non-spec OpenDeck-specific protocols are used in this file.

use openaction::*;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

/// Percent per dial tick
const DEFAULT_STEP: u8 = 1;

/// The last brightness received from OpenDeck
static BRIGHTNESS: Mutex<Option<u8>> = Mutex::const_new(None);

#[derive(Serialize)]
struct DeviceBrightnessEvent {
	event: &'static str,
	action: String,
	value: u8,
}

/// Matches the $B1 layout
#[derive(Serialize)]
struct DialFeedback {
	title: &'static str,
	value: String,
	indicator: u8,
}

async fn show_brightness(instance: &Instance, brightness: u8) -> OpenActionResult<()> {
	if instance.controller != "Encoder" {
		return Ok(());
	}
	instance
		.set_feedback(&DialFeedback {
			title: "Brightness",
			value: format!("{brightness}%"),
			indicator: brightness,
		})
		.await
}

pub async fn update_brightness(brightness: u8) -> OpenActionResult<()> {
	let mut current = BRIGHTNESS.lock().await;
	*current = Some(brightness);
	for instance in visible_instances(DeviceBrightnessAction::UUID).await {
		show_brightness(&instance, brightness).await?;
	}
	Ok(())
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct DeviceBrightnessSettings {
	action: Option<String>,
	value: Option<u8>,
	step: Option<u8>,
}

pub struct DeviceBrightnessAction;
#[async_trait]
impl Action for DeviceBrightnessAction {
	const UUID: &'static str = "com.amansprojects.starterpack.devicebrightness";
	type Settings = DeviceBrightnessSettings;

	async fn will_appear(
		&self,
		instance: &Instance,
		_settings: &Self::Settings,
	) -> OpenActionResult<()> {
		let brightness = BRIGHTNESS.lock().await;
		if let Some(brightness) = *brightness {
			show_brightness(instance, brightness).await?;
		}
		Ok(())
	}

	async fn key_up(
		&self,
		_instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		send_arbitrary_json(DeviceBrightnessEvent {
			event: "deviceBrightness",
			action: settings.action.as_deref().unwrap_or("set").to_owned(),
			value: settings.value.unwrap_or(50),
		})
		.await
	}

	async fn dial_up(
		&self,
		instance: &Instance,
		settings: &Self::Settings,
	) -> OpenActionResult<()> {
		self.key_up(instance, settings).await
	}

	async fn dial_rotate(
		&self,
		_instance: &Instance,
		settings: &Self::Settings,
		ticks: i16,
		_pressed: bool,
	) -> OpenActionResult<()> {
		let step = settings.step.unwrap_or(DEFAULT_STEP).clamp(1, 25);
		send_arbitrary_json(DeviceBrightnessEvent {
			event: "deviceBrightness",
			action: if ticks < 0 {
				"decrease".to_owned()
			} else {
				"increase".to_owned()
			},
			value: ticks.unsigned_abs().saturating_mul(step.into()).min(100) as u8,
		})
		.await
	}
}
