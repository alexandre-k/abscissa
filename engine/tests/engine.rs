use engine::ctx::*;
use engine::format;
use engine::num::*;

fn calc(c: &mut Ctx, s: &str) -> String {
    match c.exec(s) { Ok(v) => format::value(&v, &c.set, c.unit()), Err(e) => format!("{e:?}") }
}
fn check(set: impl Fn(&mut Ctx), cases: &[(&str, &str)]) {
    let mut c = Ctx::default();
    set(&mut c);
    let bad: Vec<String> = cases.iter().filter_map(|(s, w)| { let g = calc(&mut c, s); if g != *w { Some(format!("{s} => {g}, want {w}")) } else { None } }).collect();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"));
}
#[test]
fn manual_priority_and_basics() {
    check(|_| {}, &[
        ("2+3×(log sin 2π²+6.8)", "22.07101691"), ("6÷2(1+2)", "1"), ("6÷2π", "0.9549296586"), ("4.12×6.4", "26.368"), ("14÷10×2.3", "3.22"),
        ("⁻2²", "-4"), ("e^ln 120", "120"), ("2^⁻3", "0.125"), ("0.1+0.2-0.3", "0"), ("5!", "120"), ("10nCr4", "210"), ("10nPr4", "5040"), ("3ˣ√8", "2"), ("³√⁻27", "-3"),
        ("1÷0", "Math"), ("2+", "Syntax"), ("123456789×1000", "1.23456789ᴇ11"), ("1÷300", "3.333333333ᴇ-3"), ("5→A", "5"), ("2AB", "0"), ("A²", "25"), ("logab(2,8)", "3"), ("Abs ⁻5", "5"), ("√(2)+√(8)", "4.242640687"),
        ("50[mile]▶[km]", "80.4672"), ("100[°C]▶[°F]", "212"), ("{175,162,180}[m²]▶[ha]", "{0.0175,0.0162,0.018}"), ("MOD(137,7)", "4"), ("MOD_Exp(5,3,3)", "2"), ("GCD(28,35)", "7"), ("LCM(9,15)", "45"),
        ("7Int÷2", "3"), ("7Rmdr2", "1"), ("Int ⁻3.5", "-3"), ("Intg ⁻3.5", "-4"), ("3And0", "0"), ("5>3", "1"),
    ]);
}
#[test]
fn trig_modes_and_calculus() {
    check(|c| c.set.angle = Angle::Deg, &[("sin 63°52°41°", "0.897859012"), ("cos 60", "0.5"), ("sin 180", "0"), ("tan 90", "Math"), ("2×sin 45×cos 65", "0.5976724775"), ("sin⁻¹0.5", "30"), ("Pol(3,4)", "{5,53.13010235}"), ("Rec(5,53.13010235)", "{3,4}"), ("(π÷3)ʳ", "60")]);
    check(|_| {}, &[("∫(2X²+3X+4,1,5)", "134.6666667"), ("d/dx(X^(3)+4X²+X-6,3)", "52"), ("d²/dx²(X^(3)+4X²+X-6,3)", "26"), ("Σ(K²-3K+5,K,2,6)", "55"), ("SolveN(X²=2)", "{-1.414213562,1.414213562}"), ("Solve(X²-2,1)", "1.414213562"), ("FMin(X²-4X+9,0,3)", "{2,5}"), ("FMax(⁻X²+2X+2,0,3)", "{1,3}"), ("Seq(X²,X,1,11,3)", "{1,16,49,100}"), ("∫(sin X,0,π)", "2")]);
}
#[test]
fn complex_matrix_list() {
    check(|c| c.set.cplx = Cplx::Rect, &[("(1+2i)+(2+3i)", "3+5i"), ("(2+i)×(2-i)", "5"), ("√(3+i)", "1.755317302+0.2848487846i"), ("Abs (3+4i)", "5"), ("Conjg (2+4i)", "2-4i"), ("i²", "-1"), ("√(⁻4)", "2i")]);
    check(|_| {}, &[("√(⁻4)", "NonReal"), ("[[1,1][2,1]]→Mat A", "[2×2]"), ("[[2,3][2,1]]→Mat B", "[2×2]"), ("Det Mat A", "-1"), ("(Mat A×Mat B)→Mat C", "[2×2]"), ("Mat C[2,1]", "6"), ("Mat A⁻¹→Mat D", "[2×2]"), ("Mat D[1,2]", "1"),
        ("{1,2,3}→List 1", "{1,2,3}"), ("List 1²", "{1,4,9}"), ("Sum List 1", "6"), ("Cuml List 1", "{1,3,6}"), ("Mean(List 1)", "2"), ("List 1[2]", "2"), ("9→List 1[4]", "9"), ("Dim List 1", "4"), ("ΔList List 1", "{1,1,6}"), ("DotP([[1,2,3]],[[4,5,6]])", "32"), ("Norm [[1,3]]", "3.16227766"), ("StrLen(\"ABCDE\")", "5"), ("StrMid(\"ABCDEFG\",2,3)", "BCD"),
        ("\"X²+1\"→𝐘1", "X²+1"), ("𝐘1(3)", "10")]);
}
#[test]
fn distributions_finance() {
    check(|_| {}, &[("NormCD(⁻1.96,1.96)", "0.9500042097"), ("InvNormCD(0.975)", "1.959963985"), ("tCD(⁻2,2,18)", "0.9391785343"), ("ChiCD(0,3.84,1)", "0.9499564788"), ("FCD(0,3,2,20)", "0.9274618497"), ("BinomialPD(2,5,0.5)", "0.3125"), ("BinomialCD(2,5,0.5)", "0.5"), ("PoissonPD(2,3)", "0.2240418077"), ("GeoCD(3,0.5)", "0.875"), ("HypergeoPD(1,5,10,20)", "0.1354489164"), ("InvBinomialCD(0.6,5,0.5)", "3"),
        ("Cnvt_EFF(12,5)", "5.116189788"), ("Days_Prd(1,1,2020,12,31,2020)", "365"), ("Cmpd_PMT(360,6,200000,0,12,12)", "-1199.10105"), ("Cash_IRR({⁻100,60,60})", "13.06623863")]);
    use engine::finance::*;
    let t = Tvm { n: 48.0, i: 4.0, pv: -1000.0, pmt: -300.0, fv: 0.0, py: 12.0, cy: 12.0, begin: false };
    let fv = t.solve_fv();
    let u = Tvm { fv, i: 0.0, ..t };
    assert!((u.solve_i().unwrap() - 4.0).abs() < 1e-8);
    assert!((Tvm { n: 0.0, ..Tvm { fv, ..t } }.solve_n().unwrap() - 48.0).abs() < 1e-8);
    for d in [1i64, 700000, 738000, 738156] { let (y, m, k) = date_of(d); assert_eq!(day_num(y, m, k).unwrap(), d); }
}
#[test]
fn statistics() {
    use engine::stats::*;
    let g = |o: &Out, k: &str| o.iter().find(|p| p.0 == k).unwrap().1;
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{a} vs {b}");
    let o = one_var(&[55., 54., 51., 55., 53., 53., 54., 52.], None).unwrap();
    near(g(&o, "sx").powi(2), 1.982142857); near(g(&o, "x̄"), 53.375); near(g(&o, "Q₁"), 52.5); near(g(&o, "Q₃"), 54.5);
    let (x, y) = ([0.5, 1.2, 2.4, 4.0, 5.2], [-2.1, 0.3, 1.5, 2.0, 2.4]);
    let (k, o) = regress(Reg::Linear, &x, &y, None).unwrap(); near(k[0], 0.8260984648); near(g(&o, "r").powi(2), g(&o, "r²"));
    let xs: Vec<f64> = (0..12).map(|i| i as f64).collect();
    for (r, k) in [(Reg::Quad, vec![2., -3., 1.]), (Reg::Quart, vec![0.5, -1., 2., 3., -4.]), (Reg::ExpE, vec![2., 0.3]), (Reg::ExpAB, vec![2., 1.4]), (Reg::Sin, vec![3., 0.7, 0.4, 2.]), (Reg::Logistic, vec![9., 0.8, 50.])] {
        let ys: Vec<f64> = xs.iter().map(|x| r.at(&k, *x)).collect();
        let (f, _) = regress(r, &xs, &ys, None).unwrap();
        for x in [0.5, 4.3, 9.9] { near(r.at(&f, x), r.at(&k, x)); }
    }
    let o = z1(Tail::Ne, 0.0, 3.0, 24.5, 48.0); near(g(&o, "z"), 56.58032874);
    let o = t1(Tail::Ne, 11.3, 11.52, 0.61, 20.0); near(g(&o, "p"), 0.1232522409);
}
#[test]
fn equations() {
    use engine::equa::*;
    let p = |v: &[f64]| poly_roots(&v.iter().map(|x| r(*x)).collect::<Vec<_>>()).unwrap();
    let re = |v: Vec<C>| v.iter().map(|z| z.re).collect::<Vec<_>>();
    assert_eq!(re(p(&[1., -2., -1., 2.])), [2., 1., -1.]);
    assert_eq!(p(&[1., 3., 3., 1.]), vec![r(-1.); 3]);
    let z = p(&[1., 2., 3., 2.]); assert_eq!(z[0], r(-1.)); assert!((z[1].im - 1.322875656).abs() < 1e-8);
    assert_eq!(re(p(&[1., -21., 175., -735., 1624., -1764., 720.])), [6., 5., 4., 3., 2., 1.]);
}
#[test]
fn exact_forms() {
    use engine::cell::Row;
    let c = Ctx::default();
    let e = |x: f64| format::exact(x, false).map(|r: Row| r.src().replace("((", "(")).unwrap_or("-".into());
    assert_eq!(e(0.5), "(1)÷(2))"); assert_eq!(e(3.0 * 2f64.sqrt()), "3(√(2))"); assert_eq!(e(6.0 - 4.0 * 5f64.sqrt()), "6-4(√(5))"); assert_eq!(e(156.0 * std::f64::consts::PI), "156π"); assert_eq!(e(2f64.ln()), "-"); assert_eq!(e(3f64.log10() + 2f64.sqrt()), "-"); assert_eq!(e(35.32566285), "-");
    let _ = c;
}
#[test]
fn cas_manual_examples() {
    use engine::cas::*;
    let mut env = Default::default();
    let mut bad = vec![];
    for (s, w) in [
        ("simplify((15√(3)+26)^(1/3))", "√(3)+2"), ("expand((x+2)²)", "x^2+4x+4"), ("factor(x²-4x+4)", "(x-2)^2"), ("rFactor(x²-3)", "(x-√(3))(x+√(3))"), ("factorOut(ax²+bx+c,a)", ""), ("combine((x+1)/(x+2)+x(x+3))", "(x^3+5x^2+7x+1)/(x+2)"),
        ("tExpand(sin(a+b))", "cos(a)*sin(b)+cos(b)*sin(a)"), ("tCollect(cos(a)×cos(b))", ""), ("toFrac(5.28)", "132/25"), ("diff(x^6)", "6x^5"), ("∫(x)", "x^2/2"), ("lim(e^(-x),x,∞)", "0"), ("Σ(x²,x,1,10)", "385"), ("Π(x²,x,1,5)", "14400"),
        ("tanLine(x³,x,2)", "12x-16"), ("normal(x³,x,2)", "-x/12+49/6"), ("fMin(x²-1)", "{MinValue=-1,{x=0}}"), ("fMax(-x²+1)", "{MaxValue=1,{x=0}}"), ("gcd(x+1,x²-3x-4)", "x+1"), ("lcm(x²-1,x²+2x-3)", ""), ("denominator((y-2)/(x+1))", "x+1"),
        ("solve(ax+b=0,x)", "{x=-b/a}"), ("solve({3x+4y=5,2x-3y=-8},{x,y})", "{x=-1,y=2}"), ("dSolve(y'=x,x,y,x=0,y=1)", "y=x^2/2+1"), ("rewrite(x+3=5x-x²)", "x^2-4x+3=0"), ("exchange(3>5x-2y)", "5x-2y<3"), ("eliminate(y=2x+3,x,2x+3y=5)", "4y-3=5"),
        ("solve(x²+5x+6=0)", "{x=-3,x=-2}"), ("solve(x²-2=0)", "{x=-√(2),x=√(2)}"), ("solve(x²>1)", "{x<-1,1<x}"), ("solve(e^x=5)", "{x=ln(5)}"), ("diff(sin(x)×x²)", ""), ("∫(x×e^x)", ""), ("∫(1/(x²+1))", "tan⁻¹(x)"), ("∫(sin(x),x,0,π)", "2"), ("∫(e^(-x²),x,-∞,∞)", ""), ("∫(1/(x²-1))", ""),
        ("lim(sin(x)/x,x,0)", "1"), ("lim((1+1/x)^x,x,∞)", "e"), ("lim(x×ln(x),x,0,1)", "0"), ("lim(x²×e^(-x),x,∞)", "0"), ("lim(1/x,x,0,1)", "∞"), ("taylor(sin(x),x,5)", "x^5/120-x^3/6+x"), ("simplify(sin(x)²+cos(x)²)", "1"), ("sin(π/3)", "√(3)/2"), ("√(8)+√(2)", "3√(2)"), ("factor(x²-y²)", ""), ("factor(x^4+4)", "(x^2-2x+2)(x^2+2x+2)"), ("factor(12)", "2^2*3"),
        ("laplace(sin(3t),t,s)", "3/(s^2+9)"), ("invLaplace(1/(s²+4),s,t)", "sin(2t)/2"), ("det([[a,b][c,d]])", ""), ("inv([[1,2][3,4]])", "[[-2,1][3/2,-1/2]]"), ("dSolve(y''+y=0,x,y)", "y=const(1)*cos(x)+const(2)*sin(x)"), ("conjg(1+i)", "1-i"), ("1/(1+√(2))", ""), ("simplify(1/(1+√(2)))", "√(2)-1"), ("impDiff(x²+y²=1,x,y)", "y'=-x/y"), ("Σ(k²,k,1,n)", ""), ("∫(ln(x))", ""), ("∫(x²×sin(x))", ""), ("propFrac(1.2)", "1+1/5"), ("∫(√(1-x²),x,0,1)", "π/4"), ("solve(sin(x)=1/2,x)", ""), ("x²→a", "x^2"), ("a+1", "x^2+1"), ("x²+1|x=3", "10"),
    ] { let g = match run(s, &mut env, false) { Ok(e) => show(&e), Err(e) => format!("ERR {e:?}") }; if w.is_empty() || g != w { bad.push(format!("{}{s} => {g}   [{w}]", if w.is_empty() { "  ? " } else { "BAD " })); } }
    println!("{}", bad.join("\n"));
    assert!(!bad.iter().any(|b| b.starts_with("BAD") || b.contains("ERR")));
}
