//! Modèle des annotations de l'éditeur (coordonnées en pixels de l'image).

use eframe::egui::{pos2, Pos2, Rect, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Select,
    Arrow,
    Line,
    Rect,
    Ellipse,
    Highlight,
    Blur,
    Text,
    Bubble,
    Number,
    Pen,
    Magnifier,
    Stamp,
    Crop,
    Cut,
    MoveArea,
}

impl Tool {
    /// Outils de la barre (la pipette est dans le choix de couleur).
    pub const ALL: [Tool; 16] = [
        Tool::Select,
        Tool::Arrow,
        Tool::Line,
        Tool::Rect,
        Tool::Ellipse,
        Tool::Highlight,
        Tool::Blur,
        Tool::Text,
        Tool::Bubble,
        Tool::Number,
        Tool::Pen,
        Tool::Magnifier,
        Tool::Stamp,
        Tool::Crop,
        Tool::Cut,
        Tool::MoveArea,
    ];

    pub fn icon(self) -> &'static str {
        use egui_material_icons::icons::*;
        match self {
            Tool::Select => ICON_NEAR_ME,
            Tool::Arrow => ICON_NORTH_EAST,
            Tool::Line => ICON_HORIZONTAL_RULE,
            Tool::Rect => ICON_CHECK_BOX_OUTLINE_BLANK,
            Tool::Ellipse => ICON_PANORAMA_FISH_EYE,
            Tool::Highlight => ICON_INK_HIGHLIGHTER,
            Tool::Blur => ICON_BLUR_ON,
            Tool::Text => ICON_TEXT_FIELDS,
            Tool::Bubble => ICON_CHAT_BUBBLE,
            Tool::Number => ICON_FORMAT_LIST_NUMBERED,
            Tool::Pen => ICON_DRAW,
            Tool::Magnifier => ICON_LOUPE,
            Tool::Stamp => ICON_APPROVAL,
            Tool::Crop => ICON_CROP,
            Tool::Cut => ICON_CONTENT_CUT,
            Tool::MoveArea => ICON_OPEN_WITH,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Tool::Select => crate::i18n::tr("Sélection (V)"),
            Tool::Arrow => crate::i18n::tr("Flèche (A)"),
            Tool::Line => crate::i18n::tr("Ligne (L)"),
            Tool::Rect => crate::i18n::tr("Rectangle (R)"),
            Tool::Ellipse => crate::i18n::tr("Ellipse (E)"),
            Tool::Highlight => crate::i18n::tr("Surligneur (H)"),
            Tool::Blur => crate::i18n::tr("Flouter / pixeliser (B)"),
            Tool::Text => crate::i18n::tr("Texte (T)"),
            Tool::Bubble => crate::i18n::tr("Bulle de texte (U)"),
            Tool::Number => crate::i18n::tr("Numérotation (N)"),
            Tool::Pen => crate::i18n::tr("Main levée (P)"),
            Tool::Magnifier => crate::i18n::tr("Loupe (M)"),
            Tool::Stamp => crate::i18n::tr("Tampon (S)"),
            Tool::Crop => crate::i18n::tr("Rogner (C)"),
            Tool::Cut => crate::i18n::tr("Découper une bande (X)"),
            Tool::MoveArea => crate::i18n::tr("Déplacer une zone (D)"),
        }
    }
}

/// Style d'une forme, et réglages mémorisés de chaque outil (gardés d'une capture à l'autre).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Style {
    pub color: [u8; 4],
    pub width: f32,
    pub filled: bool,
    pub shadow: bool,
    /// Type de trait : continu, tirets, points, mixte, ondulé, zigzag…
    pub line_style: LineStyle,
    pub font_size: f32,
    /// Forme de la bulle de texte.
    pub bubble: BubbleKind,
    /// Pointe de la bulle, relative au coin haut gauche de la bulle (`None` : position par défaut).
    #[serde(skip)]
    pub tail: Option<Vec2>,
    /// Bulle ou tampon agrandi à la main (`None` : taille du texte).
    #[serde(skip)]
    pub box_size: Option<Vec2>,
    /// Flèche : pointe aux deux bouts.
    pub arrow_both: bool,
    /// Flèche : forme de la pointe, et allure du corps.
    pub arrow_head: ArrowHead,
    pub arrow_shape: ArrowShape,
    /// Flèche et ligne : tracé droit, coudé ou courbe.
    pub route: Route,
    /// Flou : taille des blocs (pixels) ; loupe : grossissement.
    pub intensity: f32,
    /// Tampon : couleur du texte et du fond (`None` : comme la bordure / blanc translucide).
    pub text_color: Option<[u8; 4]>,
    pub fill_color: Option<[u8; 4]>,
    /// Flou : forme de la zone, et effet (pixels ou flou doux).
    pub blur_shape: AreaShape,
    pub blur_effect: BlurEffect,
    /// Tampon : forme du cadre.
    pub stamp_shape: StampShape,
    /// Tampon : inclinaison en degrés (sens des aiguilles d'une montre).
    pub rotation: f32,
}

