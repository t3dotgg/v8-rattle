//! C++'s pointers as a type of ours.
//!
//! ```
//! p.x                 // p->x          p finds the way to its object, also to a base class of it
//! p.f(a)              // p->f(a)
//! p.m().x = 1;        // p->x = 1      the object for one who writes to it
//! x.p()               // &x            for any `x` that has a place: a variable, a field, an element
//! ```
//! A `Ptr` may be null or point to anything, and nothing checks that. It is a number to the optimizer, as `*mut T` is.

use core::cmp::Ordering;
use core::ops::{Deref, DerefMut};

#[repr(transparent)]
pub struct Ptr<T>(*mut T);

unsafe impl<T> Send for Ptr<T> {}
unsafe impl<T> Sync for Ptr<T> {}

impl<T> Clone for Ptr<T> {
    #[inline(always)]
    fn clone(&self) -> Self { *self }
}
impl<T> Copy for Ptr<T> {}

impl<T> PartialEq for Ptr<T> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool { self.0 == other.0 }
}
impl<T> Eq for Ptr<T> {}
impl<T> PartialOrd for Ptr<T> {
    #[inline(always)]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { self.0.partial_cmp(&other.0) }
    // In Rattle these are final, and the same.
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    fn lt(&self, other: &Self) -> bool { self.0 < other.0 }
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    fn le(&self, other: &Self) -> bool { self.0 <= other.0 }
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    fn gt(&self, other: &Self) -> bool { self.0 > other.0 }
    #[cfg(not(feature = "rattle"))]
    #[inline(always)]
    fn ge(&self, other: &Self) -> bool { self.0 >= other.0 }
}

impl<T> Deref for Ptr<T> {
    type Target = T;
    #[inline(always)]
    fn deref(&self) -> &T { unsafe { &*self.0 } }
}
impl<T> DerefMut for Ptr<T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut T { unsafe { &mut *self.0 } }
}

impl<T> Ptr<T> {
    #[inline(always)]
    pub const fn null() -> Self { Ptr(core::ptr::null_mut()) }

    /// From what C and machine code have.
    #[inline(always)]
    pub const fn new(p: *const T) -> Self { Ptr(p.cast_mut()) }

    /// Of a temporary, which lives to the end of the statement.
    #[inline(always)]
    pub const fn to(object: &mut T) -> Self { Ptr(&raw mut *object) }

    #[inline(always)]
    pub const fn raw(self) -> *mut T { self.0 }

    #[inline(always)]
    pub fn is_null(self) -> bool { self.0.is_null() }

    /// The object for one who writes to it. Nobody looks how long it lives, and who else has it.
    #[inline(always)]
    pub fn m<'a>(self) -> &'a mut T { unsafe { &mut *self.0 } }

    /// `static_cast` to a derived class, or `reinterpret_cast`.
    #[inline(always)]
    pub const fn cast<U>(self) -> Ptr<U> { Ptr(self.0.cast::<U>()) }

    // Arithmetic, in objects. The result has to lie in the same array, or right behind it.

    #[inline(always)]
    pub const fn add(self, n: usize) -> Self { Ptr(unsafe { self.0.add(n) }) }
    #[inline(always)]
    pub const fn sub(self, n: usize) -> Self { Ptr(unsafe { self.0.sub(n) }) }
    #[inline(always)]
    pub const fn offset(self, n: isize) -> Self { Ptr(unsafe { self.0.offset(n) }) }
    #[inline(always)]
    pub fn wrapping_add(self, n: usize) -> Self { Ptr(self.0.wrapping_add(n)) }
    #[inline(always)]
    pub fn wrapping_sub(self, n: usize) -> Self { Ptr(self.0.wrapping_sub(n)) }
    #[inline(always)]
    pub fn wrapping_offset(self, n: isize) -> Self { Ptr(self.0.wrapping_offset(n)) }
    #[inline(always)]
    pub fn offset_from(self, other: Self) -> isize { unsafe { self.0.offset_from(other.0) } }

