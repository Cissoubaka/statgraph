//! Data of a StatGraph study and the rules that work on it (see MECHANICS.md).

use egui::Color32;

pub const MAX_PT: usize = 10;
pub const MAX_TC: usize = 100;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct P {
    pub x: i32,
    pub y: i32,
}

impl P {
    pub const fn new(x: i32, y: i32) -> Self {
        P { x, y }
    }
    pub fn near(&self, x: i32, y: i32, tol: i32) -> bool {
        x < self.x + tol && x > self.x - tol && y < self.y + tol && y > self.y - tol
    }
}

/// One mechanical action (MemoTrace).
#[derive(Clone, Default, Debug)]
pub struct Action {
    pub image: String,
    pub coords: P,
    pub check_pt: bool,
    pub check_move: bool,
    pub pt2: P,
    pub pt2bis: P,
    pub pt1bis: P,
    pub pt_ext: P,
    pub dir: bool,
    pub sens: bool,
    pub intensite_c: bool,
    pub intensite: f32,
    pub commentaire: String,
}

/// One complementary drawing (MemoComple). typ: 1 point, 2 line, 4 vector.
#[derive(Clone, Debug)]
pub struct Compl {
    pub typ: i32,
    pub coords: P,
    pub pt2: P,
    pub pt2bis: P,
    pub pt1bis: P,
    pub sens: bool,
    pub intensite: f32,
    pub check_pt: bool,
    pub check_move: bool,
    pub pt_ext: P,
    pub coul: Color32,
}

impl Default for Compl {
    fn default() -> Self {
        Compl {
            typ: 0,
            coords: P::default(),
            pt2: P::default(),
            pt2bis: P::default(),
            pt1bis: P::default(),
            sens: false,
            intensite: 0.0,
            check_pt: false,
            check_move: false,
            pt_ext: P::default(),
            coul: Color32::BLACK,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Res {
    pub connu: bool,
    pub index: i32,
}

/// A whole study: what a .sta file holds.
#[derive(Clone, Debug)]
pub struct Study {
    pub trace: Vec<Action>,  // 0..=10, [0].image is the background
    pub compl: Vec<Compl>,   // 0..=100
    pub result: Vec<Res>,    // 0..=10
    pub n_pt: usize,
    pub n_tc: usize,
}

impl Default for Study {
    fn default() -> Self {
        Study {
            trace: vec![Action::default(); MAX_PT + 1],
            compl: vec![Compl::default(); MAX_TC + 1],
            result: vec![Res::default(); MAX_PT + 1],
            n_pt: 0,
            n_tc: 0,
        }
    }
}

/// Picture settings kept with a study.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub trackbar1: i32,
    pub hscroll: i32,
    pub vscroll: i32,
    pub zoom: i32,
}

impl Default for View {
    fn default() -> Self {
        View { trackbar1: 10000, hscroll: 500, vscroll: 500, zoom: 0 }
    }
}

/// px per newton (Form1::majgraph).
pub fn scale_of(trackbar1: i32) -> f64 {
    (trackbar1 as f64).powf(1.5) / 3000.0
}

/// TrackBar1 from the "Echelle" slider (TrackBar2_Scroll).
pub fn trackbar1_from_slider(v: i32) -> i32 {
    10f64.powf(v as f64 / 10.0).round() as i32
}

/// Inverse, to place the slider after opening a file.
pub fn slider_from_trackbar1(t: i32) -> i32 {
    if t <= 0 {
        return 0;
    }
    ((t as f64).log10() * 10.0).round().clamp(0.0, 45.0) as i32
}

fn sgn_or_one(d: f64) -> f64 {
    if d != 0.0 {
        d.abs() / d
    } else {
        1.0
    }
}

/// The angle used by the original: |atan(slope)|, with a vertical line handled as ±1e16.
fn abs_angle(c: P, p2: P) -> f64 {
    let dx = (p2.x - c.x) as f64;
    let dy = (p2.y - c.y) as f64;
    let m = if dx.abs() < 1e-11 { dy / dy.abs() * 1e16 } else { dy / dx };
    m.atan().abs()
}

/// Tip of a vector of intensity `i` drawn from `c` towards `p2` (sense `s` = ±1),
/// and the two arrow-head points. Same formulas as Form1::majgraph.
pub fn vector_geometry(c: P, p2: P, i: f64, s: f64, scale: f64) -> Option<(P, P, P)> {
    let th = abs_angle(c, p2);
    if th.is_nan() {
        return None;
    }
    let dx = (p2.x - c.x) as f64;
    let dy = (p2.y - c.y) as f64;
    let ex = c.x as f64 + s * sgn_or_one(dx) * th.cos() * i * scale;
    let ey = c.y as f64 + s * sgn_or_one(dy) * th.sin() * i * scale;
    if !ex.is_finite() || !ey.is_finite() {
        return None;
    }
    let end = P::new(ex.round() as i32, ey.round() as i32);
    let ddx = (end.x - c.x) as f64;
    let ddy = (end.y - c.y) as f64;
    let q = std::f64::consts::FRAC_PI_4;
    let h1 = P::new(
        (end.x as f64 - sgn_or_one(ddx) * (th + q).cos() * 10.0).round() as i32,
        (end.y as f64 - sgn_or_one(ddy) * (th + q).sin() * 10.0).round() as i32,
    );
    let h2 = P::new(
        (end.x as f64 - sgn_or_one(ddx) * (th - q).cos() * 10.0).round() as i32,
        (end.y as f64 - sgn_or_one(ddy) * (th - q).sin() * 10.0).round() as i32,
    );
    Some((end, h1, h2))
}

/// A float as VB.NET prints it on a French system (comma, up to 7 significant digits).
pub fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return if v.is_nan() { "NaN".into() } else if v > 0.0 { "+Infini".into() } else { "-Infini".into() };
    }
    if v == v.trunc() && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let mag = v.abs().log10().floor() as i32;
    let decimals = (6 - mag).clamp(0, 12) as usize;
    let mut s = format!("{:.*}", decimals, v);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s.replace('.', ",")
}

