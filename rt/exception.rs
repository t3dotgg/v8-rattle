//! C++'s exceptions, for the units that are compiled with them: of V8 only Torque.
//!
//! What is thrown waits here, and each function that it comes through returns at once: `rt::ok!(f(x))` is the value of `f(x)`, or leaves the function
//! with one that nobody looks at. So every scope on the way ends as it always does, and destroys what is in it. cpp2rt knows which functions that is, and
//! puts nothing around a call of any other.
//!
//! ```
//! 'tried: {                                                       // try {
//!     'caught: {
//!         rt::tried!(c"5Error");
//!         rt::ok!(parse(source), break 'caught);                  //   parse(source);
//!         break 'tried;
//!     }
//!     if let Some(caught) = rt::caught::<Error>(c"5Error") {      // } catch (Error& e) {
//!         let e = caught.p();
//!         break 'tried;
//!     }
//!     return rt::nothing();                                       // }: it is of another type
//! }
//! ```

use crate::{Destroy, c_void, libc, this_thread};
use core::ffi::CStr;

/// The mangled name of a type for which a handler gets the object, and where that part of it starts.
pub struct Kind(pub &'static CStr, pub isize);

struct Exception {
    object: *mut c_void,
    kinds: &'static [Kind],
    destroy: Option<unsafe fn(*mut c_void)>,
    /// How many handlers have it. `throw;` in one of them may be caught inside of it.
    handlers: usize,
    /// What the handler around the first of them has caught.
    outer: *mut Exception,
}

/// What is on its way to a handler.
#[inline(always)]
fn thrown() -> *mut *mut Exception {
    this_thread!(*mut Exception)
}

/// What the innermost handler that runs has caught.
#[inline(always)]
fn handled() -> *mut *mut Exception {
    this_thread!(*mut Exception)
}

/// How many are on their way behind a destructor that runs now (`hide_thrown`).
#[inline(always)]
fn hidden() -> *mut i32 {
    this_thread!(i32)
}

#[inline(always)]
pub fn is_thrown() -> bool {
    unsafe { !(*thrown()).is_null() }
}

/// `std::uncaught_exceptions`
pub fn uncaught_exceptions() -> i32 {
    unsafe { *hidden() + is_thrown() as i32 }
}

/// The value of a call, or leaves if something was thrown in it: the function, or a block.
#[macro_export]
macro_rules! ok {
    ($value:expr) => {
        $crate::ok!($value, return $crate::nothing())
    };
    ($value:expr, $leave:expr) => {
        match $value {
            value => {
                if $crate::is_thrown() {
                    // It is `nothing()` as well.
                    core::mem::forget(value);
                    $leave
                }
                value
            }
        }
    };
}

/// What a function returns if something was thrown in it. Nobody looks at it, but for rustc it has to be a value of its type.
#[inline(always)]
pub fn nothing<T>() -> T {
    unsafe { core::mem::zeroed() }
}

/// A `try` whose body runs, and the mangled names of what its handlers catch. None: they catch everything.
pub struct Tried {
    pub kinds: &'static [&'static CStr],
    pub outer: *const Tried,
}

#[inline(always)]
pub fn innermost_try() -> *mut *const Tried {
    this_thread!(*const Tried)
}

impl Drop for Tried {
    #[inline(always)]
    fn drop(&mut self) {
        unsafe { *innermost_try() = self.outer };
    }
}

/// The start of a `try`. It ends with the block around it.
#[macro_export]
macro_rules! tried {
    ($($kind:expr),*) => {
        let rt_tried = $crate::Tried { kinds: &[$($kind),*], outer: *$crate::innermost_try() };
        *$crate::innermost_try() = &raw const rt_tried;
    };
}

/// As in C++, the program ends where something is thrown that nothing catches, and no destructor runs.
unsafe fn is_awaited(kinds: &[Kind]) -> bool {
    let mut it = *innermost_try();
    while !it.is_null() {
        let names = (*it).kinds;
        if names.is_empty() {
            return true;
        }
        for name in names {
            for kind in kinds {
                if kind.0 == *name {
                    return true;
                }
            }
        }
        it = (*it).outer;
    }
    false
}

/// Room for what is thrown. `throw` comes when the object is made.
pub unsafe fn exception<T>() -> *mut T {
    crate::alloc::operator_new(size_of::<T>()).cast::<T>()
}

#[cold]
pub unsafe fn throw<T: Destroy>(object: *mut T, kinds: &'static [Kind]) {
    throw_with(object.cast(), kinds, Some(core::mem::transmute::<unsafe fn(*mut T), unsafe fn(*mut c_void)>(T::destroy as unsafe fn(*mut T))))
}

/// The same for what needs no destructor.
#[cold]
pub unsafe fn throw_plain<T>(object: *mut T, kinds: &'static [Kind]) {
    throw_with(object.cast(), kinds, None)
}

unsafe fn throw_with(object: *mut c_void, kinds: &'static [Kind], destroy: Option<unsafe fn(*mut c_void)>) {
    let room = crate::alloc::operator_new(size_of::<Exception>()).cast::<Exception>();
    room.write(Exception { object, kinds, destroy, handlers: 0, outer: core::ptr::null_mut() });
    *thrown() = room;
    if !is_awaited(kinds) {
        uncaught();
    }
}

