//! Authentic Fallout Equestria: Remains UI overlay (1280x800 RGBA) using real SWF skins
//! (`visPipBuck`, `visualGUI.selector`, `visualGUI.*Bar`, `visMainMenu`) and the original
//! embedded `Lucida Console` vector font from `pfe.swf`.
use crate::font::{blend_px, draw_text_outlined_px, draw_text_px, text_width_px};
use remains_import::{
    Coord, TriggerKind,
    player::{font::SwfFont, sprites::SpriteImage, ui_skins::UiSkins},
};

pub const UI_W: usize = 1280;
pub const UI_H: usize = 800;

// Authentic Remains PipBuck phosphor palette (matching original screenshots).
const PHOS: [u8; 4] = [48, 255, 138, 255];
const PHOS_SOFT: [u8; 4] = [84, 232, 148, 255];
const PHOS_DIM: [u8; 4] = [28, 128, 72, 255];
const PHOS_LINE: [u8; 4] = [24, 96, 56, 220];
const PHOS_BG_SOLID: [u8; 4] = [6, 18, 12, 244];
const PHOS_BTN: [u8; 4] = [14, 42, 26, 220];
const PHOS_BTN_HI: [u8; 4] = [32, 92, 54, 240];
const AMBER: [u8; 4] = [255, 196, 84, 255];
const CRIMSON: [u8; 4] = [255, 76, 62, 255];
const PAPER: [u8; 4] = [212, 252, 226, 255];
const MUTED: [u8; 4] = [118, 186, 144, 255];
const SHADE: [u8; 4] = [4, 10, 7, 178];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PipTab {
    #[default]
    Stat,
    Inv,
    Map,
    Opt,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiMode {
    #[default]
    Hud,
    Menu,
    PipBuck(PipTab),
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiAction {
    Resume,
    CloseOverlay,
    OpenTab(PipTab),
    OpenArmory,
    Save,
    Load,
    EquipWeapon(String),
    Reload,
    ToggleTextured,
    ToggleRtx,
    ToggleFeel,
    Zoom(f32),
    ResetRoom,
    Quit,
}

#[derive(Clone, Debug)]
struct HitRect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    action: UiAction,
}

impl HitRect {
    fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

pub struct UiWeaponRow {
    pub id: String,
    pub name: String,
    pub hold: u32,
    pub holder: u32,
    pub damage: u32,
    pub equipped: bool,
}

pub struct UiItemRow {
    pub name: String,
    pub count: u32,
}

pub struct UiRoomNode {
    pub coord: Coord,
    pub is_current: bool,
    pub enemies_alive: usize,
}

/// Floating world-object selector (`visualGUI.selector` + label, Screenshot 4).
pub struct UiSelector {
    pub screen_x: i32,
    pub screen_y: i32,
    pub title: String,
    pub prompt: String,
}

pub struct UiModel<'a> {
    pub room_name: &'a str,
    pub room_coord: Coord,
    pub player_x: f64,
    pub player_y: f64,
    pub hp: f32,
    pub max_hp: f32,
    pub kills: u32,
    pub enemies_alive: usize,
    pub weapon_name: Option<&'a str>,
    pub weapon_ammo: Option<(u32, u32, u32)>,
    pub interact_hint: Option<&'a str>,
    pub status_msg: Option<&'a str>,
    pub selector: Option<&'a UiSelector>,
    pub weapons: &'a [UiWeaponRow],
    pub items: &'a [UiItemRow],
    pub rooms: &'a [UiRoomNode],
    pub triggers: &'a [(TriggerKind, bool)],
    pub textured: bool,
    pub rtx: bool,
    pub responsive: bool,
    pub zoom: f32,
    pub paused: bool,
    pub skins: Option<&'a UiSkins>,
    pub font: Option<&'a SwfFont>,
}

pub struct UiState {
    pub mode: UiMode,
    hover: Option<(i32, i32)>,
    hits: Vec<HitRect>,
    rgba: Vec<u8>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            mode: UiMode::Hud,
            hover: None,
            hits: Vec::new(),
            rgba: vec![0u8; UI_W * UI_H * 4],
        }
    }
}

impl UiState {
    pub fn is_modal(&self) -> bool {
        !matches!(self.mode, UiMode::Hud)
    }

    pub fn pixels(&self) -> &[u8] {
        &self.rgba
    }

