//! Closures in objects that hide their type: `absl::FunctionRef`, which has the address of one, and `std::function`, which has a copy.
//!
//! Both keep the address of a function that gets the closure's and calls it. C++ makes one for each type of lambda from a template. A pointer to a generic function costs
//! Rattle 4,800 instructions before `main`, and one to a closure without captures, written where all types are known, costs nothing. So these are macros, which write that
//! closure where the other one is:
//!
//! ```
//! isolate.safepoint.iterate_local_heaps(rt::function_ref!(move |heap: *mut LocalHeap| { (*heap).n += *n; }));
//! let mut done: function<unsafe fn(*const __policy_storage, i32)> = rt::function!(move |id: i32| finish(this, id));
//! ```
//!
//! A `std::function` has room for two words, a function that calls what it keeps, and a policy: how to copy and destroy what didn't fit in the room.
//!
//! libc++ makes a policy for each type. Rust has no `extern "C"` function that is generic, but a closure here is only bytes (it is `Copy`): so there are two policies, and
//! a closure that lies elsewhere has its size before it.

use crate::{Const, c_void, same_bytes};
use core::marker::PhantomData;

/// A class that keeps the address of a closure and of who calls it. `keeps!` says it of one.
pub trait Keeps: Sized {
    /// The type of the function that calls it, which gets the address first.
    type Call: Copy;
    unsafe fn keep(what: *const c_void, call: Self::Call) -> Self;
}

/// One that keeps a copy.
pub trait Stores: Sized {
    type Call: Copy;
    unsafe fn store<F: Copy>(what: *const F, call: Self::Call) -> Self;
}

/// `rt::keeps!([T: Copy] FunctionRef<T> = T, ptr, invoker);`
#[macro_export]
macro_rules! keeps {
    ([$($parameters:tt)*] $class:ty = $call:ty, $what:ident, $function:ident) => {
        impl<$($parameters)*> $crate::Keeps for $class {
            type Call = $call;
            #[inline(always)]
            unsafe fn keep(what: *const $crate::c_void, call: $call) -> Self { Self { $what: $crate::same_bytes(what), $function: Some(call) } }
        }
    };
    ([$($parameters:tt)*] $class:ty = $call:ty, $inner:ident) => {
        impl<$($parameters)*> $crate::Keeps for $class {
            type Call = $call;
            #[inline(always)]
            unsafe fn keep(what: *const $crate::c_void, call: $call) -> Self { Self { $inner: $crate::Keeps::keep(what, call) } }
        }
    };
    ([$($parameters:tt)*] $class:ty = $call:ty, $inner:ident.$room:ident, $function:ident, $policy:ident) => {
        impl<$($parameters)*> $crate::Stores for $class {
            type Call = $call;
            #[inline(always)]
            unsafe fn store<F: Copy>(what: *const F, call: $call) -> Self {
                let mut all = core::mem::MaybeUninit::<Self>::zeroed().assume_init();
                all.$inner.$policy = $crate::same_bytes($crate::keep_closure((&raw mut all.$inner.$room).cast(), *what));
                all.$inner.$function = Some(call);
                all
            }
        }
    };
    ($($class:tt)*) => { $crate::keeps!([] $($class)*); };
}

/// Who calls an `F`, as a function of the type `Call`, which has another type for the address of the `F`.
pub struct Caller<F, Call>(Call, PhantomData<F>);

/// The closure that a `std::function` has in its room, or the address of.
pub struct Stored<F>(PhantomData<F>);

impl<F> core::ops::Deref for Stored<F> {
    type Target = F;
    #[inline(always)]
    fn deref(&self) -> &F { unsafe { &*kept_closure::<F>((&raw const *self).cast()) } }
}

#[inline(always)]
pub unsafe fn keep_ref<K: Keeps, F: Copy>(f: *const F, call: Caller<F, K::Call>) -> K { K::keep(f.cast(), call.0) }

#[inline(always)]
pub unsafe fn keep_copy<K: Stores, F: Copy>(f: *const F, call: Caller<Stored<F>, K::Call>) -> K { K::store(f, call.0) }

macro_rules! callers {
    ($($caller:ident $caller_ret:ident [$($arg:ident)*];)*) => {$(
        #[inline(always)]
        pub unsafe fn $caller<F, Object, $($arg,)* Result>(call: unsafe fn(*const F, $($arg),*) -> Result) -> Caller<F, unsafe fn(Object, $($arg),*) -> Result> {
            Caller(core::mem::transmute::<unsafe fn(*const F, $($arg),*) -> Result, unsafe fn(Object, $($arg),*) -> Result>(call), PhantomData)
        }
        /// The place for the result is before the object.
        #[inline(always)]
        pub unsafe fn $caller_ret<F, Object, Ret, $($arg,)* Result>(call: unsafe fn(Ret, *const F, $($arg),*) -> Result) -> Caller<F, unsafe fn(Ret, Object, $($arg),*) -> Result> {
            Caller(core::mem::transmute::<unsafe fn(Ret, *const F, $($arg),*) -> Result, unsafe fn(Ret, Object, $($arg),*) -> Result>(call), PhantomData)
        }
    )*};
}

callers! {
    caller_0 caller_ret_0 [];
    caller_1 caller_ret_1 [A];
    caller_2 caller_ret_2 [A B];
    caller_3 caller_ret_3 [A B C];
    caller_4 caller_ret_4 [A B C D];
    caller_5 caller_ret_5 [A B C D E];
    caller_6 caller_ret_6 [A B C D E G];
}

