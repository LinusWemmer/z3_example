use z3::{Solver, SatResult, FuncDecl, Sort};
use z3::ast::{Int,forall_const, Bool};

mod generate_vc;
fn main() {
    example1();    

}

fn example1(){
    // example rule: b(?y) :- a(?x), ?y = ?x + 1
    // e.g. with annotation: requires ?x in {0,10}, ensures ?y in {1,11}
    // We want to generate the following verification condition:
    // \forall xy.(a(x) /\ y = x+1 /\ x /\ 0 < x < 10 ==> 1< y < 11)

    //generate predicates:
    let a = FuncDecl::new("a", &[&Sort::int()], &Sort::bool());
  
    //generate variables:
    let x = Int::fresh_const("x");
    let y = Int::fresh_const("y");

    // Generate Terms (here, only a(x) is needed, as b(y) occurs only in the head)
    let a_x : Bool = a.apply(&[&x]).as_bool().unwrap();

    //precondition:
    let sum = Int::add(&[&x, &Int::from_i64(1)]);
    let lhs = Bool::and(&[a_x, Int::gt(&x, 0), Int::lt(&x, 10), Int::eq(&y, &sum)]);
    //postcondition
    let rhs = Bool::and(&[Int::gt(&y, 1), Int::lt(&y, 11)]);
    
    let body = Bool::implies(&lhs, rhs);
    
    //the verification condition(vc)
    let to_verify = forall_const(&[&x,&y], &[], &body);
    let solver = Solver::new();

    // We check if there is a model such that the vc doesn't hold
    solver.assert(Bool::not(&to_verify));
    match solver.check(){
        SatResult::Unsat => println!("unsat, i.e. vc is valid"),
        SatResult::Sat => println!("sat, i.e. vc is wrong"),
        SatResult::Unknown => println!("unknown")
    }


}

    

