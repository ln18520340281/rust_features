// ============================================================
//  Rust 核心特性全景演示
//  涵盖：所有权、借用、生命周期、枚举、模式匹配、
//        Trait、泛型、错误处理、迭代器、闭包、并发、宏
// ============================================================

use std::fmt;
use std::thread;
use std::sync::{Arc, Mutex};
use std::time::Duration;

// ==================== 1. 自定义宏 (Declarative Macro) ====================
// Rust 的宏不是字符串替换，而是语法层面的 AST 变换，这是 Rust 独有特色
macro_rules! section {
    ($title:expr) => {
        println!("\n{}", "=".repeat(60));
        println!("  >>> {}", $title);
        println!("{}", "=".repeat(60));
    };
}

// ==================== 2. 枚举 (Algebraic Data Type) ====================
// Rust 的枚举可以携带数据，这是函数式语言的代数数据类型，极强表达力
#[derive(Debug, Clone, PartialEq)]
enum TaskStatus {
    Pending,
    InProgress { since: String },          // 携带结构化数据
    Done { completed_at: String },
    Cancelled(String),                      // 元组风格携带数据
}

// 为枚举实现方法
impl TaskStatus {
    fn describe(&self) -> &str {
        // --- 模式匹配 (Pattern Matching) ---
        // 编译器强制穷尽所有分支，绝不会有遗漏的 case
        match self {
            TaskStatus::Pending => "⏳ 待处理",
            TaskStatus::InProgress { .. } => "🔄 进行中",
            TaskStatus::Done { .. } => "✅ 已完成",
            TaskStatus::Cancelled(reason) => {
                // 这里如果直接访问 reason 会报错吗？不会，因为 match 解构了它
                println!("    (取消原因: {})", reason);
                "❌ 已取消"
            }
        }
    }
}

// ==================== 3. Trait 定义 (类似接口但更强大) ====================
trait Printable {
    fn print(&self) -> String;
}

// 为外部类型实现自定义 Trait —— 孤儿规则确保安全
// 但这里是我们自己的类型，所以没问题
impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.describe())
    }
}

// ==================== 4. 带生命周期的结构体 ====================
// 生命周期 'a 表达了引用之间的存活关系，是 Rust 内存安全的核心机制
#[derive(Debug)]
struct Task<'a> {
    id: u32,
    title: &'a str,              // 引用字段，需要生命周期注解
    status: TaskStatus,
    tags: Vec<&'a str>,          // 多个引用共享同一生命周期
}

// 为结构体实现方法 (impl block)
impl<'a> Task<'a> {
    // 关联函数 (类似静态方法)
    fn new(id: u32, title: &'a str) -> Self {
        Task {
            id,
            title,
            status: TaskStatus::Pending,
            tags: Vec::new(),
        }
    }

    // 带所有权转移的方法 (消耗 self)
    fn with_tags(mut self, tags: Vec<&'a str>) -> Self {
        self.tags = tags;
        self
    }

    // 借用 &self (不可变借用)
    fn summary(&self) -> String {
        format!("#{} [{}] {} | 标签: {:?}", self.id, self.status, self.title, self.tags)
    }

    // 可变借用 &mut self
    fn start(&mut self, time: &str) {
        self.status = TaskStatus::InProgress {
            since: time.to_string(),
        };
    }
}

// ==================== 5. 泛型 + Trait Bound ====================
// 函数可以接受任何实现了特定 Trait 的类型
fn print_summary<T: fmt::Display>(item: &T, label: &str) {
    println!("  [{}] {}", label, item);
}

// where 子句写法（更可读）
fn debug_print<T, U>(a: &T, b: &U)
where
    T: fmt::Debug,
    U: fmt::Debug,
{
    println!("  Debug: {:?} | {:?}", a, b);
}

// ==================== 6. 自定义错误类型 ====================
#[derive(Debug)]
enum AppError {
    NotFound { id: u32 },
    InvalidStatus(String),
    Timeout,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::NotFound { id } => write!(f, "未找到任务 #{}", id),
            AppError::InvalidStatus(msg) => write!(f, "无效状态: {}", msg),
            AppError::Timeout => write!(f, "操作超时"),
        }
    }
}