pub fn parse_num(s: &str) -> Option<f64> {
    let t = s.trim().replace(',', ".");
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok()
}

/// VB IsNumeric, close enough for a typed intensity.
pub fn is_numeric(s: &str) -> bool {
    let t = s.trim();
    if t == "-" || t == "+" {
        return false;
    }
    parse_num(t).is_some()
}

fn vb_bool(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(s.trim().to_ascii_lowercase().as_str(), "true" | "vrai" | "1" | "-1")
}

const NAMED: &[(&str, [u8; 3])] = &[
    ("Black", [0, 0, 0]),
    ("White", [255, 255, 255]),
    ("Red", [255, 0, 0]),
    ("Lime", [0, 255, 0]),
    ("Green", [0, 128, 0]),
    ("Blue", [0, 0, 255]),
    ("Yellow", [255, 255, 0]),
    ("Fuchsia", [255, 0, 255]),
    ("Aqua", [0, 255, 255]),
    ("Maroon", [128, 0, 0]),
    ("Navy", [0, 0, 128]),
    ("Olive", [128, 128, 0]),
    ("Purple", [128, 0, 128]),
    ("Teal", [0, 128, 128]),
    ("Gray", [128, 128, 128]),
    ("Silver", [192, 192, 192]),
    ("Brown", [165, 42, 42]),
    ("Orange", [255, 165, 0]),
];

