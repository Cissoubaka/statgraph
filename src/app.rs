//! The StatGraph main window (Form1) and its dialogs.

use crate::model::{self, Action, Compl, Res, Study, View, MAX_PT, MAX_TC, P};
use crate::ui_draw::{self, SceneExtras, Tf};
use egui::{Color32, FontFamily, FontId, Pos2, Rect, Stroke, Vec2};
use std::path::PathBuf;

const W0: f32 = 816.0;
const H0: f32 = 709.0;
const GRAY: Color32 = Color32::from_rgb(240, 240, 240);
const REPO_URL: &str = "https://github.com/Cissoubaka/statgraph";

/// Status texts (Form1::.ctor Etat0..Etat20).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Etat {
    E0,
    E1,
    E2,
    E3,
    E4,
    E5,
    E6,
    E7,
    E8,
    E9,
    E10,
    E11,
    E12,
    E13,
    E14,
    E15,
    E16,
    E17,
    E18,
    E19,
    E20,
    Other,
}

impl Etat {
    fn text(self) -> &'static str {
        match self {
            Etat::E0 => "En attente de commande",
            Etat::E1 => "Choisir l'image du système à étudier",
            Etat::E2 => "Localiser un centre d'application d'action mécanique",
            Etat::E3 => "Glisser, puis relacher le bouton pour déposer ce point",
            Etat::E4 => "Cliquer pour valider la direction",
            Etat::E5 => "Localiser un point",
            Etat::E6 => "Situer un premier point de passage",
            Etat::E7 => "Situer un second point de passage",
            Etat::E8 => "Choisir une droite ou une action mécanique",
            Etat::E9 => "Choisir un point de départ du vecteur",
            Etat::E10 => "Orienter et diriger ce vecteur",
            Etat::E12 => "Donner un module au vecteur",
            Etat::E11 => "Sélectionner un vecteur existant",
            Etat::E13 => "Sélectionner un point de départ",
            Etat::E14 => "Sélectionner un point d'arriver",
            Etat::E15 => "Sélectionner une première action mécanique ou droite",
            Etat::E16 => "Sélectionner une seconde action mécanique ou droite",
            Etat::E17 => "Choisir un vecteur à associer",
            Etat::E18 => "Choisir un centre",
            Etat::E19 => "Orienter le cône",
            Etat::E20 => "Trouver la positions des centres d'action des actions mécaniques",
            Etat::Other => "",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Node {
    Root(usize),
    ImageChild,
    Bilan(usize),
    Act(usize),
    Compl(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    None,
    DelAction(usize),
    DelCompl(usize),
    DelTreeNode,
    ChargeImage,
    Raz,
    OpenFull,
    OpenExo,
    NextBame(usize),
}

struct Msg {
    title: String,
    text: String,
    yes_no: bool,
    on_yes: Act,
    on_ok: Act,
}

struct Img {
    tex: egui::TextureHandle,
    size: [usize; 2],
}

/// Form2 (Détail de l'action).
struct Form2 {
    tag: usize,
    dir: u8, // 1 horiz, 2 vert, 3 inclinée, 4 inconnue
    int_known: bool,
    text: String,
    comment: String,
}

struct Form3 {
    tag: usize,
    l1: String,
    l2: String,
    l3: String,
    btn: bool,
}

/// Form8 (Mise en page de l'image) snapshot for ReCalcTrace.
struct Form8 {
    memo_h: i32,
    memo_v: i32,
    vz2: i32,
    snap: Study,
}

pub struct App {
    st: Study,
    view: View,
    slider: i32,
    state: Etat,
    status: String,
    img: Option<Img>,
    image_label: String,
    tree_pt: usize,
    tree_tc: usize,
    selected: Option<Node>,
    expanded: [bool; 4],
    tree_focus: bool,
    accro: Option<P>,
    accro2: Option<P>,
    vect_tmp: bool,
    gb3_visible: bool,
    module_text: String,
    mode_prof: bool,
    ouverture_exo: bool,
    exo: Vec<Action>,
    cptclicexo: usize,
    corr: Option<Study>,
    assoc_queue: Vec<usize>,
    msgs: Vec<Msg>,
    form2: Option<Form2>,
    form2_hidden: bool,
    form3: Option<Form3>,
    form4: bool,
    form5: Option<String>,
    form6: Option<(bool, bool)>,
    form8: Option<Form8>,
    dialog1: Option<String>,
    dialog2: Option<String>,
    cone_angle: f64,
    color_for: Option<usize>,
    report: Option<(String, String)>,
    help: bool,
    about: bool,
    password: String,
    mouse: P,
    pressed_on_canvas: bool,
    shot: Option<PathBuf>,
    frame: u32,
    shot_sent: bool,
    print_pending: bool,
    print_rect: Rect,
    tree_scroll: f32,
    print_opts: (bool, bool),
    print_wait: u32,
    loupe_proc: Option<std::process::Child>,
}

fn font_bytes(name: &str) -> Option<Vec<u8>> {
    let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    std::fs::read(PathBuf::from(dir).join("Fonts").join(name)).ok()
}

pub fn window_icon() -> egui::IconData {
    // a small green "graph" square, drawn here (own artwork)
    let n = 32usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = (y * n + x) * 4;
            let border = x < 2 || y < 2 || x >= n - 2 || y >= n - 2;
            let (r, g, b) = if border { (40, 120, 40) } else { (120, 200, 90) };
            rgba[i..i + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    for x in 0..n {
        let y = n - 1 - ((x as f32 * 0.8) as usize).min(n - 1);
        for d in 0..2 {
            let yy = (y + d).min(n - 1);
            let i = (yy * n + x) * 4;
            rgba[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

fn password_path() -> PathBuf {
    let base = std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    base.join("StatGraph").join("mdp.txt")
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<PathBuf>, open_file: Option<PathBuf>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        if let Some(b) = font_bytes("micross.ttf") {
            fonts.font_data.insert("ms".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "ms".into());
        }
        let mut menu_fam = Vec::new();
        if let Some(b) = font_bytes("segoeui.ttf") {
            fonts.font_data.insert("segoe".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            menu_fam.push("segoe".to_string());
        }
        menu_fam.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
        fonts.families.insert(FontFamily::Name("menu".into()), menu_fam);
        let mut print_fam = Vec::new();
        if let Some(b) = font_bytes("arialbi.ttf") {
            fonts.font_data.insert("arialbi".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            print_fam.push("arialbi".to_string());
        }
        print_fam.extend(fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
        fonts.families.insert(FontFamily::Name("print".into()), print_fam);
        cc.egui_ctx.set_fonts(fonts);
        cc.egui_ctx.set_theme(egui::Theme::Light);
        cc.egui_ctx.all_styles_mut(|s| {
            s.visuals = egui::Visuals::light();
            use egui::TextStyle;
            s.text_styles.insert(TextStyle::Body, FontId::proportional(11.0));
            s.text_styles.insert(TextStyle::Button, FontId::proportional(11.0));
            s.text_styles.insert(TextStyle::Small, FontId::proportional(10.0));
            s.text_styles.insert(TextStyle::Heading, FontId::proportional(13.0));
            s.text_styles.insert(TextStyle::Monospace, FontId::monospace(11.0));
            s.spacing.button_padding = egui::vec2(6.0, 3.0);
            s.spacing.interact_size.y = 20.0;
            let w = &mut s.visuals.widgets;
            for v in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
                v.corner_radius = egui::CornerRadius::same(3);
                v.fg_stroke.color = Color32::BLACK;
                v.expansion = 0.0;
            }
            w.inactive.weak_bg_fill = Color32::from_rgb(253, 253, 253);
            w.inactive.bg_fill = Color32::from_rgb(253, 253, 253);
            w.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(204, 204, 204));
            w.hovered.weak_bg_fill = Color32::from_rgb(229, 241, 251);
            w.hovered.bg_fill = Color32::from_rgb(229, 241, 251);
            w.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0, 120, 215));
            w.active.weak_bg_fill = Color32::from_rgb(204, 228, 247);
            w.active.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0, 84, 153));
            w.noninteractive.fg_stroke.color = Color32::BLACK;
            s.visuals.window_fill = GRAY;
            s.visuals.panel_fill = GRAY;
            s.visuals.window_corner_radius = egui::CornerRadius::ZERO;
            s.visuals.extreme_bg_color = Color32::WHITE;
            s.visuals.selection.bg_fill = Color32::from_rgb(0, 120, 215);
        });
        let password = std::fs::read_to_string(password_path())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "CORRECTION".into());
        let mut app = App {
            st: Study::default(),
            view: View::default(),
            slider: 40,
            state: Etat::E0,
            status: Etat::E0.text().into(),
            img: None,
            image_label: "Sans image".into(),
            tree_pt: 0,
            tree_tc: 0,
            selected: Some(Node::Root(0)),
            expanded: [true; 4],
            tree_focus: false,
            accro: None,
            accro2: None,
            vect_tmp: false,
            gb3_visible: false,
            module_text: String::new(),
            mode_prof: false,
            ouverture_exo: false,
            exo: vec![Action::default(); MAX_PT + 1],
            cptclicexo: 0,
            corr: None,
            assoc_queue: Vec::new(),
            msgs: Vec::new(),
            form2: None,
            form2_hidden: false,
            form3: None,
            form4: false,
            form5: None,
            form6: None,
            form8: None,
            dialog1: None,
            dialog2: None,
            cone_angle: 0.0,
            color_for: None,
            report: None,
            help: false,
            about: false,
            password,
            mouse: P::default(),
            pressed_on_canvas: false,
            shot,
            frame: 0,
            shot_sent: false,
            print_pending: false,
            print_rect: Rect::NOTHING,
            tree_scroll: 0.0,
            print_opts: (true, false),
            print_wait: 0,
            loupe_proc: None,
        };
        if let Some(f) = open_file {
            app.open_full(&f, &cc.egui_ctx);
        }
        app
    }

    fn set_state(&mut self, e: Etat) {
        self.state = e;
        self.status = e.text().into();
    }

    fn msg(&mut self, text: impl Into<String>) {
        self.msgs.push(Msg { title: "StatGraph".into(), text: text.into(), yes_no: false, on_yes: Act::None, on_ok: Act::None });
    }

    fn msg_titled(&mut self, title: &str, text: impl Into<String>) {
        self.msgs.push(Msg { title: title.into(), text: text.into(), yes_no: false, on_yes: Act::None, on_ok: Act::None });
    }

    fn ask(&mut self, title: &str, text: impl Into<String>, on_yes: Act) {
        self.msgs.push(Msg { title: title.into(), text: text.into(), yes_no: true, on_yes, on_ok: Act::None });
    }

    fn scale(&self) -> f64 {
        model::scale_of(self.view.trackbar1)
    }

    /// Tips of the drawn vectors (PtExt), as majgraph stores them.
    fn update_ext(&mut self) {
        let scale = self.scale();
        for i in 1..=self.st.n_pt {
            let t = &self.st.trace[i];
            if t.intensite_c && t.dir && t.intensite != 0.0 {
                let s = if t.sens { -1.0 } else { 1.0 };
                if let Some((e, _, _)) = model::vector_geometry(t.coords, t.pt2, t.intensite as f64, s, scale) {
                    self.st.trace[i].pt_ext = e;
                }
            }
        }
        for i in 1..=self.st.n_tc {
            let c = &self.st.compl[i];
            if c.typ == 4 && c.intensite != 0.0 {
                if let Some((e, _, _)) = model::vector_geometry(c.coords, c.pt2, c.intensite as f64, 1.0, scale) {
                    self.st.compl[i].pt_ext = e;
                }
            }
        }
    }

    /// Snap a pointer position onto centres, tips and complementary points (±4 px).
    fn snap(&self, x: i32, y: i32, skip_a: Option<usize>, skip_c: Option<usize>) -> Option<P> {
        let mut hit = None;
        for i in 1..=self.st.n_pt {
            let t = &self.st.trace[i];
            if Some(i) == skip_a {
                continue;
            }
            if t.coords.near(x, y, 4) {
                hit = Some(t.coords);
            }
            if t.intensite_c && t.pt_ext.near(x, y, 4) {
                hit = Some(t.pt_ext);
            }
        }
        for i in 1..=self.st.n_tc {
            let c = &self.st.compl[i];
            if Some(i) == skip_c {
                continue;
            }
            if c.coords.near(x, y, 4) {
                hit = Some(c.coords);
            }
            if c.typ == 4 && c.pt_ext.near(x, y, 4) {
                hit = Some(c.pt_ext);
            }
        }
        hit
    }

    fn on_line(c: P, p2: P, x: i32, y: i32, vtol: i32) -> bool {
        if (p2.x - c.x).abs() < 5 {
            return x < c.x + vtol && x > c.x - vtol;
        }
        let m = (p2.y - c.y) as f64 / (p2.x - c.x) as f64;
        let b = p2.y as f64 - m * p2.x as f64;
        if m.abs() < 1.0 {
            let yy = m * x as f64 + b;
            yy < (y + 4) as f64 && yy > (y - 4) as f64
        } else {
            let xx = (y as f64 - b) / m;
            xx < (x + 4) as f64 && xx > (x - 4) as f64
        }
    }

    fn add_compl(&mut self, c: Compl) -> Option<usize> {
        if self.st.n_tc >= MAX_TC {
            return None;
        }
        self.st.n_tc += 1;
        let n = self.st.n_tc;
        self.st.compl[n] = c;
        Some(n)
    }

    // ---------------------------------------------------------------- deleting

    fn delete_action(&mut self, i: usize) {
        if i == 0 || i > self.st.n_pt {
            return;
        }
        for k in i..self.st.n_pt {
            self.st.trace[k] = self.st.trace[k + 1].clone();
            self.st.result[k] = self.st.result[k + 1];
        }
        self.st.n_pt -= 1;
        self.tree_pt = self.tree_pt.saturating_sub(1);
    }

    fn delete_compl(&mut self, i: usize) {
        if i == 0 || i > self.st.n_tc {
            return;
        }
        for k in i..self.st.n_tc {
            self.st.compl[k] = self.st.compl[k + 1].clone();
        }
        self.st.n_tc -= 1;
        self.tree_tc = self.tree_tc.saturating_sub(1);
    }

    /// Form1::raz
    fn raz(&mut self) {
        self.view.hscroll = 500;
        self.view.vscroll = 500;
        self.view.zoom = 0;
        self.st.trace[0].image.clear();
        self.img = None;
        self.st.n_pt = 0;
        self.st.n_tc = 0;
        self.vect_tmp = false;
        self.accro = None;
        self.accro2 = None;
        self.image_label = "Sans image".into();
        for i in 1..=MAX_PT {
            self.st.trace[i] = Action::default();
            self.st.result[i] = Res::default();
        }
        for i in 1..=MAX_TC {
            self.st.compl[i] = Compl::default();
        }
        self.tree_pt = 0;
        self.tree_tc = 0;
        self.ouverture_exo = false;
        self.selected = Some(Node::Root(0));
        self.set_state(Etat::E0);
    }

    // ---------------------------------------------------------------- image

    fn load_image(&mut self, path: &str, ctx: &egui::Context) -> bool {
        match image::open(path) {
            Ok(im) => {
                let rgba = im.to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let ci = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                let tex = ctx.load_texture("fond", ci, egui::TextureOptions::LINEAR);
                self.img = Some(Img { tex, size });
                true
            }
            Err(_) => {
                self.img = None;
                false
            }
        }
    }

    /// Form1::ChargementImage
    fn chargement_image(&mut self, ctx: &egui::Context) {
        self.set_state(Etat::E1);
        let pick = rfd::FileDialog::new()
            .set_title("Choisir l'image du système à étudier")
            .add_filter("Images", &["png", "jpg", "jpeg", "bmp", "gif"])
            .add_filter("Tous les fichiers", &["*"])
            .pick_file();
        if let Some(p) = pick {
            let s = p.to_string_lossy().to_string();
            if self.load_image(&s, ctx) {
                self.st.trace[0].image = s;
                self.image_label = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            } else {
                self.st.trace[0].image.clear();
                self.msg("Erreur d'ouverture de l'image\r\nOpération annulée");
                self.image_label = "Sans image".into();
            }
        }
        self.set_state(Etat::E0);
    }

    // ---------------------------------------------------------------- files

    fn save_dialog(&mut self) {
        if let Some(p) = rfd::FileDialog::new().add_filter("Fichier StatGraph (*.sta)", &["sta"]).save_file() {
            let p = if p.extension().is_none() { p.with_extension("sta") } else { p };
            let txt = model::save_xml(&self.st, &self.view);
            if std::fs::write(&p, txt).is_err() {
                self.msg("Erreur d'enregistrement du fichier.");
            }
        }
    }

    fn pick_sta() -> Option<PathBuf> {
        rfd::FileDialog::new().add_filter("Fichier StatGraph (*.sta)", &["sta"]).pick_file()
    }

    fn read_sta(&mut self, path: &PathBuf) -> Option<model::Loaded> {
        let txt = match std::fs::read(path) {
            Ok(b) => String::from_utf8_lossy(&b).to_string(),
            Err(_) => {
                self.msg_titled("Erreur", "Problème d'ouverture du script.");
                return None;
            }
        };
        match model::load_xml(&txt) {
            Ok(l) => Some(l),
            Err(_) => {
                self.msg_titled("Erreur d'ouverture de fichier", "Fichier xml non compatible.");
                None
            }
        }
    }

    /// Form1::OpenXML, teacher (complete) opening.
    fn open_full(&mut self, path: &PathBuf, ctx: &egui::Context) {
        let Some(l) = self.read_sta(path) else { return };
        self.raz();
        self.st = l.study;
        self.view = l.view;
        self.slider = model::slider_from_trackbar1(self.view.trackbar1);
        self.tree_pt = self.st.n_pt;
        self.tree_tc = self.st.n_tc;
        self.load_bg(ctx);
    }

    fn load_bg(&mut self, ctx: &egui::Context) {
        let img = self.st.trace[0].image.clone();
        if !img.is_empty() && self.load_image(&img, ctx) {
            self.image_label = PathBuf::from(&img).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        } else {
            self.image_label = "Sans image".into();
        }
    }

    /// Form1::OpenXML as an exercise, then Form1::Exercice.
    fn open_exo(&mut self, path: &PathBuf, ctx: &egui::Context) {
        let Some(l) = self.read_sta(path) else { return };
        self.raz();
        for i in 0..=MAX_PT {
            self.st.trace[i].image = l.study.trace[i].image.clone();
            self.exo[i] = l.study.trace[i].clone();
        }
        self.st.n_pt = l.study.n_pt;
        self.view = l.view;
        self.slider = model::slider_from_trackbar1(self.view.trackbar1);
        self.load_bg(ctx);
        self.msg(format!(
            "Ce système est un système soumis à {} actions mécaniques extérieures. Cliquer pour les positionner.",
            self.st.n_pt
        ));
        self.set_state(Etat::E20);
        self.cptclicexo = 0;
    }

    /// Form1::exoverifpos
    fn exoverifpos(&mut self) {
        self.status = "Compléter le bilan.".into();
        self.state = Etat::Other;
        self.ouverture_exo = true;
        let n = self.st.n_pt;
        let mut ok = 0;
        for i in 1..=n {
            for j in 1..=n {
                let a = self.st.trace[j].coords;
                let e = self.exo[i].coords;
                if (a.x - e.x).abs() < 10 && (a.y - e.y).abs() < 10 {
                    ok += 1;
                }
            }
        }
        if ok == n {
            for i in 1..=n {
                self.st.trace[i].coords = self.exo[i].coords;
            }
            self.msgs.push(Msg {
                title: "StatGraph".into(),
                text: "Points bien placés. Pour chaque action faites maintenant le bilan.".into(),
                yes_no: false,
                on_yes: Act::None,
                on_ok: Act::NextBame(1),
            });
        } else {
            self.msg(format!(
                "Erreur de positionnement de {} action(s). Placer à nouveau les {} actions mécaniques extérieures. Cliquer pour les positionner.",
                n as i32 - ok as i32,
                n
            ));
            self.set_state(Etat::E20);
            for i in 1..=n {
                self.st.trace[i].coords = P::default();
            }
            self.cptclicexo = 0;
            self.tree_pt = 0;
        }
    }

    // ---------------------------------------------------------------- dialogs

    /// Form1::InitForm2
    fn init_form2(&mut self, i: usize) {
        if i == 0 || i > MAX_PT {
            return;
        }
        let t = &mut self.st.trace[i];
        t.pt2bis = t.pt2;
        let dir = if !t.dir {
            4
        } else if t.pt2.y == t.coords.y {
            1
        } else if t.pt2.x == t.coords.x {
            2
        } else {
            3
        };
        let int_known = t.intensite_c;
        let text = if int_known { model::fmt_num(t.intensite as f64) } else { String::new() };
        self.form2 = Some(Form2 { tag: i, dir, int_known, text, comment: t.commentaire.clone() });
        self.form2_hidden = false;
        self.form3 = None;
        self.form4 = false;
        self.form5 = None;
    }

    /// Form1::InitForm3
    fn init_form3(&mut self, i: usize) {
        if i == 0 || i > MAX_PT {
            return;
        }
        let r = self.st.result[i];
        let f = if r.connu {
            let idx = r.index.clamp(0, MAX_PT as i32) as usize;
            Form3 {
                tag: i,
                l1: "Donnée dans le bilan d'action mécanique".into(),
                l2: String::new(),
                l3: format!("{} N", model::fmt_num(self.st.trace[idx].intensite as f64)),
                btn: false,
            }
        } else if r.index == 0 {
            Form3 { tag: i, l1: "Vecteur associé non défini".into(), l2: String::new(), l3: "?? N".into(), btn: true }
        } else {
            let idx = r.index.clamp(0, MAX_TC as i32) as usize;
            Form3 {
                tag: i,
                l1: "Vecteur associé :".into(),
                l2: format!("V.{}", r.index),
                l3: format!("{} N", model::fmt_num(self.st.compl[idx].intensite as f64)),
                btn: true,
            }
        };
        self.form3 = Some(f);
        self.form2 = None;
        self.form4 = false;
        self.form5 = None;
    }

    fn ouverture_boite_bame(&mut self, i: usize) {
        for k in 1..=self.st.n_pt {
            self.st.trace[k].check_pt = false;
        }
        if i <= MAX_PT {
            self.st.trace[i].check_pt = true;
        }
        self.init_form2(i);
    }

    /// Form1::DefAM
    fn def_am(&mut self) {
        self.set_state(Etat::E2);
        self.msg_titled(
            "Sélection des points d'application des actions mécaniques :",
            "> Clic gauche : création d'un point\r\n> Clic droit : arrêter la création",
        );
    }

    fn need_prof(&mut self) -> bool {
        if self.mode_prof {
            return true;
        }
        self.msg("Attention pour effectuer cette action il faut débloquer le mode prof.");
        self.form5 = Some(String::new());
        false
    }

    fn run_act(&mut self, a: Act, ctx: &egui::Context) {
        match a {
            Act::None => {}
            Act::DelAction(i) => self.delete_action(i),
            Act::DelCompl(i) => self.delete_compl(i),
            Act::DelTreeNode => self.delete_selected_node(),
            Act::ChargeImage => self.chargement_image(ctx),
            Act::Raz => self.raz(),
            Act::OpenFull => {
                if let Some(p) = Self::pick_sta() {
                    self.open_full(&p, ctx);
                }
            }
            Act::OpenExo => {
                if let Some(p) = Self::pick_sta() {
                    self.open_exo(&p, ctx);
                }
            }
            Act::NextBame(i) => self.ouverture_boite_bame(i),
        }
    }

    /// Form1::selectnoeud (double click in the tree)
    fn select_node(&mut self, n: Node) {
        match n {
            Node::Root(0) | Node::ImageChild => {
                if self.st.trace[0].image.is_empty() {
                    self.msgs.push(Msg { title: String::new(), text: String::new(), yes_no: false, on_yes: Act::None, on_ok: Act::ChargeImage });
                } else {
                    self.ask("StatGraph", "Voulez vous supprimer cette image ?", Act::ChargeImage);
                }
            }
            Node::Root(1) => self.def_am(),
            Node::Root(_) => {}
            Node::Bilan(i) => self.init_form2(i),
            Node::Act(i) => self.init_form3(i),
            Node::Compl(i) => {
                for k in 1..=self.st.n_tc {
                    self.st.compl[k].check_pt = false;
                }
                self.st.compl[i].check_pt = true;
                self.color_for = Some(i);
            }
        }
    }

    /// TreeView1_AfterSelect
    fn after_select(&mut self, n: Node) {
        for k in 1..=self.st.n_pt {
            self.st.trace[k].check_pt = false;
        }
        for k in 1..=self.st.n_tc {
            self.st.compl[k].check_pt = false;
        }
        match n {
            Node::Bilan(i) => self.st.trace[i].check_pt = true,
            Node::Compl(i) => self.st.compl[i].check_pt = true,
            _ => {}
        }
    }

    /// TreeView1_KeyDown (Delete)
    fn delete_selected_node(&mut self) {
        match self.selected {
            Some(Node::Root(0)) => {
                self.set_state(Etat::E0);
                self.st.trace[0].image.clear();
                self.img = None;
                self.image_label = "Sans image".into();
            }
            Some(Node::Root(_)) => {}
            Some(Node::ImageChild) => self.msg("Pour supprimer l'image il faut sélectionner 'Image du système'."),
            Some(Node::Bilan(i)) | Some(Node::Act(i)) => {
                self.delete_action(i);
                self.selected = None;
            }
            Some(Node::Compl(i)) => {
                self.delete_compl(i);
                self.selected = None;
            }
            None => {}
        }
    }

    // ---------------------------------------------------------------- mouse

    fn mouse_down(&mut self, x: i32, y: i32) {
        if self.state == Etat::E0 {
            let mut found = false;
            for i in 1..=self.st.n_tc {
                let c = self.st.compl[i].clone();
                let hit = if c.typ == 2 { Self::on_line(c.coords, c.pt2, x, y, 6) } else { c.coords.near(x, y, 4) };
                if hit {
                    for k in 1..=self.st.n_tc {
                        self.st.compl[k].check_move = false;
                    }
                    let cc = &mut self.st.compl[i];
                    cc.check_move = true;
                    cc.pt2bis = cc.pt2;
                    cc.pt1bis = cc.coords;
                    found = true;
                    self.set_state(Etat::E3);
                }
            }
            if !found {
                for i in 1..=self.st.n_pt {
                    if self.st.trace[i].coords.near(x, y, 4) {
                        for k in 1..=self.st.n_pt {
                            self.st.trace[k].check_move = false;
                        }
                        let t = &mut self.st.trace[i];
                        t.check_move = true;
                        t.pt2bis = t.pt2;
                        t.pt1bis = t.coords;
                        self.set_state(Etat::E3);
                    }
                }
            }
        } else if self.state == Etat::E4 {
            self.set_state(Etat::E0);
            self.accro = None;
            self.form2_hidden = false;
        }
    }

    fn mouse_up(&mut self) {
        if self.state == Etat::E3 {
            for k in 1..=self.st.n_pt {
                self.st.trace[k].check_move = false;
            }
            for k in 1..=self.st.n_tc {
                self.st.compl[k].check_move = false;
            }
            self.accro = None;
            self.set_state(Etat::E0);
        }
    }

    fn mouse_move(&mut self, x: i32, y: i32) {
        match self.state {
            Etat::E17 => {
                self.accro = None;
                for i in 1..=self.st.n_tc {
                    let c = &self.st.compl[i];
                    if c.typ == 4 && c.coords.near(x, y, 4) {
                        self.accro = Some(c.coords);
                    }
                }
            }
            Etat::E11 => {
                self.accro = None;
                for i in 1..=self.st.n_pt {
                    let t = &self.st.trace[i];
                    if t.coords.near(x, y, 4) {
                        self.accro = Some(t.coords);
                    }
                }
                for i in 1..=self.st.n_tc {
                    let c = &self.st.compl[i];
                    if c.coords.near(x, y, 4) {
                        self.accro = Some(c.coords);
                    }
                }
            }
            Etat::E8 | Etat::E15 | Etat::E16 => {
                self.accro = None;
                for i in 1..=self.st.n_pt {
                    let t = &self.st.trace[i];
                    if t.dir && Self::on_line(t.coords, t.pt2, x, y, 4) {
                        self.accro = Some(t.coords);
                    }
                }
                for i in 1..=self.st.n_tc {
                    let c = &self.st.compl[i];
                    if c.typ == 2 && Self::on_line(c.coords, c.pt2, x, y, 4) {
                        self.accro = Some(c.coords);
                    }
                }
            }
            Etat::E3 => {
                for i in 1..=self.st.n_pt {
                    if !self.st.trace[i].check_move {
                        continue;
                    }
                    let snap = self.snap(x, y, Some(i), None);
                    let p = snap.unwrap_or(P::new(x, y));
                    self.accro = snap;
                    let t = &mut self.st.trace[i];
                    t.coords = p;
                    if t.dir {
                        t.pt2 = P::new(t.pt2bis.x - t.pt1bis.x + p.x, t.pt2bis.y - t.pt1bis.y + p.y);
                    }
                }
                for i in 1..=self.st.n_tc {
                    if !self.st.compl[i].check_move {
                        continue;
                    }
                    let snap = self.snap(x, y, None, Some(i));
                    let p = snap.unwrap_or(P::new(x, y));
                    self.accro = snap;
                    let c = &mut self.st.compl[i];
                    c.coords = p;
                    c.pt2 = P::new(c.pt2bis.x - c.pt1bis.x + p.x, c.pt2bis.y - c.pt1bis.y + p.y);
                }
            }
            Etat::E4 => {
                if let Some(f) = &self.form2 {
                    let tag = f.tag;
                    let snap = self.snap(x, y, Some(tag), None);
                    self.accro = snap;
                    self.st.trace[tag].pt2 = snap.unwrap_or(P::new(x, y));
                }
            }
            Etat::E6 | Etat::E9 | Etat::E13 | Etat::E18 => {
                self.accro = self.snap(x, y, None, None);
            }
            Etat::E7 | Etat::E19 => {
                let n = self.st.n_tc;
                let snap = self.snap(x, y, None, Some(n));
                self.accro2 = snap;
                let p = snap.unwrap_or(P::new(x, y));
                self.st.compl[n].pt2 = p;
                if self.state == Etat::E19 && n >= 2 {
                    self.st.compl[n - 1].pt2 = p;
                }
            }
            Etat::E10 | Etat::E14 => {
                let n = self.st.n_tc;
                let snap = self.snap(x, y, None, Some(n));
                self.accro = snap;
                let p = snap.unwrap_or(P::new(x, y));
                self.st.compl[n].pt2 = p;
                if self.state == Etat::E14 {
                    self.st.compl[n].intensite = self.length_intensity(n);
                }
            }
            _ => {}
        }
    }

    /// Etat14: intensity = 3000 / TrackBar1^1.5 × length.
    fn length_intensity(&self, n: usize) -> f32 {
        let c = &self.st.compl[n];
        let d = (((c.pt2.x - c.coords.x) as f64).powi(2) + ((c.pt2.y - c.coords.y) as f64).powi(2)).sqrt();
        (3000.0 / (self.view.trackbar1 as f64).powf(1.5) * d) as f32
    }

    fn snapped(&self, x: i32, y: i32, skip_c: Option<usize>) -> P {
        self.snap(x, y, None, skip_c).unwrap_or(P::new(x, y))
    }

    fn mouse_click(&mut self, left: bool, x: i32, y: i32) {
        match self.state {
            Etat::E20 => {
                if left {
                    self.cptclicexo += 1;
                    let c = self.cptclicexo;
                    if c <= MAX_PT {
                        let t = &mut self.st.trace[c];
                        t.coords = P::new(x, y);
                        t.check_pt = false;
                        t.commentaire.clear();
                        self.tree_pt = self.tree_pt.max(c);
                    }
                    // the original checks for exactly 3 clicks (kept as is)
                    if self.cptclicexo == 3 {
                        self.exoverifpos();
                    }
                }
            }
            Etat::E2 => {
                if left {
                    if self.st.n_pt < MAX_PT {
                        self.st.n_pt += 1;
                        let n = self.st.n_pt;
                        let t = &mut self.st.trace[n];
                        t.coords = P::new(x, y);
                        t.check_pt = false;
                        t.commentaire.clear();
                        self.tree_pt = n;
                    }
                } else {
                    self.set_state(Etat::E0);
                }
            }
            Etat::E0 => {
                for i in 1..=self.st.n_pt {
                    if self.st.trace[i].coords.near(x, y, 4) {
                        for k in 1..=self.st.n_pt {
                            self.st.trace[k].check_pt = false;
                        }
                        self.st.trace[i].check_pt = true;
                        if !left {
                            self.ask("StatGraph", "Voulez vous supprimer cette action ?", Act::DelAction(i));
                        }
                    }
                }
                for i in 1..=self.st.n_tc {
                    if self.st.compl[i].coords.near(x, y, 4) {
                        for k in 1..=self.st.n_tc {
                            self.st.compl[k].check_pt = false;
                        }
                        self.st.compl[i].check_pt = true;
                        if !left {
                            self.ask("StatGraph", "Voulez vous supprimer ce tracé complémentaire ?", Act::DelCompl(i));
                        }
                    }
                }
            }
            Etat::E5 => {
                if left {
                    let c = Compl { typ: 1, coords: P::new(x, y), ..Default::default() };
                    if self.add_compl(c).is_some() {
                        self.tree_tc = self.st.n_tc;
                    }
                }
                self.set_state(Etat::E0);
            }
            Etat::E8 => {
                if left {
                    let mut made = false;
                    for i in 1..=self.st.n_pt {
                        let t = self.st.trace[i].clone();
                        if !made && t.dir && Self::on_line(t.coords, t.pt2, x, y, 4) {
                            let c = Compl {
                                typ: 2,
                                coords: P::new(t.coords.x + 10, t.coords.y + 10),
                                pt2: P::new(t.pt2.x + 10, t.pt2.y + 10),
                                ..Default::default()
                            };
                            made = self.add_compl(c).is_some();
                        }
                    }
                    for i in 1..=self.st.n_tc {
                        let s = self.st.compl[i].clone();
                        if !made && s.typ == 2 && Self::on_line(s.coords, s.pt2, x, y, 4) {
                            let c = Compl {
                                typ: 2,
                                coords: P::new(s.coords.x + 10, s.coords.y + 10),
                                pt2: P::new(s.pt2.x + 10, s.pt2.y + 10),
                                ..Default::default()
                            };
                            made = self.add_compl(c).is_some();
                        }
                    }
                    if made {
                        self.tree_tc = self.st.n_tc;
                    }
                }
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E11 => {
                // Form1_MouseClick (0x060000d1), Etat11: copy offset by +10 px, picked on the centre
                if left && self.st.n_tc < MAX_TC {
                    let mut made = false;
                    for i in 1..=self.st.n_pt {
                        let t = self.st.trace[i].clone();
                        if !made && t.coords.near(x, y, 4) && t.intensite_c {
                            let (dx, dy) = if !t.sens {
                                (t.coords.x - t.pt2.x, t.coords.y - t.pt2.y)
                            } else {
                                (t.pt2.x - t.coords.x, t.pt2.y - t.coords.y)
                            };
                            let c = Compl {
                                typ: 4,
                                coords: P::new(t.coords.x + 10, t.coords.y + 10),
                                pt2: P::new(t.coords.x - dx + 10, t.coords.y - dy + 10),
                                intensite: t.intensite,
                                ..Default::default()
                            };
                            made = self.add_compl(c).is_some();
                        }
                    }
                    for i in 1..=self.st.n_tc {
                        let s = self.st.compl[i].clone();
                        if !made && s.coords.near(x, y, 4) && s.typ == 4 {
                            let c = Compl {
                                typ: 4,
                                coords: P::new(s.coords.x + 10, s.coords.y + 10),
                                pt2: P::new(s.pt2.x + 10, s.pt2.y + 10),
                                intensite: s.intensite,
                                ..Default::default()
                            };
                            made = self.add_compl(c).is_some();
                        }
                    }
                    if made {
                        self.tree_tc = self.st.n_tc;
                    }
                }
                self.accro = None;
                self.accro2 = None;
                self.set_state(Etat::E0);
            }
            Etat::E17 => {
                if left {
                    for i in 1..=self.st.n_tc {
                        let c = self.st.compl[i].clone();
                        if c.typ == 4 && c.coords.near(x, y, 4) {
                            if let Some(f) = &mut self.form3 {
                                self.st.result[f.tag].index = i as i32;
                                f.l1 = "Vecteur associé :".into();
                                f.l2 = format!("V.{}", i);
                                f.btn = true;
                                f.l3 = format!("{} N", model::fmt_num(c.intensite as f64));
                            }
                        }
                    }
                }
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E6 => {
                if left {
                    let p = self.snapped(x, y, None);
                    let c = Compl { typ: 2, coords: p, pt2: P::new(p.x + 1, p.y), ..Default::default() };
                    if self.add_compl(c).is_some() {
                        self.set_state(Etat::E7);
                        return;
                    }
                }
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E7 => {
                if left {
                    let n = self.st.n_tc;
                    self.st.compl[n].pt2 = self.snapped(x, y, Some(n));
                    self.tree_tc = self.st.n_tc;
                } else if self.st.n_tc > self.tree_tc {
                    self.st.n_tc = self.tree_tc;
                }
                self.accro = None;
                self.accro2 = None;
                self.set_state(Etat::E0);
            }
            Etat::E9 | Etat::E13 => {
                if left && self.st.n_tc < MAX_TC {
                    let p = self.snapped(x, y, None);
                    let n = self.st.n_tc + 1;
                    let keep = self.st.compl[n].intensite;
                    let mut c = Compl { typ: 4, coords: p, pt2: P::new(p.x + 1, p.y), ..Default::default() };
                    if self.state == Etat::E9 {
                        c.intensite = keep;
                    }
                    self.add_compl(c);
                    self.vect_tmp = true;
                    let next = if self.state == Etat::E9 { Etat::E10 } else { Etat::E14 };
                    self.set_state(next);
                    return;
                }
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E10 | Etat::E14 => {
                if left {
                    let n = self.st.n_tc;
                    let p = self.snapped(x, y, Some(n));
                    self.st.compl[n].pt2 = p;
                    if self.state == Etat::E14 {
                        self.st.compl[n].intensite = self.length_intensity(n);
                    }
                    self.tree_tc = self.st.n_tc;
                } else if self.st.n_tc > self.tree_tc {
                    // stopped: the half-made vector is dropped
                    self.st.n_tc = self.tree_tc;
                }
                self.vect_tmp = false;
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E18 => {
                if left && self.st.n_tc + 2 <= MAX_TC {
                    let p = self.snapped(x, y, None);
                    for _ in 0..2 {
                        self.add_compl(Compl { typ: 2, coords: p, pt2: P::new(p.x + 1, p.y), ..Default::default() });
                    }
                    self.accro = None;
                    self.set_state(Etat::E19);
                    return;
                }
                self.accro = None;
                self.set_state(Etat::E0);
            }
            Etat::E19 => {
                if left {
                    let n = self.st.n_tc;
                    let p = self.snapped(x, y, Some(n));
                    let apex = self.st.compl[n].coords;
                    let dx = (p.x - apex.x) as f64;
                    let dy = (p.y - apex.y) as f64;
                    let m = if dx.abs() < 1e-11 { dy / dy.abs() * 1e16 } else { dy / dx };
                    let th = m.atan();
                    let a = 0.017453292519943295 * self.cone_angle;
                    let l1 = P::new(
                        (apex.x as f64 - (th + a).cos() * 1000.0).round() as i32,
                        (apex.y as f64 - (th + a).sin() * 1000.0).round() as i32,
                    );
                    let l2 = P::new(
                        (apex.x as f64 - (th - a).cos() * 1000.0).round() as i32,
                        (apex.y as f64 - (th - a).sin() * 1000.0).round() as i32,
                    );
                    self.st.compl[n].pt2 = l1;
                    self.st.compl[n - 1].pt2 = l2;
                    self.tree_tc = self.st.n_tc;
                } else if self.st.n_tc > self.tree_tc {
                    self.st.n_tc = self.tree_tc;
                }
                self.accro2 = None;
                self.set_state(Etat::E0);
            }
            _ => {}
        }
    }

    fn mouse_double_click(&mut self, x: i32, y: i32) {
        if !(self.state == Etat::E0 || self.state == Etat::E3) {
            return;
        }
        let mut found = false;
        for i in 1..=self.st.n_pt {
            if self.st.trace[i].coords.near(x, y, 4) {
                for k in 1..=self.st.n_pt {
                    self.st.trace[k].check_pt = false;
                }
                self.st.trace[i].check_pt = true;
                self.init_form2(i);
                found = true;
            }
        }
        if !found {
            for i in 1..=self.st.n_tc {
                if self.st.compl[i].coords.near(x, y, 4) {
                    for k in 1..=self.st.n_tc {
                        self.st.compl[k].check_pt = false;
                    }
                    self.st.compl[i].check_pt = true;
                    self.color_for = Some(i);
                    break;
                }
            }
        }
    }

    // ---------------------------------------------------------------- image layout

    /// Form8::ReCalcTrace — drawings follow the image when it is moved or zoomed.
    fn recalc_traces(&mut self) {
        let Some(f) = &self.form8 else { return };
        let dh = self.view.hscroll - f.memo_h;
        let dv = self.view.vscroll - f.memo_v;
        let vz = f.vz2 as f64;
        let tr = |p: P| -> P {
            P::new(
                (p.x as f64 + (p.x as f64 * vz) / 20.0).round() as i32 + dh,
                (p.y as f64 + ((p.y - 30) as f64 * vz) / 20.0).round() as i32 + dv,
            )
        };
        for i in 1..=f.snap.n_pt.min(self.st.n_pt) {
            let s = &f.snap.trace[i];
            let t = &mut self.st.trace[i];
            t.coords = tr(s.coords);
            t.pt2 = tr(s.pt2);
            t.pt2bis = tr(s.pt2bis);
            t.pt1bis = tr(s.pt1bis);
            t.pt_ext = tr(s.pt_ext);
        }
        for i in 1..=f.snap.n_tc.min(self.st.n_tc) {
            let s = &f.snap.compl[i];
            let c = &mut self.st.compl[i];
            c.coords = tr(s.coords);
            c.pt2 = tr(s.pt2);
            c.pt2bis = tr(s.pt2bis);
            c.pt1bis = tr(s.pt1bis);
            c.pt_ext = tr(s.pt_ext);
        }
    }

    fn open_mep(&mut self) {
        if self.st.trace[0].image.is_empty() {
            self.msg("Pour accéder à cette fonction il faut d'abord ajouter une image.");
            return;
        }
        self.form8 = Some(Form8 { memo_h: self.view.hscroll, memo_v: self.view.vscroll, vz2: 0, snap: self.st.clone() });
    }

    /// Button12_Click / ZoomDuCurseur: start LoupeCurseur (LoupeCurseur.exe on Windows), found
    /// beside StatGraph (Application.StartupPath in the original), or in the current folder.
    fn launch_loupe(&mut self) {
        if let Some(c) = &mut self.loupe_proc {
            if matches!(c.try_wait(), Ok(None)) {
                return; // already running
            }
        }
        let name = format!("LoupeCurseur{}", std::env::consts::EXE_SUFFIX);
        let mut dirs = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(d) = exe.parent() {
                dirs.push(d.to_path_buf());
            }
        }
        if let Ok(d) = std::env::current_dir() {
            dirs.push(d);
        }
        match dirs.iter().map(|d| d.join(&name)).find(|p| p.is_file()) {
            Some(p) => {
                let mut cmd = std::process::Command::new(&p);
                if let Some(d) = p.parent() {
                    cmd.current_dir(d);
                }
                match cmd.spawn() {
                    Ok(child) => self.loupe_proc = Some(child),
                    Err(_) => self.msg(&format!("Impossible de lancer {name}.")),
                }
            }
            None => self.msg(&format!("{name} est introuvable : placez-le dans le même dossier que StatGraph.")),
        }
    }

    fn start_print(&mut self, ctx: &egui::Context) {
        // wait until the dialog is gone and the page title is drawn
        self.print_pending = true;
        self.print_wait = 3;
        ctx.request_repaint();
    }
}

// ====================================================================== UI

impl eframe::App for App {
    /// Form1_FormClosing: the magnifier started by StatGraph is closed with it.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(mut c) = self.loupe_proc.take() {
            let _ = c.kill();
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.update_ext();
        self.frame += 1;
        if self.shot.is_some() {
            ctx.request_repaint();
            if self.frame >= 120 && !self.shot_sent {
                self.shot_sent = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
        }
        if self.print_pending && self.print_wait > 0 {
            self.print_wait -= 1;
            if self.print_wait == 0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            ctx.request_repaint();
        }
        let shots: Vec<std::sync::Arc<egui::ColorImage>> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
                .collect()
        });
        for img in shots {
            if self.print_pending && self.print_wait == 0 {
                self.print_pending = false;
                let ppp = ctx.pixels_per_point();
                let sub = img.region(&self.print_rect, Some(ppp));
                let path = std::env::temp_dir().join("statgraph_impression.png");
                if save_png(&sub, &path) {
                    print_file(&path);
                }
            } else if let Some(p) = self.shot.clone() {
                if let Some(d) = p.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                // the whole window as Windows shows it (frame + title bar), app picture inside
                let whole = window_handle(frame).and_then(|h| crate::winshot::whole_window(h, &img));
                save_png(whole.as_ref().unwrap_or(&img), &p);
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(GRAY)).show(ctx, |ui| {
            self.main_ui(ui, ctx);
        });
        self.dialogs(ctx);
        // keep the status label refreshed like Timer1 (600 ms)
        ctx.request_repaint_after(std::time::Duration::from_millis(600));
    }
}

/// Today's date as dd/mm/yyyy (ToShortDateString on a French system).
fn date_fr() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let days = secs.div_euclid(86400);
    // civil-from-days (Howard Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{:02}/{:02}/{}", d, m, y)
}

fn window_handle(frame: &eframe::Frame) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match frame.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get()),
        _ => None,
    }
}

fn save_png(img: &egui::ColorImage, path: &std::path::Path) -> bool {
    let [w, h] = img.size;
    let mut buf = Vec::with_capacity(w * h * 4);
    for c in &img.pixels {
        buf.extend_from_slice(&[c.r(), c.g(), c.b(), 255]);
    }
    image::save_buffer(path, &buf, w as u32, h as u32, image::ExtendedColorType::Rgba8).is_ok()
}

fn print_file(path: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = std::process::Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Start-Process -FilePath '{}' -Verb Print", path.display()),
            ])
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("lp").arg(path).spawn();
    }
}