// Result 类型别名
type AppResult<T> = Result<T, AppError>;

// ==================== 7. 演示所有权的函数 ====================
fn ownership_demo() {
    section!("所有权 (Ownership) —— Rust 最核心的特性");

    // 移动语义：s1 的所有权转移给 s2
    let s1 = String::from("hello");
    let s2 = s1;                    // s1 被移动，不再可用
    // println!("{}", s1);          // ❌ 编译错误！s1 已失效
    println!("  ✅ s2 拥有字符串: \"{}\" (s1 已移动，无法再访问)", s2);

    // 借用：不转移所有权
    let s3 = String::from("world");
    let len = calculate_length(&s3);  // 不可变借用
    println!("  ✅ \"{}\" 的长度是 {} (s3 仍可使用，只是借出)", s3, len);

    // 可变借用：同一时间只能有一个可变借用
    let mut s4 = String::from("rust");
    {
        let r1 = &mut s4;
        r1.push_str(" is awesome!");
        // let r2 = &mut s4;        // ❌ 编译错误！同时只能有一个可变借用
    } // r1 的借用在此结束
    println!("  ✅ s4 现在是: \"{}\"", s4);

    // Clone 而非移动
    let s5 = s4.clone();
    println!("  ✅ s5 clone 了 s4: \"{}\" (两者都可用)", s5);
}

// 展示借用
fn calculate_length(s: &String) -> usize {
    s.len()
}

// ==================== 8. 生命周期演示 ====================
fn lifetime_demo() {
    section!("生命周期 (Lifetime) —— 编译期保证引用安全");

    // 场景1：两个引用都有足够长的生命周期
    let string1 = String::from("长字符串");
    let string2 = String::from("短字符串");
    let result = longest(&string1, &string2);
    println!("  ✅ 较长的: \"{}\" (两者都在作用域内，没问题)", result);

    // 场景2：编译器阻止悬垂引用 —— 这就是生命周期的力量！
    let s1 = String::from("hello");
    let reference;
    {
        let s2 = String::from("world");
        // reference = longest(&s1, &s2);
        // ⬆ 如果取消注释，编译器报错：
        //    `` `s2` does not live long enough ``
        // 因为 longest 返回的引用生命周期 = min(s1生命周期, s2生命周期)
        // 即 s2 的生命周期，超出花括号就失效了
        reference = &s1; // 只借用 s1（生命周期更长），这没问题
        println!("    内部块中 s2 = \"{}\" 只在此作用域有效", s2);
    }
    // s2 已释放，但 reference 指向 s1，所以安全
    println!("  ✅ reference = \"{}\" 仍然有效 (指向 s1)", reference);

    // 场景3：生命周期省略规则 —— 大多数情况编译器自动推导
    let s3 = String::from("rustacean");
    let first = first_word(&s3);
    println!("  ✅ \"{}\" 的第一个词: \"{}\" (生命周期自动推导)", s3, first);
}

// 生命周期 'a 标注：返回引用的生命周期 = 两参数中较短的那个
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// 生命周期省略规则自动推导 —— 无需显式标注
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or(s)
}

// ==================== 9. 模式匹配深度演示 ====================
fn pattern_matching_demo() {
    section!("模式匹配 (Pattern Matching) —— 强大且穷尽");

    let status = TaskStatus::InProgress {
        since: "2026-07-21".to_string(),
    };

    // match 表达式 —— 编译器强制穷尽所有分支
    match &status {
        TaskStatus::Pending => println!("  还没开始"),
        TaskStatus::InProgress { since } => {
            // 解构并绑定变量
            println!("  从 {} 开始进行中", since);
        }
        TaskStatus::Done { completed_at } => println!("  于 {} 完成", completed_at),
        TaskStatus::Cancelled(reason) => println!("  取消: {}", reason),
    }

    // if let —— 只关心一种模式
    if let TaskStatus::InProgress { since } = &status {
        println!("  if let 解构: 开始于 {}", since);
    }

    // while let —— 循环匹配 (常用于迭代器)
    let mut stack = vec![1, 2, 3];
    print!("  while let 弹出: ");
    while let Some(top) = stack.pop() {
        print!("{} ", top);
    }
    println!();

    // matches! 宏 —— 返回 bool
    let is_active = matches!(&status, TaskStatus::InProgress { .. });
    println!("  matches! 宏判断进行中: {}", is_active);
}