pub fn color_name(c: Color32) -> String {
    for (n, rgb) in NAMED {
        if c.r() == rgb[0] && c.g() == rgb[1] && c.b() == rgb[2] {
            return (*n).to_string();
        }
    }
    format!("ff{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

pub fn color_from_name(s: &str) -> Color32 {
    for (n, rgb) in NAMED {
        if n.eq_ignore_ascii_case(s.trim()) {
            return Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        }
    }
    let t = s.trim();
    if t.len() == 8 {
        if let Ok(v) = u32::from_str_radix(t, 16) {
            return Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        }
    }
    Color32::BLACK
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Form1::SaveXML
pub fn save_xml(st: &Study, view: &View) -> String {
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n<StatGraph version=\"0.0\">\r\n  <BAME>\r\n");
    for i in 0..=st.n_pt.min(MAX_PT) {
        let a = &st.trace[i];
        o.push_str(&format!(
            "    <ACTION PT2X=\"{}\" PT2Y=\"{}\" COORDX=\"{}\" COORDY=\"{}\" DIR=\"{}\" INTENSITE=\"{}\" INTENSITEC=\"{}\" COMMENTAIRE=\"{}\" SENS=\"{}\" IMAGE=\"{}\" />\r\n",
            a.pt2.x,
            a.pt2.y,
            a.coords.x,
            a.coords.y,
            vb_bool(a.dir),
            fmt_num(a.intensite as f64),
            vb_bool(a.intensite_c),
            xml_escape(&a.commentaire),
            vb_bool(a.sens),
            xml_escape(&a.image)
        ));
    }
    o.push_str("  </BAME>\r\n  <TRACEANNEXE>\r\n");
    for i in 1..=st.n_tc.min(MAX_TC) {
        let c = &st.compl[i];
        o.push_str(&format!(
            "    <ELEMENT PT2X=\"{}\" PT2Y=\"{}\" COORDX=\"{}\" COORDY=\"{}\" TYPE=\"{}\" INTENSITE=\"{}\" SENS=\"{}\" COUL=\"{}\" />\r\n",
            c.pt2.x,
            c.pt2.y,
            c.coords.x,
            c.coords.y,
            c.typ,
            fmt_num(c.intensite as f64),
            vb_bool(c.sens),
            color_name(c.coul)
        ));
    }
    o.push_str("  </TRACEANNEXE>\r\n  <CARACTERISTIQUE>\r\n");
    o.push_str(&format!(
        "    <COMPTEURS compteurPT=\"{}\" compteurTC=\"{}\" echelle=\"{}\" hscroll=\"{}\" vscroll=\"{}\" zoom=\"{}\" />\r\n",
        st.n_pt, st.n_tc, view.trackbar1, view.hscroll, view.vscroll, view.zoom
    ));
    o.push_str("  </CARACTERISTIQUE>\r\n  <RESULTAT>\r\n");
    for i in 1..=st.n_pt.min(MAX_PT) {
        let r = &st.result[i];
        o.push_str(&format!("    <ACTION CONNU=\"{}\" INDES=\"{}\" />\r\n", vb_bool(r.connu), r.index));
    }
    o.push_str("  </RESULTAT>\r\n</StatGraph>");
    o
}

pub struct Loaded {
    pub study: Study,
    pub view: View,
}

/// Form1::OpenXML / OpenXMLC (the caller decides where the actions go).
pub fn load_xml(text: &str) -> Result<Loaded, String> {
    let doc = roxmltree::Document::parse(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if root.tag_name().name() != "StatGraph" {
        return Err("Fichier xml non compatible.".into());
    }
    let mut st = Study::default();
    let mut view = View::default();
    let a = |n: roxmltree::Node, k: &str| n.attribute(k).unwrap_or("").to_string();
    let ai = |n: roxmltree::Node, k: &str| parse_num(n.attribute(k).unwrap_or("0")).unwrap_or(0.0).round() as i32;
    let af = |n: roxmltree::Node, k: &str| parse_num(n.attribute(k).unwrap_or("0")).unwrap_or(0.0) as f32;
    let ab = |n: roxmltree::Node, k: &str| parse_bool(n.attribute(k).unwrap_or("False"));
    for sec in root.children().filter(|n| n.is_element()) {
        match sec.tag_name().name() {
            "BAME" => {
                let mut i = 0usize;
                for n in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ACTION") {
                    if i > MAX_PT {
                        break;
                    }
                    let t = &mut st.trace[i];
                    t.image = a(n, "IMAGE");
                    t.pt2 = P::new(ai(n, "PT2X"), ai(n, "PT2Y"));
                    t.coords = P::new(ai(n, "COORDX"), ai(n, "COORDY"));
                    t.dir = ab(n, "DIR");
                    t.intensite = af(n, "INTENSITE");
                    t.intensite_c = ab(n, "INTENSITEC");
                    t.sens = ab(n, "SENS");
                    t.commentaire = a(n, "COMMENTAIRE");
                    i += 1;
                }
            }
            "TRACEANNEXE" => {
                let mut i = 1usize;
                for n in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ELEMENT") {
                    if i > MAX_TC {
                        break;
                    }
                    let c = &mut st.compl[i];
                    c.pt2 = P::new(ai(n, "PT2X"), ai(n, "PT2Y"));
                    c.coords = P::new(ai(n, "COORDX"), ai(n, "COORDY"));
                    c.typ = ai(n, "TYPE");
                    c.intensite = af(n, "INTENSITE");
                    c.sens = ab(n, "SENS");
                    c.coul = color_from_name(&a(n, "COUL"));
                    i += 1;
                }
            }
            "RESULTAT" => {
                let mut i = 1usize;
                for n in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "ACTION") {
                    if i > MAX_PT {
                        break;
                    }
                    st.result[i] = Res { connu: ab(n, "CONNU"), index: ai(n, "INDES") };
                    i += 1;
                }
            }
            "CARACTERISTIQUE" => {
                for n in sec.children().filter(|n| n.is_element() && n.tag_name().name() == "COMPTEURS") {
                    st.n_pt = ai(n, "compteurPT").clamp(0, MAX_PT as i32) as usize;
                    st.n_tc = ai(n, "compteurTC").clamp(0, MAX_TC as i32) as usize;
                    let e = ai(n, "echelle");
                    view.trackbar1 = if e > 0 { e } else { 10000 };
                    view.hscroll = n.attribute("hscroll").map(|_| ai(n, "hscroll")).unwrap_or(500).clamp(500, 1000);
                    view.vscroll = n.attribute("vscroll").map(|_| ai(n, "vscroll")).unwrap_or(500).clamp(500, 1000);
                    view.zoom = ai(n, "zoom");
                }
            }
            _ => {}
        }
    }
    Ok(Loaded { study: st, view })
}

