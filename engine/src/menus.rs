//! Function-key menu trees, laid out as in the fx-9860GIII command list.
pub enum A { Sub(&'static [M]), Ins(&'static str), Unit(&'static str) }
pub struct M { pub l: &'static str, pub a: A }
macro_rules! m { ($($l:literal => $a:expr),* $(,)?) => { &[$(M { l: $l, a: $a }),*] } }
use A::*;
pub const STATIC_DIST: &[M] = m!["NORM" => Sub(m!["Npd" => Ins("NormPD("), "Ncd" => Ins("NormCD("), "InvN" => Ins("InvNormCD(")]), "t" => Sub(m!["tpd" => Ins("tPD("), "tcd" => Ins("tCD("), "Invt" => Ins("InvTCD(")]), "CHI" => Sub(m!["Cpd" => Ins("ChiPD("), "Ccd" => Ins("ChiCD("), "InvC" => Ins("InvChiCD(")]), "F" => Sub(m!["Fpd" => Ins("FPD("), "Fcd" => Ins("FCD("), "InvF" => Ins("InvFCD(")]), "BINM" => Sub(m!["Bpd" => Ins("BinomialPD("), "Bcd" => Ins("BinomialCD("), "InvB" => Ins("InvBinomialCD(")]), "POISN" => Sub(m!["Ppd" => Ins("PoissonPD("), "Pcd" => Ins("PoissonCD("), "InvP" => Ins("InvPoissonCD(")]), "GEO" => Sub(m!["Gpd" => Ins("GeoPD("), "Gcd" => Ins("GeoCD("), "InvG" => Ins("InvGeoCD(")]), "H·GEO" => Sub(m!["Hpd" => Ins("HypergeoPD("), "Hcd" => Ins("HypergeoCD("), "InvH" => Ins("InvHyperGeoCD(")])];
pub const LIST: &[M] = m!["List" => Ins("List "), "L→M" => Ins("List→Mat("), "Dim" => Ins("Dim "), "Fill" => Ins("Fill("), "Seq" => Ins("Seq("), "Min" => Ins("Min("), "Max" => Ins("Max("), "Mean" => Ins("Mean("), "Med" => Ins("Median("), "Aug" => Ins("Augment("), "Sum" => Ins("Sum "), "Prod" => Ins("Prod "), "Cuml" => Ins("Cuml "), "%" => Ins("Percent "), "Δ" => Ins("ΔList ")];
pub const MATM: &[M] = m!["Mat" => Ins("Mat "), "M→L" => Ins("Mat→List("), "Det" => Ins("Det "), "Trn" => Ins("Trn "), "Aug" => Ins("Augment("), "Iden" => Ins("Identity "), "Dim" => Ins("Dim "), "Fill" => Ins("Fill("), "Ref" => Ins("Ref "), "Rref" => Ins("Rref "), "Vct" => Ins("Vct "), "DotP" => Ins("DotP("), "CrsP" => Ins("CrossP("), "Angle" => Ins("Angle("), "UntV" => Ins("UnitV "), "Norm" => Ins("Norm "), "Eigv" => Ins("Eigval ")];
pub const OPTN: &[M] = m![
    "LIST" => Sub(LIST), "MAT" => Sub(MATM),
    "CPLX" => Sub(m!["i" => Ins("i"), "Abs" => Ins("Abs "), "Arg" => Ins("Arg "), "Conj" => Ins("Conjg "), "ReP" => Ins("ReP "), "ImP" => Ins("ImP "), "∠" => Ins("∠")]),
    "CALC" => Sub(m!["Solve" => Ins("Solve("), "d/dx" => Ins("d/dx("), "d²dx²" => Ins("d²/dx²("), "∫dx" => Ins("∫("), "SolvN" => Ins("SolveN("), "FMin" => Ins("FMin("), "FMax" => Ins("FMax("), "Σ(" => Ins("Σ("), "Π(" => Ins("Π("), "logab" => Ins("logab("), "Int÷" => Ins("Int÷"), "Rmdr" => Ins("Rmdr")]),
    "STAT" => Sub(m!["x̂" => Ins("xˡ₁("), "DIST" => Sub(STATIC_DIST), "S·Dev" => Ins("StdDev("), "Var" => Ins("Variance("), "Mode" => Ins("Mode(")]),
    "CONV" => Sub(m!["LENG" => Unit("Length"), "AREA" => Unit("Area"), "VLUM" => Unit("Volume"), "TIME" => Unit("Time"), "TMPR" => Unit("Temp"), "VELO" => Unit("Velocity"), "MASS" => Unit("Mass"), "FORC" => Unit("Force"), "PRES" => Unit("Pressure"), "ENGY" => Unit("Energy"), "PWR" => Unit("Power")]),
    "HYP" => Sub(m!["sinh" => Ins("sinh "), "cosh" => Ins("cosh "), "tanh" => Ins("tanh "), "sinh⁻" => Ins("sinh⁻¹"), "cosh⁻" => Ins("cosh⁻¹"), "tanh⁻" => Ins("tanh⁻¹")]),
    "PROB" => Sub(m!["x!" => Ins("!"), "nPr" => Ins("nPr"), "nCr" => Ins("nCr"), "RAND" => Sub(m!["Ran#" => Ins("Ran#"), "Int" => Ins("RanInt#("), "Norm" => Ins("RanNorm#("), "Bin" => Ins("RanBin#("), "List" => Ins("RanList#("), "Samp" => Ins("RanSamp#(")]), "P(" => Ins("ProbP("), "Q(" => Ins("ProbQ("), "R(" => Ins("ProbR("), "t(" => Ins("Probt(")]),
    "NUM" => Sub(m!["Abs" => Ins("Abs "), "Int" => Ins("Int "), "Frac" => Ins("Frac "), "Rnd" => Ins("Rnd "), "Intg" => Ins("Intg "), "RndFi" => Ins("RndFix("), "GCD" => Ins("GCD("), "LCM" => Ins("LCM("), "MOD" => Ins("MOD("), "MOD·E" => Ins("MOD_Exp(")]),
    "ANGL" => Sub(m!["°" => Ins("°"), "r" => Ins("ʳ"), "g" => Ins("ᵍ"), "°'\"" => Ins("°"), "Pol(" => Ins("Pol("), "Rec(" => Ins("Rec(")]),
    "ESYM" => Sub(m!["m" => Ins("×10^(⁻3)"), "μ" => Ins("×10^(⁻6)"), "n" => Ins("×10^(⁻9)"), "p" => Ins("×10^(⁻12)"), "f" => Ins("×10^(⁻15)"), "k" => Ins("×10^(3)"), "M" => Ins("×10^(6)"), "G" => Ins("×10^(9)"), "T" => Ins("×10^(12)"), "P" => Ins("×10^(15)"), "E" => Ins("×10^(18)")]),
    "LOGIC" => Sub(m!["And" => Ins(" And "), "Or" => Ins(" Or "), "Not" => Ins("Not "), "Xor" => Ins(" Xor ")]),
    "TVM" => Sub(m!["SMPL" => Sub(m!["SI" => Ins("Smpl_SI("), "SFV" => Ins("Smpl_SFV(")]), "CMPD" => Sub(m!["n" => Ins("Cmpd_n("), "I%" => Ins("Cmpd_I%("), "PV" => Ins("Cmpd_PV("), "PMT" => Ins("Cmpd_PMT("), "FV" => Ins("Cmpd_FV(")]), "CASH" => Sub(m!["NPV" => Ins("Cash_NPV("), "IRR" => Ins("Cash_IRR("), "PBP" => Ins("Cash_PBP("), "NFV" => Ins("Cash_NFV(")]), "AMT" => Sub(m!["BAL" => Ins("Amt_BAL("), "INT" => Ins("Amt_INT("), "PRN" => Ins("Amt_PRN("), "ΣINT" => Ins("Amt_ΣINT("), "ΣPRN" => Ins("Amt_ΣPRN(")]), "CNVT" => Sub(m!["EFF" => Ins("Cnvt_EFF("), "APR" => Ins("Cnvt_APR(")]), "COST" => Sub(m!["Cost" => Ins("Cost("), "Sell" => Ins("Sell("), "Mrg" => Ins("Margin(")]), "DAYS" => Sub(m!["PRD" => Ins("Days_Prd(")]), "BOND" => Sub(m!["PRC" => Ins("Bond_PRC("), "YLD" => Ins("Bond_YLD(")])]),
];
pub const VARS: &[M] = m![
    "V-WIN" => Sub(m!["X" => Sub(m!["min" => Ins("Xmin"), "max" => Ins("Xmax"), "scal" => Ins("Xscl")]), "Y" => Sub(m!["min" => Ins("Ymin"), "max" => Ins("Ymax"), "scal" => Ins("Yscl")]), "T,θ" => Sub(m!["min" => Ins("Tmin"), "max" => Ins("Tmax"), "ptch" => Ins("Tptch")])]),
    "STAT" => Sub(m!["X" => Sub(m!["n" => Ins("n"), "x̄" => Ins("x̄"), "Σx" => Ins("Σx"), "Σx²" => Ins("Σx²"), "σx" => Ins("σx"), "sx" => Ins("sx"), "minX" => Ins("minX"), "maxX" => Ins("maxX")]), "Y" => Sub(m!["ȳ" => Ins("ȳ"), "Σy" => Ins("Σy"), "Σy²" => Ins("Σy²"), "Σxy" => Ins("Σxy"), "σy" => Ins("σy"), "sy" => Ins("sy"), "minY" => Ins("minY"), "maxY" => Ins("maxY")]), "GRPH" => Sub(m!["a" => Ins("Reg_a"), "b" => Ins("Reg_b"), "c" => Ins("Reg_c"), "d" => Ins("Reg_d"), "e" => Ins("Reg_e"), "r" => Ins("Reg_r"), "r²" => Ins("Reg_r²"), "MSe" => Ins("MSe"), "Q1" => Ins("Q₁"), "Med" => Ins("Med"), "Q3" => Ins("Q₃")])]),
    "GRPH" => Sub(m!["Y" => Ins("𝐘"), "r" => Ins("𝐫"), "Xt" => Ins("𝐗t"), "Yt" => Ins("𝐘t")]),
    "RECR" => Sub(m!["an" => Ins("aₙ"), "an+1" => Ins("aₙ₊₁"), "bn" => Ins("bₙ"), "bn+1" => Ins("bₙ₊₁"), "cn" => Ins("cₙ"), "cn+1" => Ins("cₙ₊₁"), "n" => Ins("𝑛")]),
    "Str" => Ins("Str "), "List" => Ins("List "), "Mat" => Ins("Mat "), "Vct" => Ins("Vct "),
];
pub const PRGM: &[M] = m![
    "COM" => Sub(m!["If" => Ins("If "), "Then" => Ins("Then "), "Else" => Ins("Else "), "I-End" => Ins("IfEnd"), "For" => Ins("For "), "To" => Ins(" To "), "Step" => Ins(" Step "), "Next" => Ins("Next"), "Whle" => Ins("While "), "WEnd" => Ins("WhileEnd"), "Do" => Ins("Do"), "Lp-W" => Ins("LpWhile ")]),
    "CTL" => Sub(m!["Prog" => Ins("Prog \""), "Rtrn" => Ins("Return"), "Brk" => Ins("Break"), "Stop" => Ins("Stop")]),
    "JUMP" => Sub(m!["Lbl" => Ins("Lbl "), "Goto" => Ins("Goto "), "⇒" => Ins("⇒"), "Isz" => Ins("Isz "), "Dsz" => Ins("Dsz "), "Menu" => Ins("Menu \"")]),
    "?" => Ins("?"), "◢" => Ins("◢"),
    "CLR" => Sub(m!["Text" => Ins("ClrText"), "Grph" => Ins("ClrGraph"), "List" => Ins("ClrList "), "Mat" => Ins("ClrMat "), "Vct" => Ins("ClrVct ")]),
    "DISP" => Sub(m!["Stat" => Ins("DrawStat"), "Grph" => Ins("DrawGraph"), "Tabl" => Ins("DispF-Tbl")]),
    "REL" => Sub(m!["=" => Ins("="), "≠" => Ins("≠"), ">" => Ins(">"), "<" => Ins("<"), "≥" => Ins("≥"), "≤" => Ins("≤")]),
    "I/O" => Sub(m!["Lcte" => Ins("Locate "), "Gtky" => Ins("Getkey")]), ":" => Ins(":"),
    "STR" => Sub(m!["Join" => Ins("StrJoin("), "Len" => Ins("StrLen("), "Cmp" => Ins("StrCmp("), "Src" => Ins("StrSrc("), "Left" => Ins("StrLeft("), "Right" => Ins("StrRight("), "Mid" => Ins("StrMid("), "E→S" => Ins("Exp→Str("), "Exp" => Ins("Exp("), "Upr" => Ins("StrUpr("), "Lwr" => Ins("StrLwr("), "Inv" => Ins("StrInv("), "Shift" => Ins("StrShift("), "Rot" => Ins("StrRotate(")]),
];
/// The program editor's F4(MENU).
pub const PMENU: &[M] = m![
    "STAT" => Sub(m!["1VAR" => Ins("1-Variable "), "2VAR" => Ins("2-Variable "), "X" => Ins("LinearReg(ax+b) "), "Med" => Ins("Med-MedLine "), "X^2" => Ins("QuadReg "), "X^3" => Ins("CubicReg "), "X^4" => Ins("QuartReg "), "Log" => Ins("LogReg "), "Exp" => Ins("ExpReg(a·e^bx) "), "ab^x" => Ins("ExpReg(a·b^x) "), "Pwr" => Ins("PowerReg "), "Sin" => Ins("SinReg "), "Lgst" => Ins("LogisticReg ")]),
    "MAT" => Sub(m!["Swap" => Ins("Swap "), "×Rw" => Ins("*Row "), "×Rw+" => Ins("*Row+ "), "Rw+" => Ins("Row+ ")]), "LIST" => Sub(m!["Srt-A" => Ins("SortA("), "Srt-D" => Ins("SortD(")]),
    "GRPH" => Sub(m!["On" => Ins("G_SelOn "), "Off" => Ins("G_SelOff "), "V-Win" => Ins("ViewWindow "), "Cls" => Ins("Cls"), "Y=" => Ins("Graph Y="), "Plot" => Ins("PlotOn "), "F-Lin" => Ins("F-Line "), "Crcl" => Ins("Circle "), "Vert" => Ins("Vertical "), "Hztl" => Ins("Horizontal "), "Text" => Ins("Text "), "Pxl" => Ins("PxlOn ")]),
    "SETUP" => Sub(m!["Deg" => Ins("Deg"), "Rad" => Ins("Rad"), "Gra" => Ins("Gra"), "Fix" => Ins("Fix "), "Sci" => Ins("Sci "), "Norm" => Ins("Norm "), "Axes" => Ins("AxesOn"), "NoAx" => Ins("AxesOff"), "Real" => Ins("Real"), "a+bi" => Ins("a+bi")]),
];
pub const MATH: &[M] = m!["MAT" => Sub(m!["2×2" => Ins("[[,][,]]"), "3×3" => Ins("[[,,][,,][,,]]"), "2×1" => Ins("[[][]]"), "3×1" => Ins("[[][][]]"), "1×2" => Ins("[[,]]"), "1×3" => Ins("[[,,]]"), "2×3" => Ins("[[,,][,,]]"), "3×4" => Ins("[[,,,][,,,][,,,]]"), "4×4" => Ins("[[,,,][,,,][,,,][,,,]]")]), "logab" => Ins("logab("), "Abs" => Ins("Abs "), "d/dx" => Ins("d/dx("), "d²dx²" => Ins("d²/dx²("), "∫dx" => Ins("∫("), "Σ(" => Ins("Σ("), "Π(" => Ins("Π(")];
macro_rules! c { ($($l:literal),*) => { &[$(M { l: $l, a: A::Ins(concat!($l, "(")) }),*] } }
/// ClassPad-style Action menu.
pub const ACTION: &[M] = m![
    "Trans" => Sub(c!["approx", "simplify", "expand", "factor", "rFactor", "factorOut", "combine", "collect", "tExpand", "tCollect", "expToTrig", "trigToExp", "toFrac", "propFrac", "toDMS"]),
    "Advan" => Sub(c!["solve", "dSolve", "taylor", "laplace", "invLaplace", "FFT", "IFFT"]),
    "Calc" => Sub(c!["diff", "impDiff", "∫", "lim", "Σ", "Π", "mod", "tanLine", "normal", "arcLen", "fMin", "fMax", "gcd", "lcm", "denominator", "numerator"]),
    "Cplx" => Sub(c!["arg", "conjg", "re", "im", "cExpand", "compToPol", "compToRect"]),
    "List" => Sub(c!["seq", "augment", "fill", "subList", "sortA", "sortD", "min", "max", "mean", "median", "stdDev", "variance", "dim", "sum", "prod", "cuml"]),
    "Matrx" => Sub(c!["trn", "det", "inv", "rref", "ident", "eigVl", "dotP", "crossP", "norm"]),
    "Equa" => Sub(c!["solve", "dSolve", "rewrite", "exchange", "eliminate", "getRight", "getLeft"]),
];
pub const SYMBOLS: &str = "+-×÷⁻=≠<>≤≥()[]{},.:;'\"?!@#$%&^_~|\\/*→⇒◢π√²³θ∠°abcdefghijklmnopqrstuvwxyz∫ΣΔσμλ";