/// Type de trait (d'après les traits du dessin technique).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LineStyle {
    #[default]
    Solid,
    Dashed,
    Dotted,
    DashDot,
    DashDotDot,
    /// Trait ondulé (main levée).
    Wavy,
    Zigzag,
}

impl LineStyle {
    pub const ALL: [LineStyle; 7] =
        [LineStyle::Solid, LineStyle::Dashed, LineStyle::Dotted, LineStyle::DashDot, LineStyle::DashDotDot, LineStyle::Wavy, LineStyle::Zigzag];

    pub fn label(self) -> &'static str {
        match self {
            LineStyle::Solid => crate::i18n::tr("Continu"),
            LineStyle::Dashed => crate::i18n::tr("Tirets"),
            LineStyle::Dotted => crate::i18n::tr("Points"),
            LineStyle::DashDot => crate::i18n::tr("Mixte"),
            LineStyle::DashDotDot => crate::i18n::tr("Mixte double"),
            LineStyle::Wavy => crate::i18n::tr("Ondulé"),
            LineStyle::Zigzag => crate::i18n::tr("Zigzag"),
        }
    }

    /// Trait dont la forme (et non le motif) change : ondulé ou zigzag.
    pub fn is_shaped(self) -> bool {
        matches!(self, LineStyle::Wavy | LineStyle::Zigzag)
    }
}

/// Forme d'une zone (flou).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AreaShape {
    #[default]
    Rect,
    Rounded,
    Ellipse,
    Circle,
}

impl AreaShape {
    pub const ALL: [AreaShape; 4] = [AreaShape::Rect, AreaShape::Rounded, AreaShape::Ellipse, AreaShape::Circle];

    pub fn label(self) -> &'static str {
        match self {
            AreaShape::Rect => crate::i18n::tr("Rectangle"),
            AreaShape::Rounded => crate::i18n::tr("Arrondi"),
            AreaShape::Ellipse => crate::i18n::tr("Ovale"),
            AreaShape::Circle => crate::i18n::tr("Rond"),
        }
    }
}

/// Effet du flou.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BlurEffect {
    /// Pixellisation.
    #[default]
    Pixels,
    /// Flou doux.
    Smooth,
}

impl BlurEffect {
    pub const ALL: [BlurEffect; 2] = [BlurEffect::Pixels, BlurEffect::Smooth];

    pub fn label(self) -> &'static str {
        match self {
            BlurEffect::Pixels => crate::i18n::tr("Pixels"),
            BlurEffect::Smooth => crate::i18n::tr("Flou doux"),
        }
    }
}

/// Forme du cadre d'un tampon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StampShape {
    #[default]
    Rounded,
    Rect,
    Oval,
    Circle,
    /// Étiquette à bout pointu.
    Tag,
}

impl StampShape {
    pub const ALL: [StampShape; 5] = [StampShape::Rounded, StampShape::Rect, StampShape::Oval, StampShape::Circle, StampShape::Tag];

    pub fn label(self) -> &'static str {
        match self {
            StampShape::Rounded => crate::i18n::tr("Arrondi"),
            StampShape::Rect => crate::i18n::tr("Rectangle"),
            StampShape::Oval => crate::i18n::tr("Ovale"),
            StampShape::Circle => crate::i18n::tr("Rond"),
            StampShape::Tag => crate::i18n::tr("Étiquette"),
        }
    }
}

