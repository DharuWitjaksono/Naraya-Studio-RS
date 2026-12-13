//! Fokus eksklusif pada Marketing Studio (AI Video & AI Agent), tanpa elemen di luar scope Blueprint.
use crate::state::{HistoryFilter, Mode, UiState};
use crate::theme;
use naraya_translator::PHANTOM_1_3B_MODEL_ID;
use eframe::egui::{
    self, Align, Button, Frame, Layout, Margin, RichText, Rounding, Stroke, Vec2,
};
use naraya_core::{PipelineSubStage, Stage, StylePreset};

/// Semua teks UI tetap, dipakai juga oleh tes kepatuhan blueprint.
pub const LABELS: &[&str] = &[
    "NARAYA STUDIO",
    "AI Video",
    "AI Agent",
    "Style",
    "Product",
    "Naraya",
    "Generate",
    "+ Reference",
    "Describe your video.",
    "Describe your goal.",
    "Model: TBD",
    "Rasio / Resolusi: TBD",
    "Durasi: TBD",
    "Auto",
];

/// Istilah di luar scope blueprint yang tidak boleh muncul di UI.
pub const FORBIDDEN: &[&str] = &[
    "AI Image",
    "Dreamina",
    "Upgrade",
    "Buy credits",
    "Skills",
    "GPT",
    "Seedance",
];

pub fn draw(ctx: &egui::Context, st: &mut UiState) {
    st.poll_queue();
    if st.is_running() {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
    }

    egui::CentralPanel::default()
        .frame(
            Frame::none()
                .fill(theme::PAGE_BG)
                .inner_margin(Margin::symmetric(24.0, 20.0)),
        )
        .show(ctx, |ui| {
            let max_w = ui.available_width().min(900.0);
            let top_pad = if st.history.is_empty() && !st.is_running() && st.notice.is_none() {
                (ui.available_height() * 0.16).clamp(24.0, 120.0)
            } else {
                12.0
            };

            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(max_w, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(max_w);
                        ui.add_space(top_pad);
                        header_bar(ui, st);
                        ui.add_space(12.0);
                        main_prompt_card(ui, max_w, st);

                        if st.is_running() {
                            ui.add_space(14.0);
                            sequential_stepper_card(ui, st);
                        } else if let Some(n) = &st.notice {
                            ui.add_space(12.0);
                            notice_card(ui, st.next_job_id.saturating_sub(1), n.stage, &n.text);
                        }

                        if !st.history.is_empty() {
                            ui.add_space(14.0);
                            history_section(ui, st);
                        }
                    },
                );
            });
        });

    draw_modals(ctx, st);
}

fn header_bar(ui: &mut egui::Ui, st: &mut UiState) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("NARAYA STUDIO")
                .size(16.0)
                .strong()
                .color(theme::TEXT_STRONG),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(hw) = &st.hardware {
                let label = format!("{} · {} GB", hw.gpu_name, hw.available_vram_mb / 1024);
                if ui
                    .add(
                        Button::new(RichText::new(label).size(11.0).color(theme::TEXT_HINT))
                            .fill(egui::Color32::TRANSPARENT),
                    )
                    .on_hover_text("Klik untuk buka Model Manager")
                    .clicked()
                {
                    st.show_model_modal = true;
                }
            }
        });
    });
}