    pub fn set_cursor(&mut self, screen_x: f64, screen_y: f64, win_w: u32, win_h: u32) {
        if win_w == 0 || win_h == 0 {
            self.hover = None;
            return;
        }
        let lx = (screen_x * UI_W as f64 / f64::from(win_w)) as i32;
        let ly = (screen_y * UI_H as f64 / f64::from(win_h)) as i32;
        self.hover = Some((lx, ly));
    }

    pub fn toggle_pip(&mut self) {
        self.mode = match self.mode {
            UiMode::PipBuck(_) => UiMode::Hud,
            _ => UiMode::PipBuck(PipTab::Stat),
        };
    }

    pub fn toggle_menu(&mut self) {
        self.mode = match self.mode {
            UiMode::PipBuck(_) => UiMode::Hud,
            UiMode::Menu => UiMode::Hud,
            UiMode::Hud => UiMode::Menu,
        };
    }

    pub fn click(&self, screen_x: f64, screen_y: f64, win_w: u32, win_h: u32) -> Option<UiAction> {
        if win_w == 0 || win_h == 0 {
            return None;
        }
        let lx = (screen_x * UI_W as f64 / f64::from(win_w)) as i32;
        let ly = (screen_y * UI_H as f64 / f64::from(win_h)) as i32;
        self.hits
            .iter()
            .rev()
            .find(|r| r.contains(lx, ly))
            .map(|r| r.action.clone())
    }

    pub fn render(&mut self, m: &UiModel<'_>) {
        self.rgba.fill(0);
        self.hits.clear();
        let hover = self.hover;
        let is_hovered = |x: i32, y: i32, w: i32, h: i32| {
            hover.is_some_and(|(hx, hy)| hx >= x && hx < x + w && hy >= y && hy < y + h)
        };

        match self.mode {
            UiMode::Hud => self.draw_hud(m),
            UiMode::Menu => self.draw_menu(m.skins, m.font, &is_hovered),
            UiMode::PipBuck(tab) => self.draw_pipbuck(m, tab, &is_hovered),
        }
    }

