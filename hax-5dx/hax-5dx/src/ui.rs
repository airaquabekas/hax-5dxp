use crate::api::*;
use crate::App;
use eframe::egui;

fn num(ui: &mut egui::Ui, label: &str, v: &mut u32) {
	ui.label(label);
	ui.add(egui::DragValue::new(v).speed(1));
	ui.end_row();
}

fn onum(ui: &mut egui::Ui, label: &str, v: &mut Option<u32>) {
	ui.label(label);
	let mut x = v.unwrap_or(0);
	if ui.add(egui::DragValue::new(&mut x).speed(1)).changed() {
		*v = Some(x);
	}
	ui.end_row();
}

fn flag(ui: &mut egui::Ui, label: &str, v: &mut bool) {
	ui.label(label);
	ui.checkbox(v, "");
	ui.end_row();
}

fn oflag(ui: &mut egui::Ui, label: &str, v: &mut Option<bool>) {
	ui.label(label);
	let mut x = v.unwrap_or(false);
	if ui.checkbox(&mut x, "").changed() {
		*v = Some(x);
	}
	ui.end_row();
}

fn text(ui: &mut egui::Ui, label: &str, v: &mut String) {
	ui.label(label);
	ui.text_edit_singleline(v);
	ui.end_row();
}

fn otext(ui: &mut egui::Ui, label: &str, v: &mut Option<String>) {
	ui.label(label);
	let mut x = v.clone().unwrap_or_default();
	if ui.text_edit_singleline(&mut x).changed() {
		*v = Some(x);
	}
	ui.end_row();
}

// ---------------------------------------------------------------- Appearance

pub fn appearance(app: &mut App, ui: &mut egui::Ui) {
	let save = {
		let car = &mut app.car.as_mut().unwrap().car;
		ui.label("All values are raw item IDs. IDs you do not own are equipped anyway (force equip).");
		egui::Grid::new("appearance").num_columns(2).show(ui, |ui| {
			num(ui, "Custom color", &mut car.custom_color);
			num(ui, "Wheel", &mut car.wheel);
			num(ui, "Wheel color", &mut car.wheel_color);
			num(ui, "Aero", &mut car.aero);
			num(ui, "Bonnet", &mut car.bonnet);
			num(ui, "Wing", &mut car.wing);
			num(ui, "Mirror", &mut car.mirror);
			num(ui, "Sticker", &mut car.sticker);
			num(ui, "Sticker color", &mut car.sticker_color);
			num(ui, "Side sticker", &mut car.side_sticker);
			num(ui, "Side sticker color", &mut car.side_sticker_color);
			num(ui, "Roof sticker", &mut car.roof_sticker);
			num(ui, "Roof sticker color", &mut car.roof_sticker_color);
			num(ui, "Special sticker", &mut car.special_sticker);
			num(ui, "Special sticker color", &mut car.special_sticker_color);
			num(ui, "Neon", &mut car.neon);
			num(ui, "Trunk", &mut car.trunk);
			num(ui, "Number plate", &mut car.plate);
			num(ui, "Number plate color", &mut car.plate_color);
			num(ui, "Plate number", &mut car.plate_number);
			onum(ui, "Aura", &mut car.aura);
			onum(ui, "Aura motif", &mut car.aura_motif);
			onum(ui, "Rival marker", &mut car.rival_marker);
			onum(ui, "Rival marker color", &mut car.rival_marker_color);
			oflag(ui, "Team sticker", &mut car.team_sticker);
			otext(ui, "Team name", &mut car.team_name);
			onum(ui, "Team sticker font", &mut car.team_sticker_font);
			onum(ui, "Team decoration", &mut car.team_decoration);
			onum(ui, "Team decoration color", &mut car.team_decoration_color);
		});

		ui.separator();
		ui.heading("GT wing");
		let mut has_gt = car.gt_wing.is_some();
		if ui.checkbox(&mut has_gt, "Custom GT wing").changed() {
			car.gt_wing = if has_gt {
				Some(GtWing::default())
			} else {
				None
			};
		}
		if let Some(gt) = car.gt_wing.as_mut() {
			egui::Grid::new("gt").num_columns(2).show(ui, |ui| {
				num(ui, "Pillar", &mut gt.pillar);
				num(ui, "Pillar material", &mut gt.pillar_material);
				num(ui, "Main wing", &mut gt.main_wing);
				num(ui, "Main wing color", &mut gt.main_wing_color);
				num(ui, "Wing tip", &mut gt.wing_tip);
				num(ui, "Material", &mut gt.material);
			});
		}

		ui.separator();
		ui.heading("Mini stickers");
		let mut remove = None;
		for (i, m) in car.mini_stickers.iter_mut().enumerate() {
			ui.horizontal(|ui| {
				ui.label(format!("#{}", i + 1));
				ui.add(egui::DragValue::new(&mut m.mini_sticker));
				ui.label("color");
				ui.add(egui::DragValue::new(&mut m.mini_sticker_color));
				if ui.button("Remove").clicked() {
					remove = Some(i);
				}
			});
		}
		if let Some(i) = remove {
			car.mini_stickers.remove(i);
		}
		if ui.button("Add mini sticker").clicked() {
			car.mini_stickers.push(MiniSticker::default());
		}
		ui.separator();
		ui.button("Save appearance").clicked()
	};
	if save {
		app.save_car();
	}
}

