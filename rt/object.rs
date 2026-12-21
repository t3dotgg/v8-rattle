//! Objects that are built in place, and guards that destroy them.
//!
//! ```
//! let _scope = rt::scoped(HandleScope::new(isolate)); // HandleScope scope(isolate);    nothing names it again
//!
//! let mut lock = MutexGuard::new(mutex);              // MutexGuard lock(mutex);        something does
//! let _lock = rt::guard(&raw mut lock);
//! rt::scoped!(lock = MutexGuard::new(mutex));         //                                the same in one line
//!
//! rt::local!(list, List);                             // List list(zone);               its constructor keeps its address
//! List::ctor(list, zone);                             //                                `list` is a pointer to it
//! let _list = rt::guard(list);
//! rt::object!(list = List::ctor(zone));               //                                the same in one line
//! ```
//! Rust drops the locals of a block at its end, at `return` and at `break`, the last one first, as C++ does.
//!
//! An object keeps its fields in registers as long as only code that is inlined gets its address, and if its first value is a value of its type, such as
//! `T::new(..)` or `rt::room!(T)`. One that a `ctor` makes, or a function that isn't inlined, is in memory whatever comes after that. So it is a `local!`:
//! no zeros are stored that nobody reads. The same for buffers, and for more than about 128 bytes.

use crate::{Made, made, zap};
use core::mem::MaybeUninit;

/// A `T` whose bytes are all zero.
// Rattle takes a constant zero apart into fields. A call of `core::mem::zeroed` for 9 to 16 bytes is a loop, and what `uninit` returns is copied.
#[macro_export]
macro_rules! zeroed {
    ($type:ty) => {
        const { unsafe { core::mem::zeroed::<$type>() } }
    };
}

/// A part of an object with room for a `T` that somebody builds there later. In C++ it is `alignas(T) char storage[sizeof(T)]`, and only casts lead to what is in it.
// No `MaybeUninit`: Rattle takes none with zeros in it as a constant. Our types have no `Drop`, so nobody looks at what isn't there yet.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Room<T>(T);