    /// For a field of a packed class, which may lie anywhere.
    #[inline(always)]
    pub fn read_unaligned(self) -> T { unsafe { self.0.read_unaligned() } }
    #[inline(always)]
    pub fn write_unaligned(self, value: T) { unsafe { self.0.write_unaligned(value) } }
    #[inline(always)]
    pub fn write_bytes(self, byte: u8, count: usize) { unsafe { self.0.write_bytes(byte, count) } }
}

/// `*mut T`, `*const T` and `Ptr<T>`: what the functions of this crate take.
pub trait Pointer: Copy {
    type Of;
    fn address(self) -> *mut Self::Of;
    fn make(p: *mut Self::Of) -> Self;
}
impl<T> Pointer for *mut T {
    type Of = T;
    #[inline(always)]
    fn address(self) -> *mut T { self }
    #[inline(always)]
    fn make(p: *mut T) -> Self { p }
}
impl<T> Pointer for *const T {
    type Of = T;
    #[inline(always)]
    fn address(self) -> *mut T { self.cast_mut() }
    #[inline(always)]
    fn make(p: *mut T) -> Self { p }
}
impl<T> Pointer for Ptr<T> {
    type Of = T;
    #[inline(always)]
    fn address(self) -> *mut T { self.0 }
    #[inline(always)]
    fn make(p: *mut T) -> Self { Ptr(p) }
}

impl<T> From<*const T> for Ptr<T> {
    #[inline(always)]
    fn from(p: *const T) -> Self { Ptr::new(p) }
}
impl<T> From<*mut T> for Ptr<T> {
    #[inline(always)]
    fn from(p: *mut T) -> Self { Ptr(p) }
}

/// What a function of this crate gives: a `Ptr<T>`, or with the feature `raw_pointers` (`--style no-pointers`) a `*mut T`, and a `*const T` for what nobody may change.
#[cfg(not(feature = "raw_pointers"))]
mod given {
    pub type Made<T> = super::Ptr<T>;
    pub type MadeConst<T> = super::Ptr<T>;
    #[inline(always)]
    pub const fn made<T>(p: *mut T) -> Made<T> { super::Ptr::new(p) }
    #[inline(always)]
    pub const fn made_const<T>(p: *const T) -> MadeConst<T> { super::Ptr::new(p) }
    #[inline(always)]
    pub const fn plain<T>(p: MadeConst<T>) -> *const T { p.raw() }
    #[inline(always)]
    pub const fn this<'a, T>(p: Made<T>) -> &'a T { unsafe { &*p.raw() } }
    /// What a function that fills a place may want of it.
    pub trait ToFill<T> {
        unsafe fn to_fill(p: Made<T>) -> Self;
    }
    impl<T> ToFill<T> for Made<T> {
        #[inline(always)]
        unsafe fn to_fill(p: Made<T>) -> Self { p }
    }
    impl<T> ToFill<T> for *mut T {
        #[inline(always)]
        unsafe fn to_fill(p: Made<T>) -> Self { p.raw() }
    }
    impl<T> ToFill<T> for &T {
        #[inline(always)]
        unsafe fn to_fill(p: Made<T>) -> Self { this(p) }
    }
    #[inline(always)]
    pub unsafe fn to_fill<T, P: ToFill<T>>(p: Made<T>) -> P { P::to_fill(p) }
}
#[cfg(feature = "raw_pointers")]
mod given {
    pub type Made<T> = *mut T;
    pub type MadeConst<T> = *const T;
    #[inline(always)]
    pub const fn made<T>(p: *mut T) -> Made<T> { p }
    #[inline(always)]
    pub const fn made_const<T>(p: *const T) -> MadeConst<T> { p }
    #[inline(always)]
    pub const fn plain<T>(p: MadeConst<T>) -> *const T { p }
    /// The object of a method that code by hand calls: `C::f(rt::this(p), a)`.
    #[inline(always)]
    pub const fn this<T>(p: Made<T>) -> *mut T { p }
}
pub use given::*;

/// A text of C: `c"%d".p()`
pub trait Text {
    fn p(self) -> Ptr<i8>;
}
impl Text for &core::ffi::CStr {
    #[inline(always)]
    fn p(self) -> Ptr<i8> { Ptr::new(self.as_ptr()) }
}