/// Pointe de flèche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ArrowHead {
    /// Triangle plein.
    #[default]
    Filled,
    /// Deux traits en V.
    Open,
    /// Pointe effilée à encoche.
    Barbed,
    /// Point rond.
    Dot,
}

impl ArrowHead {
    pub const ALL: [ArrowHead; 4] = [ArrowHead::Filled, ArrowHead::Open, ArrowHead::Barbed, ArrowHead::Dot];

    pub fn label(self) -> &'static str {
        match self {
            ArrowHead::Filled => crate::i18n::tr("Pleine"),
            ArrowHead::Open => crate::i18n::tr("Ouverte"),
            ArrowHead::Barbed => crate::i18n::tr("Pointue"),
            ArrowHead::Dot => crate::i18n::tr("Ronde"),
        }
    }
}

/// Allure du corps de la flèche.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ArrowShape {
    /// Trait d'épaisseur constante.
    #[default]
    Line,
    /// Corps qui s'élargit vers la pointe.
    Tapered,
    /// Grosse flèche pleine, cernée.
    Block,
}

impl ArrowShape {
    pub const ALL: [ArrowShape; 3] = [ArrowShape::Line, ArrowShape::Tapered, ArrowShape::Block];

    pub fn label(self) -> &'static str {
        match self {
            ArrowShape::Line => crate::i18n::tr("Trait"),
            ArrowShape::Tapered => crate::i18n::tr("Effilée"),
            ArrowShape::Block => crate::i18n::tr("Bloc"),
        }
    }
}

/// Tracé d'une flèche ou d'une ligne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Route {
    #[default]
    Straight,
    /// À angle droit.
    Elbow,
    /// En arc.
    Curve,
}

impl Route {
    pub const ALL: [Route; 3] = [Route::Straight, Route::Elbow, Route::Curve];

    pub fn label(self) -> &'static str {
        match self {
            Route::Straight => crate::i18n::tr("Droit"),
            Route::Elbow => crate::i18n::tr("Coudé"),
            Route::Curve => crate::i18n::tr("Courbe"),
        }
    }
}

/// Forme d'une bulle de texte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BubbleKind {
    #[default]
    Rounded,
    Rectangle,
    Oval,
    Thought,
}

impl BubbleKind {
    pub const ALL: [BubbleKind; 4] = [BubbleKind::Rounded, BubbleKind::Rectangle, BubbleKind::Oval, BubbleKind::Thought];

    pub fn label(self) -> &'static str {
        match self {
            BubbleKind::Rounded => crate::i18n::tr("Arrondie"),
            BubbleKind::Rectangle => crate::i18n::tr("Rectangulaire"),
            BubbleKind::Oval => crate::i18n::tr("Ovale"),
            BubbleKind::Thought => crate::i18n::tr("Pensée"),
        }
    }
}

impl Tool {
    /// Nom stable de l'outil (clé des réglages enregistrés).
    pub fn key(self) -> String {
        format!("{self:?}")
    }

