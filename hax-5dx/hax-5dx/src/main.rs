#![allow(dead_code)]
use anyhow::Result;
use eframe::egui;
use url::Url;

mod api;
mod ui;

use api::*;

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
	Appearance,
	Settings,
	Stats,
	Items,
	User,
}

pub struct App {
	pub runtime: tokio::runtime::Runtime,
	pub server_buf: String,
	pub server: Option<Url>,
	pub user: Option<LoadUserResponse>,
	pub chip_id: String,
	pub access_code: String,
	pub car: Option<LoadCarResponse>,
	pub tab: Tab,
	pub status: String,
	// items tab
	pub item_category: usize,
	pub item_from: u32,
	pub item_to: u32,
	// user tab
	pub add_maxi_gold: u32,
	pub hp600: u32,
	// stats tab
	pub st: ui::Stats,
}

fn main() {
	let native_options = eframe::NativeOptions {
		viewport: egui::ViewportBuilder::default()
			.with_drag_and_drop(true)
			.with_inner_size([760.0, 720.0]),
		..Default::default()
	};

	let runtime = tokio::runtime::Builder::new_multi_thread()
		.enable_all()
		.build()
		.unwrap();
	eframe::run_native(
		"5DX+ hax",
		native_options,
		Box::new(|cc| {
			let mut fonts = egui::FontDefinitions::default();
			fonts.font_data.insert(
				String::from("NotoSansJP"),
				egui::FontData::from_static(include_bytes!(
					"../fonts/NotoSansJP-VariableFont_wght.ttf"
				)),
			);
			for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
				fonts
					.families
					.get_mut(&fam)
					.unwrap()
					.insert(0, String::from("NotoSansJP"));
			}
			cc.egui_ctx.set_fonts(fonts);

			Box::new(App {
				runtime,
				server_buf: String::from("https://127.0.0.1:9002"),
				server: None,
				user: None,
				chip_id: String::new(),
				access_code: String::new(),
				car: None,
				tab: Tab::Appearance,
				status: String::new(),
				item_category: 0,
				item_from: 1,
				item_to: 1,
				add_maxi_gold: 0,
				hp600: 0,
				st: ui::Stats::default(),
			})
		}),
	)
	.unwrap();
}

pub fn parse_server(s: &str) -> Option<Url> {
	let mut s = s.trim().to_string();
	if !s.starts_with("http://") && !s.starts_with("https://") {
		s.insert_str(0, "https://");
	}
	let mut url = Url::parse(&s).ok()?;
	if url.port().is_none() {
		url.set_port(Some(9002)).ok()?;
	}
	if !url.path().ends_with('/') {
		url.set_path(&format!("{}/", url.path()));
	}
	Some(url)
}

#[derive(serde::Deserialize)]
struct Card {
	#[serde(rename = "accessCode")]
	access_code: String,
	#[serde(rename = "chipId")]
	chip_id: String,
}

#[derive(serde::Deserialize)]
struct CardHolder {
	card: Card,
}

pub async fn load_user(chip_id: &str, access_code: &str, server: &Url) -> Result<LoadUserResponse> {
	let req = LoadUserRequest {
		card_chip_id: Some(chip_id.to_string()),
		access_code: Some(access_code.to_string()),
		rom_version: 0,
		max_cars: 255,
		create_user: Some(false),
		..Default::default()
	};
	let res: LoadUserResponse = send_request(req, server, "method/load_user").await?;
	check(res.error)?;
	Ok(res)
}

pub async fn load_car(car_id: u32, server: &Url) -> Result<LoadCarResponse> {
	let req = LoadCarRequest {
		car_id,
		..Default::default()
	};
	let res: LoadCarResponse = send_request(req, server, "method/load_car").await?;
	check(res.error)?;
	Ok(res)
}

impl App {
	fn read_card(&mut self, path: &std::path::Path) {
		let result: Result<()> = (|| {
			let ini = std::fs::read_to_string(path)?;
			let card: CardHolder = serde_ini::from_str(&ini)?;
			self.chip_id = card.card.chip_id;
			self.access_code = card.card.access_code;
			Ok(())
		})();
		match result {
			Ok(()) => self.login(),
			Err(e) => self.status = format!("Could not read card.ini: {e}"),
		}
	}