// ==================== 10. 错误处理演示 ====================
fn error_handling_demo() {
    section!("错误处理 —— Result / Option / ? 运算符");

    // Option —— 代替 null
    let maybe_number: Option<i32> = Some(42);
    match maybe_number {
        Some(n) => println!("  ✅ 有值: {}", n),
        None => println!("  没有值"),
    }

    // Option 的链式处理
    let result = maybe_number
        .map(|n| n * 2)        // Some(84)
        .filter(|n| n > &50)   // Some(84)
        .unwrap_or(0);         // 解包或默认值
    println!("  ✅ 链式处理 Option: {}", result);

    // Result 的 ? 运算符 —— 错误传播
    match find_task(1) {
        Ok(task) => println!("  ✅ 找到任务: {}", task),
        Err(e) => println!("  ❌ 错误: {}", e),
    }

    match find_task(999) {
        Ok(task) => println!("  找到: {}", task),
        Err(e) => println!("  ❌ 错误: {}", e),
    }

    // unwrap_or_else —— 惰性求值
    let task = find_task(42).unwrap_or_else(|_| "默认任务".to_string());
    println!("  ✅ unwrap_or_else 返回: {}", task);
}

fn find_task(id: u32) -> AppResult<String> {
    if id == 1 {
        Ok("核心功能开发".to_string())
    } else {
        Err(AppError::NotFound { id })
    }
}

// ==================== 11. 迭代器与闭包演示 ====================
fn iterator_closure_demo() {
    section!("迭代器 & 闭包 —— 零成本抽象 + 函数式编程");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // 迭代器是惰性的，链式组合零开销
    let sum_of_squares: i32 = numbers
        .iter()                         // 借用迭代
        .filter(|&&x| x % 2 == 0)      // 闭包：只保留偶数
        .map(|&x| x * x)               // 闭包：平方
        .sum();                         // 消费迭代器

    println!("  ✅ 偶数的平方和: {}", sum_of_squares);

    // 闭包捕获环境变量
    let threshold = 5;
    let above_threshold: Vec<&i32> = numbers
        .iter()
        .filter(|&x| *x > threshold)    // 闭包捕获了 threshold
        .collect();
    println!("  ✅ 大于 {} 的数: {:?}", threshold, above_threshold);

    // 闭包的三种 Trait: FnOnce, FnMut, Fn
    let mut counter = 0;
    let mut increment = || {            // FnMut: 可变捕获
        counter += 1;
        counter
    };
    println!("  ✅ FnMut 闭包: {} {} {}", increment(), increment(), increment());

    // into_iter —— 消耗集合，转移所有权
    let owned: Vec<i32> = numbers
        .into_iter()                    // 获取所有权
        .map(|x| x * 10)
        .collect();
    println!("  ✅ into_iter 消耗后: {:?}", owned);
    // println!("{:?}", numbers);       // ❌ numbers 已被消耗
}

// ==================== 12. Trait 高级用法 ====================
trait Identifiable {
    fn id(&self) -> u32;
    fn name(&self) -> String;
}

// 为 Task 实现多个 Trait
impl<'a> Identifiable for Task<'a> {
    fn id(&self) -> u32 { self.id }
    fn name(&self) -> String { self.title.to_string() }
}

impl<'a> Printable for Task<'a> {
    fn print(&self) -> String {
        self.summary()
    }
}

// Trait 作为参数 —— impl Trait 语法糖
fn show_identity(item: &impl Identifiable) {
    println!("  [#{}] {}", item.id(), item.name());
}

// 返回 impl Trait —— 不暴露具体类型
fn create_default_task() -> impl Printable {
    Task::new(0, "默认任务")
        .with_tags(vec!["系统", "自动"])
}

// ==================== 13. 智能指针 ====================
fn smart_pointer_demo() {
    section!("智能指针 —— Box / Arc");

    // Box —— 堆上分配
    let boxed = Box::new(Task::new(100, "堆上的任务"));
    println!("  ✅ Box<Task>: {}", boxed.summary());

    // Arc —— 原子引用计数，线程间共享
    let shared = Arc::new(Task::new(200, "共享任务"));
    let shared2 = Arc::clone(&shared);   // 增加引用计数，不复制数据
    println!("  ✅ Arc 引用计数: {} (共享同一份数据)", Arc::strong_count(&shared));
    drop(shared2);
    println!("  ✅ drop 后引用计数: {}", Arc::strong_count(&shared));
}