    pub fn from_key(k: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.key() == k)
    }

    /// Outil qui dessine ce type de forme (réglages proposés pour une forme sélectionnée).
    pub fn of_kind(k: &Kind) -> Tool {
        match k {
            Kind::Arrow => Tool::Arrow,
            Kind::Line => Tool::Line,
            Kind::Rect => Tool::Rect,
            Kind::Ellipse => Tool::Ellipse,
            Kind::Highlight => Tool::Highlight,
            Kind::Blur => Tool::Blur,
            Kind::Magnifier => Tool::Magnifier,
            Kind::Text(_) => Tool::Text,
            Kind::Bubble(_) => Tool::Bubble,
            Kind::Number(..) => Tool::Number,
            Kind::Pen(_) => Tool::Pen,
            Kind::Stamp(_) => Tool::Stamp,
            Kind::Patch { .. } => Tool::MoveArea,
        }
    }

    /// Options du panneau qui ont un effet sur cet outil.
    pub fn uses_fill(self) -> bool {
        matches!(self, Tool::Rect | Tool::Ellipse | Tool::Text)
    }
    /// Ordre des outils de la barre : Sélection toujours en premier, puis l'ordre choisi dans les
    /// Paramètres (clés de `Tool::key`), puis les outils absents de cet ordre.
    pub fn ordered(order: &[String]) -> Vec<Tool> {
        let mut v = vec![Tool::Select];
        for k in order {
            if let Some(t) = Tool::from_key(k) {
                if !v.contains(&t) {
                    v.push(t);
                }
            }
        }
        for t in Tool::ALL {
            if !v.contains(&t) {
                v.push(t);
            }
        }
        v
    }

    /// Outil choisi à l'ouverture de l'éditeur : le premier après Sélection.
    pub fn default_from(order: &[String]) -> Tool {
        Tool::ordered(order).get(1).copied().unwrap_or(Tool::Arrow)
    }

    pub fn uses_dashes(self) -> bool {
        matches!(self, Tool::Arrow | Tool::Line | Tool::Rect | Tool::Ellipse | Tool::Pen | Tool::Magnifier)
    }
    pub fn uses_shadow(self) -> bool {
        !matches!(self, Tool::Highlight | Tool::Blur | Tool::Select | Tool::Crop | Tool::Cut | Tool::MoveArea)
    }
    pub fn uses_width(self) -> bool {
        matches!(self, Tool::Arrow | Tool::Line | Tool::Rect | Tool::Ellipse | Tool::Pen | Tool::Highlight | Tool::Magnifier)
    }
    pub fn uses_font(self) -> bool {
        matches!(self, Tool::Text | Tool::Bubble | Tool::Number | Tool::Stamp)
    }
    pub fn uses_color(self) -> bool {
        !matches!(self, Tool::Blur | Tool::Crop | Tool::Cut | Tool::MoveArea | Tool::Select)
    }
}

impl Style {
    /// Style initial propre à chaque outil (mémorisé ensuite outil par outil).
    pub fn for_tool(t: Tool) -> Self {
        let d = Self::default();
        match t {
            Tool::Highlight => Self { color: HIGHLIGHT_COLORS[0], width: 4.0, shadow: false, ..d },
            Tool::Bubble => Self { color: [30, 136, 229, 255], ..d },
            Tool::Magnifier => Self { color: [66, 66, 66, 255], width: 3.0, intensity: 2.0, ..d },
            Tool::Blur => Self { width: 4.0, shadow: false, intensity: 12.0, ..d },
            Tool::Text => Self { shadow: false, ..d },
            _ => d,
        }
    }
}

impl Default for Style {
    fn default() -> Self {
        Self {
            color: [229, 57, 53, 255],
            width: 4.0,
            filled: false,
            shadow: true,
            line_style: LineStyle::Solid,
            font_size: 24.0,
            bubble: BubbleKind::Rounded,
            tail: None,
            box_size: None,
            arrow_both: false,
            arrow_head: ArrowHead::Filled,
            arrow_shape: ArrowShape::Line,
            route: Route::Straight,
            intensity: 12.0,
            text_color: None,
            fill_color: None,
            blur_shape: AreaShape::Rect,
            blur_effect: BlurEffect::Pixels,
            stamp_shape: StampShape::Rounded,
            rotation: 0.0,
        }
    }
}

/// Style d'incrément de l'outil Numérotation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NumberFormat {
    #[default]
    Decimal,
    Padded,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
    Greek,
}

