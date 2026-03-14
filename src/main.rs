fn main() {
    println!("=== Rust 借用和引用演示 ===\n");

    // 1. 不可变引用（不可变借用）
    let s1 = String::from("hello");
    let len = calculate_length(&s1); // & 表示借用，不获取所有权
    println!("'{}' 的长度是 {}", s1, len); // s1 仍然有效！

    // 2. 可变引用
    let mut s2 = String::from("hello");
    change(&mut s2); // 可变引用
    println!("修改后的字符串: {}", s2);

    // 3. 可变引用的限制（同一作用域只能有一个可变引用）
    let mut s3 = String::from("hello");
    let r1 = &mut s3;
    // let r2 = &mut s3; // 错误！不能同时存在两个可变引用
    println!("可变引用: {}", r1);

    // 4. 不可变引用和可变引用不能同时存在
    let mut s4 = String::from("hello");
    let r3 = &s4;
    let r4 = &s4;
    // let r5 = &mut s4; // 错误！有不可变引用时不能创建可变引用
    println!("多个不可变引用: {} 和 {}", r3, r4);

    // 5. 悬空引用（Rust 编译期就防止了）
    // 下面的代码无法编译：
    // let reference_to_nothing = dangle();

    println!("\n=== 总结 ===");
    println!("借用允许使用值但不获取所有权");
    println!("不可变引用 &T：可以同时有多个");
    println!("可变引用 &mut T：同一作用域只能有一个");
    println!("Rust 在编译期就完全消除了悬空引用！");
}

fn calculate_length(s: &String) -> usize {
    // s 是对 String 的引用，不拥有所有权
    s.len()
} // s 离开作用域，但不丢弃任何东西

fn change(s: &mut String) {
    s.push_str(", world");
}