/// Whatever has a place.
pub trait Place: Sized {
    /// Its address: C++'s `&x`, and `this` for `self`.
    #[inline(always)]
    fn p(&self) -> Ptr<Self> { Ptr((&raw const *self).cast_mut()) }

    /// To write to it behind a `&self`.
    #[inline(always)]
    #[allow(clippy::mut_from_ref)]
    fn m(&self) -> &mut Self { unsafe { &mut *(&raw const *self).cast_mut() } }
}
impl<T> Place for T {}

/// The second base class of an object, `$base`, which begins where the first one, `$first`, ends: for a class whose type the code around doesn't know.
/// `rt::base_after!(self.asm(), AssemblerData, Stack).bind(block)`.
#[macro_export]
macro_rules! base_after {
    ($object:expr, $first:ty, $base:ty) => {
        $object.cast::<u8>().add(size_of::<$first>()).cast::<$base>()
    };
}

/// The first base of a class, which is the field `base`: an object finds by itself what that has. `array.map()`, `array.map_`.
/// `Node as NodeBase`: the fields of the base are written out in the class, and start where it starts.
#[macro_export]
macro_rules! derives {
    ([$($parameters:tt)*] $class:ty, $field:ident: $base:ty) => {
        $crate::derives!([$($parameters)*] $class, $base, |this| &this.$field, |this| &mut this.$field);
    };
    ([$($parameters:tt)*] $class:ty as $base:ty) => {
        $crate::derives!([$($parameters)*] $class, $base, |this| unsafe { &*(&raw const *this).cast() }, |this| unsafe { &mut *(&raw mut *this).cast() });
    };
    ([$($parameters:tt)*] $class:ty, $base:ty, |$this:ident| $from:expr, |$this_mut:ident| $from_mut:expr) => {
        impl<$($parameters)*> core::ops::Deref for $class {
            type Target = $base;
            #[inline(always)]
            fn deref(&self) -> &$base {
                let $this = self;
                $from
            }
        }
        impl<$($parameters)*> core::ops::DerefMut for $class {
            #[inline(always)]
            fn deref_mut(&mut self) -> &mut $base {
                let $this_mut = self;
                $from_mut
            }
        }
    };
    ($($class:tt)*) => { $crate::derives!([] $($class)*); };
}

/// What the `->` of a class of C++ leads to: its objects find what that has, as with `->`. `handle.map()`.
#[macro_export]
macro_rules! leads {
    ([$($parameters:tt)*] $class:ty => $to:ty, |$this:ident| $pointer:expr $(, where $($bounds:tt)*)?) => {
        impl<$($parameters)*> core::ops::Deref for $class $(where $($bounds)*)? {
            type Target = $to;
            #[inline(always)]
            fn deref(&self) -> &$to {
                let $this = self;
                unsafe { &*$pointer.raw() }
            }
        }
        impl<$($parameters)*> core::ops::DerefMut for $class $(where $($bounds)*)? {
            #[inline(always)]
            fn deref_mut(&mut self) -> &mut $to {
                let $this = &*self;
                unsafe { &mut *$pointer.raw() }
            }
        }
    };
    ($($class:tt)*) => { $crate::leads!([] $($class)*); };
}

impl<T> crate::Walk for Ptr<T> {
    type Of = T;
    #[inline(always)]
    fn following(self) -> Self { self.wrapping_add(1) }
    #[inline(always)]
    unsafe fn value(self) -> T
    where
        T: Copy,
    {
        *self
    }
}

impl<T, const N: usize> crate::WalkArray for Ptr<[T; N]> {
    type At = Ptr<T>;
    const LEN: usize = N;
    #[inline(always)]
    fn ends(self) -> (Ptr<T>, Ptr<T>) { (self.cast::<T>(), self.cast::<T>().wrapping_add(N)) }
}

impl<T> crate::Destroy for Ptr<T> {}

impl<T> crate::VaArg for Ptr<T> {
    #[inline(always)]
    fn word(self) -> u64 { self.0 as usize as u64 }
    #[inline(always)]
    unsafe fn take(list: *mut crate::VaList) -> Self { Ptr(<*mut T as crate::VaArg>::take(list)) }
}