/// Who calls a closure with these parameters. An enum or a small struct comes as a number with the same bytes, since Rattle passes both through a pointer by their address.
#[macro_export]
macro_rules! caller {
    (@ret $caller:ident $ret:ident $f:ident $($a:ident)*) => { $crate::$caller(|$ret, $f $(, $a)*| $crate::same_bytes((*$f)($crate::same_bytes($ret) $(, $crate::same_bytes($a))*))) };
    (@ $caller:ident $f:ident $($a:ident)*) => { $crate::$caller(|$f $(, $a)*| $crate::same_bytes((*$f)($($crate::same_bytes($a)),*))) };
    () => { $crate::caller!(@ caller_0 f) };
    (ret) => { $crate::caller!(@ret caller_ret_0 ret f) };
    (ret $a:tt) => { $crate::caller!(@ret caller_ret_1 ret f a) };
    (ret $a:tt $b:tt) => { $crate::caller!(@ret caller_ret_2 ret f a b) };
    (ret $a:tt $b:tt $c:tt) => { $crate::caller!(@ret caller_ret_3 ret f a b c) };
    ($a:tt) => { $crate::caller!(@ caller_1 f a) };
    ($a:tt $b:tt) => { $crate::caller!(@ caller_2 f a b) };
    ($a:tt $b:tt $c:tt) => { $crate::caller!(@ caller_3 f a b c) };
    ($a:tt $b:tt $c:tt $d:tt) => { $crate::caller!(@ caller_4 f a b c d) };
    ($a:tt $b:tt $c:tt $d:tt $e:tt) => { $crate::caller!(@ caller_5 f a b c d e) };
    ($a:tt $b:tt $c:tt $d:tt $e:tt $g:tt) => { $crate::caller!(@ caller_6 f a b c d e g) };
}

/// A `FunctionRef` of a closure, which has to live as long. `function_ref!(callback(_, _))` is that of the closure which `callback` is, with two parameters.
#[macro_export]
macro_rules! function_ref {
    ($($closure:tt)*) => { $crate::kept!(@keep_ref $($closure)*) };
}

/// A `std::function` with a copy of a closure.
#[macro_export]
macro_rules! function {
    ($($closure:tt)*) => { $crate::kept!(@keep_copy $($closure)*) };
}

/// Finds the parameters of a closure. What it takes along may stand in a block with it: `{ let sum = &raw mut sum; move |x: i32| *sum += x }`.
#[macro_export]
macro_rules! kept {
    (@$how:ident [$($a:tt)*] $f:expr) => { $crate::$how(&$f, $crate::caller!($($a)*)) };
    (@$how:ident $(move)? || $($rest:tt)*) => { $crate::kept!(@$how [] move || $($rest)*) };
    (@$how:ident $(move)? |$($a:tt: $type:ty),*| $($rest:tt)*) => { $crate::kept!(@$how [$($a)*] move |$($a: $type),*| $($rest)*) };
    (@$how:ident { $(let $($name:ident)+ $(: $of:ty)? = $value:expr;)* move || $($rest:tt)* }) => {
        $crate::kept!(@$how [] { $(let $($name)+ $(: $of)? = $value;)* move || $($rest)* })
    };
    (@$how:ident { $(let $($name:ident)+ $(: $of:ty)? = $value:expr;)* move |$($a:tt: $type:ty),*| $($rest:tt)* }) => {
        $crate::kept!(@$how [$($a)*] { $(let $($name)+ $(: $of)? = $value;)* move |$($a: $type),*| $($rest)* })
    };
    (@$how:ident $f:tt($($a:tt),*)) => { $crate::kept!(@$how [$($a)*] $f) };
}

/// libc++'s `__function::__policy`.
#[repr(C)]
pub struct Policy {
    copy: Option<unsafe extern "C" fn(*const c_void) -> *mut c_void>,
    destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    is_empty: bool,
    type_info: *const c_void,
}

static IN_ROOM: Const<Policy> = Const::new(Policy { copy: None, destroy: None, is_empty: false, type_info: core::ptr::null() });
static ELSEWHERE: Const<Policy> = Const::new(Policy { copy: Some(copy), destroy: Some(destroy), is_empty: false, type_info: core::ptr::null() });

/// Where the closure starts behind its size.
const START: usize = 16;

const fn fits<F>() -> bool {
    size_of::<F>() <= 16 && align_of::<F>() <= 8
}

unsafe extern "C" fn copy(from: *const c_void) -> *mut c_void {
    let size = *from.cast::<usize>();
    let to = crate::alloc::operator_new(size);
    core::ptr::copy_nonoverlapping(from.cast::<u8>(), to.cast::<u8>(), size);
    to
}

unsafe extern "C" fn destroy(p: *mut c_void) {
    crate::alloc::operator_delete(p);
}

/// Puts a closure into a `std::function`'s room, or says there where it is. Gives the policy for it.
#[inline]
pub unsafe fn keep_closure<F: Copy>(room: *mut c_void, f: F) -> *const c_void {
    if fits::<F>() {
        room.cast::<F>().write(f);
        return (&raw const IN_ROOM).cast();
    }
    let size = START + size_of::<F>();
    let to = crate::alloc::operator_new(size);
    to.cast::<usize>().write(size);
    to.cast::<u8>().add(START).cast::<F>().write(f);
    room.cast::<*mut c_void>().write(to);
    (&raw const ELSEWHERE).cast()
}

/// Where `keep_closure` has put it.
#[inline(always)]
pub unsafe fn kept_closure<F>(room: *const c_void) -> *const F {
    if fits::<F>() { room.cast() } else { (*room.cast::<*const u8>()).add(START).cast() }
}