/// Where a field starts. Outside of a `const`, Rattle adds up `core::mem::offset_of!` each time that it runs.
#[macro_export]
macro_rules! offset_of {
    ($($what:tt)*) => {
        const { core::mem::offset_of!($($what)*) }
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

/// Declares `$name`, a pointer to room for a local object or a buffer: `rt::local!(buffer, [i8; 1024]);`. With a call, that one builds the object:
/// `rt::local!(m = Matcher::ctor(node));`, `rt::local!(Matcher, m = match_node(node));`. With `mut` it is no pointer but a variable, for what is small:
/// `rt::local!(FlatContent, mut content = String::get_flat_content(text, no_gc));`.
#[macro_export]
macro_rules! local {
    ($name:ident, $type:ty) => {
        let mut rt_room = core::mem::MaybeUninit::<$type>::uninit();
        #[allow(unused_unsafe)]
        unsafe { $crate::zap::blank_at(rt_room.as_mut_ptr()) };
        let $name = $crate::made(rt_room.as_mut_ptr());
    };
    // The type is what stands before the last name of the path. `@type` in place of `@path` would look to Rattle like a macro that may write an item: each
    // block that calls it would be expanded early and get its number after all others, so that profiles lose its functions (tools/profile/names.py).
    ($name:ident = $($call:tt)*) => { $crate::local!(@path [$name] [] $($call)*); };
    (mut $name:ident = $($call:tt)*) => { $crate::local!(@path [mut $name] [] $($call)*); };
    (@path $name:tt [$($type:tt)*] :: $f:ident ($($arg:tt)*)) => { $crate::local!(@call $name [$($type)*] [$($type)* :: $f] ($($arg)*)); };
    // Eight at once: a type can have more words than a macro may have rounds.
    (@path $name:tt [$($type:tt)*] $a:tt $b:tt $c:tt $d:tt $e:tt $g:tt $h:tt $i:tt $x:tt $y:tt $z:tt $($rest:tt)*) => {
        $crate::local!(@path $name [$($type)* $a $b $c $d $e $g $h $i] $x $y $z $($rest)*);
    };
    (@path $name:tt [$($type:tt)*] $next:tt $($rest:tt)*) => { $crate::local!(@path $name [$($type)* $next] $($rest)*); };
    (@call [$name:ident] [$($type:tt)*] [$($f:tt)*] ($($arg:tt)*)) => {
        $crate::local!($name, $($type)*);
        $($f)*($crate::to_fill!($name), $($arg)*);
    };
    (@call [mut $name:ident] [$($type:tt)*] [$($f:tt)*] ($($arg:tt)*)) => {
        let mut $name = $crate::room::<$($type)*>();
        $($f)*($crate::to_fill!(mut $name), $($arg)*);
    };
    (@call $name:tt [$($type:tt)*] [$($f:tt)*] $a:tt $b:tt $c:tt $d:tt $e:tt $g:tt $h:tt $i:tt $x:tt $($rest:tt)*) => {
        $crate::local!(@call $name [$($type)*] [$($f)* $a $b $c $d $e $g $h $i] $x $($rest)*);
    };
    (@call $name:tt [$($type:tt)*] [$($f:tt)*] $next:tt $($rest:tt)*) => { $crate::local!(@call $name [$($type)*] [$($f)* $next] $($rest)*); };
    ($type:ty, $name:ident = $($call:tt)*) => { $crate::local!(@call [$name] [$type] [] $($call)*); };
    ($type:ty, mut $name:ident = $($call:tt)*) => { $crate::local!(@call [mut $name] [$type] [] $($call)*); };
    // One that says the place itself, since it isn't the first argument: `rt::local!(List, all => Mapper::map_all(self, all, ids));`
    ($type:ty, $name:ident => $($call:tt)*) => {
        $crate::local!($name, $type);
        $($call)*;
    };
    ($type:ty, mut $name:ident => $($call:tt)*) => {
        let mut $name = $crate::room::<$type>();
        $($call)*;
    };
}

/// The place that `local!` gives to a call. A constructor takes a `&self`, all others a `Ptr`. With the feature `raw_pointers` it is the same for both.
#[cfg(feature = "raw_pointers")]
#[macro_export]
macro_rules! to_fill {
    ($name:ident) => {
        $name
    };
    (mut $name:ident) => {
        &raw mut $name
    };
}
#[cfg(not(feature = "raw_pointers"))]
#[macro_export]
macro_rules! to_fill {
    ($name:ident) => {
        $crate::to_fill($name)
    };
    (mut $name:ident) => {
        $crate::to_fill($crate::made(&raw mut $name))
    };
}

/// Declares `list`, a pointer to an object that a call builds in its place, and destroys the object at the end of the block:
///
/// ```
/// rt::object!(list = List::ctor(zone));       // List list(zone);
/// rt::object!(List, list = squares(5));       // List list = Squares(5);
/// rt::object!(Scope, mut scope = suspend());  // Scope scope = Suspend();   small, so it is a variable
/// ```
/// The function gets the object's address before its other arguments, and the object may keep it. `rt::local!` is the same for an object that nothing has to
/// destroy.
#[macro_export]
macro_rules! object {
    ($name:ident = $($call:tt)*) => {
        $crate::local!($name = $($call)*);
        let _guard = $crate::guard($name);
    };
    (mut $name:ident = $($call:tt)*) => {
        $crate::local!(mut $name = $($call)*);
        let _guard = $crate::guard(&raw mut $name);
    };
    ($type:ty, $name:ident = $($call:tt)*) => {
        $crate::local!($type, $name = $($call)*);
        let _guard = $crate::guard($name);
    };
    ($type:ty, mut $name:ident = $($call:tt)*) => {
        $crate::local!($type, mut $name = $($call)*);
        let _guard = $crate::guard(&raw mut $name);
    };
    ($type:ty, $name:ident => $($call:tt)*) => {
        $crate::local!($type, $name => $($call)*);
        let _guard = $crate::guard($name);
    };
    ($type:ty, mut $name:ident => $($call:tt)*) => {
        $crate::local!($type, mut $name => $($call)*);
        let _guard = $crate::guard(&raw mut $name);
    };
}

/// Declares `lock` with a value, and destroys it at the end of the block: `rt::scoped!(lock = MutexGuard::new(mutex));`
#[macro_export]
macro_rules! scoped {
    ($name:ident = $value:expr) => {
        let mut $name = $value;
        let _guard = $crate::guard(&raw mut $name);
    };
    ($type:ty, $name:ident = $value:expr) => {
        let mut $name: $type = $value;
        let _guard = $crate::guard(&raw mut $name);
    };
}

/// Declares `$name`, room for a temporary, which may be made on some paths only: `T::ctor(name.live(), ..)`, and after that `name.p()`. It is destroyed
/// at the end of the block if it was made.
// The object and the flag are two locals, so that the flag vanishes when all is known about it. No local may have the name of a static of the program.
#[macro_export]
macro_rules! temp {
    ($name:ident, $type:ty) => {
        let mut rt_room = core::mem::MaybeUninit::<$type>::uninit();
        #[allow(unused_unsafe)]
        unsafe { $crate::zap::blank_at(rt_room.as_mut_ptr()) };
        let mut rt_is_live = false;
        let $name = unsafe { $crate::Temp::<$type>::new(rt_room.as_mut_ptr(), &raw mut rt_is_live) };
        let _guard = $crate::TempGuard($name);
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
    unsafe {
        // `core::mem::zeroed` writes 9 to 16 bytes by a loop.
        if size_of::<T>() > 8 && size_of::<T>() <= 16 {
            return core::mem::transmute_copy(&[0u64; 2]);
        }
        core::mem::zeroed()
    }
}

/// `room!` in a generic function, where no constant may depend on `T`.
#[inline(always)]
pub fn room<T>() -> T {
    #[cfg(feature = "zap")]
    return zap::blank();
    #[cfg(not(any(feature = "zap", sanitizer)))]
    return zeroed();
    #[cfg(all(sanitizer, not(feature = "zap")))]
    unsafe { core::mem::MaybeUninit::uninit().assume_init() }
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
// Its methods ask nothing of `T`: in a function with `where Vector<T>: Destroy`, Rattle calls no method that wants `Vector<i32>: Destroy`.
pub struct Temp<T> {
    object: *mut T,
    is_live: *mut bool,
}

impl<T> Clone for Temp<T> {
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Temp<T> {}

impl<T> Temp<T> {
    #[inline(always)]
    pub unsafe fn new(object: *mut T, is_live: *mut bool) -> Self {
        Temp { object, is_live }
    }

    #[inline(always)]
    pub fn p(&self) -> Made<T> {
        made(self.object)
    }

    /// Says that the object is made now, and returns where.
    #[inline(always)]
    pub fn live(&self) -> Made<T> {
        unsafe { *self.is_live = true };
        made(self.object)
    }
}

/// Destroys it, if it was made.
pub struct TempGuard<T: Destroy>(pub Temp<T>);

impl<T: Destroy> Drop for TempGuard<T> {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe {
            if *self.0.is_live {
                T::destroy(self.0.object);
                zap::dead(self.0.object);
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

/// The object goes elsewhere, and is destroyed there.
#[inline(always)]
pub fn take<T: Destroy>(scoped: Scoped<T>) -> T {
    unsafe {
        let object = core::ptr::read(&raw const scoped.0);
        core::mem::forget(scoped);
        object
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
