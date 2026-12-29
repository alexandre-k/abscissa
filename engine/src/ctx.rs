//! Everything the calculator remembers. The whole struct is saved as JSON.
use crate::cell::Row;
use crate::num::{Mat, Value, C};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Angle { Deg, Rad, Gra }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Disp { Norm1, Norm2, Fix(u8), Sci(u8), Eng }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cplx { Real, Rect, Polar }
/// The four calculator classes the app can behave as.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Model { Mono, Color, Wiz, Cas }
impl Model {
    pub const ALL: [Model; 4] = [Model::Mono, Model::Color, Model::Wiz, Model::Cas];
    pub fn name(self) -> &'static str {
        match self { Model::Mono => "9860 GIII class", Model::Color => "CG50 class", Model::Wiz => "CG100 class", Model::Cas => "CP400 class" }
    }
    pub fn about(self) -> &'static str {
        match self { Model::Mono => "Mono, F-key menus", Model::Color => "Colour + 3D graphs", Model::Wiz => "Colour, Math Box", Model::Cas => "CAS + touch" }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub angle: Angle, pub disp: Disp, pub cplx: Cplx, pub math_io: bool, pub frac_mixed: bool,
    pub grid: bool, pub axes: bool, pub labels: bool, pub coord: bool, pub deriv: bool, pub connect: bool, pub simul: bool,
    pub pay_begin: bool, pub days360: bool, pub contrast: u8,
    /// 0 = Comp, otherwise the default number base in RUN-MAT.
    pub base: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { angle: Angle::Rad, disp: Disp::Norm1, cplx: Cplx::Real, math_io: true, frac_mixed: false, grid: false, axes: true, labels: false, coord: true, deriv: false, connect: true, simul: false, pay_begin: false, days360: false, contrast: 5, base: 0 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FKind { Y, R, Param, X, YGt, YLt, YGe, YLe, XGt, XLt, XGe, XLe }
impl FKind {
    pub const ALL: [FKind; 12] = [FKind::Y, FKind::R, FKind::Param, FKind::X, FKind::YGt, FKind::YLt, FKind::YGe, FKind::YLe, FKind::XGt, FKind::XLt, FKind::XGe, FKind::XLe];
    pub fn label(self) -> &'static str {
        match self { FKind::Y => "Y=", FKind::R => "r=", FKind::Param => "Param", FKind::X => "X=", FKind::YGt => "Y>", FKind::YLt => "Y<", FKind::YGe => "Y≥", FKind::YLe => "Y≤", FKind::XGt => "X>", FKind::XLt => "X<", FKind::XGe => "X≥", FKind::XLe => "X≤" }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Func { pub kind: FKind, pub a: Row, pub b: Row, pub on: bool, pub style: u8 }
impl Default for Func { fn default() -> Self { Func { kind: FKind::Y, a: Row::default(), b: Row::default(), on: true, style: 0 } } }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Win { pub xmin: f64, pub xmax: f64, pub xscl: f64, pub ymin: f64, pub ymax: f64, pub yscl: f64, pub tmin: f64, pub tmax: f64, pub tptch: f64 }
impl Default for Win { fn default() -> Self { Win { xmin: -6.3, xmax: 6.3, xscl: 1.0, ymin: -4.2, ymax: 4.2, yscl: 1.0, tmin: 0.0, tmax: 6.283185307179586, tptch: 0.06283185307179587 } } }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SGraph { pub on: bool, pub kind: u8, pub x: usize, pub y: usize, pub f: usize, pub mark: u8 }
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Note { pub name: String, pub lines: Vec<NoteLine> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NoteLine { pub calc: bool, pub row: Row, pub out: String }

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Ctx {
    pub model: Option<Model>,
    pub vars: Vec<C>,
    pub ans: Value,
    pub lists: Vec<Vec<C>>,
    pub list_names: Vec<String>,
    pub mats: Vec<Mat>,
    pub vcts: Vec<Mat>,
    pub strs: Vec<String>,
    pub set: Settings,
    pub funcs: Vec<Func>,
    pub win: Win,
    pub win_mem: Vec<Option<Win>>,
    pub stat: BTreeMap<String, f64>,
    pub rng: u64,
    pub history: Vec<(Row, Row)>,
    pub sgraph: Vec<SGraph>,
    pub table: (f64, f64, f64),
    pub rec: [Row; 3],
    pub rec_kind: u8,
    pub rec_init: [f64; 6],
    pub rec_range: (f64, f64),
    pub progs: BTreeMap<String, String>,
    pub pys: BTreeMap<String, String>,
    pub notes: Vec<Note>,
    pub sheet: BTreeMap<String, String>,
    pub graph3: Vec<Func>,
    pub win3: [f64; 6],
    pub forms: BTreeMap<String, Vec<f64>>,
    pub dyn_var: (u8, f64, f64, f64),
    pub solver_eq: Row,
    pub ode: Row,
    pub ode_ic: Vec<(f64, f64)>,
    pub cas_env: BTreeMap<String, String>,
    pub cas_hist: Vec<(Row, Row)>,
    #[serde(skip)] pub tmp: HashMap<&'static str, f64>,
    #[serde(skip)] pub depth: u32,
    #[serde(skip)] pub key: i32,
}
impl Default for Ctx {
    fn default() -> Self {
        let mut progs = BTreeMap::new();
        progs.insert("QUADRAT".into(), "\"A=\"?→A\n\"B=\"?→B\n\"C=\"?→C\nB²-4A×C→D\nIf D<0\nThen \"NO REAL ROOTS\"\nElse (⁻B+√(D))÷(2A)◢\n(⁻B-√(D))÷(2A)◢\nIfEnd".into());
        progs.insert("GUESS".into(), "RanInt#(1,100)→N\n0→T\nDo\n\"GUESS\"?→G\nT+1→T\nG<N⇒\"HIGHER\"\nG>N⇒\"LOWER\"\nLpWhile G≠N\n\"GOT IT! TRIES:\"\nT".into());
        let mut pys = BTreeMap::new();
        pys.insert("primes".into(), "n = int(input(\"Up to? \"))\nsieve = [True]*(n+1)\nfor i in range(2, n+1):\n  if sieve[i]:\n    print(i, end=\" \")\n    for j in range(i*i, n+1, i):\n      sieve[j] = False\n".into());
        pys.insert("spiral".into(), "from casioplot import *\nfrom math import *\nfor i in range(1200):\n  t = i/40\n  set_pixel(int(96+t*2.6*cos(t)), int(58+t*1.7*sin(t)), (200,40,80))\nshow_screen()\n".into());
        Ctx {
            model: None, vars: vec![C::default(); 28], ans: Value::N(C::default()), lists: vec![vec![]; 26], list_names: vec![String::new(); 26],
            mats: vec![Mat::default(); 26], vcts: vec![Mat::default(); 26], strs: vec![String::new(); 20], set: Settings::default(),
            funcs: vec![Func::default(); 20], win: Win::default(), win_mem: vec![None; 6], stat: BTreeMap::new(), rng: 0x9E3779B97F4A7C15, history: vec![],
            sgraph: (0..3).map(|i| SGraph { on: i == 0, kind: 0, x: 0, y: 1, f: 0, mark: i }).collect(),
            table: (1.0, 5.0, 1.0), rec: Default::default(), rec_kind: 1, rec_init: [1.0; 6], rec_range: (1.0, 10.0), progs, pys, notes: vec![], sheet: BTreeMap::new(),
            graph3: vec![Func::default(); 6], win3: [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], forms: BTreeMap::new(), dyn_var: (0, 1.0, 5.0, 1.0), solver_eq: Row::default(), ode: Row::default(), ode_ic: vec![(0.0, 1.0)], cas_env: BTreeMap::new(), cas_hist: vec![],
            tmp: HashMap::new(), depth: 0, key: 0,
        }
    }
}
impl Ctx {
    pub fn model(&self) -> Model { self.model.unwrap_or(Model::Mono) }
    pub fn rand(&mut self) -> f64 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn rand_norm(&mut self) -> f64 { let (u, v) = (1.0 - self.rand(), self.rand()); (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos() }
    /// Radians per angle unit.
    pub fn unit(&self) -> f64 { match self.set.angle { Angle::Deg => std::f64::consts::PI / 180.0, Angle::Rad => 1.0, Angle::Gra => std::f64::consts::PI / 200.0 } }
    pub fn reals(&self, l: usize) -> Vec<f64> { self.lists.get(l).map(|v| v.iter().map(|x| x.re).collect()).unwrap_or_default() }
}