// ------------------------------------------------------------------ Settings

pub fn settings(app: &mut App, ui: &mut egui::Ui) {
	let save = {
		let s = &mut app.car.as_mut().unwrap().setting;
		egui::Grid::new("settings").num_columns(2).show(ui, |ui| {
			flag(ui, "View (cockpit)", &mut s.view);
			flag(ui, "Manual transmission", &mut s.transmission);
			flag(ui, "Retire", &mut s.retire);
			num(ui, "Meter", &mut s.meter);
			flag(ui, "Navigation map", &mut s.navigation_map);
			num(ui, "Volume", &mut s.volume);
			num(ui, "BGM", &mut s.bgm);
			num(ui, "Name plate", &mut s.nameplate);
			num(ui, "Name plate color", &mut s.nameplate_color);
			onum(ui, "Name frame", &mut s.nameplate_frame);
			onum(ui, "Name frame color", &mut s.nameplate_frame_color);
			num(ui, "Terminal background", &mut s.terminal_background);
		});
		ui.button("Save settings").clicked()
	};
	if save {
		app.save_car();
	}
}

// --------------------------------------------------------------------- Stats

#[derive(Default, Clone)]
pub struct Stats {
	pub play_count: u32,
	pub odometer: u32,
	pub vs_play_count: u32,
	pub vs_burst_count: u32,
	pub vs_star_count: u32,
	pub vs_cool_or_wild: i32,
	pub vs_smooth_or_rough: i32,
	pub gold: u32,
	pub silver: u32,
	pub bronze: u32,
	pub plain: u32,
}

impl Stats {
	pub fn from_car(c: &LoadCarResponse) -> Self {
		Self {
			play_count: c.play_count,
			odometer: c.odometer,
			vs_play_count: c.vs_play_count,
			vs_burst_count: c.vs_burst_count,
			vs_star_count: c.vs_star_count,
			vs_cool_or_wild: c.vs_cool_or_wild,
			vs_smooth_or_rough: c.vs_smooth_or_rough,
			gold: c.vs_triple_star_medals,
			silver: c.vs_double_star_medals,
			bronze: c.vs_single_star_medals,
			plain: c.vs_plain_medals,
		}
	}
}