const GREEK: [char; 24] = [
    'α', 'β', 'γ', 'δ', 'ε', 'ζ', 'η', 'θ', 'ι', 'κ', 'λ', 'μ', 'ν', 'ξ', 'ο', 'π', 'ρ', 'σ', 'τ', 'υ', 'φ', 'χ', 'ψ', 'ω',
];
const ROMAN: [(u32, &str); 13] = [
    (1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"),
    (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I"),
];

impl NumberFormat {
    pub const ALL: [NumberFormat; 7] = [
        NumberFormat::Decimal,
        NumberFormat::Padded,
        NumberFormat::UpperAlpha,
        NumberFormat::LowerAlpha,
        NumberFormat::UpperRoman,
        NumberFormat::LowerRoman,
        NumberFormat::Greek,
    ];

    /// Aperçu affiché sur la puce de choix.
    pub fn sample(self) -> &'static str {
        match self {
            NumberFormat::Decimal => "1, 2, 3",
            NumberFormat::Padded => "01, 02, 03",
            NumberFormat::LowerAlpha => "a, b, c",
            NumberFormat::UpperAlpha => "A, B, C",
            NumberFormat::LowerRoman => crate::i18n::tr("i, ii, iii"),
            NumberFormat::UpperRoman => crate::i18n::tr("I, II, III"),
            NumberFormat::Greek => "α, β, γ",
        }
    }

    /// Libellé de la valeur `n` (≥ 1) : lettres en base bijective (z → aa), romain jusqu'à 3999.
    pub fn format(self, n: u32) -> String {
        let n = n.max(1);
        match self {
            NumberFormat::Decimal => n.to_string(),
            NumberFormat::Padded => format!("{n:02}"),
            NumberFormat::LowerAlpha | NumberFormat::UpperAlpha => {
                let s = bijective(n, 26, |d| char::from(b'a' + d as u8));
                if self == NumberFormat::UpperAlpha { s.to_uppercase() } else { s }
            }
            NumberFormat::Greek => bijective(n, 24, |d| GREEK[d as usize]),
            NumberFormat::LowerRoman | NumberFormat::UpperRoman if n < 4000 => {
                let mut s = String::new();
                let mut r = n;
                for (v, sym) in ROMAN {
                    while r >= v {
                        s.push_str(sym);
                        r -= v;
                    }
                }
                if self == NumberFormat::LowerRoman { s.to_lowercase() } else { s }
            }
            _ => n.to_string(),
        }
    }

    /// Inverse de `format` (saisie manuelle) ; accepte aussi un nombre décimal quel que soit le style.
    pub fn parse(self, s: &str) -> Option<u32> {
        let s = s.trim();
        if let Ok(n) = s.parse::<u32>() {
            return (n >= 1).then_some(n);
        }
        let lower = s.to_lowercase();
        if lower.is_empty() {
            return None;
        }
        match self {
            NumberFormat::LowerAlpha | NumberFormat::UpperAlpha => {
                lower.chars().try_fold(0u32, |acc, c| {
                    c.is_ascii_lowercase().then_some(())?;
                    acc.checked_mul(26)?.checked_add(c as u32 - 'a' as u32 + 1)
                })
            }
            NumberFormat::Greek => lower.chars().try_fold(0u32, |acc, c| {
                let c = if c == 'ς' { 'σ' } else { c };
                let i = GREEK.iter().position(|g| *g == c)?;
                acc.checked_mul(24)?.checked_add(i as u32 + 1)
            }),
            NumberFormat::LowerRoman | NumberFormat::UpperRoman => {
                let up = lower.to_uppercase();
                let mut rest = up.as_str();
                let mut n = 0;
                for (v, sym) in ROMAN {
                    while let Some(r) = rest.strip_prefix(sym) {
                        n += v;
                        rest = r;
                    }
                }
                (rest.is_empty() && n > 0 && self.format(n).to_uppercase() == up).then_some(n)
            }
            _ => None,
        }
    }
}

fn bijective(mut n: u32, base: u32, digit: impl Fn(u32) -> char) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(digit(n % base));
        n /= base;
    }
    out.iter().rev().collect()
}

#[derive(Clone, Debug)]
pub enum Kind {
    Arrow,
    Line,
    Rect,
    Ellipse,
    Highlight,
    Blur,
    Magnifier,
    Text(String),
    Bubble(String),
    Number(u32, NumberFormat),
    Pen(Vec<Pos2>),
    Stamp(String),
    /// Zone de l'image déplacée : pixels copiés depuis `src` (vidée avec `fill`), affichés en a..b.
    Patch { img: std::sync::Arc<image::RgbaImage>, src: Rect, fill: [u8; 4] },
}

/// Sens de la bande retirée par l'outil Découper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutDir {
    Horizontal,
    Vertical,
}

/// Raccord entre les deux morceaux après découpe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutEdge {
    Straight,
    Zigzag,
}

#[derive(Clone, Debug)]
pub struct Shape {
    pub kind: Kind,
    pub a: Pos2,
    pub b: Pos2,
    pub style: Style,
}

impl Shape {
    pub fn rect(&self) -> Rect {
        match &self.kind {
            Kind::Pen(pts) => {
                let mut r = Rect::NOTHING;
                for p in pts {
                    r.extend_with(*p);
                }
                r
            }
            Kind::Number(n, f) => {
                let rad = number_radius(&self.style);
                Rect::from_center_size(self.a, Vec2::new(number_half_width(&self.style, &f.format(*n)) * 2.0, rad * 2.0))
            }
            _ => Rect::from_two_pos(self.a, self.b),
        }
    }