fn main_prompt_card(ui: &mut egui::Ui, card_w: f32, st: &mut UiState) {
    Frame::none()
        .fill(theme::SIDEBAR_BG)
        .rounding(Rounding::same(16.0))
        .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
        .inner_margin(Margin::symmetric(16.0, 12.0))
        .show(ui, |ui| {
            ui.set_width((card_w - 32.0).max(280.0));

            // Tab atas: AI Video | AI Agent
            ui.horizontal(|ui| {
                mode_tab(ui, "AI Video", Mode::AiVideo, st);
                ui.add_space(4.0);
                mode_tab(ui, "AI Agent", Mode::AiAgent, st);
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(10.0);

            // Baris utama: kotak prompt + tombol Generate di kanan
            let row_h = 98.0;
            let gen_w = 104.0;
            let gap = 10.0;
            let prompt_w = (ui.available_width() - gen_w - gap).max(200.0);

            ui.horizontal_top(|ui| {
                Frame::none()
                    .fill(theme::INPUT_BG)
                    .rounding(Rounding::same(10.0))
                    .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
                    .inner_margin(Margin::same(10.0))
                    .show(ui, |ui| {
                        let inner_w = (prompt_w - 22.0).max(160.0);
                        let inner_h = row_h - 22.0;
                        ui.set_min_size(Vec2::new(inner_w, inner_h));
                        ui.set_max_size(Vec2::new(inner_w, inner_h));
                        let hint = if st.mode == Mode::AiVideo {
                            "Describe your video. Example: Unbox the product and show it off in a 15-second video."
                        } else {
                            "Describe your goal. Example: Promote my product with a set of posters and short videos."
                        };
                        ui.add_sized(
                            [inner_w, inner_h],
                            egui::TextEdit::multiline(st.prompt_mut())
                                .hint_text(RichText::new(hint).color(theme::TEXT_HINT))
                                .frame(false),
                        );
                    });

                ui.add_space(gap);

                let can = st.can_generate();
                let fill = if can {
                    theme::GENERATE_ACTIVE_BG
                } else {
                    theme::GENERATE_DISABLED_BG
                };
                let txt = RichText::new("Generate").size(13.5).strong().color(if can {
                    theme::GENERATE_ACTIVE_TEXT
                } else {
                    theme::TEXT_HINT
                });
                if ui
                    .add_enabled_ui(can, |ui| {
                        ui.add_sized(
                            [gen_w, row_h],
                            Button::new(txt).fill(fill).rounding(Rounding::same(10.0)),
                        )
                    })
                    .inner
                    .clicked()
                {
                    st.generate_async();
                }
            });

            ui.add_space(10.0);

            // Baris toolbar bawah: kiri (Product, Naraya, Style, Ratio, Durasi, Audio) | kanan (Model)
            ui.horizontal(|ui| {
                product_chip(ui, st);
                naraya_chip(ui, st);

                if st.mode == Mode::AiVideo {
                    let style_lbl = format!("Style: {}", st.style_label());
                    if toolbar_chip(ui, &style_lbl).clicked() {
                        st.show_style_modal = true;
                    }
                    let rr = format!("{} · {}", st.output.aspect_ratio, st.output.resolution);
                    if toolbar_chip(ui, &rr).clicked() {
                        st.show_ratio_res_popover = true;
                    }
                    let dur = format!("{}s", st.output.duration_secs);
                    if toolbar_chip(ui, &dur).clicked() {
                        st.show_duration_popover = true;
                    }
                } else {
                    let auto_lbl = if st.agent_auto_mode {
                        "Auto: ON"
                    } else {
                        "Auto: OFF"
                    };
                    if toolbar_chip(ui, auto_lbl).clicked() {
                        st.show_auto_popover = true;
                    }
                }

                let audio_lbl = match (st.audio.vo_enabled, st.audio.sfx_enabled) {
                    (true, true) => "Audio: VO+SFX",
                    (true, false) => "Audio: VO",
                    (false, true) => "Audio: SFX",
                    (false, false) => "Audio: OFF",
                };
                if toolbar_chip(ui, audio_lbl).clicked() {
                    st.show_audio_popover = true;
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let full_model = st.selected_model.as_deref().unwrap_or("Model: TBD");
                    let short_model = if full_model.contains("wan2.2") && full_model.contains("5B") {
                        "Wan 2.2 5B v".to_string()
                    } else if full_model.chars().count() > 16 {
                        let cut: String = full_model.chars().take(14).collect();
                        format!("{cut}.. v")
                    } else {
                        format!("{full_model} v")
                    };
                    if toolbar_chip(ui, &short_model)
                        .on_hover_text(format!("Model: {full_model}"))
                        .clicked()
                    {
                        st.show_model_modal = true;
                    }
                });
            });
        });
}

fn mode_tab(ui: &mut egui::Ui, label: &str, mode: Mode, st: &mut UiState) {
    let active = st.mode == mode;
    let color = if active {
        theme::TEXT_STRONG
    } else {
        theme::TEXT_MUTED
    };
    let fill = if active {
        theme::NAV_ACTIVE_BG
    } else {
        egui::Color32::TRANSPARENT
    };
    if ui
        .add(
            Button::new(RichText::new(label).size(13.0).color(color))
                .fill(fill)
                .rounding(Rounding::same(8.0)),
        )
        .clicked()
    {
        st.mode = mode;
    }
}

fn toolbar_chip(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add_sized(
        [0.0, 26.0],
        Button::new(RichText::new(label).size(11.5).color(theme::TEXT_MUTED))
            .fill(theme::PANEL_BG)
            .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
            .rounding(Rounding::same(7.0)),
    )
}

fn product_chip(ui: &mut egui::Ui, st: &mut UiState) {
    let count = st.product_images.len();
    if count == 0 {
        if toolbar_chip(ui, "+ Product")
            .on_hover_text("Upload atau kelola foto produk (@Product_01)")
            .clicked()
        {
            st.show_product_modal = true;
        }
        return;
    }

    let first = st.product_images[0].clone();
    let tex = product_thumbnail_texture(ui.ctx(), &first);
    let resp = ui.horizontal(|ui| {
        if let Some(t) = &tex {
            ui.add(
                egui::Image::from_texture(t)
                    .rounding(Rounding::same(4.0))
                    .fit_to_exact_size(Vec2::splat(22.0)),
            );
        }
        let lbl = if count == 1 {
            "Product".to_string()
        } else {
            format!("Product ({count})")
        };
        toolbar_chip(ui, &lbl).on_hover_text("Klik untuk kelola foto produk (@Product_01)")
    });
    if resp.inner.clicked() {
        st.show_product_modal = true;
    }
}

fn naraya_chip(ui: &mut egui::Ui, st: &mut UiState) {
    let resp = ui.horizontal(|ui| {
        ui.add(
            egui::Image::new(egui::include_image!("../assets/naraya-tile.png"))
                .rounding(Rounding::same(4.0))
                .fit_to_exact_size(Vec2::splat(22.0)),
        );
        toolbar_chip(ui, "Naraya").on_hover_text("Host Naraya (Identity Locked)")
    });
    if resp.inner.clicked() {
        st.show_naraya_modal = true;
    }
}

fn sequential_stepper_card(ui: &mut egui::Ui, st: &mut UiState) {
    let cur = st.active_substage.unwrap_or(PipelineSubStage::RenderVideo);
    let cur_stage = st
        .notice
        .as_ref()
        .map(|n| n.stage)
        .unwrap_or(Stage::BriefAndReferences);
    Frame::none()
        .fill(theme::SIDEBAR_BG)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
        .inner_margin(Margin::same(14.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Tahap 0{}/04: {} ({}%)",
                        cur_stage.number(),
                        cur_stage.label(),
                        st.progress_pct
                    ))
                    .size(13.0)
                    .strong()
                    .color(theme::TEXT_STRONG),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Batal").clicked() {
                        st.cancel_active();
                    }
                });
            });
            ui.add_space(6.0);
            ui.add(
                egui::ProgressBar::new((st.progress_pct as f32 / 100.0).clamp(0.0, 1.0))
                    .show_percentage()
                    .animate(true),
            );
            if !st.progress_msg.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(&st.progress_msg)
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                );
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for stage in [
                    Stage::BriefAndReferences,
                    Stage::AiAgent,
                    Stage::VideoGeneration,
                    Stage::VideoResult,
                ] {
                    let active = stage == cur_stage;
                    let done = stage.number() < cur_stage.number();
                    let color = if active {
                        theme::TEXT_STRONG
                    } else if done {
                        theme::TEXT_MUTED
                    } else {
                        theme::TEXT_HINT
                    };
                    let mark = if done { "✓" } else if active { "●" } else { "○" };
                    ui.label(
                        RichText::new(format!("{mark} 0{}. {}", stage.number(), stage.label()))
                            .size(11.5)
                            .color(color),
                    );
                    ui.add_space(10.0);
                }
            });
            if cur_stage == Stage::VideoGeneration {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for substage in [
                        PipelineSubStage::RenderVideo,
                        PipelineSubStage::VoiceOverNaraya,
                        PipelineSubStage::SfxMmaudio,
                        PipelineSubStage::MuxMp4,
                    ] {
                        let active = substage == cur;
                        let done = substage.step_number() < cur.step_number();
                        let color = if active {
                            theme::TEXT_STRONG
                        } else if done {
                            theme::TEXT_MUTED
                        } else {
                            theme::TEXT_HINT
                        };
                        ui.label(
                            RichText::new(format!(
                                "{}/4 {}",
                                substage.step_number(),
                                substage.label()
                            ))
                            .size(11.0)
                            .color(color),
                        );
                        ui.add_space(8.0);
                    }
                });
            }
        });
}