/// Bottom status label (Form1::Timer1_Tick): text and colour.
pub fn bilan_status(st: &Study) -> (&'static str, Color32) {
    let red = Color32::from_rgb(255, 0, 0);
    let blue = Color32::from_rgb(0, 0, 255);
    let green = Color32::from_rgb(0, 128, 0);
    match st.n_pt {
        0 | 1 => ("Bilan incomplet", red),
        2 => {
            let (a, b) = (st.trace[1].intensite_c, st.trace[2].intensite_c);
            if !a && !b {
                ("Bilan incomplet", red)
            } else if a && b {
                ("Bilan complet sous condition", blue)
            } else {
                // the original leaves the previous text in place here
                ("Bilan incomplet", red)
            }
        }
        _ => {
            let u = unknown_count(st);
            if u == 3 {
                ("Bilan complet : système résoluble", green)
            } else if u > 3 {
                ("Bilan incomplet : trop d'inconnues", red)
            } else {
                ("Bilan complet mais pas forcément statique", blue)
            }
        }
    }
}

pub fn unknown_count(st: &Study) -> i32 {
    let mut known = 0;
    let mut dir_only = 0;
    for i in 1..=st.n_pt {
        let t = &st.trace[i];
        if t.intensite_c && t.dir {
            known += 1;
        }
        if !t.intensite_c && t.dir {
            dir_only += 1;
        }
    }
    dir_only + (st.n_pt as i32 - dir_only - known) * 2
}

/// Form4::ouverture: the two texts of the analysis window.
pub fn bilan_analysis(st: &Study) -> (String, String) {
    match st.n_pt {
        0 => ("Le bilan n'est pas encore renseigné.".into(), String::new()),
        1 => ("Système soumis à une seule action : il ne peut donc être statique.".into(), String::new()),
        2 => {
            let l1 = "Système soumis à 2 actions qui sont :\r\n  > De même intensité\r\n  > De même direction\r\n  > De sens opposé\r\n  > De même support (celui passant par les 2 centres d'application)".to_string();
            let mut l2 = String::new();
            if st.trace[1].intensite_c && st.trace[2].intensite_c {
                l2 = "Attention dans le bilan proposé si les 2 actions ne respectent pas ces conditions\r\ncela veut dire que le système n'est pas statique.".into();
            }
            if !st.trace[1].intensite_c && !st.trace[2].intensite_c {
                l2 = "Ce système ne peut être entièrement déterminé car il y a trop d'inconnues.".into();
            }
            (l1, l2)
        }
        n => {
            let l1 = format!("Système soumis à {} actions mécaniques.", n);
            let mut known = 0;
            for i in 1..=n {
                if st.trace[i].intensite_c && st.trace[i].dir {
                    known += 1;
                }
            }
            let u = unknown_count(st);
            let l2 = if u == 3 {
                let mut s = String::from("Le système est résoluble.");
                if known > 1 {
                    s.push_str("\r\nSi les actions connues ne sont pas parallèles, associer les 2 à 2 jusqu'à n'en obtenir qu'une seule résultante.");
                }
                s
            } else if u > 3 {
                "Le système n'est pas résoluble, il y a trop d'inconnues.".into()
            } else {
                "Le système ne donne pas forcement un résultat statique.".into()
            };
            (l1, l2)
        }
    }
}