// ==================== 14. 并发演示 ====================
fn concurrency_demo() {
    section!("并发 (Fearless Concurrency) —— 编译期防止数据竞争");

    // 线程 + 消息传递 (Channel 风格)
    let (tx, rx) = std::sync::mpsc::channel();

    let handle = thread::spawn(move || {
        // move 将 tx 所有权移入线程
        for i in 1..=3 {
            tx.send(format!("消息 #{}", i)).unwrap();
            thread::sleep(Duration::from_millis(50));
        }
    });

    // 主线程接收消息
    for received in rx {
        println!("  📨 收到: {}", received);
    }
    handle.join().unwrap();

    // Mutex + Arc 共享可变状态
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for i in 0..3 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
            println!("    线程 {} 将 counter 增加到 {}", i, *num);
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("  ✅ 最终 counter 值: {} (安全的多线程共享可变状态)", *counter.lock().unwrap());
}

// ==================== 15. 类型推导与表达式 ====================
fn type_inference_demo() {
    section!("类型推导 & 表达式导向 —— 代码简洁但类型安全");

    // Rust 几乎所有东西都是表达式
    let x = 42;                              // 类型推导为 i32
    let y = {
        let a = 10;
        let b = 20;
        a + b                                // 块表达式返回值（注意无分号）
    };
    println!("  ✅ x={}, y={} (y 来自块表达式)", x, y);

    // if 也是表达式
    let condition = true;
    let value = if condition { "是" } else { "否" };
    println!("  ✅ if 表达式: {}", value);

    // 各种集合的类型推导
    let vec = vec![1, 2, 3];                // Vec<i32>
    let map = std::collections::HashMap::from([
        ("key1", 100),
        ("key2", 200),
    ]);
    println!("  ✅ Vec: {:?}, HashMap: {:?}", vec, map);
}

// ==================== 16. 单元测试 (内置) ====================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, "测试");
        assert_eq!(task.status, TaskStatus::Pending);
    }

    #[test]
    fn test_pattern_match() {
        let status = TaskStatus::Done {
            completed_at: "today".into(),
        };
        assert!(matches!(status, TaskStatus::Done { .. }));
    }
}

// ==================== 主函数 ====================
fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║         🦀  Rust 核心特性全景演示  🦀                    ║");
    println!("╚══════════════════════════════════════════════════════════╝");

    // 1. 所有权
    ownership_demo();

    // 2. 生命周期
    lifetime_demo();

    // 3. 枚举 & 模式匹配
    pattern_matching_demo();

    // 4. 错误处理
    error_handling_demo();

    // 5. 迭代器 & 闭包
    iterator_closure_demo();

    // 6. Trait & 泛型
    section!("Trait & 泛型 —— 零成本抽象");
    let task = Task::new(1, "学习 Rust")
        .with_tags(vec!["编程", "系统"]);

    println!("  {}", task.summary());
    print_summary(&task.status, "任务状态");
    show_identity(&task);
    println!("  {}", create_default_task().print());
    debug_print(&42, &"hello");

    // 7. 智能指针
    smart_pointer_demo();

    // 8. 并发
    concurrency_demo();

    // 9. 类型推导
    type_inference_demo();

    // 10. 总结
    section!("总结：Rust 的独特优势");
    println!("  🔒 所有权系统 → 无 GC 的内存安全");
    println!("  🧵  fearless concurrency → 编译期消灭数据竞争");
    println!("  🎯 模式匹配 + 枚举 → 类型安全的穷尽处理");
    println!("  ⚡ 零成本抽象 → 高阶写法不掉性能");
    println!("  📦 Trait 系统 → 无继承的多态");
    println!("  🚫 无 null / 无异常 → Option & Result");
    println!("  🔍 生命周期 → 编译期保证引用有效性");
    println!("  🏭 宏系统 → 元编程能力");
    println!("\n  运行测试: cargo test");
}
