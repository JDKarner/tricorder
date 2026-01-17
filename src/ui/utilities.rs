//! UI for the Utilities tab.
//!
//! Contains various utility tools including a dead pixel test.

use eframe::egui::{self, Color32, Key, Ui, ViewportCommand};

/// Colors to cycle through in the pixel test
const PIXEL_TEST_COLORS: &[Color32] = &[
    Color32::RED,
    Color32::GREEN,
    Color32::BLUE,
    Color32::WHITE,
    Color32::BLACK,
];

/// State for the pixel test
#[derive(Debug, Clone, Default)]
pub struct PixelTestState {
    /// Whether the pixel test is currently active
    pub active: bool,
    /// Current color index in the cycle
    pub color_index: usize,
}

impl PixelTestState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start the pixel test
    pub fn start(&mut self) {
        self.active = true;
        self.color_index = 0;
    }

    /// Advance to the next color, returns false if test is complete
    pub fn advance(&mut self) -> bool {
        self.color_index += 1;
        if self.color_index >= PIXEL_TEST_COLORS.len() {
            self.active = false;
            self.color_index = 0;
            false
        } else {
            true
        }
    }

    /// Stop the test
    pub fn stop(&mut self) {
        self.active = false;
        self.color_index = 0;
    }

    /// Get the current color
    pub fn current_color(&self) -> Color32 {
        PIXEL_TEST_COLORS
            .get(self.color_index)
            .copied()
            .unwrap_or(Color32::BLACK)
    }
}

/// Render the utilities tab
pub fn render_utilities_tab(ui: &mut Ui, pixel_test: &mut PixelTestState) {
    ui.heading("Utilities");
    ui.separator();
    ui.add_space(10.0);

    ui.group(|ui| {
        ui.set_min_width(400.0);
        ui.label(
            egui::RichText::new("Display Tools")
                .size(16.0)
                .strong(),
        );
        ui.add_space(5.0);

        ui.horizontal(|ui| {
            if ui.button("🖥 Pixel Test").clicked() {
                pixel_test.start();
            }
            ui.label("Test for dead pixels by cycling through solid colors");
        });

        ui.add_space(5.0);
        ui.label(
            egui::RichText::new("Colors: Red → Green → Blue → White → Black")
                .small()
                .color(Color32::GRAY),
        );
        ui.label(
            egui::RichText::new("Click, Space, or Enter to advance • Escape to cancel")
                .small()
                .color(Color32::GRAY),
        );
    });
}

/// Render the fullscreen pixel test overlay
/// Returns true if the test is still active, false if it should close
pub fn render_pixel_test_overlay(ctx: &egui::Context, pixel_test: &mut PixelTestState) -> bool {
    if !pixel_test.active {
        return false;
    }

    // Enter fullscreen mode
    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));

    // Check for input to advance
    let mut should_advance = false;
    let mut should_cancel = false;

    // Check for keyboard input
    ctx.input(|i| {
        if i.key_pressed(Key::Space) || i.key_pressed(Key::Enter) {
            should_advance = true;
        }
        if i.key_pressed(Key::Escape) {
            should_cancel = true;
        }
    });

    // Render fullscreen solid color overlay
    let screen_rect = ctx.screen_rect();
    let color = pixel_test.current_color();

    egui::Area::new(egui::Id::new("pixel_test_overlay"))
        .fixed_pos(screen_rect.min)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let response = ui.allocate_response(
                screen_rect.size(),
                egui::Sense::click(),
            );

            // Check for click
            if response.clicked() {
                should_advance = true;
            }

            // Draw the solid color background - no text, just pure color
            ui.painter().rect_filled(screen_rect, 0.0, color);
        });

    // Handle cancel
    if should_cancel {
        pixel_test.stop();
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        return false;
    }

    // Advance if triggered
    if should_advance {
        if !pixel_test.advance() {
            // Test complete, exit fullscreen
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            return false;
        }
    }

    pixel_test.active
}