    /// Les formes à deux points exposent des poignées de redimensionnement.
    pub fn has_handles(&self) -> bool {
        !matches!(self.kind, Kind::Pen(_) | Kind::Number(..) | Kind::Text(_) | Kind::Stamp(_))
    }

    pub fn is_textual(&self) -> bool {
        matches!(self.kind, Kind::Text(_) | Kind::Bubble(_))
    }

    /// Formes dont le contenu se modifie par double-clic (texte, bulle, numéro, tampon).
    pub fn is_editable(&self) -> bool {
        matches!(self.kind, Kind::Text(_) | Kind::Bubble(_) | Kind::Number(..) | Kind::Stamp(_))
    }

    pub fn hit(&self, p: Pos2, tol: f32) -> bool {
        let tol = tol + self.style.width / 2.0;
        match &self.kind {
            Kind::Arrow | Kind::Line => self.path_points().windows(2).any(|w| seg_dist(p, w[0], w[1]) <= tol),
            Kind::Pen(pts) => pts.windows(2).any(|w| seg_dist(p, w[0], w[1]) <= tol),
            Kind::Rect | Kind::Ellipse if !self.style.filled => {
                let r = self.rect();
                r.expand(tol).contains(p) && !r.shrink(tol).contains(p)
                    || (matches!(self.kind, Kind::Ellipse) && ellipse_border_hit(r, p, tol))
            }
            // Tampon incliné : le point est ramené dans le repère du tampon.
            Kind::Stamp(_) if self.style.rotation.abs() > 0.1 => {
                let r = self.rect();
                let c = r.center();
                let (sin, cos) = (-self.style.rotation.to_radians()).sin_cos();
                let d = p - c;
                let q = c + Vec2::new(d.x * cos - d.y * sin, d.x * sin + d.y * cos);
                r.expand(tol).contains(q)
            }
            _ => self.rect().expand(tol).contains(p),
        }
    }

    /// Tracé d'une flèche ou d'une ligne : droit, ou coudé à angle droit (horizontal d'abord si
    /// l'écart horizontal est le plus grand).
    pub fn path_points(&self) -> Vec<Pos2> {
        // Flèche effilée ou en bloc : toujours droite.
        let straight = matches!(self.kind, Kind::Arrow) && self.style.arrow_shape != ArrowShape::Line;
        let d = self.b - self.a;
        match self.style.route {
            _ if straight => vec![self.a, self.b],
            Route::Straight => vec![self.a, self.b],
            Route::Elbow => {
                let corner = if d.x.abs() >= d.y.abs() { pos2(self.b.x, self.a.y) } else { pos2(self.a.x, self.b.y) };
                vec![self.a, corner, self.b]
            }
            Route::Curve => {
                // Arc (courbe de Bézier) bombé d'un quart de la longueur, du côté gauche du tracé.
                let n = Vec2::new(d.y, -d.x) * 0.25;
                let c = self.a + d * 0.5 + n;
                (0..=32)
                    .map(|i| {
                        let t = i as f32 / 32.0;
                        let u = 1.0 - t;
                        pos2(
                            u * u * self.a.x + 2.0 * u * t * c.x + t * t * self.b.x,
                            u * u * self.a.y + 2.0 * u * t * c.y + t * t * self.b.y,
                        )
                    })
                    .collect()
            }
        }
    }

    pub fn translate(&mut self, d: Vec2) {
        self.a += d;
        self.b += d;
        if let Kind::Pen(pts) = &mut self.kind {
            for p in pts {
                *p += d;
            }
        }
    }

    pub fn map_points(&mut self, f: impl Fn(Pos2) -> Pos2) {
        self.a = f(self.a);
        self.b = f(self.b);
        if let Kind::Pen(pts) = &mut self.kind {
            for p in pts {
                *p = f(*p);
            }
        }
    }
}

pub fn number_radius(style: &Style) -> f32 {
    (style.font_size * 0.85).max(12.0)
}