	fn login(&mut self) {
		let Some(server) = parse_server(&self.server_buf) else {
			self.status = "Invalid server URL".into();
			return;
		};
		let res = self
			.runtime
			.block_on(load_user(&self.chip_id, &self.access_code, &server));
		match res {
			Ok(user) => {
				self.hp600 = user.hp600_count;
				self.user = Some(user);
				self.server = Some(server);
				self.status = "Card loaded".into();
			}
			Err(e) => self.status = format!("Login failed: {e}"),
		}
	}

	fn select_car(&mut self, car_id: u32) {
		let server = self.server.clone().unwrap();
		match self.runtime.block_on(load_car(car_id, &server)) {
			Ok(car) => {
				self.st = ui::Stats::from_car(&car);
				self.car = Some(car);
				self.tab = Tab::Appearance;
				self.status = "Car loaded".into();
			}
			Err(e) => self.status = format!("Load car failed: {e}"),
		}
	}
}

impl eframe::App for App {
	fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
		egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
			ui.label(&self.status);
		});

		if self.user.is_some() {
			egui::TopBottomPanel::top("top").show(ctx, |ui| {
				ui.horizontal(|ui| {
					if ui.button("Back").clicked() {
						if self.car.is_some() {
							self.car = None;
						} else {
							self.user = None;
							self.server = None;
						}
					}
					if let Some(car) = self.car.as_ref().map(|c| &c.car) {
						ui.label(format!(
							"{} (car {}, model {})",
							car.name(),
							car.car_id(),
							car.visual_model()
						));
					}
				});
				if self.car.is_some() {
					ui.horizontal(|ui| {
						ui.selectable_value(&mut self.tab, Tab::Appearance, "Appearance");
						ui.selectable_value(&mut self.tab, Tab::Settings, "Settings");
						ui.selectable_value(&mut self.tab, Tab::Stats, "Stats / VS");
						ui.selectable_value(&mut self.tab, Tab::Items, "Items");
						ui.selectable_value(&mut self.tab, Tab::User, "User");
					});
				}
			});
		}

		egui::CentralPanel::default().show(ctx, |ui| {
			egui::ScrollArea::vertical().show(ui, |ui| {
				if self.user.is_none() {
					self.login_screen(ui, ctx);
				} else if self.car.is_none() {
					self.car_list(ui);
				} else {
					match self.tab {
						Tab::Appearance => ui::appearance(self, ui),
						Tab::Settings => ui::settings(self, ui),
						Tab::Stats => ui::stats(self, ui),
						Tab::Items => ui::items(self, ui),
						Tab::User => ui::user(self, ui),
					}
				}
			});
		});
	}
}

impl App {
	fn login_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
		ui.heading("5DX+ hax");
		ui.horizontal(|ui| {
			ui.label("Server");
			ui.text_edit_singleline(&mut self.server_buf);
		});
		ui.label("Drop card.ini onto the window, or enter the card details:");
		ui.horizontal(|ui| {
			ui.label("chipId");
			ui.text_edit_singleline(&mut self.chip_id);
		});
		ui.horizontal(|ui| {
			ui.label("accessCode");
			ui.text_edit_singleline(&mut self.access_code);
		});
		if ui.button("Load").clicked() {
			self.login();
		}
		let dropped = ctx.input(|i| i.raw.dropped_files.clone());
		for file in dropped {
			if let Some(path) = file.path {
				self.read_card(&path);
				break;
			}
		}
	}

	fn car_list(&mut self, ui: &mut egui::Ui) {
		let cars: Vec<(u32, String)> = self
			.user
			.as_ref()
			.unwrap()
			.cars
			.iter()
			.map(|c| {
				(
					c.car_id(),
					format!("{} (model {})", c.name(), c.visual_model()),
				)
			})
			.collect();
		ui.heading("Select a car");
		for (id, label) in cars {
			if ui.button(label).clicked() {
				self.select_car(id);
			}
		}
	}
}