fn group_box(painter: &egui::Painter, r: Rect, title: &str, font: &FontId) {
    painter.rect_filled(r, 0.0, GRAY);
    let top = r.top() + 7.0;
    let br = Rect::from_min_max(Pos2::new(r.left(), top), r.max);
    painter.rect_stroke(br.shrink(0.5), 3.0, Stroke::new(1.0, Color32::from_rgb(220, 220, 220)), egui::StrokeKind::Middle);
    let galley = painter.layout_no_wrap(title.to_string(), font.clone(), Color32::BLACK);
    let tr = Rect::from_min_size(Pos2::new(r.left() + 6.0, r.top()), galley.size() + egui::vec2(2.0, 0.0));
    painter.rect_filled(tr, 0.0, GRAY);
    painter.galley(Pos2::new(r.left() + 7.0, r.top()), galley, Color32::BLACK);
}

impl App {
    fn modal_open(&self) -> bool {
        !self.msgs.is_empty() || self.dialog1.is_some() || self.dialog2.is_some() || self.report.is_some()
    }

    fn main_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let full = ui.max_rect();
        let o = full.min;
        let dx = full.width() - W0;
        let dy = full.height() - H0;
        let font = FontId::proportional(11.0);
        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + egui::vec2(x, y), egui::vec2(w, h));

        // ---- layout rects (Form1::InitializeComponent, anchored like the original)
        let menu_r = at(0.0, 0.0, full.width(), 23.0);
        let gb1 = at(627.0 + dx, 27.0, 177.0, 243.0);
        let gb4 = at(627.0 + dx, 276.0, 176.0, 100.0);
        let gb2 = at(627.0 + dx, 382.0 + dy, 176.0, 252.0);
        // The scale slider spans the whole width (the right-hand boxes end above it), so a
        // given scale is easy to pick; it was 286 px wide in the original.
        let track_r = at(0.0, 636.0 + dy, full.width(), 47.0);
        let status_r = at(0.0, 687.0 + dy, full.width(), 22.0);
        let canvas = Rect::from_min_max(o + egui::vec2(0.0, 24.0), Pos2::new(full.right(), status_r.top()));
        self.print_rect = Rect::from_min_max(canvas.min, Pos2::new(gb1.left() - 2.0, track_r.top()));
        let blocked = [gb1, gb4, gb2, track_r, status_r, menu_r];

        // ---- canvas (majgraph)
        let painter = ui.painter().clone();
        let tf = Tf::identity(o);
        let extra = SceneExtras { accro: self.accro, accro2: self.accro2 };
        ui_draw::draw_scene(&painter, &tf, canvas, &self.st, &self.view, self.img.as_ref().map(|i| (&i.tex, i.size)), &extra, &font);

        // ---- print page (Form1::PrintDocument1_PrintPage [0x060000f8]): drawing + dated title
        if self.print_pending {
            if !self.print_opts.0 {
                painter.rect_filled(canvas, 0.0, Color32::WHITE);
            }
            let y = match &self.img {
                Some(i) => (i.size[1] as f64 + (i.size[1] as f64 * self.view.zoom as f64) / 20.0).round() as f32,
                None => 10.0,
            } + (self.view.vscroll - 500) as f32;
            let date = date_fr();
            painter.text(
                o + egui::vec2(10.0, y.max(30.0)),
                egui::Align2::LEFT_TOP,
                format!("STATGRAPH                le {}", date),
                FontId::new(16.0, FontFamily::Name("print".into())),
                Color32::BLACK,
            );
        }

        // ---- canvas input
        let hover = ctx.input(|i| i.pointer.hover_pos());
        let over_bg = hover
            .map(|p| ctx.layer_id_at(p).map(|l| l.order == egui::Order::Background).unwrap_or(true))
            .unwrap_or(false);
        let in_canvas = hover.map(|p| canvas.contains(p) && !blocked.iter().any(|r| r.contains(p))).unwrap_or(false);
        let usable = in_canvas && over_bg && !self.modal_open();
        if let Some(p) = hover {
            let (x, y) = ((p.x - o.x).round() as i32, (p.y - o.y).round() as i32);
            if usable && self.mouse != P::new(x, y) {
                self.mouse = P::new(x, y);
                self.mouse_move(x, y);
            }
            let (pressed, released, sec_click, dbl) = ctx.input(|i| {
                (
                    i.pointer.button_pressed(egui::PointerButton::Primary),
                    i.pointer.button_released(egui::PointerButton::Primary),
                    i.pointer.button_clicked(egui::PointerButton::Secondary),
                    i.pointer.button_double_clicked(egui::PointerButton::Primary),
                )
            });
            if pressed {
                self.pressed_on_canvas = usable;
                if usable {
                    self.tree_focus = false;
                    self.mouse_down(x, y);
                }
            }
            if released && self.pressed_on_canvas {
                self.pressed_on_canvas = false;
                self.mouse_up();
                if usable {
                    self.mouse_click(true, x, y);
                }
            }
            if sec_click && usable {
                self.mouse_click(false, x, y);
            }
            if dbl && usable {
                self.mouse_double_click(x, y);
            }
        }
        if !ctx.input(|i| i.pointer.primary_down()) && self.pressed_on_canvas {
            self.pressed_on_canvas = false;
            self.mouse_up();
        }

        // ---- menu bar
        painter.rect_filled(menu_r, 0.0, Color32::from_rgb(245, 245, 245));
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(menu_r.shrink2(egui::vec2(4.0, 1.0))), |ui| {
            ui.style_mut().text_styles.insert(egui::TextStyle::Button, FontId::new(12.0, FontFamily::Name("menu".into())));
            ui.style_mut().visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.style_mut().visuals.widgets.inactive.bg_stroke = Stroke::NONE;
            egui::menu::bar(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.spacing_mut().button_padding = egui::vec2(8.0, 3.0);
                self.menus(ui, ctx);
            });
        });

        // ---- Etude en cours (tree)
        group_box(&painter, gb1, "Etude en cours", &font);
        let tree_r = Rect::from_min_size(gb1.min + egui::vec2(10.0, 20.0), egui::vec2(157.0, 217.0));
        self.tree_ui(ui, tree_r, &font);

        // ---- Outils standards
        group_box(&painter, gb4, "Outils standards", &font);
        let icons: [(f32, f32, f32, f32); 6] = [
            (6.0, 19.0, 36.0, 35.0),
            (72.0, 19.0, 33.0, 35.0),
            (129.0, 19.0, 38.0, 35.0),
            (6.0, 59.0, 36.0, 35.0),
            (72.0, 60.0, 33.0, 34.0),
            (129.0, 59.0, 38.0, 35.0),
        ];
        let tips = ["Nouveau", "Ouverture", "Enregistrement", "Impression", "Mise en page de l'image", "Zoom du curseur"];
        for (k, (x, y, w, h)) in icons.iter().enumerate() {
            let r = Rect::from_min_size(gb4.min + egui::vec2(*x, *y), egui::vec2(*w, *h));
            let resp = ui.interact(r, ui.id().with(("tool", k)), egui::Sense::click()).on_hover_text(tips[k]);
            let fill = if resp.is_pointer_button_down_on() {
                Color32::from_rgb(170, 170, 170)
            } else if resp.hovered() {
                Color32::from_rgb(205, 205, 205)
            } else {
                Color32::from_rgb(192, 192, 192)
            };
            // Windows 11 flat button with a silver face (BackColor = Silver)
            painter.rect_filled(r, 4.0, Color32::from_rgb(253, 253, 253));
            painter.rect_stroke(r, 4.0, Stroke::new(1.0, Color32::from_rgb(208, 208, 208)), egui::StrokeKind::Inside);
            painter.rect_filled(r.shrink(3.0), 0.0, fill);
            ui_draw::draw_icon(&painter, r, k);
            if resp.clicked() && !self.modal_open() {
                match k {
                    0 => self.ask("StatGraph", "Etes vous certain de vouloir tout supprimer ?", Act::Raz),
                    1 => self.ask("StatGraph", "Charger un document supprimera l'étude en cours. Confirmez-vous la commande ?", Act::OpenFull),
                    2 => self.save_dialog(),
                    3 => self.form6 = Some((false, self.mode_prof)),
                    4 => self.open_mep(),
                    _ => self.launch_loupe(),
                }
            }
        }

        // ---- Tracés complémentaires
        if self.gb3_visible {
            group_box(&painter, gb2, "Définition du vecteur", &font);
            painter.text(gb2.min + egui::vec2(18.0, 49.0), egui::Align2::LEFT_TOP, "Module", font.clone(), Color32::BLACK);
            painter.text(gb2.min + egui::vec2(154.0, 49.0), egui::Align2::LEFT_TOP, "N", font.clone(), Color32::BLACK);
            let tr = Rect::from_min_size(gb2.min + egui::vec2(63.0, 46.0), egui::vec2(85.0, 20.0));
            let r = ui.put(tr, egui::TextEdit::singleline(&mut self.module_text).desired_width(85.0));
            if r.changed() && !self.module_text.is_empty() && !model::is_numeric(&self.module_text) {
                self.module_text.pop();
            }
            let br = Rect::from_min_size(gb2.min + egui::vec2(72.0, 98.0), egui::vec2(61.0, 27.0));
            if ui.put(br, egui::Button::new("Suivant >")).clicked() {
                // Button6_Click
                self.gb3_visible = false;
                self.set_state(Etat::E9);
                let v = model::parse_num(&self.module_text).map(|v| v.round() as f32).unwrap_or(10.0);
                let n = (self.st.n_tc + 1).min(MAX_TC);
                self.st.compl[n].intensite = v;
            }
        } else {
            group_box(&painter, gb2, "Tracés complémentaires", &font);
            let buttons: [(&str, f32, f32, f32, Etat); 7] = [
                ("Point", 33.0, 19.0, 121.0, Etat::E5),
                ("Droite par 2 points", 33.0, 50.0, 121.0, Etat::E6),
                ("Droite parallèle", 33.0, 81.0, 121.0, Etat::E8),
                ("Copie de vecteur", 33.0, 115.0, 121.0, Etat::E11),
                ("Vecteur par 2 points", 33.0, 148.0, 121.0, Etat::E13),
                ("Nouveau vecteur", 33.0, 182.0, 121.0, Etat::E12),
                ("Droites inclinées", 32.0, 216.0, 122.0, Etat::E18),
            ];
            for (label, x, y, w, e) in buttons {
                let r = Rect::from_min_size(gb2.min + egui::vec2(x, y), egui::vec2(w, 28.0));
                if ui.put(r, egui::Button::new(label)).clicked() && !self.modal_open() {
                    match e {
                        Etat::E12 => {
                            if self.state == Etat::E12 {
                                self.set_state(Etat::E0);
                                self.gb3_visible = false;
                            } else {
                                self.set_state(Etat::E12);
                                self.gb3_visible = true;
                            }
                        }
                        Etat::E18 => self.dialog2 = Some(String::new()),
                        _ => {
                            if self.state == e {
                                self.set_state(Etat::E0);
                            } else {
                                self.set_state(e);
                            }
                        }
                    }
                }
            }
        }

        // ---- Echelle (TrackBar2)
        painter.rect_filled(track_r, 0.0, GRAY);
        self.trackbar_ui(ui, Rect::from_min_size(track_r.min + egui::vec2(0.0, 2.0), egui::vec2(track_r.width(), 30.0)));
        painter.text(o + egui::vec2(4.0, 670.0 + dy), egui::Align2::LEFT_TOP, "Echelle", font.clone(), Color32::BLACK);

        // ---- status strip
        painter.rect_filled(status_r, 0.0, GRAY);
        painter.line_segment([status_r.left_top(), status_r.right_top()], Stroke::new(1.0, Color32::from_rgb(215, 215, 215)));
        let sfont = FontId::new(12.0, FontFamily::Name("menu".into()));
        let g1 = painter.layout_no_wrap(self.status.clone(), sfont.clone(), Color32::BLACK);
        let w1 = g1.size().x;
        painter.galley(status_r.min + egui::vec2(2.0, 3.0), g1, Color32::BLACK);
        let (t2, c2) = model::bilan_status(&self.st);
        let g2 = painter.layout_no_wrap(t2.to_string(), sfont.clone(), Color32::BLACK);
        let r2 = Rect::from_min_size(status_r.min + egui::vec2(w1 + 5.0, 3.0), egui::vec2((g2.size().x + 4.0).max(90.0), 17.0));
        painter.rect_filled(r2, 0.0, c2);
        painter.galley(r2.min + egui::vec2(2.0, 0.0), g2, Color32::BLACK);
        let grip = status_r.right_bottom() - egui::vec2(4.0, 4.0);
        for (gx, gy) in [(0.0, 0.0), (-4.0, 0.0), (0.0, -4.0), (-8.0, 0.0), (-4.0, -4.0), (0.0, -8.0)] {
            painter.rect_filled(Rect::from_center_size(grip + egui::vec2(gx, gy), egui::vec2(2.0, 2.0)), 0.0, Color32::from_rgb(160, 160, 160));
        }

        // ---- keyboard: Delete in the tree
        if self.tree_focus && !ctx.wants_keyboard_input() && !self.modal_open() && ctx.input(|i| i.key_pressed(egui::Key::Delete)) {
            self.form2 = None;
            self.form3 = None;
            self.ask("StatGraph", "Voulez vous supprimer cet élément ?", Act::DelTreeNode);
        }
    }

    fn trackbar_ui(&mut self, ui: &mut egui::Ui, r: Rect) {
        let painter = ui.painter().clone();
        let left = r.left() + 12.0;
        let right = r.right() - 16.0;
        let ty = r.top() + 11.0;
        let max = 45;
        let resp = ui.interact(r, ui.id().with("echelle"), egui::Sense::click_and_drag());
        if (resp.dragged() || resp.clicked()) && !self.modal_open() {
            if let Some(p) = resp.interact_pointer_pos() {
                let t = ((p.x - left) / (right - left)).clamp(0.0, 1.0);
                let v = (t * max as f32).round() as i32;
                if v != self.slider {
                    self.slider = v;
                    self.view.trackbar1 = model::trackbar1_from_slider(v);
                }
            }
        }
        let track = Rect::from_min_max(Pos2::new(left - 5.0, ty - 2.0), Pos2::new(right + 5.0, ty + 2.0));
        painter.rect_filled(track, 0.0, Color32::from_rgb(231, 234, 234));
        painter.rect_stroke(track, 0.0, Stroke::new(1.0, Color32::from_rgb(214, 214, 214)), egui::StrokeKind::Inside);
        for k in 0..=max {
            let x = left + (right - left) * k as f32 / max as f32;
            painter.line_segment([Pos2::new(x, ty + 13.0), Pos2::new(x, ty + 16.0)], Stroke::new(1.0, Color32::from_rgb(196, 196, 196)));
        }
        let x = left + (right - left) * self.slider as f32 / max as f32;
        let thumb = vec![
            Pos2::new(x - 5.5, ty - 9.0),
            Pos2::new(x + 5.5, ty - 9.0),
            Pos2::new(x + 5.5, ty + 5.0),
            Pos2::new(x, ty + 10.0),
            Pos2::new(x - 5.5, ty + 5.0),
        ];
        let col = if resp.hovered() || resp.dragged() { Color32::from_rgb(23, 23, 23) } else { Color32::from_rgb(0, 120, 215) };
        painter.add(egui::Shape::convex_polygon(thumb, col, Stroke::NONE));
    }

    fn tree_rows(&self) -> Vec<(usize, String, Node, bool)> {
        let mut rows = Vec::new();
        rows.push((0, "Image du système".to_string(), Node::Root(0), true));
        if self.expanded[0] {
            rows.push((1, self.image_label.clone(), Node::ImageChild, false));
        }
        rows.push((0, "Bilan actions extérieures".to_string(), Node::Root(1), self.tree_pt > 0));
        if self.expanded[1] {
            for i in 1..=self.tree_pt.min(MAX_PT) {
                rows.push((1, format!("{}", i), Node::Bilan(i), false));
            }
        }
        rows.push((0, "Résolution".to_string(), Node::Root(2), self.tree_pt > 0));
        if self.expanded[2] {
            for i in 1..=self.tree_pt.min(MAX_PT) {
                rows.push((1, format!("Action.{}", i), Node::Act(i), false));
            }
        }
        rows.push((0, "Tracés complémentaires".to_string(), Node::Root(3), self.tree_tc > 0));
        if self.expanded[3] {
            for i in 1..=self.tree_tc.min(MAX_TC) {
                let pre = match self.st.compl[i].typ {
                    1 => "P.",
                    2 => "L.",
                    _ => "V.",
                };
                rows.push((1, format!("{}{}", pre, i), Node::Compl(i), false));
            }
        }
        rows
    }

    fn tree_ui(&mut self, ui: &mut egui::Ui, r: Rect, font: &FontId) {
        let painter = ui.painter().with_clip_rect(r);
        painter.rect_filled(r, 0.0, Color32::WHITE);
        ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgb(130, 135, 144)), egui::StrokeKind::Inside);
        let rows = self.tree_rows();
        let rh = 16.0;
        // vertical scroll bar when the rows overflow (like the TreeView)
        let content_h = rows.len() as f32 * rh + 6.0;
        let overflow = (content_h - r.height()).max(0.0);
        if overflow > 0.0 {
            let sb = Rect::from_min_max(Pos2::new(r.right() - 18.0, r.top() + 1.0), Pos2::new(r.right() - 1.0, r.bottom() - 1.0));
            let hov = ui.rect_contains_pointer(r);
            if hov {
                let d = ui.input(|i| i.smooth_scroll_delta.y);
                self.tree_scroll -= d;
            }
            let sresp = ui.interact(sb, ui.id().with("tree_sb"), egui::Sense::click_and_drag());
            if sresp.dragged() {
                self.tree_scroll += sresp.drag_delta().y * content_h / sb.height();
            }
            self.tree_scroll = self.tree_scroll.clamp(0.0, overflow);
            ui.painter().rect_filled(sb, 0.0, Color32::from_rgb(240, 240, 240));
            let th = (sb.height() * r.height() / content_h).max(17.0);
            let ty = sb.top() + (sb.height() - th) * (self.tree_scroll / overflow);
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(sb.left() + 4.0, ty), egui::vec2(9.0, th)), 4.0, Color32::from_rgb(160, 160, 160));
        } else {
            self.tree_scroll = 0.0;
        }
        let r_rows = if overflow > 0.0 { Rect::from_min_max(r.min, Pos2::new(r.right() - 18.0, r.bottom())) } else { r };
        let painter = painter.with_clip_rect(r_rows.shrink(1.0));
        let top = r.top() + 3.0 - self.tree_scroll;
        let dot = Color32::from_rgb(160, 160, 160);
        let dotted = |p: &egui::Painter, a: Pos2, b: Pos2| {
            let off = egui::vec2(0.5, 0.5);
            p.add(egui::Shape::dashed_line(&[a + off, b + off], Stroke::new(1.0, dot), 1.0, 2.0));
        };
        let root_x = r.left() + 12.0;
        let root_rows: Vec<usize> = rows.iter().enumerate().filter(|(_, x)| x.0 == 0).map(|(i, _)| i).collect();
        if let (Some(&f), Some(&l)) = (root_rows.first(), root_rows.last()) {
            dotted(&painter, Pos2::new(root_x, top + f as f32 * rh + 8.0), Pos2::new(root_x, top + l as f32 * rh + 8.0));
        }
        let resp_area = ui.interact(r_rows, ui.id().with("tree"), egui::Sense::click());
        let click = if resp_area.clicked() || resp_area.double_clicked() { resp_area.interact_pointer_pos() } else { None };
        let dbl = resp_area.double_clicked();
        let mut last_root_row = 0usize;
        for (ri, (depth, label, node, has_kids)) in rows.iter().enumerate() {
            let y = top + ri as f32 * rh;
            let cy = y + 8.0;
            if *depth == 0 {
                last_root_row = ri;
                let tx = r.left() + 23.0;
                dotted(&painter, Pos2::new(root_x, cy), Pos2::new(tx - 2.0, cy));
                if *has_kids {
                    let b = Rect::from_center_size(Pos2::new(root_x + 0.5, cy + 0.5), egui::vec2(9.0, 9.0));
                    painter.rect_filled(b, 0.0, Color32::WHITE);
                    painter.rect_stroke(b, 0.0, Stroke::new(1.0, Color32::from_rgb(150, 150, 150)), egui::StrokeKind::Inside);
                    painter.line_segment([Pos2::new(root_x - 2.0, cy + 0.5), Pos2::new(root_x + 3.0, cy + 0.5)], Stroke::new(1.0, Color32::BLACK));
                    let idx = if let Node::Root(k) = node { *k } else { 0 };
                    if !self.expanded[idx] {
                        painter.line_segment([Pos2::new(root_x + 0.5, cy - 2.0), Pos2::new(root_x + 0.5, cy + 3.0)], Stroke::new(1.0, Color32::BLACK));
                    }
                    if let Some(p) = click {
                        if b.expand(2.0).contains(p) && !dbl {
                            self.expanded[idx] = !self.expanded[idx];
                        }
                    }
                }
                self.tree_label(&painter, Pos2::new(tx, y), label, *node, font, click, dbl);
            } else {
                let lx = root_x + 19.0;
                dotted(&painter, Pos2::new(lx, top + last_root_row as f32 * rh + 14.0), Pos2::new(lx, cy));
                dotted(&painter, Pos2::new(lx, cy), Pos2::new(lx + 10.0, cy));
                self.tree_label(&painter, Pos2::new(lx + 13.0, y), label, *node, font, click, dbl);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tree_label(&mut self, painter: &egui::Painter, at: Pos2, label: &str, node: Node, font: &FontId, click: Option<Pos2>, dbl: bool) {
        let g = painter.layout_no_wrap(label.to_string(), font.clone(), Color32::BLACK);
        let lr = Rect::from_min_size(at + egui::vec2(0.0, 1.0), egui::vec2(g.size().x + 3.0, 14.0));
        let sel = self.selected == Some(node);
        if sel {
            painter.rect_filled(lr, 0.0, Color32::from_rgb(0, 120, 215));
        }
        painter.galley(at + egui::vec2(1.0, 1.0), g, if sel { Color32::WHITE } else { Color32::BLACK });
        if let Some(p) = click {
            if !self.modal_open() && lr.contains(p) {
                self.tree_focus = true;
                if self.selected != Some(node) {
                    self.selected = Some(node);
                    self.after_select(node);
                }
                if dbl {
                    self.select_node(node);
                }
            }
        }
    }

    fn menus(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let blocked = self.modal_open();
        let menu_font = FontId::new(12.0, FontFamily::Name("menu".into()));
        ui.add_enabled_ui(!blocked, |ui| {
            ui.menu_button("Résolution", |ui| {
                ui.style_mut().text_styles.insert(egui::TextStyle::Button, menu_font.clone());
                if ui.button("1- Charger une image").clicked() {
                    ui.close_menu();
                    if self.st.trace[0].image.is_empty() {
                        self.chargement_image(ctx);
                    } else {
                        self.ask("StatGraph", "Voulez vous supprimer cette image ?", Act::ChargeImage);
                    }
                }
                if ui.button("2- Faire le bilan des actions extérieures ").clicked() {
                    ui.close_menu();
                    self.def_am();
                }
                if ui.button("3- Analyser le bilan").clicked() {
                    ui.close_menu();
                    self.form4 = true;
                    self.form3 = None;
                    self.form2 = None;
                    self.form5 = None;
                }
                if ui.button("4- Associer vecteurs et actions").clicked() {
                    ui.close_menu();
                    self.assoc_queue = (1..=self.st.n_pt).filter(|i| !self.st.result[*i].connu).collect();
                    self.assoc_queue.reverse();
                    if let Some(i) = self.assoc_queue.pop() {
                        self.init_form3(i);
                    }
                }
                if ui.button("5- Analyser le résultat").clicked() {
                    ui.close_menu();
                    let t = model::correction_auto(&self.st, true);
                    self.report = Some(("StatGraph".into(), t));
                }
            });
            ui.menu_button("Fichier", |ui| {
                ui.style_mut().text_styles.insert(egui::TextStyle::Button, menu_font.clone());
                if ui.button("Nouveau").clicked() {
                    ui.close_menu();
                    self.ask("StatGraph", "Etes vous certain de vouloir tout supprimer ?", Act::Raz);
                }
                if ui.button("Ouverture").clicked() {
                    ui.close_menu();
                    if self.mode_prof {
                        self.ask("Ouverture complète", "Charger un document supprimera l'étude en cours. Confirmez-vous la commande ?", Act::OpenFull);
                    } else {
                        self.ask("Ouverture comme exercice", "Charger un document supprimera l'étude en cours. Confirmez-vous la commande ?", Act::OpenExo);
                    }
                }
                if ui.button("Enregistrement").clicked() {
                    ui.close_menu();
                    self.save_dialog();
                }
                if ui.button("Impression").clicked() {
                    ui.close_menu();
                    self.form6 = Some((false, self.mode_prof));
                }
                if ui.button("Mise en page de l'image").clicked() {
                    ui.close_menu();
                    self.open_mep();
                }
                if ui.button("Zoom du curseur").clicked() {
                    ui.close_menu();
                    self.launch_loupe();
                }
            });
            ui.menu_button("Menu prof", |ui| {
                ui.style_mut().text_styles.insert(egui::TextStyle::Button, menu_font.clone());
                if ui.button("Débloquer").clicked() {
                    ui.close_menu();
                    self.form5 = Some(String::new());
                }
                if ui.button("Changer le mot de passe").clicked() {
                    ui.close_menu();
                    if self.need_prof() {
                        self.dialog1 = Some(self.password.clone());
                    }
                }
                if ui.button("Mettre en mémoire un corrigé").clicked() {
                    ui.close_menu();
                    if self.need_prof() {
                        if let Some(p) = Self::pick_sta() {
                            if let Some(l) = self.read_sta(&p) {
                                self.corr = Some(l.study);
                            }
                        }
                    }
                }
                if ui.button("Comparer avec un corrigé").clicked() {
                    ui.close_menu();
                    if self.need_prof() {
                        let corr = self.corr.clone().unwrap_or_default();
                        let r = model::comparaison(&self.st, &corr);
                        self.report = Some(("StatGraph".into(), r));
                    }
                }
                if ui.button("Corriger le BAME").clicked() {
                    ui.close_menu();
                    if self.need_prof() {
                        let t = model::correction_auto(&self.st, false);
                        self.report = Some(("StatGraph".into(), format!("La résolution avec ce BAME donne les résultats suivants : \r\n{}", t)));
                    }
                }
            });
            if ui.button("?").clicked() {
                self.help = true;
            }
            if ui.button("À propos").clicked() {
                self.about = true;
            }
        });
    }

    // ------------------------------------------------------------------ dialogs

    fn dialogs(&mut self, ctx: &egui::Context) {
        let font = FontId::proportional(11.0);
        let center = ctx.screen_rect().center();

        // Form2 — Détail de l'action
        if let Some(mut f) = self.form2.take() {
            let mut open = true;
            let mut close = false;
            let mut valider = false;
            if !self.form2_hidden {
                egui::Window::new(format!("Détail de l'action  : {}", f.tag))
                    .id(egui::Id::new("form2"))
                    .open(&mut open)
                    .collapsible(false)
                    .resizable(false)
                    .fixed_size([264.0, 281.0])
                    .default_pos(center - Vec2::new(132.0, 140.0))
                    .show(ctx, |ui| {
                        let o = ui.max_rect().min - Vec2::new(4.0, 4.0);
                        let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + Vec2::new(x, y), Vec2::new(w, h));
                        ui.allocate_space(Vec2::new(264.0, 281.0));
                        let p = ui.painter().clone();
                        group_box(&p, at(12.0, 12.0, 114.0, 166.0), "Direction", &font);
                        group_box(&p, at(132.0, 12.0, 114.0, 59.0), "Sens", &font);
                        group_box(&p, at(132.0, 77.0, 114.0, 101.0), "Intensité", &font);
                        group_box(&p, at(12.0, 184.0, 234.0, 50.0), "Commentaire associé", &font);
                        let tag = f.tag;
                        for (k, label, y) in [(4u8, "Inconnue", 39.0), (1, "Horizontale", 62.0), (2, "Verticale", 85.0), (3, "Inclinée", 108.0)] {
                            if ui.put(at(27.0, y, 90.0, 17.0), egui::RadioButton::new(f.dir == k, label)).clicked() && f.dir != k {
                                f.dir = k;
                                let t = &mut self.st.trace[tag];
                                match k {
                                    1 => {
                                        t.pt2.y = t.coords.y;
                                        t.pt2.x = t.pt2bis.x;
                                        t.dir = true;
                                    }
                                    2 => {
                                        t.pt2.x = t.coords.x;
                                        t.pt2.y = t.pt2bis.y;
                                        t.dir = true;
                                    }
                                    3 => t.dir = true,
                                    _ => {
                                        t.dir = false;
                                        self.st.result[tag] = Res::default();
                                    }
                                }
                                if k != 4 && f.int_known {
                                    self.st.result[tag] = Res { connu: true, index: tag as i32 };
                                }
                            }
                        }
                        if f.dir == 3 && ui.put(at(40.0, 139.0, 62.0, 27.0), egui::Button::new("Modifier")).clicked() {
                            // Form2::Button2_Click
                            self.set_state(Etat::E4);
                            self.form2_hidden = true;
                        }
                        ui.add_enabled_ui(f.int_known, |ui| {
                            if ui.put(at(153.0, 31.0, 69.0, 27.0), egui::Button::new("Changer")).clicked() {
                                let t = &mut self.st.trace[tag];
                                t.sens = !t.sens;
                            }
                        });
                        for (known, label, y) in [(false, "Inconnue", 96.0), (true, "Connue", 119.0)] {
                            if ui.put(at(138.0, y, 80.0, 17.0), egui::RadioButton::new(f.int_known == known, label)).clicked() && f.int_known != known {
                                f.int_known = known;
                                self.st.trace[tag].intensite_c = known;
                                self.st.result[tag] = if known && f.dir != 4 { Res { connu: true, index: tag as i32 } } else { Res::default() };
                            }
                        }
                        if f.int_known {
                            let r = ui.put(at(139.0, 145.0, 83.0, 20.0), egui::TextEdit::singleline(&mut f.text).desired_width(83.0));
                            if r.changed() && !f.text.is_empty() {
                                if !model::is_numeric(&f.text) {
                                    f.text.pop();
                                } else if let Some(v) = model::parse_num(&f.text) {
                                    let t = &mut self.st.trace[tag];
                                    t.intensite_c = true;
                                    t.intensite = v as f32;
                                }
                            }
                            p.text(o + Vec2::new(225.0, 148.0), egui::Align2::LEFT_TOP, "N", font.clone(), Color32::BLACK);
                        }
                        let r = ui.put(at(22.0, 203.0, 218.0, 20.0), egui::TextEdit::singleline(&mut f.comment).desired_width(218.0));
                        if r.changed() {
                            self.st.trace[tag].commentaire = f.comment.clone();
                        }
                        if ui.put(at(84.0, 246.0, 75.0, 23.0), egui::Button::new("Valider")).clicked() {
                            valider = true;
                        }
                    });
            }
            if valider {
                if !self.ouverture_exo {
                    close = true;
                } else {
                    let tag = f.tag;
                    if model::exo_action_ok(&self.st.trace[tag], &self.exo[tag]) {
                        let img = self.st.trace[tag].image.clone();
                        self.st.trace[tag] = self.exo[tag].clone();
                        self.st.trace[tag].image = img;
                        close = true;
                        let next = tag + 1;
                        if next <= self.st.n_pt {
                            self.msgs.push(Msg {
                                title: "StatGraph".into(),
                                text: "Action bien identifiée !".into(),
                                yes_no: false,
                                on_yes: Act::None,
                                on_ok: Act::NextBame(next),
                            });
                        } else {
                            self.msg("Action bien identifiée !");
                            self.msg("Bilan complet : passer maintenant à la résolution.");
                        }
                    } else {
                        self.msg("Erreur sur cette action.");
                    }
                }
            }
            if open && !close {
                self.form2 = Some(f);
            }
        }

        // Form3 — action in the resolution
        if let Some(f) = self.form3.take() {
            let mut open = true;
            let mut close = false;
            egui::Window::new(format!("Détail de l'action  : {}", f.tag))
                .id(egui::Id::new("form3"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .fixed_size([309.0, 102.0])
                .default_pos(center - Vec2::new(155.0, 51.0))
                .show(ctx, |ui| {
                    let o = ui.max_rect().min - Vec2::new(4.0, 4.0);
                    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + Vec2::new(x, y), Vec2::new(w, h));
                    ui.allocate_space(Vec2::new(309.0, 102.0));
                    let p = ui.painter();
                    p.text(o + Vec2::new(8.0, 34.0), egui::Align2::LEFT_TOP, &f.l1, font.clone(), Color32::BLACK);
                    p.text(o + Vec2::new(118.0, 50.0), egui::Align2::LEFT_TOP, &f.l2, font.clone(), Color32::BLACK);
                    p.text(o + Vec2::new(89.0, 71.0), egui::Align2::LEFT_TOP, &f.l3, font.clone(), Color32::BLACK);
                    ui.add_enabled_ui(f.btn, |ui| {
                        if ui.put(at(206.0, 12.0, 91.0, 43.0), egui::Button::new("Associer  un vecteur").wrap()).clicked() {
                            if self.state == Etat::E17 {
                                self.set_state(Etat::E0);
                            } else {
                                self.set_state(Etat::E17);
                            }
                        }
                    });
                    if ui.put(at(206.0, 62.0, 91.0, 28.0), egui::Button::new("OK")).clicked() {
                        close = true;
                    }
                });
            if open && !close {
                // keep the window if a click in Etat17 did not already rebuild it
                if self.form3.is_none() {
                    self.form3 = Some(f);
                }
            } else if let Some(i) = self.assoc_queue.pop() {
                self.init_form3(i);
            }
        }

        // Form4 — analyse du bilan
        if self.form4 {
            let (l1, l2) = model::bilan_analysis(&self.st);
            let mut open = true;
            egui::Window::new("Analyse du Bilan des Actions Mécaniques Extérieures")
                .id(egui::Id::new("form4"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(650.0)
                .default_pos(center - Vec2::new(325.0, 120.0))
                .show(ctx, |ui| {
                    ui.set_min_width(630.0);
                    ui.add_space(4.0);
                    ui.label(l1.replace("\r\n", "\n"));
                    ui.add_space(10.0);
                    ui.label(l2.replace("\r\n", "\n"));
                    ui.add_space(40.0);
                });
            self.form4 = open;
        }

        // Form5 — mot de passe
        if let Some(mut t) = self.form5.take() {
            let mut open = true;
            let mut keep = true;
            egui::Window::new("Mot de passe")
                .id(egui::Id::new("form5"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_pos(center - Vec2::new(100.0, 40.0))
                .show(ctx, |ui| {
                    let r = ui.add(egui::TextEdit::singleline(&mut t).password(true).desired_width(180.0));
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Valider").clicked() || enter {
                        if t == self.password {
                            self.mode_prof = true;
                            keep = false;
                        } else {
                            self.msg("Mot de passe erronné.");
                        }
                    }
                });
            if open && keep {
                self.form5 = Some(t);
            }
        }

        // Form6 — paramètre d'impression
        if let Some((mut c1, mut c3)) = self.form6.take() {
            let mut open = true;
            let mut go = false;
            egui::Window::new("Paramètre d'impression")
                .id(egui::Id::new("form6"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_pos(center - Vec2::new(110.0, 60.0))
                .show(ctx, |ui| {
                    ui.checkbox(&mut c1, "Tracés de l'exercice à l'écran");
                    ui.add_enabled_ui(self.mode_prof, |ui| {
                        ui.checkbox(&mut c3, "Bilan du corrigé");
                    });
                    if ui.button("Suivant >>>").clicked() {
                        go = true;
                    }
                });
            if go {
                self.print_opts = (c1, c3);
                if c3 {
                    // the original runs comparaison() here; its report is not printed
                    let corr = self.corr.clone().unwrap_or_default();
                    let _ = model::comparaison(&self.st, &corr);
                }
                self.start_print(ctx);
            } else if open {
                self.form6 = Some((c1, c3));
            }
        }

        // Form8 — mise en page de l'image
        if self.form8.is_some() {
            let mut open = true;
            let mut ok = false;
            let mut changed = false;
            egui::Window::new("Image")
                .id(egui::Id::new("form8"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .fixed_size([184.0, 217.0])
                .default_pos(center - Vec2::new(92.0, 108.0))
                .show(ctx, |ui| {
                    let o = ui.max_rect().min - Vec2::new(4.0, 4.0);
                    let at = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(o + Vec2::new(x, y), Vec2::new(w, h));
                    ui.allocate_space(Vec2::new(184.0, 217.0));
                    let mut h = self.view.hscroll as f32;
                    let mut v = self.view.vscroll as f32;
                    ui.spacing_mut().slider_width = 100.0;
                    if ui.put(at(49.0, 9.0, 100.0, 29.0), egui::Slider::new(&mut h, 500.0..=1000.0).show_value(false)).changed() {
                        self.view.hscroll = h.round() as i32;
                        changed = true;
                    }
                    if ui.put(at(9.0, 44.0, 26.0, 100.0), egui::Slider::new(&mut v, 1000.0..=500.0).vertical().show_value(false)).changed() {
                        self.view.vscroll = v.round() as i32;
                        changed = true;
                    }
                    let p = ui.painter();
                    let box_r = at(49.0, 44.0, 100.0, 100.0);
                    p.rect_filled(box_r, 0.0, Color32::WHITE);
                    p.rect_stroke(box_r, 0.0, Stroke::new(1.0, Color32::GRAY), egui::StrokeKind::Inside);
                    if let Some(img) = &self.img {
                        let z = 1.0 + self.view.zoom as f32 / 20.0;
                        let r = Rect::from_min_size(
                            box_r.min + Vec2::new((self.view.hscroll - 500) as f32 / 20.0, (self.view.vscroll - 500) as f32 / 20.0),
                            Vec2::new(img.size[0] as f32 / 20.0 * z, img.size[1] as f32 / 20.0 * z),
                        );
                        p.with_clip_rect(box_r).image(img.tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
                    }
                    ui_draw::draw_icon(p, at(6.0, 150.0, 26.0, 24.0), 5);
                    if ui.put(at(37.0, 150.0, 31.0, 23.0), egui::Button::new("-")).clicked() {
                        self.view.zoom -= 1;
                        if let Some(f) = &mut self.form8 {
                            f.vz2 -= 1;
                        }
                        changed = true;
                    }
                    if ui.put(at(69.0, 150.0, 31.0, 23.0), egui::Button::new("+")).clicked() {
                        self.view.zoom += 1;
                        if let Some(f) = &mut self.form8 {
                            f.vz2 += 1;
                        }
                        changed = true;
                    }
                    if ui.put(at(97.0, 178.0, 75.0, 23.0), egui::Button::new("OK")).clicked() {
                        ok = true;
                    }
                });
            if changed {
                self.recalc_traces();
            }
            if !open || ok {
                self.form8 = None;
            }
        }

        // Color dialog (Form1::couleur)
        if let Some(i) = self.color_for {
            let mut open = true;
            let mut done = false;
            egui::Window::new("Couleur")
                .id(egui::Id::new("couleur"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_pos(center - Vec2::new(110.0, 90.0))
                .show(ctx, |ui| {
                    ui.label("Couleurs de base :");
                    const BASIC: [[u8; 3]; 48] = [
                        [255, 128, 128], [255, 255, 128], [128, 255, 128], [0, 255, 128], [128, 255, 255], [0, 128, 255], [255, 128, 192], [255, 128, 255],
                        [255, 0, 0], [255, 255, 0], [128, 255, 0], [0, 255, 64], [0, 255, 255], [0, 128, 192], [128, 128, 192], [255, 0, 255],
                        [128, 64, 64], [255, 128, 64], [0, 255, 0], [0, 128, 128], [0, 64, 128], [128, 128, 255], [128, 0, 64], [255, 0, 128],
                        [128, 0, 0], [255, 128, 0], [0, 128, 0], [0, 128, 64], [0, 0, 255], [0, 0, 160], [128, 0, 128], [128, 0, 255],
                        [64, 0, 0], [128, 64, 0], [0, 64, 0], [0, 64, 64], [0, 0, 128], [0, 0, 64], [64, 0, 64], [64, 0, 128],
                        [0, 0, 0], [128, 128, 0], [128, 128, 64], [128, 128, 128], [64, 128, 128], [192, 192, 192], [64, 0, 64], [255, 255, 255],
                    ];
                    egui::Grid::new("pal").spacing([3.0, 3.0]).show(ui, |ui| {
                        for (k, c) in BASIC.iter().enumerate() {
                            let col = Color32::from_rgb(c[0], c[1], c[2]);
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(20.0, 16.0), egui::Sense::click());
                            ui.painter().rect_filled(r, 0.0, col);
                            ui.painter().rect_stroke(r, 0.0, Stroke::new(1.0, Color32::DARK_GRAY), egui::StrokeKind::Inside);
                            if resp.clicked() {
                                self.st.compl[i].coul = col;
                                done = true;
                            }
                            if k % 8 == 7 {
                                ui.end_row();
                            }
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label("Personnalisée :");
                        let mut c = self.st.compl[i].coul;
                        if ui.color_edit_button_srgba(&mut c).changed() {
                            self.st.compl[i].coul = c;
                        }
                    });
                    if ui.button("OK").clicked() {
                        done = true;
                    }
                });
            if !open || done {
                self.color_for = None;
            }
        }

        // Aide
        if self.help {
            let mut open = true;
            egui::Window::new("Aide de StatGraph")
                .id(egui::Id::new("aide"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(440.0)
                .default_pos(center - Vec2::new(220.0, 150.0))
                .show(ctx, |ui| {
                    ui.label("Étapes d'une étude (menu Résolution) :");
                    ui.label("1. Charger la photo ou le schéma du système.");
                    ui.label("2. Placer les centres des actions extérieures (clic gauche ; clic droit pour finir).");
                    ui.label("   Double-cliquer un centre pour donner direction, sens, intensité et commentaire.");
                    ui.label("3. Analyser le bilan : la barre du bas indique s'il est résoluble.");
                    ui.label("4. Tracer la résolution avec les outils « Tracés complémentaires »,");
                    ui.label("   puis associer chaque inconnue à un vecteur tracé.");
                    ui.label("5. Analyser le résultat : comparaison avec la résolution calculée.");
                    ui.add_space(6.0);
                    ui.label("Clic droit sur un point : le supprimer. Glisser un point ou une droite : le déplacer.");
                    ui.label("Double-clic sur un tracé complémentaire : changer sa couleur.");
                    ui.label("Touche Suppr dans l'arbre : supprimer l'élément choisi.");
                    ui.add_space(6.0);
                    ui.label("Menu prof : débloquer avec le mot de passe pour ouvrir un document complet,");
                    ui.label("mettre en mémoire un corrigé, comparer et corriger le bilan.");
                });
            self.help = open;
        }

        // À propos
        if self.about {
            let mut open = true;
            let mut close = false;
            egui::Window::new("À propos de StatGraph")
                .id(egui::Id::new("a_propos"))
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(300.0)
                .default_pos(center - Vec2::new(150.0, 70.0))
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("StatGraph");
                        ui.add_space(4.0);
                        ui.label(format!("Version : {}", env!("CARGO_PKG_VERSION")));
                        ui.label(format!("Date de la version : {}", env!("STATGRAPH_DATE")));
                        ui.add_space(6.0);
                        ui.label("Dépôt GitHub :");
                        ui.hyperlink(REPO_URL);
                        ui.add_space(8.0);
                        if ui.button("Fermer").clicked() {
                            close = true;
                        }
                    });
                });
            self.about = open && !close;
        }

        // Dialog1 — changer le mot de passe
        if let Some(mut t) = self.dialog1.take() {
            let mut keep = true;
            modal_window(ctx, "Changer le MdP", |ui| {
                ui.label("Nouveau mot de passe");
                ui.add(egui::TextEdit::singleline(&mut t).desired_width(200.0));
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        self.password = t.clone();
                        let p = password_path();
                        if let Some(d) = p.parent() {
                            let _ = std::fs::create_dir_all(d);
                        }
                        let _ = std::fs::write(p, &t);
                        keep = false;
                    }
                    if ui.button("Annuler").clicked() {
                        keep = false;
                    }
                });
            });
            if keep {
                self.dialog1 = Some(t);
            }
        }

        // Dialog2 — droites inclinées
        if let Some(mut t) = self.dialog2.take() {
            let mut keep = true;
            modal_window(ctx, "Droites inclinées", |ui| {
                ui.label("Demi angle au sommet en degré");
                ui.add(egui::TextEdit::singleline(&mut t).desired_width(200.0));
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() {
                        self.cone_angle = model::parse_num(&t).unwrap_or(0.0);
                        self.set_state(Etat::E18);
                        keep = false;
                    }
                    if ui.button("Annuler").clicked() {
                        self.set_state(Etat::E0);
                        keep = false;
                    }
                });
            });
            if keep {
                self.dialog2 = Some(t);
            }
        }

        // long reports (MsgBox with the resolution)
        if let Some((title, text)) = self.report.take() {
            let mut keep = true;
            modal_window(ctx, &title, |ui| {
                egui::ScrollArea::vertical().max_height(480.0).show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(text.replace("\r\n", "\n")).monospace()).wrap_mode(egui::TextWrapMode::Extend));
                });
                ui.vertical_centered(|ui| {
                    if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                        keep = false;
                    }
                });
            });
            if keep {
                self.report = Some((title, text));
            }
        }

        // message boxes (one at a time, like MsgBox)
        if !self.msgs.is_empty() {
            if self.msgs[0].text.is_empty() {
                // a deferred action (no box to show)
                let m = self.msgs.remove(0);
                self.run_act(m.on_ok, ctx);
                return;
            }
            let mut result: Option<bool> = None;
            let (title, text, yes_no) = (self.msgs[0].title.clone(), self.msgs[0].text.clone(), self.msgs[0].yes_no);
            modal_window(ctx, &title, |ui| {
                ui.add_space(6.0);
                ui.add(egui::Label::new(text.replace("\r\n", "\n")).wrap_mode(egui::TextWrapMode::Extend));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if yes_no {
                        if ui.add_sized([75.0, 23.0], egui::Button::new("Oui")).clicked() {
                            result = Some(true);
                        }
                        if ui.add_sized([75.0, 23.0], egui::Button::new("Non")).clicked() {
                            result = Some(false);
                        }
                    } else if ui.add_sized([75.0, 23.0], egui::Button::new("OK")).clicked() {
                        result = Some(true);
                    }
                });
            });
            if let Some(yes) = result {
                let m = self.msgs.remove(0);
                if m.yes_no {
                    if yes {
                        self.run_act(m.on_yes, ctx);
                    }
                } else {
                    self.run_act(m.on_ok, ctx);
                }
            }
        }
    }
}

fn modal_window(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let screen = ctx.screen_rect();
    egui::Area::new(egui::Id::new("modal_shade"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.allocate_response(screen.size(), egui::Sense::click_and_drag());
        });
    egui::Window::new(if title.is_empty() { "StatGraph" } else { title })
        .id(egui::Id::new("modal_box"))
        .order(egui::Order::Foreground)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.set_min_width(220.0);
            add(ui);
        });
    // A click on the shade brings the shade to the top of the Foreground layers, over the box:
    // the box would then stay visible but take no clicks, and the whole app would look frozen.
    ctx.move_to_top(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("modal_box")));
}
