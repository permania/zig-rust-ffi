/// A wrapper for the FFI provided by `libadd`, written in Zig.
mod libadd {
    #[link(name = "add")]
    unsafe extern "C" {
        fn add(a: i32, b: i32) -> i32;
        fn say_hi();
    }

    pub fn safe_add(a: i32, b: i32) -> i32 {
        unsafe { add(a, b) }
    }

    pub fn safe_say_hi() {
        unsafe {
            say_hi();
        }
    }
}

fn main() {
    libadd::safe_say_hi();
    println!("6 + 8 = {}", libadd::safe_add(6, 8));
}
