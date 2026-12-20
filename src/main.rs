use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, FontFamily, FontId, Pos2, Rect, RichText, Stroke,
    TextEdit, Vec2,
};
use meval::Context;
use std::process::Command;

// ─── Colors ───────────────────────────────────────────────────────────────────
const BG: Color32 = Color32::from_rgb(0x1f, 0x1f, 0x1f);
const BTN: Color32 = Color32::from_rgb(0x24, 0x24, 0x24);
const ACTIVE: Color32 = Color32::from_rgb(0x3a, 0x3a, 0x3a);
const TOP_ACTIVE: Color32 = Color32::from_rgb(0x2b, 0x2b, 0x2b);
const GREEN: Color32 = Color32::from_rgb(0x00, 0xb9, 0x00);
const GREEN_LIGHT: Color32 = Color32::from_rgb(0x1e, 0xe3, 0x1e);
const RED: Color32 = Color32::from_rgb(0xff, 0x00, 0x00);
const WHITE: Color32 = Color32::WHITE;

// ─── Tabs & button grids ──────────────────────────────────────────────────────
#[derive(PartialEq, Clone, Copy)]
enum Tab { Basic, Sci, Calc }

const BASIC: &[&str] = &[
    "C", "()", "%", "/",
    "7", "8", "9", "x",
    "4", "5", "6", "−",
    "1", "2", "3", "+",
    "+/-", "0", ".", "=",
];
const SCI: &[&str] = &[
    "C", "x²", "xʸ", "√",
    "sin", "cos", "tan", "ⁿ√",
    "sec", "cot", "csc", "ln",
    "sin⁻¹", "cos⁻¹", "tan⁻¹", "log",
    "exp", "π", "e", "=",
];
const CALC: &[&str] = &[
    "C", "d/dx", "∫", "∫[a,b]",
    "Σ", "∂", "lim", "(",
    "∏", "∮", "∞", ")",
    "sinh", "cosh", "tanh", "|x|",
    "sec⁻¹", "cot⁻¹", "csc⁻¹", "=",
];

// ─── Dialogs ──────────────────────────────────────────────────────────────────
#[derive(Clone)]
enum Dialog {
    Derivative { f: String, var: String },
    Integral { f: String, var: String, lower: String, upper: String, definite: bool },
    Limit { f: String, var: String, point: String },
    Summation { f: String, var: String, lower: String, upper: String },
    Product { f: String, var: String, lower: String, upper: String },
    Message(String),
}

// ─── App state ────────────────────────────────────────────────────────────────
struct CalcApp {
    display: String,
    last_answer: Option<String>,
    tab: Tab,
    dialog: Option<Dialog>,
    just_evaluated: bool,
}

impl Default for CalcApp {
    fn default() -> Self {
        Self {
            display: String::new(),
            last_answer: None,
            tab: Tab::Basic,
            dialog: None,
            just_evaluated: false,
        }
    }
}

// ─── Font setup ───────────────────────────────────────────────────────────────
fn load_font(candidates: &[&str], fc_query: Option<&str>) -> Option<Vec<u8>> {
    for p in candidates {
        if let Ok(b) = std::fs::read(p) {
            if !b.is_empty() { return Some(b); }
        }
    }
    let q = fc_query?;
    let out = Command::new("fc-match").args(["-f", "%{file}", q]).output().ok()?;
    if !out.status.success() { return None; }
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if path.is_empty() { return None; }
    std::fs::read(path).ok()
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let regular_paths = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ];
    let bold_paths = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ];

    let regular = load_font(
        &regular_paths,
        Some(":charset=220f 222e 232b 02b8 207f 207b 221e 2202"),
    );
    let bold = load_font(&bold_paths, Some(":weight=200"));

    if let Some(bytes) = regular {
        fonts.font_data.insert(
            "ui_regular".to_owned(),
            egui::FontData::from_owned(bytes).into(),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "ui_regular".to_owned());
    }

    let prop_list: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let bold_family = FontFamily::Name("bold".into());
    if let Some(bytes) = bold {
        fonts.font_data.insert(
            "ui_bold".to_owned(),
            egui::FontData::from_owned(bytes).into(),
        );
        let mut list = vec!["ui_bold".to_owned()];
        list.extend(prop_list.iter().cloned());
        fonts.families.insert(bold_family, list);
    } else {
        fonts.families.insert(bold_family, prop_list);
    }

    ctx.set_fonts(fonts);
}

fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

// ─── Button → inserted text ───────────────────────────────────────────────────
fn insert_text(label: &str) -> &str {
    match label {
        "x" => "*",
        "−" => "-",
        "÷" => "/",
        "()" => "()",
        "√" => "sqrt(",
        "sin" => "sin(", "cos" => "cos(", "tan" => "tan(",
        "sec" => "sec(", "csc" => "csc(", "cot" => "cot(",
        "sin⁻¹" => "asin(", "cos⁻¹" => "acos(", "tan⁻¹" => "atan(",
        "sec⁻¹" => "asec(", "csc⁻¹" => "acsc(", "cot⁻¹" => "acot(",
        "ln" => "log(",
        "log" => "log10(",
        "exp" => "exp(",
        "π" => "pi",
        "e" => "E",
        "x²" => "**2",
        "xʸ" => "**",
        "ⁿ√" => "root(",
        "∞" => "oo",
        "|x|" => "Abs(x)",
        "sinh" => "sinh(", "cosh" => "cosh(", "tanh" => "tanh(",
        "∂" => "Derivative(",
        "∮" => "contour_integrate(",
        other => other,
    }
}

// ─── Button colors: (bg, fg, hover_bg) ────────────────────────────────────────
fn button_colors(label: &str) -> (Color32, Color32, Color32) {
    if label == "=" { return (GREEN, WHITE, GREEN_LIGHT); }
    if label == "C" { return (BTN, RED, ACTIVE); }
    let green = matches!(
        label,
        "+" | "−" | "x" | "/" | "%" | "()"
            | "x²" | "xʸ" | "√" | "ⁿ√"
            | "sin" | "cos" | "tan" | "sec" | "cot" | "csc"
            | "sin⁻¹" | "cos⁻¹" | "tan⁻¹" | "sec⁻¹" | "cot⁻¹" | "csc⁻¹"
            | "ln" | "log" | "exp" | "π" | "e"
            | "d/dx" | "∫" | "∫[a,b]" | "Σ" | "∂" | "lim" | "∏" | "∮" | "∞"
            | "sinh" | "cosh" | "tanh" | "|x|" | "(" | ")"
    );
    if green { (BTN, GREEN, ACTIVE) } else { (BTN, WHITE, ACTIVE) }
}

// ─── Expression helpers ───────────────────────────────────────────────────────
fn clean_for_rust(s: &str) -> String {
    s.replace("**", "^")
        .replace('E', "e")
        .replace("log(", "ln(")
        .replace("Abs(", "abs(")
}

fn needs_python(s: &str) -> bool {
    ["oo", "root(", "Derivative(", "contour_integrate("]
        .iter()
        .any(|k| s.contains(k))
}

fn eval_rust(expr: &str) -> Result<f64, String> {
    let mut ctx = Context::new();
    ctx.func("sec", |x: f64| 1.0 / x.cos());
    ctx.func("csc", |x: f64| 1.0 / x.sin());
    ctx.func("cot", |x: f64| 1.0 / x.tan());
    ctx.func("asec", |x: f64| (1.0 / x).acos());
    ctx.func("acsc", |x: f64| (1.0 / x).asin());
    ctx.func("acot", |x: f64| (1.0 / x).atan());
    meval::eval_str_with_context(expr, &ctx).map_err(|e| e.to_string())
}

