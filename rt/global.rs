//! Global variables.
//!
//! ```
//! static COUNTER: Global<i32> = Global::new(5);       // int counter = 5;
//! static TABLE: Global<[u8; 65536]> = Global::zeroed();
//! static NAMES: Const<[*const i8; 2]> = Const::new([c"a".as_ptr(), c"b".as_ptr()]);
//! static START: Late<Time> = Late::zeroed();          // const Time start = now();
//! *COUNTER.p() += 1;
//! *START.start() = now();
//! ```

use crate::{Made, MadeConst, made, made_const};
use core::cell::UnsafeCell;
use core::ops::Deref;

/// A variable that lives as long as the program. One whose bytes are all zero takes no room in the file.
#[repr(transparent)]
pub struct Global<T>(UnsafeCell<T>);

unsafe impl<T> Sync for Global<T> {}

impl<T> Global<T> {
    pub const fn new(value: T) -> Self {
        Global(UnsafeCell::new(value))
    }

    /// Also for what a constructor fills as the program starts.
    pub const fn zeroed() -> Self {
        Global(UnsafeCell::new(unsafe { core::mem::zeroed() }))
    }

    #[inline(always)]
    pub const fn p(&self) -> Made<T> {
        made(self.0.get())
    }
}

/// `COUNTS.start` reads a field. Nothing may write to the variable while the reference is there, so only a read that ends at once uses this.
impl<T> Deref for Global<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        unsafe { &*self.0.get() }
    }
}

/// What never changes, such as a table or a vtable. Nobody can write it: what has addresses in it becomes read-only once they are there (native/pointers.c), all else is in the
/// read-only part of the file.
// PERF: `(*TABLE.p())[i]` becomes the number if `i` is known after inlining and below 256, and has a test if it isn't known.
// `*(TABLE.p() as *const T).add(i)` has no test and is always a load.
#[repr(transparent)]
pub struct Const<T>(pub T);

unsafe impl<T> Sync for Const<T> {}

impl<T> Const<T> {
    pub const fn new(value: T) -> Self {
        Const(value)
    }

    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        made_const(&raw const self.0)
    }
}

/// A constant whose value isn't known before the program runs, or that has parts which may change.
#[repr(transparent)]
pub struct Late<T>(UnsafeCell<T>);

unsafe impl<T> Sync for Late<T> {}

impl<T> Late<T> {
    pub const fn new(value: T) -> Self {
        Late(UnsafeCell::new(value))
    }

    pub const fn zeroed() -> Self {
        Late(UnsafeCell::new(unsafe { core::mem::zeroed() }))
    }

    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        made_const(self.0.get())
    }

    /// Where the one that computes the value puts it.
    #[inline(always)]
    pub const fn start(&self) -> Made<T> {
        made(self.0.get())
    }
}

/// A constant with addresses where its type has bytes or integers: a union with a pointer in it, or a function's address as a number. A compiler
/// can't compute that, since only the loader knows addresses. So its value is written as words, each a number or a pointer.
///
/// ```
/// static ENTRY: ConstWords<Entry, 2> = ConstWords::new([bits(5), word(f as unsafe fn(i32))]);
/// ```
#[repr(C)]
pub struct ConstWords<T, const N: usize> {
    words: [*const (); N],
    _of: [T; 0],
}

unsafe impl<T, const N: usize> Sync for ConstWords<T, N> {}

impl<T, const N: usize> ConstWords<T, N> {
    pub const fn new(words: [*const (); N]) -> Self {
        assert!(size_of::<T>() == N * 8);
        ConstWords { words, _of: [] }
    }

    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        made_const((&raw const self.words).cast::<T>())
    }
}

/// The same for a variable.
#[repr(C)]
pub struct GlobalWords<T, const N: usize> {
    words: UnsafeCell<[*const (); N]>,
    _of: [T; 0],
}

unsafe impl<T, const N: usize> Sync for GlobalWords<T, N> {}

impl<T, const N: usize> GlobalWords<T, N> {
    pub const fn new(words: [*const (); N]) -> Self {
        assert!(size_of::<T>() == N * 8);
        GlobalWords { words: UnsafeCell::new(words), _of: [] }
    }

    #[inline(always)]
    pub const fn p(&self) -> Made<T> {
        made(self.words.get().cast::<T>())
    }
}

impl<T, const N: usize> Deref for GlobalWords<T, N> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        unsafe { &*self.words.get().cast::<T>() }
    }
}

/// A variable that its own `alignas` aligns, and not its type.
///
/// ```
/// static LINE: Aligned<Align64<()>, Global<[i8; 64]>> = Aligned::new(Global::zeroed());
/// ```
#[repr(C)]
pub struct Aligned<As, Place> {
    _as: [As; 0],
    place: Place,
}

unsafe impl<As, Place: Sync> Sync for Aligned<As, Place> {}

impl<As, Place> Aligned<As, Place> {
    pub const fn new(place: Place) -> Self {
        Aligned { _as: [], place }
    }
}

impl<As, T> Aligned<As, Global<T>> {
    #[inline(always)]
    pub const fn p(&self) -> Made<T> {
        self.place.p()
    }
}

impl<As, T> Deref for Aligned<As, Global<T>> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T {
        &self.place
    }
}

impl<As, T> Aligned<As, Const<T>> {
    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        self.place.p()
    }
}

impl<As, T> Aligned<As, Late<T>> {
    #[inline(always)]
    pub const fn p(&self) -> MadeConst<T> {
        self.place.p()
    }

    #[inline(always)]
    pub const fn start(&self) -> Made<T> {
        self.place.start()
    }
}

/// A word that is a number.
pub const fn bits(number: u64) -> *const () {
    number as usize as *const ()
}

/// A word that is the address of a function, as `fn_address` gives it.
pub const fn word<F: Copy>(function: F) -> *const () {
    unsafe { crate::plain::transmute::<F, *const ()>(function) }
}

/// An array that starts with these elements, and has `rest` in all others.
pub const fn filled<T: Copy, const N: usize, const M: usize>(first: [T; M], rest: T) -> [T; N] {
    let mut all = [rest; N];
    let mut i = 0usize;
    while i < M {
        all[i] = first[i];
        i += 1;
    }
    all
}