/// Demi-largeur de la pastille : cercle pour un libellé court, gélule au-delà (ex. « VIII »).
pub fn number_half_width(style: &Style, label: &str) -> f32 {
    let rad = number_radius(style);
    let text_w = label.chars().count() as f32 * rad * 1.1 * 0.6;
    (text_w / 2.0 + rad * 0.3).max(rad)
}

fn seg_dist(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_sq();
    if len2 < 1e-6 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

fn ellipse_border_hit(r: Rect, p: Pos2, tol: f32) -> bool {
    let c = r.center();
    let (rx, ry) = (r.width() / 2.0, r.height() / 2.0);
    if rx < 1.0 || ry < 1.0 {
        return false;
    }
    let d = ((p.x - c.x) / rx).powi(2) + ((p.y - c.y) / ry).powi(2);
    let t = tol / rx.min(ry);
    (d.sqrt() - 1.0).abs() <= t
}

/// Contraint un segment à des multiples de 45° (Maj).
pub fn snap45(a: Pos2, b: Pos2) -> Pos2 {
    let d = b - a;
    let ang = d.y.atan2(d.x);
    let step = std::f32::consts::FRAC_PI_4;
    let ang = (ang / step).round() * step;
    let len = d.length();
    pos2(a.x + len * ang.cos(), a.y + len * ang.sin())
}

/// Contraint un rectangle à un carré (Maj).
pub fn snap_square(a: Pos2, b: Pos2) -> Pos2 {
    let d = b - a;
    let s = d.x.abs().max(d.y.abs());
    pos2(a.x + s * d.x.signum(), a.y + s * d.y.signum())
}

/// Tampons proposés, dans la langue de l'interface.
pub fn stamps() -> [&'static str; 10] {
    [
        crate::i18n::tr("APPROUVÉ"),
        crate::i18n::tr("VALIDÉ"),
        crate::i18n::tr("REFUSÉ"),
        crate::i18n::tr("CONFIDENTIEL"),
        crate::i18n::tr("BROUILLON"),
        crate::i18n::tr("À CORRIGER"),
        crate::i18n::tr("NOUVEAU"),
        crate::i18n::tr("IMPORTANT"),
        crate::i18n::tr("AVANT"),
        crate::i18n::tr("APRÈS"),
    ]
}

/// Palette d'origine du surligneur : couleurs pastel translucides.
pub const HIGHLIGHT_COLORS: [[u8; 4]; 8] = [
    [255, 241, 118, 170],
    [174, 213, 129, 170],
    [129, 212, 250, 170],
    [244, 143, 177, 170],
    [255, 204, 128, 170],
    [206, 147, 216, 170],
    [128, 222, 234, 170],
    [224, 224, 224, 170],
];

pub const COLORS: [[u8; 4]; 12] = [
    [229, 57, 53, 255],
    [251, 140, 0, 255],
    [253, 216, 53, 255],
    [67, 160, 71, 255],
    [0, 172, 193, 255],
    [30, 136, 229, 255],
    [103, 80, 164, 255],
    [216, 27, 96, 255],
    [0, 0, 0, 255],
    [117, 117, 117, 255],
    [255, 255, 255, 255],
    [0, 0, 0, 0],
];

#[cfg(test)]
mod tests {
    use super::NumberFormat::*;

    #[test]
    fn formats() {
        assert_eq!(Decimal.format(12), "12");
        assert_eq!(Padded.format(7), "07");
        assert_eq!(LowerAlpha.format(1), "a");
        assert_eq!(LowerAlpha.format(26), "z");
        assert_eq!(UpperAlpha.format(27), "AA");
        assert_eq!(UpperRoman.format(1994), "MCMXCIV");
        assert_eq!(LowerRoman.format(4), "iv");
        assert_eq!(Greek.format(3), "γ");
        assert_eq!(Greek.format(25), "αα");
    }

    #[test]
    fn round_trip() {
        for f in super::NumberFormat::ALL {
            for n in 1..=800 {
                assert_eq!(f.parse(&f.format(n)), Some(n), "{f:?} {n}");
            }
        }
        assert_eq!(UpperRoman.parse("IIII"), None);
        assert_eq!(LowerAlpha.parse("E"), Some(5));
        assert_eq!(UpperRoman.parse("9"), Some(9));
    }
}
