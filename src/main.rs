#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

fn main() -> eframe::Result {


    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]), ..Default::default()
    };

    eframe::run_native(
        "Simple application with custom styling",
        options,
        Box::new(|cc| {
            setup_thai_fonts(&cc.egui_ctx);
            Ok(Box::new(MyApp::default()))
        }),
    )
}

// --- App State ---
#[derive(Default)]
struct MyApp {
    name: String,
    age: u32,
    show_greeting: bool,
}

// --- UI ---
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        // ========================================
        // 1) Global Style — ปรับ theme ทั้ง app
        // ========================================
        // เลือก dark/light mode
        ctx.set_visuals(egui::Visuals::dark());   // หรือ egui::Visuals::light()

        // ปรับ global style เพิ่มเติม
        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);  // ระยะห่างระหว่าง widget
        style.spacing.button_padding = egui::vec2(12.0, 6.0); // padding ในปุ่ม
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8); // มุมมน widget
        style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
        style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
        ctx.set_style(style);

        egui::CentralPanel::default().show(ctx, |ui| {

            // ========================================
            // 2) RichText — จัดสไตล์ตัวอักษรแต่ละตัว
            // ========================================
            ui.label(
                egui::RichText::new(format!("Hello! Mr. {}", self.name))
                    .heading()                              // ขนาด heading
                    .color(egui::Color32::from_rgb(100, 200, 255))  // สีฟ้า
            );

            ui.label(
                egui::RichText::new("My egui Application")
                    .size(28.0)                             // กำหนดขนาดเอง
                    .strong()                               // ตัวหนา
                    .color(egui::Color32::GOLD)
            );

            ui.label(
                egui::RichText::new("Styled Label")
                    .size(16.0)
                    .italics()                              // ตัวเอียง
                    .underline()                            // ขีดเส้นใต้
                    .color(egui::Color32::LIGHT_GREEN)
            );

            ui.add_space(8.0); // เว้นระยะ

            // ========================================
            // 3) Frame — กรอบ/พื้นหลังรอบ widget
            // ========================================
            egui::Frame::new()
                .fill(egui::Color32::from_rgb(30, 30, 50))       // สีพื้นหลัง
                .stroke(egui::Stroke::new(2.0, egui::Color32::from_rgb(100, 100, 255))) // ขอบ
                .corner_radius(egui::CornerRadius::same(12))     // มุมมน
                .inner_margin(egui::Margin::same(16))          // padding ด้านใน
                .outer_margin(egui::Margin::same(4))           // margin ด้านนอก
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("อยู่ในกรอบสวยๆ")
                            .size(18.0)
                            .color(egui::Color32::WHITE),
                    );
                    ui.label("content ข้างในกรอบ");
                });

            ui.add_space(8.0);

            // ========================================
            // 4) Colored Button — ปุ่มเปลี่ยนสี
            // ========================================
            ui.horizontal(|ui| {
                // ปุ่มปกติ
                if ui.button(egui::RichText::new("ปุ่มธรรมดา").size(14.0)).clicked() {
                    self.age = self.age.saturating_add(1);
                }

                if ui.button("คลิกเลย!").clicked() {
                println!("สวัสดี {} อายุ {}", self.name, self.age);
                }

                // ปุ่มสีแดง (ใช้ ui.visuals_mut ชั่วคราว)
                let red_btn = egui::Button::new(
                    egui::RichText::new("ปุ่มแดง ⚡").size(14.0).color(egui::Color32::WHITE)
                ).fill(egui::Color32::from_rgb(200, 50, 50))
                 .corner_radius(egui::CornerRadius::same(10));
                if ui.add(red_btn).clicked() {
                    self.age = self.age.saturating_sub(1);
                }

                // ปุ่มสีเขียว
                let green_btn = egui::Button::new(
                    egui::RichText::new("ปุ่มเขียว ✓").size(14.0).color(egui::Color32::WHITE)
                ).fill(egui::Color32::from_rgb(50, 180, 80))
                 .corner_radius(egui::CornerRadius::same(10));
                if ui.add(green_btn).clicked() {
                    self.show_greeting = !self.show_greeting;
                }
            });

            ui.add_space(8.0);

            // ========================================
            // 5) Input + Slider styling
            // ========================================
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("ชื่อ: ").strong().size(15.0));
                ui.text_edit_singleline(&mut self.name);
            });

            ui.add(
                egui::Slider::new(&mut self.age, 0..=120)
                    .text(egui::RichText::new("อายุ").size(14.0).strong()),
            );

            // ========================================
            // 6) Separator + spacing
            // ========================================
            ui.add_space(4.0);
            ui.separator();  // เส้นแบ่ง
            ui.add_space(4.0);

            // ========================================
            // 7) Collapsing / Group
            // ========================================
            ui.collapsing(
                egui::RichText::new("▸ เปิดดูเพิ่มเติม").size(15.0),
                |ui| {
                    ui.label("ซ่อนอยู่ข้างใน!");
                    ui.label(format!("age = {}", self.age));
                },
            );

            // Checkbox
            ui.checkbox(&mut self.show_greeting, "Show Greeting");
            if self.show_greeting {
                ui.label(
                    egui::RichText::new("Welcome to the egui world!")
                        .color(egui::Color32::LIGHT_GREEN)
                        .size(16.0),
                );
            }

            // ========================================
            // 8) Hyperlink styling
            // ========================================
            ui.hyperlink_to(
                egui::RichText::new("🤢 ไปที่ egui GitHub").size(14.0),
                "https://github.com/emilk/egui",
            );
        });
    }
}

fn setup_thai_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let font_path = "./lib/NotoSansThai.ttf";
    let font_data = std::fs::read(font_path).unwrap_or_else(|_| panic!("ไม่พบไฟล์ font: {}", font_path));

    fonts.font_data.insert(
        "thai_font".to_owned(),
        egui::FontData::from_owned(font_data).into(),);

    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "thai_font".to_owned());

    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .push("thai_font".to_owned());

    ctx.set_fonts(fonts);
}