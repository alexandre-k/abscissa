use engine::ctx::*;
use engine::prog::Vm;
use engine::ui::Calc;

fn calc(m: Model) -> Calc { let mut c = Calc::new(None); c.c.model = Some(m); c.reset(); c }
fn press(c: &mut Calc, keys: &str) { for k in keys.split_whitespace() { c.key(k); c.tick(); c.render(); c.release(); } }

#[test]
fn every_app_survives_every_key() {
    let keys = "F1 F2 F3 F4 F5 F6 SHIFT ALPHA OPTN VARS MENU EXIT UP DOWN LEFT RIGHT X LOG LN SIN COS TAN FRAC SD LP RP COMMA STO 7 8 9 DEL AC 4 5 6 MUL DIV 1 2 3 ADD SUB 0 DOT EXP NEG EXE SQ POW";
    let all: Vec<&str> = keys.split(' ').collect();
    for m in Model::ALL {
        let n = engine::apps::apps(m).len();
        for app in 0..n {
            let mut seed = 0x1234_5678u64 + app as u64 * 7919 + m as u64;
            let mut c = calc(m);
            c.c.lists[0] = (0..12).map(|i| engine::num::r(i as f64)).collect();
            c.c.lists[1] = (0..12).map(|i| engine::num::r((i * i) as f64 + 1.0)).collect();
            c.c.funcs[0].a = engine::cell::Row::from_src("X²-2");
            c.c.funcs[1].a = engine::cell::Row::from_src("sin X");
            for round in 0..5000 {
                if c.stack.len() == 1 || round % 120 == 0 { c.stack.truncate(1); c.soft.clear(); c.msg = None; let s = (engine::apps::apps(m)[app].make)(&mut c.c); c.stack.push(s); }
                seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17;
                let k = all[(seed % all.len() as u64) as usize];
                if k == "MENU" && seed % 3 != 0 { continue; }
                if seed % 11 == 0 { c.event(engine::ui::K::Touch((seed >> 8) as i32 % 192, (seed >> 20) as i32 % 128)); }
                c.key(k); c.tick(); c.render(); c.release();
            }
            let s = c.save(); let back = Calc::new(Some(&s)); assert!(back.c.model.is_some()); assert_eq!((back.c.lists.iter().map(|l| l.len()).collect::<Vec<_>>(), back.c.notes.len(), back.c.history.len()), (c.c.lists.iter().map(|l| l.len()).collect(), c.c.notes.len(), c.c.history.len()));
        }
    }
}
#[test]
fn keyed_calculations() {
    let mut c = calc(Model::Mono);
    press(&mut c, "1 1 FRAC 2 RIGHT ADD 1 FRAC 3 EXE");
    assert_eq!(c.c.ans, engine::num::Value::N(engine::num::r(1.0 / 2.0 + 1.0 / 3.0)));
    assert_eq!(c.c.history[0].1.src(), "((5)÷(6))");
    press(&mut c, "SHIFT SQ 2 RIGHT ADD SHIFT SQ 8 EXE");
    assert_eq!(c.c.history[1].1.src(), "3(√(2))");
    press(&mut c, "SD"); assert_eq!(c.c.history[1].1.src(), "4.242640687");
    press(&mut c, "F4 F6 F1 X SQ RIGHT 0 RIGHT 3 RIGHT EXE"); // MATH menu, integral
    assert_eq!(c.c.history[2].1.src(), "9");
    let s = c.save(); assert!(Calc::new(Some(&s)).c.history.len() == 3);
}
#[test]
fn programs() {
    let mut c = Ctx::default();
    let mut run = |s: &str, i: &[&str]| Vm::new("T", s).batch(&mut c, i);
    assert_eq!(run("1→S\nFor 1→I To 5\nS×I→S\nNext\nS", &[]), ["120"]);
    assert_eq!(run("\"N\"?→N\nIf N>3\nThen \"BIG\"\nElse \"SMALL\"\nIfEnd", &["5"]), ["N?", "BIG"]);
    assert_eq!(run("\"N\"?→N\nIf N>3:Then \"BIG\":Else \"SMALL\":IfEnd", &["2"]), ["N?", "SMALL"]);
    assert_eq!(run("0→A\nLbl 1\nA+1→A\nA<4⇒Goto 1\nA", &[]), ["4"]);
    assert_eq!(run("10→A\nDo\nA-3→A\nLpWhile A>0\nA◢\nWhile A<3\nIsz A\nWhileEnd\nA", &[]), ["-2", "0"]);
    assert_eq!(run("3→A\nFor 1→I To 9\nIf I=A\nThen Break\nIfEnd\nNext\nI", &[]), ["3"]);
    assert_eq!(run("{3,1,2}→List 1\nSortA(List 1)\nList 1", &[]), ["{1,2,3}"]);
    assert_eq!(run("{1,2,3,4}→List 1\n{3,5,7,9}→List 2\nLinearReg(ax+b) List 1,List 2\nReg_a+Reg_b", &[]).last().unwrap(), "3");
    assert_eq!(run("Locate 3,2,\"HI\"\nLocate 6,2,42", &[]), ["", "HI 42"]);
    let q = Ctx::default().progs["QUADRAT"].clone();
    assert_eq!(run(&q, &["1", "⁻3", "2"]), ["A=?", "B=?", "C=?", "2", "1"]);
}