pub fn stats(app: &mut App, ui: &mut egui::Ui) {
	let save = {
		let car = &mut app.car.as_mut().unwrap().car;
		egui::Grid::new("car stats").num_columns(2).show(ui, |ui| {
			text(ui, "Title", &mut car.title);
			num(ui, "Level", &mut car.level);
			num(ui, "Tune power", &mut car.tune_power);
			num(ui, "Tune handling", &mut car.tune_handling);
			onum(ui, "Region ID", &mut car.region_id);
		});
		let st = &mut app.st;
		ui.separator();
		egui::Grid::new("stats").num_columns(2).show(ui, |ui| {
			num(ui, "Play count", &mut st.play_count);
			num(ui, "Odometer", &mut st.odometer);
			ui.heading("VS");
			ui.end_row();
			num(ui, "VS play count", &mut st.vs_play_count);
			num(ui, "VS burst count", &mut st.vs_burst_count);
			num(ui, "VS stars", &mut st.vs_star_count);
			ui.label("Cool (-) / Wild (+)");
			ui.add(egui::DragValue::new(&mut st.vs_cool_or_wild));
			ui.end_row();
			ui.label("Smooth (-) / Rough (+)");
			ui.add(egui::DragValue::new(&mut st.vs_smooth_or_rough));
			ui.end_row();
			num(ui, "Triple star medals", &mut st.gold);
			num(ui, "Double star medals", &mut st.silver);
			num(ui, "Single star medals", &mut st.bronze);
			num(ui, "Plain medals", &mut st.plain);
		});
		ui.label("Bayshore ignores a value of 0 for VS stars and medals, so they cannot be reset to 0 from here.");
		ui.button("Save stats").clicked()
	};
	if save {
		app.save_stats();
	}
}

// --------------------------------------------------------------------- Items

pub fn items(app: &mut App, ui: &mut egui::Ui) {
	ui.horizontal(|ui| {
		ui.label("Category");
		egui::ComboBox::from_id_source("cat")
			.selected_text(CATEGORIES[app.item_category].1)
			.show_ui(ui, |ui| {
				for (i, (_, name)) in CATEGORIES.iter().enumerate() {
					ui.selectable_value(&mut app.item_category, i, *name);
				}
			});
	});
	let category = CATEGORIES[app.item_category].0;

	let mut owned: Vec<u32> = app
		.car
		.as_ref()
		.unwrap()
		.owned_items
		.iter()
		.filter(|i| i.category == category as i32)
		.map(|i| i.item_id)
		.collect();
	owned.sort_unstable();
	ui.label(format!("Owned ({}):", owned.len()));
	ui.label(
		owned
			.iter()
			.map(|i| i.to_string())
			.collect::<Vec<_>>()
			.join(", "),
	);

	ui.separator();
	ui.horizontal(|ui| {
		ui.label("From ID");
		ui.add(egui::DragValue::new(&mut app.item_from));
		ui.label("to ID");
		ui.add(egui::DragValue::new(&mut app.item_to));
	});
	if app.item_to < app.item_from {
		app.item_to = app.item_from;
	}
	ui.label("Set both to the same number to add a single item. Items already owned are skipped.");
	if ui.button("Add item(s)").clicked() {
		let ids: Vec<u32> = (app.item_from..=app.item_to)
			.filter(|id| !owned.contains(id))
			.collect();
		if ids.len() > 5000 {
			app.status = "Range too large (max 5000)".into();
		} else if !ids.is_empty() {
			app.add_items(category, ids);
		}
	}
	ui.label("The server can only add items, not remove them. Item IDs that do not exist in the game may show up as blanks.");
}

// ---------------------------------------------------------------------- User

pub fn user(app: &mut App, ui: &mut egui::Ui) {
	let u = app.user.as_ref().unwrap();
	ui.label(format!(
		"Maxi Gold: {}    Discarded vehicle cards (HP600): {}",
		u.maxi_gold, u.hp600_count
	));
	ui.separator();
	ui.horizontal(|ui| {
		ui.label("Add Maxi Gold");
		ui.add(egui::DragValue::new(&mut app.add_maxi_gold));
		if ui.button("Add").clicked() {
			app.apply_user(Some(app.add_maxi_gold), None);
		}
	});
	ui.horizontal(|ui| {
		ui.label("Discarded vehicle cards (0-5)");
		ui.add(egui::DragValue::new(&mut app.hp600).clamp_range(0..=5));
		if ui.button("Set").clicked() {
			app.apply_user(None, Some(app.hp600));
		}
	});
	ui.separator();
	ui.label("Car tickets cannot be edited: the 5DX+ protocol has no message for them, so there is nothing to send.");
}

// ------------------------------------------------------------------- Actions

