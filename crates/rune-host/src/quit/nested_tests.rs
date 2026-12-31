use super::nested::nested_loop;

#[test]
fn nested_loop_runs_closure_and_returns_when_not_quitting() {
    let mut ran = 0;
    nested_loop(|| {
        ran += 1;
        nested_loop(|| {
            ran += 1;
        });
    });
    assert_eq!(ran, 2);
}