fn notice_card(ui: &mut egui::Ui, job_num: u64, stage: Stage, text: &str) {
    Frame::none()
        .fill(theme::SIDEBAR_BG)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
        .inner_margin(Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!(
                    "Job #{job_num} — Tahap 0{} ({})",
                    stage.number(),
                    stage.label()
                ))
                .size(12.5)
                .strong()
                .color(theme::TEXT_STRONG),
            );
            ui.add_space(2.0);
            ui.label(RichText::new(text).size(12.0).color(theme::ACCENT_WARN));
        });
}

fn history_section(ui: &mut egui::Ui, st: &mut UiState) {
    if st.history.len() > 2 {
        ui.horizontal(|ui| {
            for (f, lbl) in [
                (HistoryFilter::All, "All"),
                (HistoryFilter::Favorites, "Favorites"),
                (HistoryFilter::AiVideo, "AI Video"),
                (HistoryFilter::AiAgent, "AI Agent"),
            ] {
                let active = st.history_filter == f;
                if ui
                    .selectable_label(active, RichText::new(lbl).size(12.0))
                    .clicked()
                {
                    st.history_filter = f;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut st.history_search)
                        .hint_text("Search results...")
                        .desired_width(170.0),
                );
            });
        });
        ui.add_space(8.0);
    }

    let q = st.history_search.trim().to_ascii_lowercase();
    let visible_indices: Vec<usize> = st
        .history
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            let filter_ok = match st.history_filter {
                HistoryFilter::All => true,
                HistoryFilter::Favorites => item.favorite,
                HistoryFilter::AiVideo => item.mode == "AI Video",
                HistoryFilter::AiAgent => item.mode == "AI Agent",
            };
            let search_ok = q.is_empty() || item.prompt.to_ascii_lowercase().contains(&q);
            filter_ok && search_ok
        })
        .map(|(i, _)| i)
        .collect();

    let mut fav_idx = None;
    let mut del_idx = None;
    let mut reuse_prompt = None;

    egui::ScrollArea::vertical()
        .id_salt("history_scroll")
        .show(ui, |ui| {
            for idx in visible_indices {
                let item = &st.history[idx];
                Frame::none()
                    .fill(theme::SIDEBAR_BG)
                    .rounding(Rounding::same(10.0))
                    .stroke(Stroke::new(1.0_f32, theme::PANEL_BORDER))
                    .inner_margin(Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Job #{} · {}", item.job_id.0, item.mode))
                                    .size(12.5)
                                    .strong()
                                    .color(theme::TEXT_STRONG),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Delete").clicked() {
                                    del_idx = Some(idx);
                                }
                                if ui
                                    .small_button(if item.favorite { "★" } else { "☆" })
                                    .clicked()
                                {
                                    fav_idx = Some(idx);
                                }
                                if ui.small_button("Edit Prompt").clicked() {
                                    reuse_prompt = Some(item.prompt.clone());
                                }
                            });
                        });
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&item.prompt)
                                .size(12.0)
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new(&item.status)
                                .size(11.5)
                                .color(theme::ACCENT_WARN),
                        );
                    });
                ui.add_space(8.0);
            }
        });

    if let Some(i) = fav_idx {
        st.toggle_favorite(i);
    }
    if let Some(i) = del_idx {
        st.delete_history(i);
    }
    if let Some(p) = reuse_prompt {
        *st.prompt_mut() = p;
    }
}