/// The functions of this crate for any kind of pointer. They stand in the place of those with the same names, but not with the feature `raw_pointers`.
#[cfg(not(feature = "raw_pointers"))]
pub mod ours {
    use super::{Pointer, Ptr};
    use crate::exception as thrown;
    use crate::{Destroy, alloc, arith, atomic, c_void, direct, mem, object, ptr, translated, va};

    // Objects.

    #[inline(always)]
    pub fn guard<P: Pointer<Of: Destroy>>(object: P) -> object::Guard<P::Of> { object::guard(object.address()) }
    #[inline(always)]
    pub unsafe fn new_at<P: Pointer>(at: P, object: P::Of) -> P {
        *at.address() = object;
        at
    }
    #[inline(always)]
    pub unsafe fn exchange<P: Pointer<Of: Copy>>(p: P, value: P::Of) -> P::Of { ptr::exchange(p.address(), value) }
    #[inline(always)]
    pub fn ptr_diff<P: Pointer, Q: Pointer<Of = P::Of>>(a: P, b: Q) -> isize { ptr::ptr_diff(a.address(), b.address()) }
    #[inline(always)]
    pub unsafe fn load_volatile<T: Copy>(p: impl Pointer<Of = T>) -> T { atomic::load_volatile(p.address()) }
    #[inline(always)]
    pub unsafe fn store_volatile<P: Pointer<Of: Copy>>(p: P, value: P::Of) { atomic::store_volatile(p.address(), value) }
    #[inline(always)]
    pub unsafe fn destroy_array<P: Pointer<Of: Destroy>>(first: P, count: usize) { object::destroy_array(first.address(), count) }
    #[inline(always)]
    pub unsafe fn construct_array<P: Pointer, F: FnMut(P)>(first: P, count: usize, mut construct: F) {
        object::construct_array(first.address(), count, |at| construct(P::make(at)))
    }
    #[inline(always)]
    pub unsafe fn construct_array_of_parts<P: Pointer<Of: Destroy>, F: FnMut(P)>(first: P, count: usize, mut construct: F) {
        thrown::construct_array_of_parts(first.address(), count, |at| construct(P::make(at)))
    }
    #[inline(always)]
    pub unsafe fn construct_array_until_thrown<P: Pointer, F: FnMut(P)>(first: P, count: usize, mut construct: F) {
        thrown::construct_array_until_thrown(first.address(), count, |at| construct(P::make(at)))
    }
    #[inline(always)]
    pub unsafe fn start_array<T, R: Pointer>(room: R, count: usize) -> Ptr<T> { Ptr::new(object::start_array::<T, R::Of>(room.address(), count)) }
    #[inline(always)]
    pub unsafe fn array_count<P: Pointer>(first: P) -> usize { object::array_count(first.address()) }
    #[inline(always)]
    pub unsafe fn array_room<P: Pointer>(first: P) -> Ptr<c_void> { Ptr::new(object::array_room(first.address())) }
    #[inline(always)]
    pub unsafe fn at_exit<P: Pointer>(object: P, destroy: unsafe fn(*mut P::Of)) { crate::guard::at_exit(object.address(), destroy) }
    #[inline(always)]
    pub unsafe fn at_thread_exit<P: Pointer>(object: P, destroy: unsafe fn(*mut P::Of)) { crate::local::at_thread_exit(object.address(), destroy) }
    #[inline(always)]
    pub unsafe fn virtual_base<T, Base>(object: Ptr<T>, at: isize) -> Ptr<Base> { Ptr::new(translated::virtual_base::<T, Base>(object.raw(), at)) }
    #[inline(always)]
    pub fn member_at<T, C: Pointer>(object: C, offset: isize) -> Ptr<T> { Ptr::new(crate::function::member_at::<T, C::Of>(object.address(), offset)) }

    // Exceptions.

