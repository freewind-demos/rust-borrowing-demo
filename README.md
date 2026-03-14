# Rust Borrowing Demo

## 简介

演示 Rust 借用和引用的概念。

## 基本原理

借用允许使用值但不获取所有权，避免了移动语义带来的不便。

### 引用类型

- `&T` - 不可变引用
- `&mut T` - 可变引用

### 借用规则

1. 任意数量的不可变引用
2. 只能有一个可变引用
3. 不可变和可变引用不能同时存在

## 启动和使用

```bash
cargo run
```

## 教程

### 不可变引用

```rust
let s1 = String::from("hello");
let len = calculate_length(&s1); // 借用
println!("'{}' 的长度是 {}", s1, len); // s1 仍然有效
```

### 可变引用

```rust
let mut s = String::from("hello");
change(&mut s);
println!("{}", s); // "hello, world"
```

### 借用规则示例

```rust
let mut s = String::from("hello");
let r1 = &mut s;
// let r2 = &mut s; // 错误！不能同时有多个可变引用
println!("{}", r1);
```