    /// Clean, cinematic gameplay HUD matching Screenshots 1, 2 & 4 with embedded `Lucida Console`.
    fn draw_hud(&mut self, m: &UiModel<'_>) {
        let f = m.font;

        // Real floating 4-triangle selector over interactive container / door / sign (Screenshot 4).
        if let Some(sel) = m.selector {
            let cx = sel.screen_x;
            let cy = sel.screen_y;
            if let Some(skin) = m.skins.and_then(|s| s.selector.as_ref()) {
                let ox = cx - skin.origin_x;
                let oy = cy - skin.origin_y;
                blit_premul(&mut self.rgba, &skin.image, ox, oy, 0.92);
            } else {
                draw_selector_triangles(&mut self.rgba, cx, cy, 42);
            }
            let tw = text_width_px(&sel.title, 16, f);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                cx - tw / 2,
                cy + 24,
                &sel.title,
                16,
                PHOS,
                f,
            );
            let pw = text_width_px(&sel.prompt, 15, f);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                cx - pw / 2,
                cy + 44,
                &sel.prompt,
                15,
                PHOS,
                f,
            );
        }

        // Minimal unobtrusive top-left HP bar & value (no dark panel).
        let hp_ratio = (m.hp / m.max_hp.max(1.0)).clamp(0.0, 1.0);
        let hp_col = if hp_ratio < 0.35 { CRIMSON } else { PHOS };
        if let Some(hp_skin) = m.skins.and_then(|s| s.hp_bar.as_ref()) {
            blit_clipped_bar(&mut self.rgba, &hp_skin.image, 18, 16, hp_ratio, 0.92);
            let hp_txt = format!("{:.0}/{:.0}", m.hp, m.max_hp);
            draw_text_outlined_px(&mut self.rgba, UI_W, UI_H, 200, 19, &hp_txt, 14, hp_col, f);
        } else {
            let hp_txt = format!("ОЗ {:.0}/{:.0}", m.hp, m.max_hp);
            draw_text_outlined_px(&mut self.rgba, UI_W, UI_H, 20, 18, &hp_txt, 14, hp_col, f);
        }

        if let Some((hold, holder, reserve)) = m.weapon_ammo {
            let wname = m.weapon_name.unwrap_or("");
            let line = format!("{wname}  {hold}/{holder} ({reserve})");
            let tw = text_width_px(&line, 14, f);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                UI_W as i32 - tw - 22,
                UI_H as i32 - 34,
                &line,
                14,
                if hold == 0 { CRIMSON } else { PHOS_SOFT },
                f,
            );
        }

        // Centered bright-green outlined message at the bottom (Screenshots 1 & 2!).
        if let Some(msg) = m.status_msg {
            let tw = text_width_px(msg, 14, f);
            let mx = ((UI_W as i32 - tw) / 2).max(20);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                mx,
                UI_H as i32 - 60,
                msg,
                14,
                PHOS,
                f,
            );
        } else if m.selector.is_none()
            && let Some(hint) = m.interact_hint
        {
            let tw = text_width_px(hint, 14, f);
            let hx = ((UI_W as i32 - tw) / 2).max(20);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                hx,
                UI_H as i32 - 60,
                hint,
                14,
                PHOS,
                f,
            );
        }

        if m.paused {
            let lbl = "ПАУЗА  [P]";
            let tw = text_width_px(lbl, 22, f);
            draw_text_outlined_px(
                &mut self.rgba,
                UI_W,
                UI_H,
                (UI_W as i32 - tw) / 2,
                32,
                lbl,
                22,
                AMBER,
                f,
            );
        }
    }

    fn draw_menu(
        &mut self,
        skins: Option<&UiSkins>,
        font: Option<&SwfFont>,
        hovered: &impl Fn(i32, i32, i32, i32) -> bool,
    ) {
        fill_rect(
            &mut self.rgba,
            0,
            0,
            UI_W as i32,
            UI_H as i32,
            [4, 10, 7, 212],
        );
        if let Some(bg) = skins.and_then(|s| s.menu_bg.as_ref()) {
            let bx = (UI_W as i32 - bg.image.width as i32) / 2;
            let by = (UI_H as i32 - bg.image.height as i32) / 2;
            blit_premul(&mut self.rgba, &bg.image, bx, by, 0.72);
        }
        let mw = 380;
        let mh = 430;
        let mx = (UI_W as i32 - mw) / 2;
        let my = (UI_H as i32 - mh) / 2;
        fill_rect(&mut self.rgba, mx, my, mw, mh, [6, 18, 12, 224]);
        apply_scanlines(&mut self.rgba, mx, my, mw, mh);
        stroke_rect(&mut self.rgba, mx, my, mw, mh, PHOS);
        stroke_rect(&mut self.rgba, mx + 4, my + 4, mw - 8, mh - 8, PHOS_DIM);

        let title = "REMAINS RUST";
        let tx = mx + (mw - text_width_px(title, 24, font)) / 2;
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            tx,
            my + 24,
            title,
            24,
            PHOS,
            true,
            font,
        );
        let sub = "МЕНЮ ПАУЗЫ";
        let sx = mx + (mw - text_width_px(sub, 14, font)) / 2;
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            sx,
            my + 58,
            sub,
            14,
            AMBER,
            true,
            font,
        );

        let items = [
            ("Продолжить", UiAction::Resume),
            ("Оружейная (бой)", UiAction::OpenArmory),
            ("Сохранить (Ctrl+S)", UiAction::Save),
            ("Загрузить (Ctrl+L)", UiAction::Load),
            ("Настройки (ПипБак)", UiAction::OpenTab(PipTab::Opt)),
            ("Выход", UiAction::Quit),
        ];
        for (i, (label, action)) in items.into_iter().enumerate() {
            let bx = mx + 40;
            let by = my + 96 + i as i32 * 50;
            let bw = mw - 80;
            let bh = 40;
            self.button(
                bx,
                by,
                bw,
                bh,
                label,
                14,
                hovered(bx, by, bw, bh),
                false,
                action,
                font,
            );
        }
    }

    /// Exact visPipBuck layout derived from pfe.swf (Screenshot 3) with embedded `Lucida Console`.
    fn draw_pipbuck(
        &mut self,
        m: &UiModel<'_>,
        tab: PipTab,
        hovered: &impl Fn(i32, i32, i32, i32) -> bool,
    ) {
        let f = m.font;
        fill_rect(&mut self.rgba, 0, 0, UI_W as i32, UI_H as i32, SHADE);

        let (ox, oy, layout) = if let Some(skins) = m.skins
            && let Some(pip) = &skins.pipbuck
        {
            let ox = (UI_W as i32 - pip.image.width as i32) / 2;
            let oy = (UI_H as i32 - pip.image.height as i32) / 2;
            blit_premul(&mut self.rgba, &pip.image, ox, oy, 1.0);
            (ox, oy, skins.pip_layout.clone())
        } else {
            (100, 96, None)
        };

        if layout.is_none() {
            fill_rect(&mut self.rgba, ox + 190, oy + 112, 740, 412, PHOS_BG_SOLID);
            stroke_rect(&mut self.rgba, ox + 190, oy + 112, 740, 412, PHOS);
        }

        // Exact SWF left-bezel buttons (`but1/but2/but3/but5/but0`).
        let b1 = layout.as_ref().map_or([212, 153, 73, 37], |l| l.but1);
        let b2 = layout.as_ref().map_or([212, 197, 73, 37], |l| l.but2);
        let b3 = layout.as_ref().map_or([212, 242, 73, 37], |l| l.but3);
        let b5 = layout.as_ref().map_or([212, 332, 73, 37], |l| l.but5);
        let b0 = layout.as_ref().map_or([219, 467, 73, 37], |l| l.but0);
        let pr = layout
            .as_ref()
            .map_or([824, 153, 91, 288], |l| l.right_panel);

        for (rect, label, active, action) in [
            (
                b1,
                "Статус",
                tab == PipTab::Stat,
                UiAction::OpenTab(PipTab::Stat),
            ),
            (
                b2,
                "Инвент.",
                tab == PipTab::Inv,
                UiAction::OpenTab(PipTab::Inv),
            ),
            (
                b3,
                "Инфо",
                tab == PipTab::Map,
                UiAction::OpenTab(PipTab::Map),
            ),
            (
                b5,
                "Меню",
                tab == PipTab::Opt,
                UiAction::OpenTab(PipTab::Opt),
            ),
            (b0, "Закр", false, UiAction::CloseOverlay),
        ] {
            let bx = ox + rect[0];
            let by = oy + rect[1];
            let bw = rect[2];
            let bh = rect[3];
            self.pip_side_button(
                bx,
                by,
                bw,
                bh,
                label,
                hovered(bx, by, bw, bh),
                active,
                action,
                f,
            );
        }

        // Right mini-screen (`pr = [824, 153, 91, 288]`): HP / Armor / Caps (Screenshot 3!).
        let rx = ox + pr[0];
        let ry = oy + pr[1];
        let rw = pr[2];
        let rh = pr[3];
        fill_rect(&mut self.rgba, rx, ry, rw, rh, [4, 16, 10, 210]);
        apply_scanlines(&mut self.rgba, rx, ry, rw, rh);
        let hp_line = format!("+{:.0}/{:.0}", m.hp, m.max_hp);
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            rx + 8,
            ry + 14,
            &hp_line,
            12,
            PHOS,
            true,
            f,
        );
        fill_rect(&mut self.rgba, rx + 6, ry + 34, rw - 12, 1, PHOS_LINE);
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            rx + 8,
            ry + 190,
            "100%",
            12,
            PHOS_SOFT,
            true,
            f,
        );
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            rx + 8,
            ry + 214,
            "0",
            12,
            PHOS_SOFT,
            true,
            f,
        );

        // Usable inner glass screen strictly between left buttons and right bezel!
        let sx = ox + 298;
        let sy = oy + 142;
        let sw = 510;
        let sh = 352;
        fill_rect(&mut self.rgba, sx, sy, sw, sh, [4, 18, 10, 214]);
        apply_scanlines(&mut self.rgba, sx, sy, sw, sh);

        let title = match tab {
            PipTab::Stat => "Главное",
            PipTab::Inv => "Инвентарь",
            PipTab::Map => "Карта",
            PipTab::Opt => "Меню и настройки",
        };
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            sx + 14,
            sy + 10,
            title,
            15,
            PHOS,
            true,
            f,
        );
        fill_rect(&mut self.rgba, sx + 10, sy + 32, sw - 20, 2, PHOS_DIM);

        let bx = sx + 14;
        let by = sy + 44;

        match tab {
            PipTab::Stat => {
                let rows = [
                    ("Имя", "Литлпип".to_string()),
                    ("Уровень", "1".to_string()),
                    ("Здоровье", format!("{:.0} / {:.0}", m.hp, m.max_hp)),
                    (
                        "Комната",
                        format!("{} ({},{})", m.room_name, m.room_coord.0, m.room_coord.1),
                    ),
                    (
                        "Позиция",
                        format!("X={:.0} Y={:.0}", m.player_x, m.player_y),
                    ),
                    ("Враги", format!("{}", m.enemies_alive)),
                    ("Убийства", format!("{}", m.kills)),
                    (
                        "Физика",
                        if m.responsive {
                            "RESPONSIVE"
                        } else {
                            "CLASSIC"
                        }
                        .to_string(),
                    ),
                    (
                        "Рендер",
                        if m.rtx { "RTX ON" } else { "Standard" }.to_string(),
                    ),
                ];
                for (i, (k, v)) in rows.iter().enumerate() {
                    let ry_row = by + i as i32 * 28;
                    draw_text_px(
                        &mut self.rgba,
                        UI_W,
                        UI_H,
                        bx,
                        ry_row,
                        k,
                        13,
                        MUTED,
                        false,
                        f,
                    );
                    draw_text_px(
                        &mut self.rgba,
                        UI_W,
                        UI_H,
                        bx + 150,
                        ry_row,
                        v,
                        13,
                        PHOS,
                        false,
                        f,
                    );
                    fill_rect(&mut self.rgba, bx, ry_row + 20, sw - 28, 1, PHOS_LINE);
                }
                let foot = "F удар · Shift+F пинок · E/ЛКМ действие · R перез.";
                draw_text_px(
                    &mut self.rgba,
                    UI_W,
                    UI_H,
                    bx,
                    sy + sh - 24,
                    foot,
                    11,
                    MUTED,
                    false,
                    f,
                );
            }
            PipTab::Inv => {
                let rw_item = 318;
                for (i, w) in m.weapons.iter().take(7).enumerate() {
                    let ry_row = by + i as i32 * 33;
                    let label = format!(
                        "{}{} {}/{} ({})",
                        if w.equipped { "> " } else { "" },
                        truncate(&w.name, 16),
                        w.hold,
                        w.holder,
                        w.damage
                    );
                    self.button(
                        bx,
                        ry_row,
                        rw_item,
                        28,
                        &label,
                        12,
                        hovered(bx, ry_row, rw_item, 28),
                        w.equipped,
                        UiAction::EquipWeapon(w.id.clone()),
                        f,
                    );
                }
                if m.weapons.is_empty() {
                    draw_text_px(
                        &mut self.rgba,
                        UI_W,
                        UI_H,
                        bx,
                        by + 6,
                        "Оружия нет",
                        13,
                        MUTED,
                        false,
                        f,
                    );
                }
                let rel_y = sy + sh - 46;
                self.button(
                    bx,
                    rel_y,
                    200,
                    30,
                    "Перезарядить [R]",
                    13,
                    hovered(bx, rel_y, 200, 30),
                    false,
                    UiAction::Reload,
                    f,
                );

                // Items column on right side of inner screen.
                let ix = bx + 334;
                draw_text_px(
                    &mut self.rgba,
                    UI_W,
                    UI_H,
                    ix,
                    by,
                    "Предметы",
                    13,
                    AMBER,
                    false,
                    f,
                );
                for (i, item) in m.items.iter().take(9).enumerate() {
                    let line = format!("{} ×{}", truncate(&item.name, 12), item.count);
                    draw_text_px(
                        &mut self.rgba,
                        UI_W,
                        UI_H,
                        ix,
                        by + 24 + i as i32 * 24,
                        &line,
                        12,
                        PAPER,
                        false,
                        f,
                    );
                }
            }
            PipTab::Map => {
                if let (Some(min_x), Some(min_y)) = (
                    m.rooms.iter().map(|r| r.coord.0).min(),
                    m.rooms.iter().map(|r| r.coord.1).min(),
                ) {
                    for r in m.rooms {
                        let gx = bx + (r.coord.0 - min_x) * 76;
                        let gy = by + 10 + (r.coord.1 - min_y) * 50;
                        let fill = if r.is_current {
                            [28, 92, 52, 230]
                        } else {
                            [10, 30, 18, 210]
                        };
                        let border = if r.is_current {
                            AMBER
                        } else if r.enemies_alive > 0 {
                            CRIMSON
                        } else {
                            PHOS_DIM
                        };
                        fill_rect(&mut self.rgba, gx, gy, 68, 40, fill);
                        stroke_rect(&mut self.rgba, gx, gy, 68, 40, border);
                        let lbl = format!("{}-{}", r.coord.0, r.coord.1);
                        let lw = text_width_px(&lbl, 13, f);
                        draw_text_px(
                            &mut self.rgba,
                            UI_W,
                            UI_H,
                            gx + (68 - lw) / 2,
                            gy + 12,
                            &lbl,
                            13,
                            if r.is_current { AMBER } else { PHOS_SOFT },
                            false,
                            f,
                        );
                    }
                }
                let doors = m
                    .triggers
                    .iter()
                    .filter(|(k, _)| *k == TriggerKind::Door)
                    .count();
                let signs = m
                    .triggers
                    .iter()
                    .filter(|(k, _)| *k == TriggerKind::Sign)
                    .count();
                let info = format!(
                    "Двери: {doors}  ·  Знаки: {signs}  ·  Враги: {}",
                    m.enemies_alive
                );
                draw_text_px(
                    &mut self.rgba,
                    UI_W,
                    UI_H,
                    bx,
                    sy + sh - 28,
                    &info,
                    12,
                    MUTED,
                    false,
                    f,
                );
            }
            PipTab::Opt => {
                let rows = [
                    (
                        format!("Текстуры: {}", if m.textured { "ВКЛ" } else { "ВЫКЛ" }),
                        UiAction::ToggleTextured,
                    ),
                    (
                        format!("RTX свет: {}", if m.rtx { "ВКЛ" } else { "ВЫКЛ" }),
                        UiAction::ToggleRtx,
                    ),
                    (
                        format!(
                            "Физика: {}",
                            if m.responsive {
                                "RESPONSIVE"
                            } else {
                                "CLASSIC"
                            }
                        ),
                        UiAction::ToggleFeel,
                    ),
                    ("Сохранить (Ctrl+S)".into(), UiAction::Save),
                    ("Загрузить (Ctrl+L)".into(), UiAction::Load),
                    ("Оружейная (G)".into(), UiAction::OpenArmory),
                    ("Сброс комнаты".into(), UiAction::ResetRoom),
                ];
                for (i, (label, action)) in rows.into_iter().enumerate() {
                    let ry_row = by + i as i32 * 38;
                    self.button(
                        bx,
                        ry_row,
                        320,
                        32,
                        &label,
                        13,
                        hovered(bx, ry_row, 320, 32),
                        false,
                        action,
                        f,
                    );
                }
                let zx = bx + 340;
                draw_text_px(
                    &mut self.rgba,
                    UI_W,
                    UI_H,
                    zx,
                    by + 6,
                    &format!("Зум {:.2}x", m.zoom),
                    13,
                    PHOS_SOFT,
                    false,
                    f,
                );
                self.button(
                    zx,
                    by + 38,
                    60,
                    32,
                    "-",
                    16,
                    hovered(zx, by + 38, 60, 32),
                    false,
                    UiAction::Zoom(-0.15),
                    f,
                );
                self.button(
                    zx + 72,
                    by + 38,
                    60,
                    32,
                    "+",
                    16,
                    hovered(zx + 72, by + 38, 60, 32),
                    false,
                    UiAction::Zoom(0.15),
                    f,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn pip_side_button(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: &str,
        hovered: bool,
        active: bool,
        action: UiAction,
        font: Option<&SwfFont>,
    ) {
        let bg = if active {
            [36, 128, 72, 235]
        } else if hovered {
            PHOS_BTN_HI
        } else {
            PHOS_BTN
        };
        let border = if active || hovered { PHOS } else { PHOS_DIM };
        fill_rect(&mut self.rgba, x, y, w, h, bg);
        stroke_rect(&mut self.rgba, x, y, w, h, border);
        let px = 12u16;
        let tw = text_width_px(label, px, font);
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            x + (w - tw) / 2,
            y + (h - i32::from(px)) / 2,
            label,
            px,
            if active || hovered { PAPER } else { PHOS },
            false,
            font,
        );
        self.hits.push(HitRect { x, y, w, h, action });
    }

    #[allow(clippy::too_many_arguments)]
    fn button(
        &mut self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        label: &str,
        px_size: u16,
        hovered: bool,
        active: bool,
        action: UiAction,
        font: Option<&SwfFont>,
    ) {
        let bg = if hovered {
            PHOS_BTN_HI
        } else if active {
            [22, 66, 40, 235]
        } else {
            [10, 28, 18, 220]
        };
        let border = if hovered || active { PHOS } else { PHOS_DIM };
        let fg = if hovered || active { PAPER } else { PHOS };
        fill_rect(&mut self.rgba, x, y, w, h, bg);
        stroke_rect(&mut self.rgba, x, y, w, h, border);
        let tw = text_width_px(label, px_size, font);
        let lx = x + ((w - tw) / 2).max(6);
        let ly = y + (h - i32::from(px_size)) / 2;
        draw_text_px(
            &mut self.rgba,
            UI_W,
            UI_H,
            lx,
            ly,
            label,
            px_size,
            fg,
            true,
            font,
        );
        self.hits.push(HitRect { x, y, w, h, action });
    }
}

/// Fallback 4 green triangles selector (Screenshot 4).
fn draw_selector_triangles(buf: &mut [u8], cx: i32, cy: i32, r: i32) {
    let col = [48, 255, 138, 190];
    for i in 0..10 {
        let w = (10 - i) / 2 + 1;
        fill_rect(buf, cx - w, cy - r + i, w * 2, 1, col);
        fill_rect(buf, cx - w, cy + r - i, w * 2, 1, col);
        fill_rect(buf, cx - r + i, cy - w, 1, w * 2, col);
        fill_rect(buf, cx + r - i, cy - w, 1, w * 2, col);
    }
}

fn fill_rect(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32, col: [u8; 4]) {
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(UI_W as i32).max(0) as usize;
    let y1 = (y + h).min(UI_H as i32).max(0) as usize;
    for py in y0..y1 {
        for px in x0..x1 {
            blend_px(buf, UI_W, UI_H, px as i32, py as i32, col);
        }
    }
}

fn stroke_rect(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32, col: [u8; 4]) {
    fill_rect(buf, x, y, w, 1, col);
    fill_rect(buf, x, y + h - 1, w, 1, col);
    fill_rect(buf, x, y, 1, h, col);
    fill_rect(buf, x + w - 1, y, 1, h, col);
}

fn apply_scanlines(buf: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
    let x0 = x.max(0) as usize;
    let y0 = y.max(0) as usize;
    let x1 = (x + w).min(UI_W as i32).max(0) as usize;
    let y1 = (y + h).min(UI_H as i32).max(0) as usize;
    for py in (y0..y1).step_by(3) {
        for px in x0..x1 {
            let idx = (py * UI_W + px) * 4;
            buf[idx] = (buf[idx] as u16 * 88 / 100) as u8;
            buf[idx + 1] = (buf[idx + 1] as u16 * 88 / 100) as u8;
            buf[idx + 2] = (buf[idx + 2] as u16 * 88 / 100) as u8;
        }
    }
}

fn blit_premul(dst: &mut [u8], src: &SpriteImage, dx: i32, dy: i32, alpha_mul: f32) {
    let sw = src.width as usize;
    let sh = src.height as usize;
    for y in 0..sh {
        let py = dy + y as i32;
        if py < 0 || py >= UI_H as i32 {
            continue;
        }
        for x in 0..sw {
            let px = dx + x as i32;
            if px < 0 || px >= UI_W as i32 {
                continue;
            }
            let si = (y * sw + x) * 4;
            let a_raw = src.rgba[si + 3];
            if a_raw == 0 {
                continue;
            }
            let a = (f32::from(a_raw) * alpha_mul).round().clamp(0.0, 255.0) as u32;
            let inv = 255 - a;
            let sr = (f32::from(src.rgba[si]) * alpha_mul)
                .round()
                .clamp(0.0, 255.0) as u32;
            let sg = (f32::from(src.rgba[si + 1]) * alpha_mul)
                .round()
                .clamp(0.0, 255.0) as u32;
            let sb = (f32::from(src.rgba[si + 2]) * alpha_mul)
                .round()
                .clamp(0.0, 255.0) as u32;
            let di = (py as usize * UI_W + px as usize) * 4;
            dst[di] = (sr + (u32::from(dst[di]) * inv + 127) / 255).min(255) as u8;
            dst[di + 1] = (sg + (u32::from(dst[di + 1]) * inv + 127) / 255).min(255) as u8;
            dst[di + 2] = (sb + (u32::from(dst[di + 2]) * inv + 127) / 255).min(255) as u8;
            dst[di + 3] = (a + (u32::from(dst[di + 3]) * inv + 127) / 255).min(255) as u8;
        }
    }
}

fn blit_clipped_bar(
    dst: &mut [u8],
    src: &SpriteImage,
    dx: i32,
    dy: i32,
    ratio: f32,
    alpha_mul: f32,
) {
    let sw = src.width as usize;
    let sh = src.height as usize;
    let fill_x = (src.width as f32 * ratio.clamp(0.0, 1.0)).round() as usize;
    for y in 0..sh {
        let py = dy + y as i32;
        if py < 0 || py >= UI_H as i32 {
            continue;
        }
        for x in 0..sw {
            let px = dx + x as i32;
            if px < 0 || px >= UI_W as i32 {
                continue;
            }
            let si = (y * sw + x) * 4;
            let a_raw = src.rgba[si + 3];
            if a_raw == 0 {
                continue;
            }
            let mul = if x < fill_x {
                alpha_mul
            } else {
                alpha_mul * 0.24
            };
            let a = (f32::from(a_raw) * mul).round().clamp(0.0, 255.0) as u32;
            let inv = 255 - a;
            let sr = (f32::from(src.rgba[si]) * mul).round().clamp(0.0, 255.0) as u32;
            let sg = (f32::from(src.rgba[si + 1]) * mul)
                .round()
                .clamp(0.0, 255.0) as u32;
            let sb = (f32::from(src.rgba[si + 2]) * mul)
                .round()
                .clamp(0.0, 255.0) as u32;
            let di = (py as usize * UI_W + px as usize) * 4;
            dst[di] = (sr + (u32::from(dst[di]) * inv + 127) / 255).min(255) as u8;
            dst[di + 1] = (sg + (u32::from(dst[di + 1]) * inv + 127) / 255).min(255) as u8;
            dst[di + 2] = (sb + (u32::from(dst[di + 2]) * inv + 127) / 255).min(255) as u8;
            dst[di + 3] = (a + (u32::from(dst[di + 3]) * inv + 127) / 255).min(255) as u8;
        }
    }
}

fn truncate(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let out: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{out}...")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_model<'a>(weapons: &'a [UiWeaponRow], items: &'a [UiItemRow]) -> UiModel<'a> {
        UiModel {
            room_name: "room_4_0",
            room_coord: (4, 0),
            player_x: 500.0,
            player_y: 600.0,
            hp: 80.0,
            max_hp: 100.0,
            kills: 1,
            enemies_alive: 0,
            weapon_name: Some("Револьвер кал. 32"),
            weapon_ammo: Some((5, 5, 12)),
            interact_hint: Some("[E] - открыть"),
            status_msg: Some("Сохранено"),
            selector: None,
            weapons,
            items,
            rooms: &[UiRoomNode {
                coord: (4, 0),
                is_current: true,
                enemies_alive: 0,
            }],
            triggers: &[(TriggerKind::Door, false)],
            textured: true,
            rtx: false,
            responsive: true,
            zoom: 1.0,
            paused: false,
            skins: None,
            font: None,
        }
    }

    #[test]
    fn hud_and_pipbuck_buttons_hit_test() {
        let weapons = vec![UiWeaponRow {
            id: "r32".into(),
            name: "Револьвер кал. 32".into(),
            hold: 5,
            holder: 5,
            damage: 14,
            equipped: true,
        }];
        let items = vec![UiItemRow {
            name: "Патроны .32".into(),
            count: 12,
        }];
        let m = sample_model(&weapons, &items);
        let mut ui = UiState::default();

        ui.render(&m);
        assert!(ui.pixels().iter().any(|&b| b > 0));

        ui.mode = UiMode::PipBuck(PipTab::Stat);
        ui.render(&m);
        assert_eq!(
            ui.click(100.0 + 240.0, 96.0 + 210.0, UI_W as u32, UI_H as u32),
            Some(UiAction::OpenTab(PipTab::Inv))
        );
        assert_eq!(
            ui.click(100.0 + 245.0, 96.0 + 480.0, UI_W as u32, UI_H as u32),
            Some(UiAction::CloseOverlay)
        );

        ui.mode = UiMode::PipBuck(PipTab::Inv);
        ui.render(&m);
        assert_eq!(
            ui.click(100.0 + 350.0, 96.0 + 198.0, UI_W as u32, UI_H as u32),
            Some(UiAction::EquipWeapon("r32".into()))
        );

        ui.mode = UiMode::Menu;
        ui.render(&m);
        assert_eq!(
            ui.click(640.0, 300.0, UI_W as u32, UI_H as u32),
            Some(UiAction::Resume)
        );
    }
}