fn format_number(v: f64) -> String {
    if v.is_nan() { return "NaN".into(); }
    if v.is_infinite() {
        return if v > 0.0 { "∞".into() } else { "-∞".into() };
    }
    if v == 0.0 { return "0".into(); }
    if (v - v.round()).abs() < 1e-12 {
        format!("{}", v.round() as i64)
    } else {
        format!("{:.12}", v)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_string()
    }
}

// ─── Python / SymPy bridge ────────────────────────────────────────────────────
const CLEAN_FN: &str = r#"
import sympy as sp
def clean(expr):
    if expr.is_number:
        val = expr.evalf()
        if abs(val - round(val)) < 1e-12:
            return str(int(round(val)))
        return f"{val:.12f}".rstrip('0').rstrip('.')
    return str(expr)
"#;

fn run_python(code: &str) -> Result<String, String> {
    let out = Command::new("python3")
        .arg("-c").arg(code)
        .output()
        .map_err(|e| format!("python3 not found: {}", e))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn python_eval(expr: &str) -> Result<String, String> {
    let code = format!(r#"{CLEAN_FN}
allowed = {{
    'sin': sp.sin, 'cos': sp.cos, 'tan': sp.tan,
    'sec': sp.sec, 'csc': sp.csc, 'cot': sp.cot,
    'asin': sp.asin, 'acos': sp.acos, 'atan': sp.atan,
    'asec': sp.asec, 'acsc': sp.acsc, 'acot': sp.acot,
    'sinh': sp.sinh, 'cosh': sp.cosh, 'tanh': sp.tanh,
    'log': sp.log, 'ln': sp.log, 'log10': lambda x: sp.log(x, 10),
    'exp': sp.exp, 'sqrt': sp.sqrt, 'root': sp.root,
    'pi': sp.pi, 'E': sp.E, 'oo': sp.oo,
    'Abs': sp.Abs, 'abs': sp.Abs,
    'Derivative': sp.Derivative,
}}
print(clean(sp.sympify('''{}''', locals=allowed)))
"#, expr);
    run_python(&code)
}

fn python_derivative(f: &str, var: &str) -> Result<String, String> {
    let code = format!(r#"{CLEAN_FN}
x = sp.Symbol('{var}')
print(clean(sp.diff(sp.sympify('''{f}'''), x)))
"#);
    run_python(&code)
}

fn python_integral(f: &str, var: &str, a: Option<&str>, b: Option<&str>) -> Result<String, String> {
    let integ = match (a, b) {
        (Some(a), Some(b)) => format!(
            "sp.integrate(sp.sympify('''{}'''), (x, sp.sympify('''{}'''), sp.sympify('''{}''')))",
            f, a, b
        ),
        _ => format!("sp.integrate(sp.sympify('''{}'''), x)", f),
    };
    let code = format!(r#"{CLEAN_FN}
x = sp.Symbol('{var}')
print(clean({integ}))
"#);
    run_python(&code)
}

fn python_limit(f: &str, var: &str, point: &str) -> Result<String, String> {
    let code = format!(r#"{CLEAN_FN}
x = sp.Symbol('{var}')
print(clean(sp.limit(sp.sympify('''{f}'''), x, sp.sympify('''{point}'''))))
"#);
    run_python(&code)
}

fn python_summation(f: &str, var: &str, a: &str, b: &str) -> Result<String, String> {
    let code = format!(r#"{CLEAN_FN}
x = sp.Symbol('{var}')
print(clean(sp.summation(sp.sympify('''{f}'''), (x, sp.sympify('''{a}'''), sp.sympify('''{b}''')))))
"#);
    run_python(&code)
}

fn python_product(f: &str, var: &str, a: &str, b: &str) -> Result<String, String> {
    let code = format!(r#"{CLEAN_FN}
x = sp.Symbol('{var}')
print(clean(sp.product(sp.sympify('''{f}'''), (x, sp.sympify('''{a}'''), sp.sympify('''{b}''')))))
"#);
    run_python(&code)
}

// ─── App logic ────────────────────────────────────────────────────────────────
impl CalcApp {
    fn button(&mut self, label: &str) {
        if self.dialog.is_some() { return; }

        match label {
            "C" => { self.display.clear(); self.just_evaluated = false; }
            "=" => self.evaluate(),
            "+/-" => { self.toggle_sign(); self.just_evaluated = false; }
            "⌫" => { self.display.pop(); self.just_evaluated = false; }
            "history" => self.dialog = Some(Dialog::Message(
                "History feature coming soon!".into())),
            "d/dx" => self.dialog = Some(Dialog::Derivative {
                f: String::new(), var: "x".into() }),
            "∫" => self.dialog = Some(Dialog::Integral {
                f: String::new(), var: "x".into(),
                lower: "0".into(), upper: "1".into(), definite: false }),
            "∫[a,b]" => self.dialog = Some(Dialog::Integral {
                f: String::new(), var: "x".into(),
                lower: "0".into(), upper: "1".into(), definite: true }),
            "lim" => self.dialog = Some(Dialog::Limit {
                f: String::new(), var: "x".into(), point: "0".into() }),
            "Σ" => self.dialog = Some(Dialog::Summation {
                f: String::new(), var: "i".into(),
                lower: "1".into(), upper: "10".into() }),
            "∏" => self.dialog = Some(Dialog::Product {
                f: String::new(), var: "i".into(),
                lower: "1".into(), upper: "10".into() }),
            _ => {
                if self.just_evaluated {
                    let starts_digit = label
                        .chars()
                        .next()
                        .map_or(false, |c| c.is_ascii_digit() || c == '.');
                    if starts_digit { self.display.clear(); }
                    self.just_evaluated = false;
                }
                self.display.push_str(insert_text(label));
            }
        }
    }

    fn toggle_sign(&mut self) {
        if self.display.starts_with('-') {
            self.display.remove(0);
        } else if !self.display.is_empty() {
            self.display.insert(0, '-');
        }
    }

    fn evaluate(&mut self) {
        if self.display.is_empty() { return; }
        let raw = self.display.clone();

        let result = if needs_python(&raw) {
            python_eval(&raw)
        } else {
            let cleaned = clean_for_rust(&raw);
            match eval_rust(&cleaned) {
                Ok(v) => Ok(format_number(v)),
                Err(_) => python_eval(&raw),
            }
        };

        match result {
            Ok(r) => {
                self.display = r.clone();
                self.last_answer = Some(r);
                self.just_evaluated = true;
            }
            Err(e) => {
                self.display = "Error".into();
                self.just_evaluated = true;
                self.dialog = Some(Dialog::Message(format!("Evaluation failed: {}", e)));
            }
        }
    }

    fn apply_result(&mut self, res: Result<String, String>) {
        match res {
            Ok(r) => {
                self.display = r.clone();
                self.last_answer = Some(r);
                self.just_evaluated = true;
                self.dialog = None;
            }
            Err(e) => {
                self.dialog = Some(Dialog::Message(format!("Error: {}", e)));
            }
        }
    }
}

// ─── Custom painted button helpers ────────────────────────────────────────────
fn paint_btn(
    ui: &mut egui::Ui,
    rect: Rect,
    id_salt: impl std::hash::Hash,
    label: &str,
    font_id: FontId,
    fg: Color32,
    bg: Color32,
    hover_bg: Color32,
) -> egui::Response {
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("btn", id_salt)),
        egui::Sense::click(),
    );
    let is_active = response.hovered() || response.is_pointer_button_down_on();
    let fill = if is_active { hover_bg } else { bg };

    let painter = ui.painter();
    painter.rect_filled(rect, egui::CornerRadius::ZERO, fill);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        font_id,
        fg,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

fn paint_backspace_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let w = 20.0;
    let h = 15.0;
    let stroke = Stroke::new(2.0_f32, color);
    let p_tip = pos2(center.x - w * 0.52, center.y);
    let p_tl = pos2(center.x - w * 0.18, center.y - h * 0.5);
    let p_tr = pos2(center.x + w * 0.48, center.y - h * 0.5);
    let p_br = pos2(center.x + w * 0.48, center.y + h * 0.5);
    let p_bl = pos2(center.x - w * 0.18, center.y + h * 0.5);
    painter.add(egui::Shape::line(
        vec![p_tip, p_tl, p_tr, p_br, p_bl, p_tip],
        stroke,
    ));
    let cx = center.x + w * 0.12;
    let r = h * 0.24;
    painter.line_segment(
        [pos2(cx - r, center.y - r), pos2(cx + r, center.y + r)],
        stroke,
    );
    painter.line_segment(
        [pos2(cx - r, center.y + r), pos2(cx + r, center.y - r)],
        stroke,
    );
}

// ─── UI ───────────────────────────────────────────────────────────────────────
impl eframe::App for CalcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut vis = egui::Visuals::dark();
        vis.panel_fill = BG;
        vis.window_fill = BG;
        vis.override_text_color = Some(WHITE);
        ctx.set_visuals(vis);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BG)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| {
                let full = ui.available_rect_before_wrap();
                let win_w = full.width();
                let win_h = full.height();

                // ── Display (2px top/side margin, ~165px tall) ─────────────
                let display_top = 2.0;
                let display_h = 165.0;
                let display_rect = Rect::from_min_size(
                    pos2(2.0, display_top),
                    vec2(win_w - 4.0, display_h),
                );

                // Place TextEdit inside display rect via child UI
                let mut display_ui = ui.new_child(
                    egui::UiBuilder::new().max_rect(display_rect),
                );
                display_ui.add(
                    TextEdit::singleline(&mut self.display)
                        .font(bold_font(64.0))
                        .text_color(WHITE)
                        .frame(false)
                        .desired_width(display_rect.width())
                        .horizontal_align(Align::RIGHT)
                        .margin(egui::Margin::symmetric(12, 46)),
                );

                // ── Content area (10px left/right/bottom margins) ─────────
                let content_left = 10.0;
                let content_right = win_w - 10.0;
                let content_w = content_right - content_left;
                let content_bottom = win_h - 10.0;

                // Top bar: 12px below display (display pady 2 + frame pady 10)
                let top_y = display_top + display_h + 12.0;
                let top_h = 30.0;

                // ── Top bar buttons (left, padded like Tk) ────────────────
                let top_font = FontId::new(16.5, FontFamily::Proportional);
                let tabs = [(Tab::Basic, "123"), (Tab::Sci, "πe√"), (Tab::Calc, "d/dx")];
                let mut cur_x = content_left;

                for (i, (tab, label)) in tabs.iter().enumerate() {
                    let galley = ui
                        .painter()
                        .layout_no_wrap(label.to_string(), top_font.clone(), WHITE);
                    let text_w = galley.size().x;
                    let bw = text_w + 22.0; // Tk button internal padx + pack padx
                    let rect = Rect::from_min_size(
                        pos2(cur_x, top_y + 1.0),
                        vec2(bw, top_h - 2.0),
                    );
                    let resp = paint_btn(
                        ui,
                        rect,
                        ("top", i),
                        label,
                        top_font.clone(),
                        WHITE,
                        BG,
                        TOP_ACTIVE,
                    );
                    if resp.clicked() {
                        self.tab = *tab;
                    }
                    cur_x += bw + 4.0;
                }

                // History button
                {
                    let label = "history";
                    let galley = ui
                        .painter()
                        .layout_no_wrap(label.to_string(), top_font.clone(), WHITE);
                    let bw = galley.size().x + 22.0;
                    let rect = Rect::from_min_size(
                        pos2(cur_x, top_y + 1.0),
                        vec2(bw, top_h - 2.0),
                    );
                    if paint_btn(
                        ui,
                        rect,
                        ("top", 3usize),
                        label,
                        top_font.clone(),
                        WHITE,
                        BG,
                        TOP_ACTIVE,
                    )
                    .clicked()
                    {
                        self.button("history");
                    }
                }

                // Backspace button (right-aligned, proper hitbox)
                {
                    let bs_w = 40.0;
                    let bs_h = top_h - 2.0;
                    let bs_rect = Rect::from_min_size(
                        pos2(content_right - bs_w, top_y + 1.0),
                        vec2(bs_w, bs_h),
                    );
                    let resp = ui.interact(
                        bs_rect,
                        ui.make_persistent_id("backspace"),
                        egui::Sense::click(),
                    );
                    let is_active =
                        resp.hovered() || resp.is_pointer_button_down_on();
                    let fill = if is_active { TOP_ACTIVE } else { BG };
                    ui.painter()
                        .rect_filled(bs_rect, egui::CornerRadius::ZERO, fill);
                    paint_backspace_icon(ui.painter(), bs_rect.center(), GREEN);
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        self.button("⌫");
                    }
                }

                // ── Button grid (4px gaps → 117×81.8 buttons) ─────────────
                let grid_top = top_y + top_h + 4.0;
                let grid_h = content_bottom - grid_top;
                let gap = 4.0;
                let btn_w = (content_w - gap * 3.0) / 4.0;
                let btn_h = (grid_h - gap * 4.0) / 5.0;

                let font_size = if self.tab == Tab::Basic { 24.0 } else { 21.0 };
                let grid_font = bold_font(font_size);

                let buttons: &[&str] = match self.tab {
                    Tab::Basic => BASIC,
                    Tab::Sci => SCI,
                    Tab::Calc => CALC,
                };

                let mut clicked: Option<&'static str> = None;
                for (i, &label) in buttons.iter().enumerate() {
                    let r = i / 4;
                    let c = i % 4;
                    let x = content_left + c as f32 * (btn_w + gap);
                    let y = grid_top + r as f32 * (btn_h + gap);
                    let rect = Rect::from_min_size(pos2(x, y), vec2(btn_w, btn_h));
                    let (bg, fg, hover_bg) = button_colors(label);
                    let resp = paint_btn(
                        ui,
                        rect,
                        (self.tab as u8, i),
                        label,
                        grid_font.clone(),
                        fg,
                        bg,
                        hover_bg,
                    );
                    if resp.clicked() {
                        clicked = Some(label);
                    }
                }

                if let Some(l) = clicked {
                    self.button(l);
                }
            });

        self.render_dialog(ctx);
    }
}