fn draw_modals(ctx: &egui::Context, st: &mut UiState) {
    if st.show_product_modal {
        let mut open = true;
        egui::Window::new("Product Input (@Product_01)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(440.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nama Produk:").color(theme::TEXT_MUTED));
                    ui.text_edit_singleline(&mut st.product_name);
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Deskripsi:     ").color(theme::TEXT_MUTED));
                    ui.text_edit_singleline(&mut st.product_desc);
                });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("+ Tambah Foto Produk").clicked() {
                        if let Some(p) = pick_image_file() {
                            st.add_product_image(p);
                        }
                    }
                    if ui.button("Sisipkan @Product_01").clicked() {
                        st.insert_product_mention();
                    }
                });
                if let Some(err) = &st.asset_error {
                    ui.add_space(6.0);
                    ui.label(RichText::new(err).color(theme::ACCENT_WARN));
                }
                ui.add_space(8.0);
                let mut to_remove = None;
                let ctx_clone = ui.ctx().clone();
                for (idx, path) in st.product_images.iter().enumerate() {
                    let tex = product_thumbnail_texture(&ctx_clone, path);
                    ui.horizontal(|ui| {
                        if let Some(t) = &tex {
                            ui.add(
                                egui::Image::from_texture(t)
                                    .rounding(Rounding::same(6.0))
                                    .fit_to_exact_size(Vec2::splat(48.0)),
                            );
                        }
                        ui.label(RichText::new(path).size(11.5).color(theme::TEXT_MUTED));
                        if ui.small_button("Hapus").clicked() {
                            to_remove = Some(idx);
                        }
                    });
                    ui.add_space(4.0);
                }
                if let Some(idx) = to_remove {
                    st.remove_product_image(idx);
                }
            });
        if !open {
            st.show_product_modal = false;
        }
    }

    if st.show_naraya_modal {
        let mut open = true;
        egui::Window::new("Naraya — Identity Locked")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Image::new(egui::include_image!("../assets/naraya-tile.png"))
                            .rounding(Rounding::same(10.0))
                            .fit_to_exact_size(Vec2::splat(96.0)),
                    );
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Host Utama Terkunci")
                                .size(13.5)
                                .strong()
                                .color(theme::TEXT_STRONG),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Referensi: assets/naraya/naraya-reference.mp4")
                                .size(11.5)
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(
                            RichText::new("Voice-Over: assets/naraya/naraya-voice.wav")
                                .size(11.5)
                                .color(theme::TEXT_HINT),
                        );
                    });
                });
            });
        if !open {
            st.show_naraya_modal = false;
        }
    }

    if st.show_audio_popover {
        let mut open = true;
        let est_secs = st.audio.estimated_vo_secs();
        let max_secs = st.output.duration_secs as f32;
        let too_long = st.audio.vo_enabled && est_secs > max_secs;
        egui::Window::new("Audio & Voice-Over Naraya")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.checkbox(&mut st.audio.vo_enabled, "Voice-Over Naraya (Identity Locked)");
                if st.audio.vo_enabled {
                    ui.add_space(4.0);
                    ui.add_sized(
                        [ui.available_width(), 56.0],
                        egui::TextEdit::multiline(&mut st.audio.vo_script).hint_text(
                            RichText::new("Naskah yang diucapkan Naraya...")
                                .color(theme::TEXT_HINT),
                        ),
                    );
                    let dur_text = if too_long {
                        format!(
                            "Est. baca ~{est_secs:.1}s / {}s (terlalu panjang)",
                            st.output.duration_secs
                        )
                    } else {
                        format!("Est. baca ~{est_secs:.1}s / {}s", st.output.duration_secs)
                    };
                    ui.label(
                        RichText::new(dur_text)
                            .size(11.0)
                            .color(if too_long {
                                theme::ACCENT_WARN
                            } else {
                                theme::TEXT_HINT
                            }),
                    );
                }
                ui.add_space(8.0);
                ui.checkbox(&mut st.audio.sfx_enabled, "Efek Suara Latar (MMAudio)");
                if st.audio.sfx_enabled {
                    ui.add_space(4.0);
                    ui.add_sized(
                        [ui.available_width(), 24.0],
                        egui::TextEdit::singleline(&mut st.audio.sfx_prompt).hint_text(
                            RichText::new("Opsional: suara botol dibuka, ambience studio...")
                                .color(theme::TEXT_HINT),
                        ),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("SFX Balance:").size(11.5).color(theme::TEXT_MUTED));
                        ui.add(
                            egui::Slider::new(&mut st.audio.sfx_balance_pct, 0..=50)
                                .suffix("%")
                                .step_by(5.0),
                        );
                    });
                }
            });
        if !open {
            st.show_audio_popover = false;
        }
    }

    if st.show_model_modal {
        let mut open = true;
        egui::Window::new("Model Manager")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                if let Some(hw) = &st.hardware {
                    ui.label(
                        RichText::new(format!("GPU: {}", hw.gpu_name))
                            .size(13.0)
                            .strong()
                            .color(theme::TEXT_STRONG),
                    );
                    ui.label(
                        RichText::new(format!(
                            "VRAM: {} MB | RAM: {} MB",
                            hw.available_vram_mb, hw.available_ram_mb
                        ))
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                    );
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);
                }
                if st.installed_models.is_empty() {
                    ui.label(
                        RichText::new("Belum ada model AI lokal terpasang.")
                            .size(12.5)
                            .color(theme::ACCENT_WARN),
                    );
                } else {
                    for m in &st.installed_models {
                        let sel = st.selected_model.as_deref() == Some(m.id.as_str());
                        if ui
                            .selectable_label(sel, RichText::new(&m.display_name).size(12.0))
                            .clicked()
                        {
                            st.selected_model = Some(m.id.clone());
                            st.show_model_modal = false;
                        }
                    }
                }
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Reference profile")
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_STRONG),
                );
                let phantom_installed = st
                    .installed_models
                    .iter()
                    .any(|model| model.id.to_ascii_lowercase().contains("phantom"));
                let phantom_selected = st
                    .selected_model
                    .as_deref()
                    .is_some_and(|model| model.to_ascii_lowercase().contains("phantom"));
                if ui
                    .selectable_label(phantom_selected, "Phantom 1.3B - Naraya + Product references")
                    .clicked()
                {
                    st.selected_model = Some(PHANTOM_1_3B_MODEL_ID.into());
                }
                ui.label(
                    RichText::new(
                        "A lower-memory reference profile intended for MMGP on 8 GB GPUs. Actual VRAM use depends on resolution and settings; verify on the target GPU.",
                    )
                    .size(10.5)
                    .color(theme::TEXT_MUTED),
                );
                if !phantom_installed {
                    ui.label(
                        RichText::new(
                            "Phantom 1.3B checkpoint is not installed. Install it in WanGP before generating.",
                        )
                        .size(10.5)
                        .color(theme::ACCENT_WARN),
                    );
                }
            });
        if !open {
            st.show_model_modal = false;
        }
    }

    if st.show_style_modal {
        let mut open = true;
        egui::Window::new("Choose style")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(480.0);
                let styles: &[(Option<StylePreset>, &str)] = &[
                    (None, "General Video"),
                    (Some(StylePreset::Ugc), "UGC"),
                    (Some(StylePreset::Commercial), "Commercial"),
                    (Some(StylePreset::Luxury), "Luxury"),
                    (Some(StylePreset::Cinematic), "Cinematic"),
                    (Some(StylePreset::Unboxing), "Unboxing"),
                    (Some(StylePreset::ProductShowcase), "Product Showcase"),
                    (Some(StylePreset::Asmr), "ASMR"),
                ];
                egui::Grid::new("style_grid")
                    .spacing(Vec2::splat(10.0))
                    .show(ui, |ui| {
                        for (idx, (val, name)) in styles.iter().enumerate() {
                            let selected = st.style == *val;
                            let stroke = if selected {
                                Stroke::new(1.5_f32, theme::TEXT_STRONG)
                            } else {
                                Stroke::new(1.0_f32, theme::PANEL_BORDER)
                            };
                            if ui
                                .add_sized(
                                    [112.0, 64.0],
                                    Button::new(
                                        RichText::new(*name).size(12.0).color(theme::TEXT_STRONG),
                                    )
                                    .fill(theme::TILE_BG)
                                    .stroke(stroke)
                                    .rounding(Rounding::same(10.0)),
                                )
                                .clicked()
                            {
                                st.style = *val;
                                st.show_style_modal = false;
                            }
                            if (idx + 1) % 4 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        if !open {
            st.show_style_modal = false;
        }
    }

    if st.show_ratio_res_popover {
        let mut open = true;
        egui::Window::new("Aspect ratio & Resolution")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(300.0);
                ui.label(
                    RichText::new("Aspect ratio")
                        .size(12.0)
                        .strong()
                        .color(theme::TEXT_STRONG),
                );
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for r in ["21:9", "16:9", "4:3", "1:1", "3:4", "9:16"] {
                        let sel = st.output.aspect_ratio == r;
                        if ui
                            .selectable_label(sel, RichText::new(r).size(12.0))
                            .clicked()
                        {
                            st.output.aspect_ratio = r.into();
                        }
                    }
                });
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Resolution")
                        .size(12.0)
                        .strong()
                        .color(theme::TEXT_STRONG),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for res in ["480P", "720P", "1080P"] {
                        let sel = st.output.resolution == res;
                        if ui
                            .selectable_label(sel, RichText::new(res).size(12.0))
                            .clicked()
                        {
                            st.output.resolution = res.into();
                        }
                    }
                });
            });
        if !open {
            st.show_ratio_res_popover = false;
        }
    }

    if st.show_duration_popover {
        let mut open = true;
        egui::Window::new("Duration")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(280.0);
                ui.add(
                    egui::Slider::new(&mut st.output.duration_secs, 0..=30)
                        .suffix("s")
                        .step_by(1.0),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "Skala 0s–30s (default 15s; batas akhir mengikuti model terpilih)",
                    )
                    .size(10.5)
                    .color(theme::TEXT_HINT),
                );
            });
        if !open {
            st.show_duration_popover = false;
        }
    }

    if st.show_auto_popover {
        let mut open = true;
        egui::Window::new("Settings (AI Agent)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_min_width(280.0);
                ui.checkbox(&mut st.agent_auto_mode, "Auto");
                ui.add_space(6.0);
                ui.add_enabled_ui(!st.agent_auto_mode, |ui| {
                    ui.label(
                        RichText::new("Video Aspect ratio")
                            .size(11.5)
                            .color(theme::TEXT_MUTED),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for r in ["21:9", "16:9", "4:3", "1:1", "3:4", "9:16"] {
                            let sel = st.output.aspect_ratio == r;
                            if ui.selectable_label(sel, r).clicked() {
                                st.output.aspect_ratio = r.into();
                            }
                        }
                    });
                });
            });
        if !open {
            st.show_auto_popover = false;
        }
    }
}

