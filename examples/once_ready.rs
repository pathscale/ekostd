#![no_std]
#![no_main]

use core::sync::atomic::{AtomicUsize, Ordering};
use eko::thread::{spawn, OnceLock};

#[global_allocator]
static ALLOCATOR: eko::heap::Malloc = eko::heap::Malloc;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    eko::eprintln!("{info}");
    eko::exit(101)
}

static VALUE: OnceLock<[usize; 2]> = OnceLock::new();
static ARRIVED: AtomicUsize = AtomicUsize::new(0);
static INITIALIZATIONS: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn main() -> i32 {
    assert!(VALUE.get().is_none());
    let threads = [1usize, 2, 3, 4].map(|rank| spawn(move || {
        ARRIVED.fetch_add(1, Ordering::AcqRel);
        while ARRIVED.load(Ordering::Acquire) < 4 {
            core::hint::spin_loop();
        }
        *VALUE.get_or_init(|| {
            INITIALIZATIONS.fetch_add(1, Ordering::Relaxed);
            [rank, rank * 17]
        })
    }).expect("spawn worker"));
    for thread in threads {
        let pair = thread.join().expect("join worker");
        assert_eq!(pair[1], pair[0] * 17);
        assert_eq!(VALUE.get(), Some(&pair));
    }
    assert_eq!(INITIALIZATIONS.load(Ordering::Relaxed), 1);
    assert_eq!(VALUE.get_or_init(|| panic!("initialized twice")), VALUE.get().unwrap());
    eko::println!("concurrent initialization and ready reads passed");
    0
}