fn r0(v: f64) -> String {
    fmt_num(v.round())
}
fn r2(v: f64) -> String {
    fmt_num((v * 100.0).round() / 100.0)
}

/// Form1::CorrectionAuto. `eleve` = student report (only the sum of errors).
pub fn correction_auto(st: &Study, eleve: bool) -> String {
    let mut torseurs = String::new();
    let (mut sx, mut sy, mut sm) = (0.0f64, 0.0f64, 0.0f64);
    let mut dir_only = 0;
    for k in 1..=st.n_pt {
        let t = &st.trace[k];
        if t.intensite_c {
            let s = if t.sens { 1.0 } else { -1.0 };
            let dx = s * (t.coords.x - t.pt2.x) as f64;
            let dy = s * (t.coords.y - t.pt2.y) as f64;
            let l = (dx * dx + dy * dy).sqrt();
            let fx = t.intensite as f64 * dx / l;
            let fy = t.intensite as f64 * dy / l;
            let m = fx * t.coords.y as f64 - fy * t.coords.x as f64;
            torseurs.push_str(&format!("\r\nAction {} connue : {{T}}= {{{} 0}}     {{T}}= {{{} 0}}", k, r0(fx), r0(fx)));
            torseurs.push_str(&format!("\r\n                                         {{{} 0}}           {{{} 0}}", r0(fy), r0(fy)));
            torseurs.push_str(&format!("\r\n                                 en{} {{0          0}}    en0 {{0       {}}}", k, r0(m)));
            sx += fx;
            sy += fy;
            sm += m;
        } else if t.dir {
            dir_only += 1;
        }
    }
    if dir_only != 1 && dir_only != 3 {
        return "Systeme non résoluble tel quel...".into();
    }
    // unknown columns: (coef x, coef y, coef moment), owner action, kind
    #[derive(Clone, Copy, PartialEq)]
    enum K {
        Dir,
        PinX,
        PinY,
    }
    let mut cols: Vec<([f64; 3], usize, K)> = Vec::new();
    for k in 1..=st.n_pt {
        let t = &st.trace[k];
        if t.intensite_c {
            continue;
        }
        if t.dir {
            let dx = (t.coords.x - t.pt2.x) as f64;
            let dy = (t.coords.y - t.pt2.y) as f64;
            let l = (dx * dx + dy * dy).sqrt();
            let (ux, uy) = (dx / l, dy / l);
            let m = ux * t.coords.y as f64 - uy * t.coords.x as f64;
            torseurs.push_str(&format!("\r\nAction {} inconnue : {{T}}= {{{}.F{} 0}}     {{T}}= {{{}.F{} 0}}", k, r2(ux), k, r2(ux), k));
            torseurs.push_str(&format!("\r\n                                            {{{}.F{} 0}}       {{{}.F{} 0}}", r2(uy), k, r2(uy), k));
            torseurs.push_str(&format!("\r\n                                     en{} {{0               0}}      en0 {{0       {}.F{}}}", k, r0(m), k));
            cols.push(([ux, uy, m], k, K::Dir));
        } else {
            if dir_only == 3 {
                return "Systeme non résoluble tel quel...".into();
            }
            let (cy, cx) = (t.coords.y as f64, t.coords.x as f64);
            torseurs.push_str(&format!("\r\nAction {} inconnue : {{T}}= {{X{} 0}}     {{T}}= {{X{} 0     }}", k, k, k));
            torseurs.push_str(&format!("\r\n                                            {{Y{} 0}}       {{Y{} 0      }}", k, k));
            torseurs.push_str(&format!(
                "\r\n                                     en{} {{0 0}}      en0 {{0 {}.X{}+{}.Y{}}}",
                k,
                r0(cy),
                k,
                r0(-cx),
                k
            ));
            cols.push(([1.0, 0.0, cy], k, K::PinX));
            cols.push(([0.0, 1.0, -cx], k, K::PinY));
        }
    }
    let sol = if cols.len() == 3 { solve3(&cols.iter().map(|c| c.0).collect::<Vec<_>>(), [-sx, -sy, -sm]) } else { [f64::NAN; 3] };

    let assoc = |k: usize| -> f64 {
        let idx = st.result[k].index.clamp(0, MAX_TC as i32) as usize;
        st.compl[idx].intensite.abs() as f64
    };
    let mut texte = String::new();
    let mut somme = 0.0f64;
    let mut done_pin = false;
    for (ci, c) in cols.iter().enumerate() {
        let k = c.1;
        let val = match c.2 {
            K::Dir => sol[ci].abs(),
            K::PinX => {
                if done_pin {
                    continue;
                }
                done_pin = true;
                (sol[ci].powi(2) + sol[ci + 1].powi(2)).sqrt()
            }
            K::PinY => continue,
        };
        let err = ((1000.0 * (val - assoc(k)).abs() / val).round()) / 10.0;
        if !eleve {
            texte.push_str(&format!("\r\nAction : {} intensité = {} N", k, fmt_num((10.0 * val).round() / 10.0)));
            texte.push_str(&format!("     Erreur relative : {} %", fmt_num(err)));
        } else if err.is_finite() {
            somme += err;
        }
    }
    texte.push_str("\r\n\r\nTorseurs du bilan :");
    texte.push_str(&torseurs);
    if eleve {
        texte.push_str(&format!("\r\nSomme des erreurs : {}%", fmt_num(somme)));
        if somme < 5.0 {
            texte.push_str("\r\n Bonne précision");
        } else if somme < 20.0 {
            texte.push_str("\r\n Précision grossière, il faut faire mieux.");
        } else {
            texte = " Précision insuffisante ou résolution fausse !".into();
        }
    }
    texte
}