fn product_thumbnail_texture(ctx: &egui::Context, path: &str) -> Option<egui::TextureHandle> {
    use std::collections::HashMap;
    let id = egui::Id::new("product_thumb_cache");
    let cached = ctx.data_mut(|d| {
        d.get_temp::<HashMap<String, Option<egui::TextureHandle>>>(id)
            .and_then(|m| m.get(path).cloned())
    });
    if let Some(hit) = cached {
        return hit;
    }

    let tex = image::open(path).ok().map(|img| {
        let thumb = img.thumbnail(256, 256).to_rgba8();
        let size = [thumb.width() as usize, thumb.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
        ctx.load_texture(
            format!("product_thumb:{path}"),
            color_image,
            egui::TextureOptions::LINEAR,
        )
    });

    ctx.data_mut(|d| {
        let map = d.get_temp_mut_or_default::<HashMap<String, Option<egui::TextureHandle>>>(id);
        map.insert(path.to_string(), tex.clone());
    });
    tex
}

#[cfg(windows)]
fn pick_image_file() -> Option<String> {
    let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Filter = 'Images (*.png;*.jpg;*.jpeg;*.webp)|*.png;*.jpg;*.jpeg;*.webp'; if ($d.ShowDialog() -eq 'OK') { Write-Output $d.FileName }";
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(not(windows))]
fn pick_image_file() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ScreenLayout;

    fn frame(st: &mut UiState) -> usize {
        let ctx = egui::Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1280.0, 800.0),
            )),
            ..Default::default()
        };
        let out = ctx.run(raw, |ctx| draw(ctx, st));
        ctx.tessellate(out.shapes, out.pixels_per_point).len()
    }

    #[test]
    fn both_modes_and_layouts_render_without_panic() {
        let mut st = UiState::default();
        assert!(frame(&mut st) > 0);
        st.mode = Mode::AiAgent;
        assert!(frame(&mut st) > 0);
        st.layout = ScreenLayout::Home;
        assert!(frame(&mut st) > 0);
        st.mode = Mode::AiVideo;
        assert!(frame(&mut st) > 0);
    }

    #[test]
    fn labels_stay_within_blueprint_scope() {
        for l in LABELS {
            for f in FORBIDDEN {
                assert!(!l.contains(f), "label '{l}' memuat istilah terlarang '{f}'");
            }
        }
    }

    #[test]
    fn naraya_tile_asset_decodes() {
        let img = image::load_from_memory(include_bytes!("../assets/naraya-tile.png"))
            .expect("aset Naraya harus terbaca");
        assert_eq!((img.width(), img.height()), (256, 256));
    }

    #[test]
    fn ai_image_mode_does_not_exist() {
        let all = [Mode::AiVideo, Mode::AiAgent];
        for m in all {
            match m {
                Mode::AiVideo | Mode::AiAgent => {} // tambah varian baru memaksa tes ini diperbarui
            }
        }
    }
}
