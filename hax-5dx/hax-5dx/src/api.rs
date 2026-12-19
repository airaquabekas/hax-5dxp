use url::Url;

include!(concat!(env!("OUT_DIR"), "/wm5.protobuf.rs"));

/// POST a protobuf request to the 5DX+ server (Bayshore serves `/` and `/wmmt5/`).
pub async fn send_request<I: prost::Message, O: prost::Message + Default>(
	req: I,
	server: &Url,
	path: &str,
) -> anyhow::Result<O> {
	let client = reqwest::Client::builder()
		.danger_accept_invalid_certs(true)
		.build()?;

	let res = client
		.post(format!("{server}wmmt5/{path}"))
		.body(req.encode_to_vec())
		.header("user-agent", "Mozilla/3.0 (compatible; Indy Library)")
		.header("cache-control", "no-cache")
		.header("content-type", "application/x-protobuf; revision=8053")
		.header("accept", "application/x-protobuf; revision=8053")
		.timeout(std::time::Duration::from_secs(15))
		.send()
		.await?;

	if res.status() != 200 {
		return Err(anyhow::format_err!("Server returned HTTP {}", res.status()));
	}
	let bytes = res.bytes().await?;
	Ok(O::decode(bytes)?)
}

pub fn check(err: i32) -> anyhow::Result<()> {
	if err == ErrorCode::ErrSuccess as i32 {
		Ok(())
	} else {
		Err(anyhow::format_err!(
			"Server error: {:?}",
			ErrorCode::try_from(err).ok()
		))
	}
}

pub fn now() -> u32 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|d| d.as_secs() as u32)
		.unwrap_or(0)
}

pub const CATEGORIES: &[(ItemCategory, &str)] = &[
	(ItemCategory::CatCustomColor, "Custom Color"),
	(ItemCategory::CatWheel, "Wheel"),
	(ItemCategory::CatAero, "Aero"),
	(ItemCategory::CatBonnet, "Bonnet"),
	(ItemCategory::CatWing, "Wing"),
	(ItemCategory::CatMirror, "Mirror"),
	(ItemCategory::CatSticker, "Sticker"),
	(ItemCategory::CatNeon, "Neon"),
	(ItemCategory::CatTrunk, "Trunk"),
	(ItemCategory::CatNumberPlate, "Number Plate"),
	(ItemCategory::CatSpecialSticker, "Special Sticker"),
	(ItemCategory::CatGtWing, "GT Wing"),
	(ItemCategory::CatMiniSticker, "Mini Sticker"),
	(ItemCategory::CatAuraMotif, "Aura Motif"),
	(ItemCategory::CatMeter, "Meter"),
	(ItemCategory::CatBgm, "BGM"),
	(ItemCategory::CatNamePlate, "Name Plate"),
	(ItemCategory::CatNameFrame, "Name Frame"),
	(ItemCategory::CatNumber, "Number"),
	(ItemCategory::CatCharEffect, "Character Effect"),
	(ItemCategory::CatMotionEffect, "Motion Effect"),
	(ItemCategory::CatBgmTrack, "BGM Track"),
	(ItemCategory::CatSideSticker, "Side Sticker"),
	(ItemCategory::CatRoofSticker, "Roof Sticker"),
	(ItemCategory::CatTeamDecoration, "Team Decoration"),
	(ItemCategory::CatRivalMarker, "Rival Marker"),
	(ItemCategory::CatStamp, "Stamp"),
	(ItemCategory::CatTerminalBackground, "Terminal Background"),
];

#[cfg(test)]
mod tests {
	use super::*;
	use prost::Message;

	// Wire-format check against replies/requests produced by Bayshore's own protobuf code.
	// Set WIRE_DIR to a folder holding res_car.bin (from node) to run it.
	#[test]
	fn wire_roundtrip() {
		let Ok(dir) = std::env::var("WIRE_DIR") else {
			return;
		};
		let bytes = std::fs::read(format!("{dir}/res_car.bin")).unwrap();
		let res = LoadCarResponse::decode(bytes.as_slice()).unwrap();
		assert_eq!(res.car.car_id(), 7);
		assert_eq!(res.car.title, "Hello");
		assert_eq!(res.car.mini_stickers.len(), 1);
		assert_eq!(res.odometer, 1234);
		assert_eq!(res.vs_cool_or_wild, -4);
		assert_eq!(res.vs_triple_star_medals, 1);
		assert_eq!(res.owned_items.len(), 2);
		assert_eq!(res.owned_items[1].item_id, 6);
		assert_eq!(res.setting.nameplate, 5);

		let upd = UpdateCarRequest {
			car_id: 7,
			car: Some(res.car.clone()),
			setting: Some(res.setting.clone()),
			earned_items: vec![CarItem {
				category: ItemCategory::CatWheel as i32,
				item_id: 99,
				amount: Some(1),
			}],
			earned_maxi_gold: Some(500),
			hp600_count: Some(3),
			timestamp: 42,
			..Default::default()
		};
		std::fs::write(format!("{dir}/req_update.bin"), upd.encode_to_vec()).unwrap();

		let save = SaveGameResultRequest {
			car_id: 7,
			game_mode: GameMode::ModeVsBattle as i32,
			played_at: 1,
			play_count: 77,
			retired: false,
			timeup: false,
			car: Some(res.car.clone()),
			odometer: Some(4321),
			vs_result: Some(save_game_result_request::VersusBattleResult {
				result: 0,
				survived: true,
				num_of_players: 0,
				area: 0,
				is_morning: false,
				vs_play_count: 12,
				vs_star_count: Some(999),
				vs_cool_or_wild: Some(-7),
				..Default::default()
			}),
			..Default::default()
		};
		std::fs::write(format!("{dir}/req_save.bin"), save.encode_to_vec()).unwrap();
	}
}