/// `throw;` in a handler: once more what it has caught.
#[cold]
pub unsafe fn throw_again() {
    if (*handled()).is_null() {
        uncaught();
    }
    *thrown() = *handled();
    if !is_awaited((**handled()).kinds) {
        uncaught();
    }
}

/// What a handler has caught. It is destroyed at the end of the handler.
pub struct Caught<T>(*mut T);

impl<T> Caught<T> {
    #[inline(always)]
    pub fn p(&self) -> crate::Made<T> {
        crate::made(self.0)
    }
}

impl<T> Drop for Caught<T> {
    fn drop(&mut self) {
        unsafe {
            let done = *handled();
            (*done).handlers -= 1;
            if (*done).handlers > 0 {
                return;
            }
            *handled() = (*done).outer;
            // If it is on its way again, the next handler destroys it.
            if done != *thrown() {
                let _hidden = hide_thrown();
                if let Some(destroy) = (*done).destroy {
                    destroy((*done).object);
                }
                crate::alloc::operator_delete((*done).object);
                crate::alloc::operator_delete(done.cast());
            }
        }
    }
}

unsafe fn catch<T>(object: *mut T) -> Option<Caught<T>> {
    let it = *thrown();
    if (*it).handlers == 0 {
        (*it).outer = *handled();
        *handled() = it;
    }
    (*it).handlers += 1;
    *thrown() = core::ptr::null_mut();
    Some(Caught(object))
}

/// `catch (T& e)`. `kind` is the mangled name of T.
#[cold]
pub unsafe fn caught<T>(kind: &CStr) -> Option<Caught<T>> {
    let it = *thrown();
    for known in (*it).kinds {
        if known.0 == kind {
            return catch((*it).object.cast::<u8>().offset(known.1).cast::<T>());
        }
    }
    None
}

/// `catch (...)`
#[cold]
pub unsafe fn caught_any() -> Option<Caught<c_void>> {
    catch((**thrown()).object)
}

/// Lets a destructor run on the way to a handler as if nothing had been thrown.
pub struct Hidden(*mut Exception);

#[inline(always)]
pub fn hide_thrown() -> Hidden {
    unsafe {
        let it = *thrown();
        if !it.is_null() {
            *thrown() = core::ptr::null_mut();
            *hidden() += 1;
        }
        Hidden(it)
    }
}

impl Drop for Hidden {
    #[inline(always)]
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                *thrown() = self.0;
                *hidden() -= 1;
            }
        }
    }
}

/// A part of an object that isn't finished. If something is thrown before it is, the part is destroyed.
pub struct Part<T: Destroy>(*mut T);

#[inline(always)]
pub fn part<T: Destroy>(part: *mut T) -> Part<T> {
    Part(part)
}

impl<T: Destroy> Drop for Part<T> {
    #[inline(always)]
    fn drop(&mut self) {
        if is_thrown() {
            unsafe { T::destroy(self.0) };
        }
    }
}

/// The same for the first `count` elements of an array.
pub struct Parts<T: Destroy>(*mut T, *const usize);

#[inline(always)]
pub fn parts<T: Destroy>(first: *mut T, count: *const usize) -> Parts<T> {
    Parts(first, count)
}

impl<T: Destroy> Drop for Parts<T> {
    #[inline(always)]
    fn drop(&mut self) {
        if is_thrown() {
            unsafe { crate::object::destroy_array(self.0, *self.1) };
        }
    }
}

/// Runs `undo` if something is thrown before the scope ends.
pub struct OnThrow<F: FnMut()>(F);

#[inline(always)]
pub fn on_throw<F: FnMut()>(undo: F) -> OnThrow<F> {
    OnThrow(undo)
}

impl<F: FnMut()> Drop for OnThrow<F> {
    #[inline(always)]
    fn drop(&mut self) {
        if is_thrown() {
            let _hidden = hide_thrown();
            (self.0)();
        }
    }
}

/// `construct_array` with a `construct` that may throw. Then there are no more elements, and those before are destroyed.
#[inline(always)]
pub unsafe fn construct_array_of_parts<T: Destroy, F: FnMut(*mut T)>(first: *mut T, count: usize, mut construct: F) {
    let mut i = 0usize;
    while i < count {
        construct(first.add(i));
        if is_thrown() {
            crate::object::destroy_array(first, i);
            return;
        }
        i = i.wrapping_add(1);
    }
}

/// The same for elements without a destructor.
#[inline(always)]
pub unsafe fn construct_array_until_thrown<T, F: FnMut(*mut T)>(first: *mut T, count: usize, mut construct: F) {
    let mut i = 0usize;
    while i < count && !is_thrown() {
        construct(first.add(i));
        i = i.wrapping_add(1);
    }
}

unsafe extern "C" {
    fn rt_terminate() -> !;
}

/// Something was thrown that has no handler, or that a function without exceptions would let through. As in C++, `std::terminate` counts as its handler:
/// the program may have a function for that, which looks at it with `throw;`.
#[cold]
#[inline(never)]
pub fn uncaught() -> ! {
    unsafe {
        if is_thrown() {
            core::mem::forget(caught_any());
        }
        rt_terminate()
    }
}
