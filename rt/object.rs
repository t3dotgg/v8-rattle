//! Objects that are built in place, and guards that destroy them.
//!
//! ```
//! let _scope = rt::scoped(HandleScope::new(isolate)); // HandleScope scope(isolate);    nothing names it again
//!
//! let mut lock = MutexGuard::new(mutex);              // MutexGuard lock(mutex);        something does
//! let _lock = rt::guard(&raw mut lock);
//!
//! let mut list = rt::room!(List);                     // List list(zone);               its constructor keeps its address
//! List::ctor(&raw mut list, zone);
//! let _list = rt::guard(&raw mut list);
//! ```
//! Rust drops the locals of a block at its end, at `return` and at `break`, the last one first, as C++ does.
//!
//! An object keeps its fields in registers as long as only code that is inlined gets its address. Its first value has to be a value of its type
//! then, and no `MaybeUninit`. For more than about 128 bytes, and for buffers, the stores of the zeros cost more than that is worth:
//!
//! ```
//! rt::large!(buffer, [i8; 1024]);                     // char buffer[1024]; `buffer` is a pointer to it
//! ```

use crate::zap;
use core::mem::MaybeUninit;

/// A `T` whose bytes are all zero.
// Rattle takes a constant zero apart into fields. A call of `core::mem::zeroed` for 9 to 16 bytes is a loop, and what `uninit` returns is copied.
#[macro_export]
macro_rules! zeroed {
    ($type:ty) => {
        const { unsafe { core::mem::zeroed::<$type>() } }
    };
}

/// Room for a local object that something fills through a pointer: zeros, since they cost nothing if the constructor is inlined, and since `uninit` is copied.
/// With the feature `zap` it is what shows that a field was forgotten.
#[cfg(not(any(feature = "zap", sanitizer)))]
#[macro_export]
macro_rules! room {
    ($type:ty) => {
        $crate::zeroed!($type)
    };
}
#[cfg(feature = "zap")]
#[macro_export]
macro_rules! room {
    ($type:ty) => {
        $crate::zap::blank::<$type>()
    };
}
/// MemorySanitizer knows what nobody has written yet.
#[cfg(sanitizer)]
#[macro_export]
macro_rules! room {
    ($type:ty) => {
        unsafe { core::mem::MaybeUninit::<$type>::uninit().assume_init() }
    };
}

/// Declares `$name`, a pointer to room for a large local object or for a buffer.
#[macro_export]
macro_rules! large {
    ($name:ident, $type:ty) => {
        let mut room = core::mem::MaybeUninit::<$type>::uninit();
        let $name: *mut $type = room.as_mut_ptr();
        #[allow(unused_unsafe)]
        unsafe { $crate::zap::blank_at($name) };
    };
}

/// Declares `$name`, room for a temporary, which may be made on some paths only: `T::ctor(name.live(), ..)`, and after that `name.p()`. It is destroyed
/// at the end of the block if it was made.
// The object and the flag are two locals, so that the flag vanishes when all is known about it.
#[macro_export]
macro_rules! temp {
    ($name:ident, $type:ty) => {
        let mut room = $crate::room!($type);
        let mut is_live = false;
        let $name = unsafe { $crate::Temp::<$type>::new(&raw mut room, &raw mut is_live) };
    };
}

/// `temp!` in a generic function, where no constant may depend on `$type`.
#[macro_export]
macro_rules! temp_of_any {
    ($name:ident, $type:ty) => {
        let mut room = $crate::zeroed::<$type>();
        let mut is_live = false;
        let $name = unsafe { $crate::Temp::<$type>::new(&raw mut room, &raw mut is_live) };
    };
}

/// `temp!` for more than about 128 bytes.
#[macro_export]
macro_rules! large_temp {
    ($name:ident, $type:ty) => {
        let mut room = core::mem::MaybeUninit::<$type>::uninit();
        let mut is_live = false;
        let $name = unsafe { $crate::Temp::<$type>::new(room.as_mut_ptr(), &raw mut is_live) };
    };
}

/// A variable whose address has to be a multiple of 16 and so on, by its own `alignas` and not by its type.
macro_rules! aligned {
    ($($name:ident $align:literal)*) => { $(
        #[repr(C, align($align))]
        #[derive(Clone, Copy)]
        pub struct $name<T>(pub T);
    )* };
}
aligned! { Align2 2 Align4 4 Align8 8 Align16 16 Align32 32 Align64 64 Align128 128 Align256 256 Align4096 4096 }

/// Room for a `T` where a macro can't be used. If its address goes to a call, it is copied once.
#[inline(always)]
pub fn uninit<T>() -> T {
    let mut room = MaybeUninit::<T>::uninit();
    unsafe {
        zap::blank_at(room.as_mut_ptr());
        room.assume_init()
    }
}

/// A `T` whose bytes are all zero.
#[inline(always)]
pub const fn zeroed<T>() -> T {
    unsafe { core::mem::zeroed() }
}

/// What has a destructor. Those of numbers and pointers do nothing, so that code for any type can call it.
pub trait Destroy {
    #[inline(always)]
    unsafe fn destroy(_this: *mut Self) {}
}