impl App {
	fn finish<T>(&mut self, what: &str, r: anyhow::Result<T>) -> bool {
		match r {
			Ok(_) => {
				self.status = format!("{what}: OK");
				true
			}
			Err(e) => {
				self.status = format!("{what} failed: {e}");
				false
			}
		}
	}

	pub fn save_car(&mut self) {
		let server = self.server.clone().unwrap();
		let car = self.car.as_ref().unwrap();
		let req = UpdateCarRequest {
			car_id: car.car.car_id(),
			car: Some(car.car.clone()),
			setting: Some(car.setting.clone()),
			timestamp: now(),
			..Default::default()
		};
		let r = self.runtime.block_on(async {
			let res: UpdateCarResponse = send_request(req, &server, "method/update_car").await?;
			check(res.error)
		});
		self.finish("Save", r);
	}

	pub fn save_stats(&mut self) {
		let server = self.server.clone().unwrap();
		let car = self.car.as_ref().unwrap();
		let st = self.st.clone();
		let req = SaveGameResultRequest {
			car_id: car.car.car_id(),
			game_mode: GameMode::ModeVsBattle as i32,
			played_at: car.car.last_played_at(),
			play_count: st.play_count,
			retired: false,
			timeup: false,
			car: Some(car.car.clone()),
			setting: Some(car.setting.clone()),
			odometer: Some(st.odometer),
			earned_custom_color: Some(false),
			vs_result: Some(save_game_result_request::VersusBattleResult {
				result: 0,
				survived: true,
				num_of_players: 0,
				area: 0,
				is_morning: false,
				vs_play_count: st.vs_play_count,
				vs_burst_count: Some(st.vs_burst_count),
				vs_star_count: Some(st.vs_star_count),
				vs_cool_or_wild: Some(st.vs_cool_or_wild),
				vs_smooth_or_rough: Some(st.vs_smooth_or_rough),
				vs_triple_star_medals: Some(st.gold),
				vs_double_star_medals: Some(st.silver),
				vs_single_star_medals: Some(st.bronze),
				vs_plain_medals: Some(st.plain),
				..Default::default()
			}),
			..Default::default()
		};
		let r = self.runtime.block_on(async {
			let res: SaveGameResultResponse =
				send_request(req, &server, "method/save_game_result").await?;
			check(res.error)
		});
		self.finish("Save stats", r);
	}

	pub fn add_items(&mut self, category: ItemCategory, ids: Vec<u32>) {
		let server = self.server.clone().unwrap();
		let car = self.car.as_ref().unwrap();
		let items: Vec<CarItem> = ids
			.iter()
			.map(|&id| CarItem {
				category: category as i32,
				item_id: id,
				amount: Some(1),
			})
			.collect();
		let req = UpdateCarRequest {
			car_id: car.car.car_id(),
			car: Some(car.car.clone()),
			earned_items: items.clone(),
			timestamp: now(),
			..Default::default()
		};
		let r = self.runtime.block_on(async {
			let res: UpdateCarResponse = send_request(req, &server, "method/update_car").await?;
			check(res.error)
		});
		let n = items.len();
		if self.finish(&format!("Add {n} item(s)"), r) {
			self.car.as_mut().unwrap().owned_items.extend(items);
		}
	}

	pub fn apply_user(&mut self, earned_gold: Option<u32>, hp600: Option<u32>) {
		let server = self.server.clone().unwrap();
		let car = self.car.as_ref().unwrap();
		let req = UpdateCarRequest {
			car_id: car.car.car_id(),
			car: Some(car.car.clone()),
			earned_maxi_gold: earned_gold,
			hp600_count: hp600,
			timestamp: now(),
			..Default::default()
		};
		let r = self.runtime.block_on(async {
			let res: UpdateCarResponse = send_request(req, &server, "method/update_car").await?;
			check(res.error)
		});
		if self.finish("User update", r) {
			let u = self.user.as_mut().unwrap();
			if let Some(g) = earned_gold {
				u.maxi_gold += g;
			}
			if let Some(h) = hp600 {
				u.hp600_count = h;
			}
		}
	}
}