/// 3×3 linear solve with partial pivoting.
fn solve3(cols: &[[f64; 3]], rhs: [f64; 3]) -> [f64; 3] {
    let mut m = [[0.0f64; 4]; 3];
    for r in 0..3 {
        for c in 0..3 {
            m[r][c] = cols[c][r];
        }
        m[r][3] = rhs[r];
    }
    for c in 0..3 {
        let mut p = c;
        for r in c + 1..3 {
            if m[r][c].abs() > m[p][c].abs() {
                p = r;
            }
        }
        m.swap(c, p);
        if m[c][c].abs() < 1e-12 {
            return [f64::NAN; 3];
        }
        for r in 0..3 {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..4 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    [m[0][3] / m[0][0], m[1][3] / m[1][1], m[2][3] / m[2][2]]
}

/// Form1::comparaison: current study against a stored corrigé.
pub fn comparaison(st: &Study, corr: &Study) -> String {
    let mut rapport = String::from("Rapport :\r\n");
    let (n, nc) = (st.n_pt, corr.n_pt);
    if nc > n {
        rapport = format!("Il y a {} action(s) manquante(s).", nc - n);
    } else if nc < n {
        rapport = format!("Il y a {} action(s) en trop.", n - nc);
    } else {
        let mut map = vec![0usize; MAX_PT + 1];
        let mut placed = 0;
        for i in 1..=nc {
            for j in 1..=n {
                let a = st.trace[j].coords;
                let c = corr.trace[i].coords;
                if a.x < c.x + 6 && a.x > c.x - 6 && a.y < c.y + 6 && a.y > c.y - 6 {
                    map[i] = j;
                }
            }
            if map[i] != 0 {
                placed += 1;
            }
        }
        if nc > placed {
            rapport.push_str(&format!("\r\n{} action(s) mal(s) placée(s).", nc - placed));
        }
        let mut bad = 0;
        for i in 1..=nc {
            let s = &st.trace[map[i]];
            let c = &corr.trace[i];
            if c.intensite_c != s.intensite_c || c.dir != s.dir {
                bad += 1;
            }
        }
        if bad > 0 {
            rapport.push_str(&format!("\r\n{} action(s) mal(s) définie(s).", bad));
        }
        let ratio = |i: usize| -> f64 {
            let rc = corr.result[i];
            let rs = st.result[map[i]];
            if !rc.connu {
                let a = corr.compl[rc.index.clamp(0, MAX_TC as i32) as usize].intensite as f64;
                let b = st.compl[rs.index.clamp(0, MAX_TC as i32) as usize].intensite as f64;
                a / b
            } else {
                let a = corr.trace[rc.index.clamp(0, MAX_PT as i32) as usize].intensite as f64;
                let b = st.trace[rs.index.clamp(0, MAX_PT as i32) as usize].intensite as f64;
                a / b
            }
        };
        let mut g10 = 0;
        let mut g20 = 0;
        for i in 1..=nc {
            let r = ratio(i);
            if r > 0.9 && r < 1.1 {
                g10 += 1;
            }
            if r > 0.8 && r < 1.2 {
                g20 += 1;
            }
        }
        rapport.push_str(&format!("\r\n{} intensité(s) bonne(s) à 10% d'erreur.", g10));
        rapport.push_str(&format!("\r\n{} intensité(s) bonne(s) à 20% d'erreur.", g20 - g10));
        rapport.push_str(&format!("\r\n{} intensité(s) totalement erronnée(s).", nc as i32 - g20));
    }
    rapport.push_str("\r\nLe BAME du document analysé devait donner comme résultats :\r\n");
    rapport.push_str(&correction_auto(st, false));
    rapport
}

/// Form2::Button3_Click — does the student's action match the exercise?
pub fn exo_action_ok(a: &Action, e: &Action) -> bool {
    if a.dir != e.dir || a.intensite_c != e.intensite_c {
        return false;
    }
    if !(a.intensite == e.intensite || !a.intensite_c) {
        return false;
    }
    if !a.dir {
        return true;
    }
    let unit = |c: P, p: P, sens: bool| -> (f64, f64) {
        let (mut px, mut py) = (p.x as f64, p.y as f64);
        if c.x == p.x && p.y == 0 {
            py = 1000.0;
        }
        if c.y == p.y && p.x == 0 {
            px = 1000.0;
        }
        let (dx, dy) = (c.x as f64 - px, c.y as f64 - py);
        let l = (dx * dx + dy * dy).sqrt();
        let s = if sens { 1.0 } else { -1.0 };
        (s * dx / l, s * dy / l)
    };
    let (ax, ay) = unit(a.coords, a.pt2, a.sens);
    let (ex, ey) = unit(a.coords, e.pt2, e.sens);
    if !a.intensite_c {
        (ex.abs() - ax.abs()).abs() < 0.1 && (ey.abs() - ay.abs()).abs() < 0.1
    } else {
        (ex - ax).abs() < 0.1 && (ey - ay).abs() < 0.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beam() -> Study {
        let mut st = Study::default();
        st.n_pt = 3;
        // 1: weight 100 N pointing down at the middle
        st.trace[1] = Action { coords: P::new(300, 300), pt2: P::new(300, 400), dir: true, intensite_c: true, intensite: 100.0, ..Default::default() };
        // 2: pin (unknown direction and intensity)
        st.trace[2] = Action { coords: P::new(200, 300), ..Default::default() };
        // 3: vertical support
        st.trace[3] = Action { coords: P::new(400, 300), pt2: P::new(400, 200), dir: true, ..Default::default() };
        st.result[1] = Res { connu: true, index: 1 };
        st
    }

    #[test]
    fn solves_a_beam() {
        let st = beam();
        assert_eq!(unknown_count(&st), 3);
        assert_eq!(bilan_status(&st).0, "Bilan complet : système résoluble");
        let t = correction_auto(&st, false);
        println!("{}", t);
        assert!(t.contains("Action : 3 intensité = 50 N"), "{}", t);
        assert!(t.contains("Action : 2 intensité = 50 N"), "{}", t);
    }

    #[test]
    fn file_round_trip() {
        let mut st = beam();
        st.n_tc = 1;
        st.compl[1] = Compl { typ: 4, coords: P::new(10, 20), pt2: P::new(30, 40), intensite: 12.5, coul: Color32::from_rgb(1, 2, 3), ..Default::default() };
        st.trace[0].image = "C:/img/a.png".into();
        st.trace[1].commentaire = "Poids <P>".into();
        let txt = save_xml(&st, &View::default());
        assert!(txt.contains("INTENSITE=\"12,5\""));
        let l = load_xml(&txt).unwrap();
        assert_eq!(l.study.n_pt, 3);
        assert_eq!(l.study.trace[1].commentaire, "Poids <P>");
        assert_eq!(l.study.trace[0].image, "C:/img/a.png");
        assert_eq!(l.study.compl[1].intensite, 12.5);
        assert_eq!(l.study.compl[1].coul, Color32::from_rgb(1, 2, 3));
        assert!(l.study.result[1].connu);
    }

    #[test]
    fn numbers_like_vb() {
        assert_eq!(fmt_num(12.0), "12");
        assert_eq!(fmt_num(12.5), "12,5");
        assert_eq!(trackbar1_from_slider(40), 10000);
        assert!((scale_of(10000) - 333.333).abs() < 0.01);
    }
}