macro_rules! destroys_nothing {
    ($($name:ty)*) => { $(impl Destroy for $name {})* };
}
destroys_nothing! { bool i8 u8 i16 u16 i32 u32 i64 u64 isize usize i128 u128 f32 f64 }
impl<T> Destroy for *mut T {}
impl<T> Destroy for *const T {}

impl<T: Destroy, const N: usize> Destroy for [T; N] {
    #[inline]
    unsafe fn destroy(this: *mut Self) {
        destroy_array(this.cast::<T>(), N);
    }
}

/// Destroys what it points to when its scope ends.
pub struct Guard<T: Destroy>(*mut T);

#[inline(always)]
pub fn guard<T: Destroy>(object: *mut T) -> Guard<T> {
    Guard(object)
}

impl<T: Destroy> Guard<T> {
    /// Leaves the object as it is.
    #[inline(always)]
    pub fn forget(self) {
        core::mem::forget(self);
    }
}

impl<T: Destroy> Drop for Guard<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            T::destroy(self.0);
            zap::dead(self.0);
        }
    }
}

/// What `temp!` declares.
pub struct Temp<T: Destroy> {
    object: *mut T,
    is_live: *mut bool,
}

impl<T: Destroy> Temp<T> {
    #[inline(always)]
    pub unsafe fn new(object: *mut T, is_live: *mut bool) -> Self {
        Temp { object, is_live }
    }

    #[inline(always)]
    pub fn p(&self) -> *mut T {
        self.object
    }

    /// Says that the object is made now, and returns where.
    #[inline(always)]
    pub fn live(&self) -> *mut T {
        unsafe { *self.is_live = true };
        self.object
    }
}

impl<T: Destroy> Drop for Temp<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            if *self.is_live {
                T::destroy(self.object);
                zap::dead(self.object);
            }
        }
    }
}

/// An object that is destroyed when its scope ends, by itself: `let _scope = rt::scoped(HandleScope::new(isolate));` for one that nothing names
/// again, and `f(&rt::scoped(T::new(1)).0)` for a temporary, which Rust keeps to the end of the statement, as C++ does.
pub struct Scoped<T: Destroy>(pub T);

#[inline(always)]
pub fn scoped<T: Destroy>(object: T) -> Scoped<T> {
    Scoped(object)
}

impl<T: Destroy> Drop for Scoped<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            T::destroy(&raw mut self.0);
            zap::dead(&raw mut self.0);
        }
    }
}

impl<T: Destroy> Scoped<T> {
    /// The object goes elsewhere, and is destroyed there.
    #[inline(always)]
    pub fn take(self) -> T {
        unsafe {
            let object = core::ptr::read(&raw const self.0);
            core::mem::forget(self);
            object
        }
    }
}

/// Puts a new object at `at`, and gives its address: `new (at) T(..)`.
#[inline(always)]
pub unsafe fn new_at<T>(at: *mut T, object: T) -> *mut T {
    // `*at = object` would first drop what is there, and there may be nothing. A `drop` of `Option<fn()>` reads it.
    at.write(object);
    at
}

/// Destroys `count` objects, the last one first.
#[inline]
pub unsafe fn destroy_array<T: Destroy>(first: *mut T, count: usize) {
    let mut left = count;
    while left != 0 {
        left = left.wrapping_sub(1);
        T::destroy(first.add(left));
    }
}

/// Calls `construct` with the address of each of `count` objects, the first one first.
#[inline(always)]
pub unsafe fn construct_array<T, F: FnMut(*mut T)>(first: *mut T, count: usize, mut construct: F) {
    let mut i = 0usize;
    while i < count {
        construct(first.add(i));
        i = i.wrapping_add(1);
    }
}

/// How many bytes `new T[n]` puts before the array to keep `n`. It does if `T` has a destructor, or an `operator delete[]` that takes a size.
#[inline(always)]
pub const fn array_cookie<T>() -> usize {
    if align_of::<T>() > 8 { align_of::<T>() } else { 8 }
}

/// The bytes of `count` objects and `more` for what is in front of them. If there can't be so many, it is a number that no allocator has.
#[inline(always)]
pub const fn array_size<T>(count: usize, more: usize) -> usize {
    match count.checked_mul(size_of::<T>()) {
        Some(size) => match size.checked_add(more) {
            Some(size) => size,
            None => usize::MAX,
        },
        None => usize::MAX,
    }
}

/// Keeps `count` at the start of the room that `operator new[]` gave, and returns the address of the first object.
#[inline(always)]
pub unsafe fn start_array<T, R>(room: *mut R, count: usize) -> *mut T {
    let first = room.cast::<u8>().add(array_cookie::<T>());
    *first.sub(8).cast::<usize>() = count;
    first.cast::<T>()
}

/// How many objects there are in an array that `start_array` began.
#[inline(always)]
pub unsafe fn array_count<T>(first: *const T) -> usize {
    *first.cast::<usize>().sub(1)
}

/// The room of an array that `start_array` began, for `operator delete[]`.
#[inline(always)]
pub unsafe fn array_room<T>(first: *mut T) -> *mut crate::c_void {
    first.cast::<u8>().sub(array_cookie::<T>()).cast()
}