    #[inline(always)]
    pub fn part<P: Pointer<Of: Destroy>>(part: P) -> thrown::Part<P::Of> { thrown::part(part.address()) }
    #[inline(always)]
    pub fn parts<P: Pointer<Of: Destroy>, N: Pointer<Of = usize>>(first: P, count: N) -> thrown::Parts<P::Of> { thrown::parts(first.address(), count.address()) }
    #[inline(always)]
    pub unsafe fn exception<T>() -> Ptr<T> { Ptr::new(thrown::exception::<T>()) }
    #[inline(always)]
    pub unsafe fn throw<P: Pointer<Of: Destroy>>(object: P, kinds: &'static [thrown::Kind]) { thrown::throw(object.address(), kinds) }
    #[inline(always)]
    pub unsafe fn throw_plain<P: Pointer>(object: P, kinds: &'static [thrown::Kind]) { thrown::throw_plain(object.address(), kinds) }

    // Memory.

    #[inline(always)]
    pub unsafe fn operator_new(size: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new(size)) }
    #[inline(always)]
    pub unsafe fn operator_new_aligned(size: usize, align: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_aligned(size, align)) }
    #[inline(always)]
    pub unsafe fn operator_new_nothrow(size: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_nothrow(size)) }
    #[inline(always)]
    pub unsafe fn operator_new_aligned_nothrow(size: usize, align: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_aligned_nothrow(size, align)) }
    #[inline(always)]
    pub unsafe fn operator_delete<P: Pointer>(p: P) { alloc::operator_delete(p.address().cast()) }
    #[inline(always)]
    pub unsafe fn operator_delete_aligned<P: Pointer>(p: P, align: usize) { alloc::operator_delete_aligned(p.address().cast(), align) }
    #[inline(always)]
    pub unsafe fn operator_new_array(size: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_array(size)) }
    #[inline(always)]
    pub unsafe fn operator_new_array_aligned(size: usize, align: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_array_aligned(size, align)) }
    #[inline(always)]
    pub unsafe fn operator_new_array_nothrow(size: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_array_nothrow(size)) }
    #[inline(always)]
    pub unsafe fn operator_new_array_aligned_nothrow(size: usize, align: usize) -> Ptr<c_void> { Ptr::new(alloc::operator_new_array_aligned_nothrow(size, align)) }
    #[inline(always)]
    pub unsafe fn operator_delete_array<P: Pointer>(p: P) { alloc::operator_delete_array(p.address().cast()) }
    #[inline(always)]
    pub unsafe fn operator_delete_array_aligned<P: Pointer>(p: P, align: usize) { alloc::operator_delete_array_aligned(p.address().cast(), align) }
    #[inline(always)]
    pub unsafe fn malloc(size: usize) -> Ptr<c_void> { Ptr::new(alloc::malloc(size)) }
    #[inline(always)]
    pub unsafe fn calloc(count: usize, size: usize) -> Ptr<c_void> { Ptr::new(alloc::calloc(count, size)) }
    #[inline(always)]
    pub unsafe fn realloc<P: Pointer>(room: P, size: usize) -> Ptr<c_void> { Ptr::new(alloc::realloc(room.address().cast(), size)) }
    #[inline(always)]
    pub unsafe fn free<P: Pointer>(room: P) { alloc::free(room.address().cast()) }
    #[inline(always)]
    pub unsafe fn malloc_usable_size<P: Pointer>(room: P) -> usize { alloc::malloc_usable_size(room.address().cast()) }

    #[inline(always)]
    pub unsafe fn memcpy<A: Pointer, B: Pointer>(to: A, from: B, n: usize) -> A {
        direct::memcpy(to.address().cast(), from.address().cast(), n);
        to
    }
    #[inline(always)]
    pub unsafe fn memmove<A: Pointer, B: Pointer>(to: A, from: B, n: usize) -> A {
        direct::memmove(to.address().cast(), from.address().cast(), n);
        to
    }
    #[inline(always)]
    pub unsafe fn memset<A: Pointer>(to: A, byte: i32, n: usize) -> A {
        direct::memset(to.address().cast(), byte, n);
        to
    }
    #[inline(always)]
    pub unsafe fn memcmp<A: Pointer, B: Pointer>(a: A, b: B, n: usize) -> i32 { direct::memcmp(a.address().cast(), b.address().cast(), n) }
    #[inline(always)]
    pub unsafe fn memchr<A: Pointer>(p: A, byte: i32, n: usize) -> A { A::make(direct::memchr(p.address().cast(), byte, n).cast()) }
    #[inline(always)]
    pub unsafe fn strlen<A: Pointer<Of = i8>>(text: A) -> usize { direct::strlen(text.address()) }
    #[inline(always)]
    pub unsafe fn memcpy_inline<A: Pointer, B: Pointer>(to: A, from: B, n: usize) -> A {
        mem::memcpy_inline(to.address(), from.address(), n);
        to
    }
    #[inline(always)]
    pub unsafe fn memmove_inline<A: Pointer, B: Pointer>(to: A, from: B, n: usize) -> A {
        mem::memmove_inline(to.address(), from.address(), n);
        to
    }
    #[inline(always)]
    pub unsafe fn memset_inline<A: Pointer>(to: A, byte: i32, n: usize) -> A {
        mem::memset_inline(to.address(), byte, n);
        to
    }
    #[inline(always)]
    pub unsafe fn copy_bytes<A: Pointer<Of = u8>, B: Pointer<Of = u8>>(to: A, from: B, n: usize) { mem::copy_bytes(to.address(), from.address(), n) }

    // Lists of arguments, and C's functions that take one.

    #[inline(always)]
    pub unsafe fn va_start<P: Pointer<Of = va::VaList>>(list: P, given: va::Varargs) { va::va_start(list.address(), given) }
    #[inline(always)]
    pub unsafe fn va_start_of_any<P: Pointer<Of = va::VaList>>(list: P, given: va::Varargs) { va::va_start_of_any(list.address(), given) }
    #[inline(always)]
    pub unsafe fn va_copy<P: Pointer<Of = va::VaList>, Q: Pointer<Of = va::VaList>>(to: P, from: Q) { va::va_copy(to.address(), from.address()) }
    #[inline(always)]
    pub unsafe fn va_end<P: Pointer<Of = va::VaList>>(_list: P) {}
    #[inline(always)]
    pub unsafe fn va_arg<T: va::VaArg>(list: impl Pointer<Of = va::VaList>) -> T { va::va_arg::<T>(list.address()) }

    pub unsafe fn printf<P: Pointer<Of = i8>>(format: P, rest: va::Varargs) -> i32 { va::printf(format.address(), rest) }
    pub unsafe fn sprintf<P: Pointer<Of = i8>, Q: Pointer<Of = i8>>(to: P, format: Q, rest: va::Varargs) -> i32 { va::sprintf(to.address(), format.address(), rest) }
    pub unsafe fn snprintf<P: Pointer<Of = i8>, Q: Pointer<Of = i8>>(to: P, size: usize, format: Q, rest: va::Varargs) -> i32 { va::snprintf(to.address(), size, format.address(), rest) }
    pub unsafe fn scanf<P: Pointer<Of = i8>>(format: P, rest: va::Varargs) -> i32 { va::scanf(format.address(), rest) }
    pub unsafe fn sscanf<P: Pointer<Of = i8>, Q: Pointer<Of = i8>>(from: P, format: Q, rest: va::Varargs) -> i32 { va::sscanf(from.address(), format.address(), rest) }
    pub unsafe fn fprintf<F: Pointer, P: Pointer<Of = i8>>(file: F, format: P, rest: va::Varargs) -> i32 { va::fprintf(file.address(), format.address(), rest) }
    pub unsafe fn fscanf<F: Pointer, P: Pointer<Of = i8>>(file: F, format: P, rest: va::Varargs) -> i32 { va::fscanf(file.address(), format.address(), rest) }

    // Numbers.

    #[inline(always)]
    pub unsafe fn addc<T: arith::Carrying, P: Pointer<Of = T>>(a: T, b: T, carry: T, over: P) -> T { arith::addc(a, b, carry, over.address()) }
    #[inline(always)]
    pub unsafe fn subc<T: arith::Carrying, P: Pointer<Of = T>>(a: T, b: T, borrow: T, over: P) -> T { arith::subc(a, b, borrow, over.address()) }
    #[inline(always)]
    pub unsafe fn div_wide<P: Pointer<Of = usize>>(high: usize, low: usize, divisor: usize, remainder: P) -> usize { arith::div_wide(high, low, divisor, remainder.address()) }
    #[inline(always)]
    pub unsafe fn add_overflow<T: arith::Overflowing, P: Pointer<Of = T>>(a: T, b: T, result: P) -> bool { arith::add_overflow(a, b, result.address()) }
    #[inline(always)]
    pub unsafe fn sub_overflow<T: arith::Overflowing, P: Pointer<Of = T>>(a: T, b: T, result: P) -> bool { arith::sub_overflow(a, b, result.address()) }
    #[inline(always)]
    pub unsafe fn mul_overflow<T: arith::Overflowing, P: Pointer<Of = T>>(a: T, b: T, result: P) -> bool { arith::mul_overflow(a, b, result.address()) }

    // Atomics.

    #[inline(always)]
    pub unsafe fn atomic_load<P: Pointer<Of: Copy>>(p: P, order: i32) -> P::Of { atomic::atomic_load(p.address(), order) }
    #[inline(always)]
    pub unsafe fn atomic_store<P: Pointer<Of: Copy>>(p: P, value: P::Of, order: i32) { atomic::atomic_store(p.address(), value, order) }
    #[inline(always)]
    pub unsafe fn atomic_set_bits<P: Pointer<Of: Copy>>(p: P, mask: P::Of, order: i32) -> bool { atomic::atomic_set_bits(p.address(), mask, order) }
    #[inline(always)]
    pub unsafe fn atomic_init<P: Pointer<Of: Copy>>(p: P, value: P::Of) { atomic::atomic_init(p.address(), value) }
    #[inline(always)]
    pub unsafe fn atomic_compare_exchange_strong<P: Pointer<Of: Copy>, Q: Pointer<Of = P::Of>>(p: P, expected: Q, desired: P::Of, order: i32, failure: i32) -> bool {
        atomic::atomic_compare_exchange_strong(p.address(), expected.address(), desired, order, failure)
    }
    #[inline(always)]
    pub unsafe fn atomic_compare_exchange_weak<P: Pointer<Of: Copy>, Q: Pointer<Of = P::Of>>(p: P, expected: Q, desired: P::Of, order: i32, failure: i32) -> bool {
        atomic::atomic_compare_exchange_weak(p.address(), expected.address(), desired, order, failure)
    }
    #[inline(always)]
    pub unsafe fn sync_bool_compare_and_swap<P: Pointer<Of: Copy>>(p: P, expected: P::Of, desired: P::Of) -> bool { atomic::sync_bool_compare_and_swap(p.address(), expected, desired) }
    #[inline(always)]
    pub unsafe fn sync_val_compare_and_swap<P: Pointer<Of: Copy>>(p: P, expected: P::Of, desired: P::Of) -> P::Of { atomic::sync_val_compare_and_swap(p.address(), expected, desired) }

    macro_rules! changes {
        ($($name:ident)*) => { $(
            #[inline(always)]
            pub unsafe fn $name<P: Pointer<Of: Copy>>(p: P, value: P::Of, order: i32) -> P::Of { atomic::$name(p.address(), value, order) }
        )* };
    }
    changes! {
        atomic_exchange atomic_fetch_add atomic_fetch_sub atomic_fetch_and atomic_fetch_or atomic_fetch_xor atomic_fetch_nand
        atomic_add_fetch atomic_sub_fetch atomic_and_fetch atomic_or_fetch atomic_xor_fetch atomic_nand_fetch
    }
    macro_rules! moves {
        ($($name:ident)*) => { $(
            #[inline(always)]
            pub unsafe fn $name<T>(p: Ptr<Ptr<T>>, by: isize, order: i32) -> Ptr<T> { Ptr::new(atomic::$name(p.raw().cast::<*mut T>(), by, order)) }
        )* };
    }
    moves! { atomic_fetch_add_bytes atomic_fetch_sub_bytes atomic_fetch_add_pointer atomic_fetch_sub_pointer }
}
