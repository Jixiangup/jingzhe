//! 对宏的主要输入约束执行真实编译测试。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[test]
fn handler_and_callback_macros_compile_and_reject_invalid_inputs() {
    let tests = trybuild::TestCases::new();

    tests.pass("tests/ui/pass.rs");
    tests.pass("tests/ui/events.rs");
    tests.compile_fail("tests/ui/fail_*.rs");
}