impl CalcApp {
    fn render_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.dialog.take() else { return; };

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dialog = None;
            return;
        }
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));

        let mut ok_pressed = false;
        let mut cancel_pressed = false;

        egui::Window::new("dlg")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([460.0, 0.0])
            .frame(egui::Frame::new().fill(BG).inner_margin(20))
            .show(ctx, |ui| {
                match &mut dlg {
                    Dialog::Derivative { f, var } => {
                        ui.label(RichText::new("Derivative").color(WHITE).size(16.0).strong());
                        field(ui, "f(x):", f);
                        field(ui, "Variable:", var);
                    }
                    Dialog::Integral { f, var, lower, upper, definite } => {
                        ui.label(RichText::new("Integral").color(WHITE).size(16.0).strong());
                        field(ui, "f(x):", f);
                        field(ui, "Variable:", var);
                        if *definite {
                            field(ui, "Lower limit:", lower);
                            field(ui, "Upper limit:", upper);
                        }
                    }
                    Dialog::Limit { f, var, point } => {
                        ui.label(RichText::new("Limit").color(WHITE).size(16.0).strong());
                        field(ui, "f(x):", f);
                        field(ui, "Variable:", var);
                        field(ui, "Point:", point);
                    }
                    Dialog::Summation { f, var, lower, upper } => {
                        ui.label(RichText::new("Summation").color(WHITE).size(16.0).strong());
                        field(ui, "f(i):", f);
                        field(ui, "Variable:", var);
                        field(ui, "Lower limit:", lower);
                        field(ui, "Upper limit:", upper);
                    }
                    Dialog::Product { f, var, lower, upper } => {
                        ui.label(RichText::new("Product").color(WHITE).size(16.0).strong());
                        field(ui, "f(i):", f);
                        field(ui, "Variable:", var);
                        field(ui, "Lower limit:", lower);
                        field(ui, "Upper limit:", upper);
                    }
                    Dialog::Message(text) => {
                        ui.add(
                            egui::Label::new(
                                RichText::new(text.as_str()).color(WHITE).size(15.0),
                            )
                            .wrap(),
                        );
                    }
                }

                ui.add_space(15.0);

                if matches!(dlg, Dialog::Message(_)) {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("OK").color(WHITE).size(16.0).strong(),
                            )
                            .fill(GREEN)
                            .min_size(Vec2::new(90.0, 34.0)),
                        )
                        .clicked()
                    {
                        cancel_pressed = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("OK").color(WHITE).size(16.0).strong(),
                                )
                                .fill(GREEN)
                                .min_size(Vec2::new(90.0, 34.0)),
                            )
                            .clicked()
                        {
                            ok_pressed = true;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Cancel").color(WHITE).size(16.0),
                                )
                                .fill(Color32::from_rgb(0x55, 0x55, 0x55))
                                .min_size(Vec2::new(90.0, 34.0)),
                            )
                            .clicked()
                        {
                            cancel_pressed = true;
                        }
                    });
                }
            });

        if enter {
            if matches!(dlg, Dialog::Message(_)) {
                cancel_pressed = true;
            } else {
                ok_pressed = true;
            }
        }

        if cancel_pressed {
            self.dialog = None;
            return;
        }

        if ok_pressed {
            let result = match dlg {
                Dialog::Derivative { ref f, ref var } => python_derivative(f, var),
                Dialog::Integral { ref f, ref var, ref lower, ref upper, definite } => {
                    if definite {
                        python_integral(f, var, Some(lower), Some(upper))
                    } else {
                        python_integral(f, var, None, None)
                    }
                }
                Dialog::Limit { ref f, ref var, ref point } => python_limit(f, var, point),
                Dialog::Summation { ref f, ref var, ref lower, ref upper } => {
                    python_summation(f, var, lower, upper)
                }
                Dialog::Product { ref f, ref var, ref lower, ref upper } => {
                    python_product(f, var, lower, upper)
                }
                Dialog::Message(_) => return,
            };
            self.apply_result(result);
            return;
        }

        self.dialog = Some(dlg);
    }
}

fn field(ui: &mut egui::Ui, label: &str, buf: &mut String) {
    ui.add_space(8.0);
    ui.label(RichText::new(label).color(WHITE).size(16.0));
    egui::Frame::new()
        .fill(Color32::from_rgb(0x3a, 0x3a, 0x3a))
        .inner_margin(egui::Margin::symmetric(6, 6))
        .show(ui, |ui| {
            ui.add(
                TextEdit::singleline(buf)
                    .frame(false)
                    .desired_width(f32::INFINITY)
                    .text_color(WHITE)
                    .font(FontId::proportional(16.0)),
            );
        });
}

// ─── Main ─────────────────────────────────────────────────────────────────────
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 650.0])
            .with_min_inner_size([360.0, 520.0]),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "Calculator",
        options,
        Box::new(|cc| {
            setup_fonts(&cc.egui_ctx);
            Ok(Box::new(CalcApp::default()))
        }),
    )
}
